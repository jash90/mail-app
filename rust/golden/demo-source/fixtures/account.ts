import type { GoogleUser } from '@/src/shared/store/authStore';
import { ME } from './contacts';

/** Account id used as the SQLite `account_id` — never collides with a real Google user id. */
export const DEMO_ACCOUNT_ID = 'demo-jan-kowalski';

export const DEMO_USER: GoogleUser = {
  id: DEMO_ACCOUNT_ID,
  email: ME.email,
  name: ME.name,
  givenName: 'Jan',
  familyName: 'Kowalski',
  photo: null,
  idToken: null,
};
