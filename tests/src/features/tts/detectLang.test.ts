import { detectLang } from '@/src/features/tts/services/detectLang';

describe('detectLang', () => {
  it.each([
    'Dzień dobry, chciałbym zapytać o szczegóły spotkania w przyszłym tygodniu',
    'Faktura za prąd na 249,50 zł, termin płatności 14 stycznia.',
    // Without a single Polish letter
    'Nowy komentarz w projekcie, autor prosi o sprawdzenie kodu przed piatkiem.',
    'Paczka dotrze jutro rano do paczkomatu przy ulicy Szkolnej.',
    'Google Workspace podnosi cenę od lutego, zmiana dotyczy planu Business Standard.',
    'Cześć',
  ])('reads as Polish: %s', (text) => {
    expect(detectLang(text)).toBe('pl');
  });

  it.each([
    'This is a sample email about the project meeting next week',
    'Your subscription renews on January 12 and the invoice will follow.',
    // A Polish name does not make the text Polish
    'Katarzyna Wójcik invited you to review the quarterly report before the end of the week.',
    'Michał commented on the pull request and asked for a small change in the login form.',
    'Hello world',
    '',
    '12345678901234567890',
  ])('reads as English: %s', (text) => {
    expect(detectLang(text)).toBe('en');
  });
});
