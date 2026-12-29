// Fictional threads that the demo mailbox needs next to the fixtures.
import { COURIER, ME } from '../demo-source/fixtures/contacts.ts';

export const NEWSLETTER_HTML = 'rust/golden/extra/newsletter.html';

/** The fixtures are plain paragraphs, this mail has a real layout. */
export const NEWSLETTER_THREAD = {
  key: 'winter-garden',
  subject: 'Zimowy przegląd ogrodu',
  labels: ['INBOX', 'CATEGORY_PROMOTIONS'],
  unread: true,
  newsletter: true,
  summary: '',
  messages: [
    {
      from: {
        name: 'Przykładowy Dom i Ogród',
        email: 'newsletter@ogrod.example.com',
      },
      to: [ME],
      daysAgo: 1,
      at: '09:30',
      body: `Cześć, Janie! W styczniu ogród odpoczywa, ale kilka rzeczy warto zrobić teraz, zanim ruszy sezon.

Trzy zadania na ten tydzień:

• Otrzep śnieg z iglaków, żeby nie połamał gałęzi.
• Sprawdź, czy kopczyki przy różach są na miejscu.
• Zamów nasiona pomidorów – najlepsze odmiany kończą się w lutym.

Oferta tygodnia:

Karmnik dla ptaków, drewno sosnowe – 79,90 zł
Agrowłóknina 1,6 × 10 m, biała, 50 g/m² – 24,50 zł
Sekator ręczny, ostrze 60 mm – 64,00 zł

Zobacz całą ofertę: https://example.com/oferta?utm_source=newsletter&id=7

„Najlepszy czas na zaplanowanie grządek jest wtedy, gdy za oknem leży śnieg.”

Masz pytanie? Napisz na ogrod@example.com.

Przykładowy Dom i Ogród, ul. Testowa 5, 00-000 Przykładowo`,
    },
  ],
};

/**
 * The second mail of the courier on one day. Without it no sender has a bundle
 * in the list.
 */
export const COURIER_THREAD = {
  key: 'parcel-on-its-way',
  subject: 'Kurier dostarczy dziś Twoją paczkę',
  labels: ['INBOX', 'CATEGORY_UPDATES'],
  summary: '',
  messages: [
    {
      from: COURIER,
      to: [ME],
      daysAgo: 2,
      at: '07:20',
      body: `Dzień dobry!

Twoja paczka jest w drodze. Kurier umieści ją dziś do godziny 16:00 w automacie paczkowym PRZ01 przy ul. Testowej 12.

Kod odbioru wyślemy w osobnej wiadomości.`,
    },
  ],
};
