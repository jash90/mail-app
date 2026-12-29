// Dev-only demo data mode — fictional account and mailbox for screenshots (see README → Demo Data Mode).
export { DEMO_ACCOUNT_ID, DEMO_USER, DEMO_THREADS } from './fixtures';
export { createDemoMailbox, DemoMailbox } from './services/mailbox';
export { createDemoGoogleApiTransport } from './services/transport';
export { createDemoAiProvider } from './services/aiProvider';
export { seedDemoCache } from './services/seed';
export type { DemoSeedDeps } from './services/seed';
export type {
  DemoThreadFixture,
  DemoMessageFixture,
  DemoContact,
} from './types';
