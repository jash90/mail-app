import {
  isKeepsake,
  withoutKeepsakes,
} from '@/src/features/asks/services/keepsake';
import type { EmailThread } from '@/src/shared/types';

describe('isKeepsake', () => {
  it.each([
    'Twoja kolejna faktura za zakup od sklepu',
    'Kupiłeś i zapłaciłeś: przedłużacz',
    'Zwrot 40,23 zł za zakup',
    'Potwierdzenie rezerwacji: Gdańsk',
    'Your receipt #2674',
    'Your Order has shipped',
  ])('keeps "%s"', (subject) => expect(isKeepsake(subject)).toBe(true));

  it.each([
    'Czekamy na Twoją ocenę',
    'Okazje na dziś',
    'Your weekly digest',
    'Reordering lists in React',
    '',
  ])('lets "%s" go', (subject) => expect(isKeepsake(subject)).toBe(false));
});

describe('withoutKeepsakes', () => {
  it('leaves a bill out of what is deleted together', () => {
    const threads = ['Okazje na dziś', 'Twoja faktura', 'Your order'].map(
      (subject) => ({ subject }) as EmailThread,
    );
    expect(withoutKeepsakes(threads)).toEqual([threads[0]]);
  });
});
