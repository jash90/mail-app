import { toSpeechText } from '@/src/features/tts/services/speechText';

describe('toSpeechText', () => {
  it.each([
    [
      'Do zapłaty 1 249,50 zł do 14.01.2027.',
      'Do zapłaty tysiąc dwieście czterdzieści dziewięć złotych pięćdziesiąt groszy do czternastego stycznia dwa tysiące dwudziestego siódmego.',
    ],
    [
      'Spotkanie o godz. 14:30.',
      'Spotkanie o godzinie czternastej trzydzieści.',
    ],
    [
      'Sala jest wolna 9:00-10:30.',
      'Sala jest wolna od dziewiątej do dziesiątej trzydzieści.',
    ],
    ['np. ok. 5 tys. zł', 'na przykład około pięciu tysięcy złotych.'],
  ])('reads Polish %s', (text, spoken) => {
    expect(toSpeechText(text, 'pl')).toBe(spoken);
  });

  it('reads English amounts, dates and hours', () => {
    expect(
      toSpeechText('Pay $1,249.50 by Jan 14, 2027 at 2:30 PM.', 'en'),
    ).toBe(
      'Pay one thousand two hundred forty-nine dollars and fifty cents by January fourteenth, twenty twenty-seven at two thirty PM.',
    );
  });

  it('leaves out markdown, HTML and pictures', () => {
    expect(
      toSpeechText(
        '## Podsumowanie\n- **Ważne**: `umowa` do podpisu 🎉\n- _Pilne_ sprawy → <b>dzisiaj</b>&nbsp;✅',
        'pl',
      ),
    ).toBe('Podsumowanie. Ważne: umowa do podpisu. Pilne sprawy dzisiaj.');
  });

  it('keeps underscores and stars that are not markdown', () => {
    expect(toSpeechText('Plik raport_koncowy gotowy.', 'pl')).toContain(
      'raport',
    );
  });

  it('says only the site of a link', () => {
    const link = 'https://www.github.com/org/repo/pull/34?utm=a-b_c#x';
    expect(toSpeechText(`Zobacz ${link}.`, 'pl')).toBe(
      'Zobacz link do github kropka com.',
    );
    expect(toSpeechText(`See <${link}> now`, 'en')).toBe(
      'See link to github dot com now.',
    );
    expect(toSpeechText(`[Zapłać teraz](${link})`, 'pl')).toBe('Zapłać teraz.');
  });

  it('ends a line that has no mark, so that the voice makes a pause', () => {
    expect(toSpeechText('Pierwsza sprawa\nDruga sprawa?', 'pl')).toBe(
      'Pierwsza sprawa. Druga sprawa?',
    );
  });

  it('is empty when nothing can be read', () => {
    expect(toSpeechText('🎉 --- ***', 'pl')).toBe('');
    expect(toSpeechText('', 'en')).toBe('');
  });

  it('leaves out letters the voices do not know', () => {
    expect(toSpeechText('Zamówienie 你好 przyjęte.', 'pl')).toBe(
      'Zamówienie przyjęte.',
    );
  });
});
