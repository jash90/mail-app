import { ME, thread } from './threads.mjs';
import { garbled, NOW } from './values.mjs';

const ola = { name: 'Ola', email: 'ola@example.com' };
const of = (people, rest) => ({
  thread: thread('t', people, NOW, rest),
  userEmail: ME,
});

const cases = {
  'the user wrote first': of([ola]),
  'only the user': of([]),
  nobody: of([], { participants: [] }),
  'two others': of([ola, { name: 'Jan', email: 'jan@example.com' }]),
  'no name': of([{ name: null, email: 'bot@example.com' }]),
  'empty name': of([{ name: '', email: 'bot@example.com' }]),
  'no name and no address': of([{ name: null, email: '' }]),
  'garbled name': of([{ name: garbled('Łukasz'), email: 'l@example.com' }]),
  'garbled address': of([{ name: null, email: garbled('żółw@example.com') }]),
  'the user in capitals': {
    thread: thread('t', [{ name: 'Me', email: 'ME@example.com' }, ola], NOW),
    userEmail: 'Me@Example.com',
  },
};

export default {
  file: 'sender.json',
  source: 'src/features/asks/services/sender.ts',
  functions: {
    getSender: { params: ['thread', 'userEmail'], cases },
    getSenderName: { params: ['thread', 'userEmail'], cases },
  },
};
