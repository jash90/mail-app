import {
  getPauseAfter,
  splitSpeech,
} from '@/src/features/tts/services/speechParts';

const LONG_SENTENCE =
  'Bank informuje, że ze względu na prace techniczne w nocy z soboty na niedzielę aplikacja mobilna, płatności kartą w internecie oraz przelewy natychmiastowe będą niedostępne przez około sześć godzin, a pełna lista przerw jest na stronie banku.';

describe('splitSpeech', () => {
  it.each(['piper', 'supertonic'] as const)(
    'divides a text for %s at the ends of sentences',
    (kind) => {
      expect(
        splitSpeech(
          'Paczka dotrze jutro przed południem. Kurier poprosi o kod odbioru! Czy możesz go odebrać?',
          kind,
        ),
      ).toEqual([
        'Paczka dotrze jutro przed południem.',
        'Kurier poprosi o kod odbioru!',
        'Czy możesz go odebrać?',
      ]);
    },
  );

  it('reads a very short sentence with the next one', () => {
    expect(
      splitSpeech('Pilne. Umowa czeka na podpis do jutra.', 'supertonic'),
    ).toEqual(['Pilne. Umowa czeka na podpis do jutra.']);
  });

  it('keeps a sentence whole for a voice that is fast enough', () => {
    const sentence = LONG_SENTENCE.slice(0, 170);
    expect(splitSpeech(sentence, 'piper')).toEqual([sentence]);
    expect(splitSpeech(sentence, 'supertonic').length).toBeGreaterThan(1);
  });

  it('divides a very long sentence at commas and loses nothing', () => {
    const parts = splitSpeech(LONG_SENTENCE, 'piper');
    expect(parts.length).toBeGreaterThan(1);
    expect(parts.every(({ length }) => length <= 180 && length >= 25)).toBe(
      true,
    );
    expect(parts.slice(0, -1).every((part) => part.endsWith(','))).toBe(true);
    expect(parts.join(' ')).toBe(LONG_SENTENCE);
  });

  it('takes a breath in a long sentence that follows a short one', () => {
    expect(
      splitSpeech(
        'Tak brzmią podsumowania Twojej poczty. Katarzyna Wójcik prosi o opłacenie faktury na dwieście czterdzieści dziewięć złotych do czternastego stycznia.',
        'supertonic',
      ),
    ).toEqual([
      'Tak brzmią podsumowania Twojej poczty.',
      'Katarzyna Wójcik prosi o opłacenie faktury,',
      'na dwieście czterdzieści dziewięć złotych do czternastego stycznia.',
    ]);
  });

  it('waits a little longer for a comma instead of taking a breath', () => {
    expect(splitSpeech(LONG_SENTENCE, 'supertonic')[0]).toBe(
      'Bank informuje, że ze względu na prace techniczne w nocy z soboty na niedzielę aplikacja mobilna,',
    );
  });

  it.each([
    'Infolinia naszego banku odpowiada na pytania klientów od poniedziałku do piątku w godzinach pracy placówek i oddziałów oraz w soboty.',
    'Serwis nie będzie dostępny z powodu prac technicznych w nocy z soboty na niedzielę przez około sześć godzin i kilkanaście minut.',
    'The support team answers questions about invoices from Monday to Friday during the opening hours of the office and on Saturdays.',
  ])('does not cut a range: %s', (sentence) => {
    const parts = splitSpeech(sentence, 'supertonic');
    expect(parts.length).toBeGreaterThan(1);
    expect(parts.join(' ')).toMatch(
      /od poniedziałku do piątku|z soboty na niedzielę|from Monday to Friday/,
    );
  });

  it('takes a breath after a "z" that does not begin a range', () => {
    expect(
      splitSpeech(
        'Spotkanie z zespołem przeniesiono na wtorek piątego stycznia dwa tysiące dwudziestego siódmego o godzinie czternastej trzydzieści.',
        'supertonic',
      )[0],
    ).toBe('Spotkanie z zespołem przeniesiono,');
  });

  it('divides a text without any marks too', () => {
    const parts = splitSpeech('słowo '.repeat(100).trim(), 'piper');
    expect(parts.length).toBeGreaterThan(2);
    expect(parts.join(' ').match(/słowo/g)).toHaveLength(100);
  });

  it('has no parts for an empty text', () => {
    expect(splitSpeech('', 'supertonic')).toEqual([]);
  });
});

describe('getPauseAfter', () => {
  it('is short after a comma, longer after a sentence and longest at the end', () => {
    const comma = getPauseAfter('Paczka dotrze jutro,', false);
    const sentence = getPauseAfter('Paczka dotrze „jutro”.', false);
    const end = getPauseAfter('Paczka dotrze jutro', true);
    expect(comma).toBeLessThan(sentence);
    expect(sentence).toBeLessThan(end);
  });
});
