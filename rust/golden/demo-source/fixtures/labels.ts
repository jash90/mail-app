import type { DemoLabelId } from '../types';

export interface DemoLabelDefinition {
  id: DemoLabelId;
  name: string;
  type: 'system' | 'user';
  color?: { textColor: string; backgroundColor: string };
}

export const DEMO_LABELS: DemoLabelDefinition[] = [
  { id: 'INBOX', name: 'INBOX', type: 'system' },
  { id: 'SENT', name: 'SENT', type: 'system' },
  { id: 'UNREAD', name: 'UNREAD', type: 'system' },
  { id: 'STARRED', name: 'STARRED', type: 'system' },
  { id: 'IMPORTANT', name: 'IMPORTANT', type: 'system' },
  { id: 'TRASH', name: 'TRASH', type: 'system' },
  { id: 'CATEGORY_PERSONAL', name: 'CATEGORY_PERSONAL', type: 'system' },
  { id: 'CATEGORY_SOCIAL', name: 'CATEGORY_SOCIAL', type: 'system' },
  { id: 'CATEGORY_PROMOTIONS', name: 'CATEGORY_PROMOTIONS', type: 'system' },
  { id: 'CATEGORY_UPDATES', name: 'CATEGORY_UPDATES', type: 'system' },
  { id: 'CATEGORY_FORUMS', name: 'CATEGORY_FORUMS', type: 'system' },
  {
    id: 'Label_work',
    name: 'Praca',
    type: 'user',
    color: { textColor: '#ffffff', backgroundColor: '#4a86e8' },
  },
  {
    id: 'Label_bills',
    name: 'Rachunki',
    type: 'user',
    color: { textColor: '#ffffff', backgroundColor: '#16a766' },
  },
  {
    id: 'Label_travel',
    name: 'Podróże',
    type: 'user',
    color: { textColor: '#ffffff', backgroundColor: '#f691b3' },
  },
];
