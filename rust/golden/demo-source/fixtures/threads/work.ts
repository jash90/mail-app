import type { DemoThreadFixture } from '../../types';
import { KATARZYNA, MAGDALENA, ME, PIOTR, TOMASZ } from '../contacts';

const WORK = ['INBOX', 'CATEGORY_PERSONAL', 'Label_work'] as const;

export const WORK_THREADS: DemoThreadFixture[] = [
  {
    key: 'team-meeting-moved',
    subject: 'Spotkanie zespołu przeniesione na czwartek 14:00',
    labels: [...WORK, 'IMPORTANT'],
    unread: true,
    summary:
      'Cotygodniowe spotkanie zespołu zostaje przeniesione ze środy na czwartek na 14:00, sala „Orzech” lub link wideo jak zwykle. Katarzyna prosi o przygotowanie krótkiego statusu (3 zdania) i wpisanie blokerów do wspólnego dokumentu do środy wieczorem. Piotr potwierdził obecność.',
    messages: [
      {
        from: KATARZYNA,
        to: [ME, PIOTR, TOMASZ],
        daysAgo: 0,
        at: '08:15',
        body: 'Cześć wszystkim,\n\nz powodu warsztatów z klientem musimy przenieść nasze cotygodniowe spotkanie ze środy na czwartek, godz. 14:00. Sala „Orzech” albo link wideo jak zwykle.\n\nProszę, przygotujcie krótki status (maks. 3 zdania) i wpiszcie blokery do wspólnego dokumentu do środy wieczorem.\n\nDzięki!\nKasia',
      },
      {
        from: PIOTR,
        to: [KATARZYNA, ME, TOMASZ],
        daysAgo: 0,
        at: '08:41',
        body: 'Pasuje mi, będę. Dopiszę też punkt o wdrożeniu modułu płatności.\n\nPiotr',
      },
    ],
  },
  {
    key: 'payment-module-review',
    subject: 'Code review: moduł płatności',
    labels: [...WORK],
    unread: true,
    summary:
      'Piotr prosi o code review modułu płatności przed piątkowym wdrożeniem. Najważniejsze zmiany: nowa obsługa zwrotów, ponawianie nieudanych transakcji i testy integracyjne. Szczególnie prosi o sprawdzenie obsługi błędów przy przekroczeniu limitu czasu.',
    messages: [
      {
        from: PIOTR,
        to: [ME],
        daysAgo: 3,
        at: '15:20',
        body: 'Hej Janek,\n\nwrzuciłem zmiany w module płatności. Najważniejsze: nowa obsługa zwrotów, ponawianie nieudanych transakcji i komplet testów integracyjnych.\n\nZerkniesz przed piątkowym wdrożeniem? Najbardziej zależy mi na obsłudze błędów przy przekroczeniu limitu czasu.\n\nPiotr',
      },
      {
        from: ME,
        to: [PIOTR],
        daysAgo: 3,
        at: '16:05',
        body: 'Jasne, przejrzę jutro do południa i dam znać w komentarzach.\n\nJan',
      },
      {
        from: PIOTR,
        to: [ME],
        daysAgo: 0,
        at: '07:55',
        body: 'Dzięki za uwagi! Poprawiłem ponawianie i dodałem test na timeout. Możesz rzucić okiem jeszcze raz?\n\nPiotr',
      },
    ],
  },
  {
    key: 'website-offer',
    subject: 'Oferta na nową stronę – poprawki',
    labels: [...WORK],
    starred: true,
    summary:
      'Tomasz przesłał poprawioną ofertę na nową stronę internetową: krótszy harmonogram (6 tygodni zamiast 8), dodatkowy moduł bloga i dwie rundy poprawek w cenie. Czeka na decyzję do końca tygodnia, żeby zarezerwować zespół.',
    messages: [
      {
        from: TOMASZ,
        to: [ME],
        daysAgo: 8,
        at: '11:30',
        body: 'Dzień dobry,\n\nw załączeniu wstępna oferta na nową stronę firmową. Proponujemy 8 tygodni pracy w trzech etapach: projekt, wdrożenie, testy.\n\nPozdrawiam,\nTomasz Lewandowski',
        attachments: [
          {
            filename: 'oferta-strona.pdf',
            mimeType: 'application/pdf',
            size: 248_310,
          },
        ],
      },
      {
        from: ME,
        to: [TOMASZ],
        daysAgo: 7,
        at: '09:10',
        body: 'Dzień dobry,\n\ndziękuję za ofertę. Czy da się skrócić harmonogram i dodać prosty moduł bloga?\n\nPozdrawiam,\nJan Kowalski',
      },
      {
        from: TOMASZ,
        to: [ME],
        daysAgo: 2,
        at: '13:45',
        body: 'Dzień dobry,\n\nprzesyłam poprawioną wersję: 6 tygodni zamiast 8, dodatkowy moduł bloga i dwie rundy poprawek w cenie.\n\nJeśli decyzja zapadnie do końca tygodnia, zarezerwujemy zespół od poniedziałku.\n\nPozdrawiam,\nTomasz',
        attachments: [
          {
            filename: 'oferta-strona-v2.pdf',
            mimeType: 'application/pdf',
            size: 261_904,
          },
        ],
      },
      {
        from: ME,
        to: [TOMASZ],
        daysAgo: 2,
        at: '17:20',
        body: 'Dziękuję, wygląda dobrze. Omówię to z zespołem i wrócę z odpowiedzią do piątku.\n\nJan',
      },
    ],
  },
  {
    key: 'sprint-plan',
    subject: 'Plan sprintu i podział zadań',
    labels: [...WORK],
    summary:
      'Katarzyna rozesłała plan sprintu: Jan odpowiada za ekran statystyk i testy wyszukiwarki, Piotr za płatności, Magdalena za nowe ekrany onboardingu. Sprint trwa dwa tygodnie, demo w ostatni piątek.',
    messages: [
      {
        from: KATARZYNA,
        to: [ME, PIOTR, MAGDALENA],
        daysAgo: 6,
        at: '09:05',
        body: 'Cześć,\n\nplan na najbliższy sprint:\n\n• Jan – ekran statystyk i testy wyszukiwarki\n• Piotr – moduł płatności\n• Magda – nowe ekrany onboardingu\n\nSprint trwa dwa tygodnie, demo w ostatni piątek.\n\nKasia',
      },
      {
        from: MAGDALENA,
        to: [KATARZYNA, ME, PIOTR],
        daysAgo: 6,
        at: '09:06',
        autoReply: true,
        body: 'Dzień dobry, jestem na urlopie do poniedziałku. W pilnych sprawach proszę o kontakt z Katarzyną Zielińską.\n\nMagdalena Wójcik',
      },
      {
        from: ME,
        to: [KATARZYNA, PIOTR, MAGDALENA],
        daysAgo: 6,
        at: '10:30',
        body: 'Biorę statystyki i wyszukiwarkę. Szacuję, że testy skończę do środy.\n\nJan',
      },
    ],
  },
  {
    key: 'retro-notes',
    subject: 'Retrospektywa – notatki',
    labels: [...WORK],
    summary:
      'Notatki z retrospektywy: zespół chwali szybsze code review i nowe testy, do poprawy są zbyt długie spotkania i niejasne zgłoszenia. Ustalono limit 30 minut na planowanie i szablon zgłoszeń.',
    messages: [
      {
        from: KATARZYNA,
        to: [ME, PIOTR, MAGDALENA, TOMASZ],
        daysAgo: 11,
        at: '16:40',
        body: 'Dzięki za dzisiejszą retrospektywę!\n\nCo poszło dobrze: szybsze code review, nowe testy.\nDo poprawy: za długie spotkania, niejasne zgłoszenia.\n\nUstalenia: limit 30 minut na planowanie, nowy szablon zgłoszeń.\n\nKasia',
      },
    ],
  },
  {
    key: 'release-checklist',
    subject: 'Wdrożenie wersji 2.4 – checklista',
    labels: [...WORK],
    summary:
      'Piotr przygotował checklistę wdrożenia wersji 2.4: kopia zapasowa bazy, migracje, testy dymne i komunikat dla użytkowników. Jan potwierdził testy wyszukiwarki, wdrożenie zaplanowano na wtorek rano.',
    messages: [
      {
        from: PIOTR,
        to: [ME, KATARZYNA],
        daysAgo: 13,
        at: '10:00',
        body: 'Checklista na wdrożenie 2.4:\n\n1. Kopia zapasowa bazy\n2. Migracje\n3. Testy dymne\n4. Komunikat dla użytkowników\n\nCzy ktoś może potwierdzić testy wyszukiwarki?',
      },
      {
        from: ME,
        to: [PIOTR, KATARZYNA],
        daysAgo: 13,
        at: '11:25',
        body: 'Testy wyszukiwarki zielone, możemy jechać.\n\nJan',
      },
      {
        from: KATARZYNA,
        to: [PIOTR, ME],
        daysAgo: 12,
        at: '08:30',
        body: 'Super, w takim razie wdrażamy we wtorek rano.\n\nKasia',
      },
    ],
  },
  {
    key: 'client-meeting-notes',
    subject: 'Notatki ze spotkania z klientem',
    labels: ['Label_work'],
    summary:
      'Jan wysłał Piotrowi notatki ze spotkania z klientem: klient chce eksportu raportów do PDF, prosi o wycenę integracji z kalendarzem i akceptuje termin pierwszej wersji za miesiąc.',
    messages: [
      {
        from: ME,
        to: [PIOTR],
        daysAgo: 1,
        at: '17:50',
        body: 'Piotrze,\n\nnotatki z dzisiejszego spotkania:\n\n• klient chce eksportu raportów do PDF,\n• prosi o wycenę integracji z kalendarzem,\n• akceptuje termin pierwszej wersji za miesiąc.\n\nJan',
      },
    ],
  },
];
