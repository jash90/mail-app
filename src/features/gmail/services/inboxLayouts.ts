import type { InboxLayout } from '@/src/shared/store/inboxLayoutStore';

interface InboxLayoutOption {
  id: InboxLayout;
  icon: 'check' | 'grid' | 'list' | 'people';
  name: string;
  description: string;
}

export const INBOX_LAYOUTS: InboxLayoutOption[] = [
  {
    id: 'asks',
    icon: 'check',
    name: 'Needs you',
    description:
      'What needs you as cards, the most serious first, with all mail below. The AI reads the sender, subject and preview of recent inbox mail.',
  },
  {
    id: 'tiles',
    icon: 'grid',
    name: 'Tiles',
    description: 'Bigger tiles for senders you read more.',
  },
  {
    id: 'list',
    icon: 'list',
    name: 'List',
    description: 'All mail by date.',
  },
  {
    id: 'senders',
    icon: 'people',
    name: 'Senders',
    description: 'Mail grouped by the address of the sender.',
  },
];
