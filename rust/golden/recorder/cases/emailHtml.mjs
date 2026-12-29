export default {
  file: 'emailHtml.json',
  source: 'src/shared/services/emailHtml.ts',
  functions: {
    wrapHtml: {
      params: ['html'],
      cases: { 'a paragraph': { html: '<p>Hej</p>' } },
    },
  },
};
