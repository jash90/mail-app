import {
  getThreadTileSize,
  getTileSizes,
} from '@/src/features/gmail/services/tileSize';
import type { EmailThread } from '@/src/shared/types';

const sender = (read: number, total: number, views = 0) => ({
  read,
  total,
  views,
});

/** A mailbox with enough rarely read senders for the ranking to mean something. */
const crowd = Array.from(
  { length: 40 },
  (_, i) => [`shop${i}@x.pl`, sender(1, 20)] as const,
);

describe('getTileSizes', () => {
  it('gives the biggest tile to the sender you always read', () => {
    const sizes = getTileSizes(
      new Map([['ola@x.pl', sender(38, 40)], ...crowd]),
    );

    expect(sizes.get('ola@x.pl')).toBe('hero');
    expect(sizes.get('shop1@x.pl')).toBe('small');
  });

  it('grows with how often a sender is read', () => {
    const sizes = getTileSizes(
      new Map([
        ['always@x.pl', sender(40, 40)],
        ['mostly@x.pl', sender(30, 40)],
        ['often@x.pl', sender(25, 40)],
        ['sometimes@x.pl', sender(18, 40)],
        ...crowd,
      ]),
    );

    expect(
      ['always', 'mostly', 'often', 'sometimes', 'shop1'].map((name) =>
        sizes.get(`${name}@x.pl`),
      ),
    ).toEqual(['hero', 'wide', 'compact', 'medium', 'small']);
  });

  it('keeps tiles varied for someone who reads everything', () => {
    const sizes = getTileSizes(
      new Map(
        Array.from({ length: 100 }, (_, i) => [
          `p${i}@x.pl`,
          sender(i + 5, i + 5),
        ]),
      ),
    );
    const heroes = [...sizes.values()].filter((size) => size === 'hero');

    expect(heroes.length).toBeGreaterThan(0);
    expect(heroes.length).toBeLessThanOrEqual(5);
    expect(new Set(sizes.values()).size).toBe(5);
  });

  it('counts threads opened in the app', () => {
    const sizes = getTileSizes(
      new Map([
        ['opened@x.pl', sender(10, 20, 30)],
        ['same@x.pl', sender(10, 20)],
        ...crowd,
      ]),
    );

    expect(sizes.get('opened@x.pl')).toBe('wide');
    expect(sizes.get('same@x.pl')).toBe('medium');
  });

  it('does not judge a sender by a single message', () => {
    const sizes = getTileSizes(
      new Map([
        ['new-read@x.pl', sender(1, 1)],
        ['new-unread@x.pl', sender(0, 1)],
        ['new-reopened@x.pl', sender(1, 1, 5)],
        ...crowd,
      ]),
    );

    expect(sizes.get('new-read@x.pl')).toBe('medium');
    expect(sizes.get('new-unread@x.pl')).toBe('medium');
    expect(sizes.get('new-reopened@x.pl')).toBe('medium');
  });
});

describe('getThreadTileSize', () => {
  const sizes = new Map([['ola@x.pl', 'hero' as const]]);
  const sizeFor = (...emails: string[]) =>
    getThreadTileSize(
      {
        participants: emails.map((email) => ({ email, name: null })),
      } as unknown as EmailThread,
      sizes,
      'Me@x.pl',
    );

  it('uses the sender', () => {
    expect(sizeFor('Ola@x.pl', 'me@x.pl')).toBe('hero');
  });

  it('uses the other person when the user started the thread', () => {
    expect(sizeFor('me@x.pl', 'ola@x.pl')).toBe('hero');
  });

  it('falls back to a medium tile', () => {
    expect(sizeFor('stranger@x.pl')).toBe('medium');
    expect(sizeFor('me@x.pl')).toBe('medium');
    expect(sizeFor()).toBe('medium');
  });
});
