import type { DemoThreadFixture } from '../types';
import { NEWSLETTER_THREADS } from './threads/newsletters';
import { PERSONAL_THREADS } from './threads/personal';
import { SERVICE_THREADS } from './threads/services';
import { WORK_THREADS } from './threads/work';

export { DEMO_ACCOUNT_ID, DEMO_USER } from './account';
export { ADDRESS_BOOK, ME } from './contacts';
export { DEMO_LABELS } from './labels';

export const DEMO_THREADS: DemoThreadFixture[] = [
  ...WORK_THREADS,
  ...PERSONAL_THREADS,
  ...SERVICE_THREADS,
  ...NEWSLETTER_THREADS,
];
