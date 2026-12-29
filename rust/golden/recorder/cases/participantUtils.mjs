const me = { name: 'Me', email: 'me@example.com' };
const ola = { name: 'Ola', email: 'ola@example.com' };
const bot = { name: null, email: 'bot@example.com' };

const lists = {
  nobody: [],
  'only the user': [me],
  'the user first': [me, ola, bot],
  'someone else first': [bot, me, ola],
  'the user in capitals': [{ ...me, email: 'ME@Example.com' }, ola],
  'empty name': [{ name: '', email: 'x@example.com' }],
  'no name and no address': [{ name: null, email: '' }, ola],
};

const withUser = (userEmail) =>
  Object.fromEntries(
    Object.entries(lists).map(([name, participants]) => [
      name,
      { participants, userEmail },
    ]),
  );

export default {
  file: 'participantUtils.json',
  source: 'src/shared/services/participantUtils.ts',
  functions: {
    getCorrespondent: {
      params: ['participants', 'userEmail'],
      cases: {
        ...withUser('me@example.com'),
        'the user given in capitals': {
          participants: [me, ola],
          userEmail: 'ME@EXAMPLE.COM',
        },
        'letters beyond ASCII': {
          participants: [{ name: null, email: 'żółw@example.com' }, bot],
          userEmail: 'ŻÓŁW@example.com',
        },
        'unknown user': { participants: [me, ola], userEmail: '' },
      },
    },
    getSenderDisplayName: {
      params: ['participants'],
      cases: Object.fromEntries(
        Object.entries(lists).map(([name, participants]) => [
          name,
          { participants },
        ]),
      ),
    },
  },
};
