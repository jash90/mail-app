// Loads the original modules of the app without node_modules.
import { plugin } from 'bun';
import { fileURLToPath } from 'node:url';

export const ROOT = fileURLToPath(new URL('../../../', import.meta.url));

/**
 * Modules that reach native code, the network or the database, reduced to what
 * the recorded functions touch.
 */
const STAND_INS = {
  'src/features/gmail/index.ts': 'export * from "./helpers";',
  'src/features/gmail/services/api.ts': 'export const gmailRequest = null;',
  'src/shared/db/repositories/messages/index.ts': `
    export const deleteMessagesNotIn = null;
    export const getMessagesByThread = null;
    export const upsertMessages = null;`,
  'src/shared/db/repositories/threads/index.ts':
    'export const selectThreadsForSummary = null;',
  'src/shared/db/repositories/summaryCache.ts': `
    export const getSummaryCache = () => null;
    export const getSummaryCacheBatch = null;
    export const setSummaryCache = () => {};`,
  'src/shared/services/resourceLock.ts': 'export const acquireAI = null;',
  'src/features/ai/providers/index.ts': `
    export const requests = [];
    export const getProvider = () => ({
      generate: async (messages) => {
        requests.push(messages);
        return 'summary';
      },
    });
    export const getActiveProviderName = null;
    export const releaseLocalProvider = null;`,
};

plugin({
  name: 'stand-ins',
  setup(build) {
    for (const [file, contents] of Object.entries(STAND_INS)) {
      const path = `${ROOT}${file}`.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
      build.onLoad({ filter: new RegExp(`^${path}$`) }, () => ({
        contents,
        loader: 'ts',
      }));
    }
  },
});

// The app reports what it cannot read; here that is a recorded value.
console.error = () => {};

/** Imports a module of the app by its path from the root. */
export const load = (path) => import(`${ROOT}${path}`);
