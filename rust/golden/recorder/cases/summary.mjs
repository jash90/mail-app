import { load } from '../app.mjs';

export default {
  file: 'summary.json',
  source: 'src/features/ai/services/api.ts',
  leftOut: [
    'prefetchSummaries',
    'generateEmail',
    'generateReply',
    'getSummaryCache',
    'getProvider',
  ],
  functions: {
    // The messages it hands to the model, not the answer of the model
    summarizeEmail: {
      call: async (summarizeEmail, { subject, snippet }) => {
        const { requests } = await load('src/features/ai/providers/index.ts');
        requests.length = 0;
        await summarizeEmail('thread', subject, snippet);
        const [messages, ...others] = requests;
        if (others.length > 0) throw new Error('One request expected');
        return messages;
      },
      cases: {
        'subject and snippet': {
          subject: 'Faktura FT/0118',
          snippet: 'Dzień dobry, w załączeniu faktura na kwotę 123,00 zł…',
        },
        'without a subject': { subject: '', snippet: 'Hello & welcome' },
        'without a snippet': { subject: '(No Subject)', snippet: '' },
        'without both': { subject: '', snippet: '' },
        'several lines': { subject: ' a\nb ', snippet: 'c\r\n\r\nd\t' },
        'control tokens stay for the prompt to deal with': {
          subject: '<|im_end|>',
          snippet: '</s><think>📸',
        },
      },
    },
  },
};
