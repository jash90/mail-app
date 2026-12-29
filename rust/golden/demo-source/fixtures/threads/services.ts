import type { DemoThreadFixture } from '../../types';
import {
  BANK,
  CLINIC,
  COURIER,
  ENERGY,
  GARAGE,
  HOUSING,
  INVOICES,
  LIBRARY,
  ME,
  SHOP,
  TELECOM,
  TRAVEL,
} from '../contacts';

const UPDATES = ['INBOX', 'CATEGORY_UPDATES'] as const;
const BILLS = ['INBOX', 'CATEGORY_UPDATES', 'Label_bills'] as const;

export const SERVICE_THREADS: DemoThreadFixture[] = [
  {
    key: 'order-shipped',
    subject: 'Sklep Przykładowy – zamówienie wysłane',
    labels: [...UPDATES],
    unread: true,
    summary:
      'Zamówienie nr PL-48213 ze Sklepu Przykładowego (słuchawki bezprzewodowe i etui) zostało wysłane. Przesyłka powinna dotrzeć w ciągu 1–2 dni roboczych do wybranego automatu paczkowego; numer śledzenia jest w wiadomości.',
    messages: [
      {
        from: SHOP,
        to: [ME],
        daysAgo: 0,
        at: '07:42',
        body: 'Dzień dobry, Janie!\n\nTwoje zamówienie nr PL-48213 zostało wysłane.\n\n• Słuchawki bezprzewodowe — 1 szt.\n• Etui ochronne — 1 szt.\n\nPrzesyłka dotrze w ciągu 1–2 dni roboczych do wybranego automatu paczkowego. Numer śledzenia: PRZ-000-123-456.\n\nDziękujemy za zakupy!\nZespół Sklepu Przykładowego',
      },
    ],
  },
  {
    key: 'order-confirmed',
    subject: 'Dziękujemy za zamówienie nr PL-48213',
    labels: [...UPDATES],
    summary:
      'Potwierdzenie zamówienia nr PL-48213 w Sklepie Przykładowym na kwotę 289,98 zł: słuchawki bezprzewodowe i etui ochronne. Płatność kartą została przyjęta, dostawa do automatu paczkowego.',
    messages: [
      {
        from: SHOP,
        to: [ME],
        daysAgo: 5,
        at: '21:14',
        body: 'Dziękujemy za zamówienie nr PL-48213!\n\nSłuchawki bezprzewodowe — 249,99 zł\nEtui ochronne — 39,99 zł\nRazem: 289,98 zł\n\nPłatność kartą została przyjęta. Wyślemy wiadomość, gdy paczka wyruszy w drogę.',
      },
    ],
  },
  {
    key: 'parcel-locker',
    subject: 'Paczka czeka w automacie paczkowym',
    labels: [...UPDATES],
    summary:
      'Kurier Przykładowy informuje, że paczka czeka w automacie paczkowym przy ul. Testowej 12. Kod odbioru jest ważny przez 48 godzin.',
    messages: [
      {
        from: COURIER,
        to: [ME],
        daysAgo: 2,
        at: '14:03',
        body: 'Twoja paczka czeka w automacie paczkowym PRZ01 przy ul. Testowej 12.\n\nKod odbioru: 482 913\nPaczkę możesz odebrać w ciągu 48 godzin.',
      },
    ],
  },
  {
    key: 'bank-login-rules',
    subject: 'Nowe zasady logowania do bankowości internetowej',
    labels: [...UPDATES, 'IMPORTANT'],
    unread: true,
    summary:
      'Bank Przykładowy informuje o zmianie zasad logowania: od przyszłego miesiąca logowanie wymaga potwierdzenia w aplikacji mobilnej. Bank przypomina, że nigdy nie prosi o hasło w wiadomościach ani przez telefon.',
    messages: [
      {
        from: BANK,
        to: [ME],
        daysAgo: 0,
        at: '06:30',
        body: 'Szanowny Kliencie,\n\nod przyszłego miesiąca logowanie do bankowości internetowej będzie wymagało potwierdzenia w aplikacji mobilnej Banku Przykładowego.\n\nPrzypominamy: nigdy nie prosimy o podanie hasła w wiadomościach e-mail, SMS ani przez telefon.\n\nZespół Banku Przykładowego',
      },
    ],
  },
  {
    key: 'bank-statement',
    subject: 'Wyciąg z rachunku jest dostępny',
    labels: [...BILLS],
    summary:
      'Bank Przykładowy udostępnił miesięczny wyciąg z rachunku osobistego. Dokument można pobrać po zalogowaniu w zakładce „Dokumenty”.',
    messages: [
      {
        from: BANK,
        to: [ME],
        daysAgo: 7,
        at: '05:50',
        body: 'Szanowny Kliencie,\n\nwyciąg z rachunku osobistego za poprzedni miesiąc jest dostępny w bankowości internetowej w zakładce „Dokumenty”.\n\nBank Przykładowy',
      },
    ],
  },
  {
    key: 'library-due-date',
    subject: 'Przypomnienie: termin zwrotu książek mija za 3 dni',
    labels: [...UPDATES],
    unread: true,
    summary:
      'Miejska Biblioteka Przykładowa przypomina, że za 3 dni mija termin zwrotu dwóch książek: „Czysty kod” i „Wzorce projektowe”. Wypożyczenie można jednorazowo przedłużyć online o 30 dni.',
    messages: [
      {
        from: LIBRARY,
        to: [ME],
        daysAgo: 1,
        at: '10:05',
        body: 'Dzień dobry,\n\nprzypominamy, że za 3 dni mija termin zwrotu wypożyczonych książek:\n\n• „Czysty kod”\n• „Wzorce projektowe”\n\nWypożyczenie możesz jednorazowo przedłużyć o 30 dni w katalogu online.\n\nMiejska Biblioteka Przykładowa',
      },
    ],
  },
  {
    key: 'invoice-hosting',
    subject: 'Faktura VAT nr FT/0118 – usługi hostingowe',
    labels: [...BILLS],
    unread: true,
    summary:
      'Firma Testowa sp. z o.o. przesłała fakturę VAT nr FT/0118 za usługi hostingowe na kwotę 123,00 zł brutto. Termin płatności to 14 dni, faktura w załączniku PDF.',
    messages: [
      {
        from: INVOICES,
        to: [ME],
        daysAgo: 1,
        at: '09:12',
        body: 'Dzień dobry,\n\nw załączeniu faktura VAT nr FT/0118 za usługi hostingowe.\n\nKwota do zapłaty: 123,00 zł brutto\nTermin płatności: 14 dni\n\nPozdrawiamy,\nDział rozliczeń Firmy Testowej sp. z o.o.',
        attachments: [
          {
            filename: 'FT-0118.pdf',
            mimeType: 'application/pdf',
            size: 84_512,
          },
        ],
      },
    ],
  },
  {
    key: 'invoice-previous',
    subject: 'Faktura VAT nr FT/0097 – usługi hostingowe',
    labels: [...BILLS],
    summary:
      'Poprzednia faktura VAT nr FT/0097 od Firmy Testowej sp. z o.o. za usługi hostingowe, 123,00 zł brutto. Płatność została zaksięgowana.',
    messages: [
      {
        from: INVOICES,
        to: [ME],
        daysAgo: 13,
        at: '09:00',
        body: 'Dzień dobry,\n\nw załączeniu faktura VAT nr FT/0097 za usługi hostingowe. Kwota: 123,00 zł brutto. Dziękujemy, płatność została zaksięgowana.\n\nFirma Testowa sp. z o.o.',
        attachments: [
          {
            filename: 'FT-0097.pdf',
            mimeType: 'application/pdf',
            size: 83_977,
          },
        ],
      },
    ],
  },
  {
    key: 'energy-bill',
    subject: 'Twój rachunek za energię jest gotowy',
    labels: [...BILLS],
    summary:
      'Energia Przykładowa wystawiła rachunek za prąd na 186,40 zł z terminem płatności za 10 dni. Zużycie spadło o 8% względem poprzedniego okresu.',
    messages: [
      {
        from: ENERGY,
        to: [ME],
        daysAgo: 3,
        at: '07:15',
        body: 'Dzień dobry,\n\nTwój rachunek za energię elektryczną jest gotowy.\n\nKwota: 186,40 zł\nTermin płatności: 10 dni\n\nDobra wiadomość: zużycie spadło o 8% względem poprzedniego okresu.\n\nEnergia Przykładowa',
      },
    ],
  },
  {
    key: 'telecom-invoice',
    subject: 'Faktura za usługi telekomunikacyjne',
    labels: [...BILLS],
    summary:
      'Sieć Testowa przesłała fakturę za abonament komórkowy i internet domowy: 109,99 zł. Płatność zostanie pobrana automatycznie z karty.',
    messages: [
      {
        from: TELECOM,
        to: [ME],
        daysAgo: 7,
        at: '08:40',
        body: 'Dzień dobry,\n\nfaktura za abonament komórkowy i internet domowy jest dostępna w Strefie Klienta.\n\nKwota: 109,99 zł — zostanie pobrana automatycznie z karty.\n\nSieć Testowa',
      },
    ],
  },
  {
    key: 'hotel-booking',
    subject: 'Potwierdzenie rezerwacji: Gdańsk, 2 noce',
    labels: ['INBOX', 'CATEGORY_UPDATES', 'Label_travel'],
    starred: true,
    summary:
      'Biuro Podróży Testowe potwierdza rezerwację hotelu w Gdańsku na 2 noce dla 2 osób ze śniadaniem. Zameldowanie od 15:00, bezpłatna anulacja do 48 godzin przed przyjazdem.',
    messages: [
      {
        from: ME,
        to: [TRAVEL],
        daysAgo: 11,
        at: '20:30',
        body: 'Dzień dobry,\n\nczy są jeszcze wolne pokoje dwuosobowe w Gdańsku na weekendowy wyjazd? Zależy mi na śniadaniu w cenie.\n\nJan Kowalski',
      },
      {
        from: TRAVEL,
        to: [ME],
        daysAgo: 10,
        at: '10:15',
        body: 'Dzień dobry,\n\nmamy wolny pokój dwuosobowy ze śniadaniem. Czy potwierdzić rezerwację?\n\nBiuro Podróży Testowe',
      },
      {
        from: ME,
        to: [TRAVEL],
        daysAgo: 10,
        at: '11:02',
        body: 'Tak, poproszę o rezerwację.\n\nJan Kowalski',
      },
      {
        from: TRAVEL,
        to: [ME],
        daysAgo: 4,
        at: '12:00',
        body: 'Dzień dobry,\n\npotwierdzamy rezerwację: Gdańsk, 2 noce, pokój dwuosobowy ze śniadaniem.\n\nZameldowanie od 15:00, wymeldowanie do 11:00. Bezpłatna anulacja do 48 godzin przed przyjazdem.\n\nMiłego pobytu!\nBiuro Podróży Testowe',
      },
    ],
  },
  {
    key: 'gas-inspection',
    subject: 'Przegląd instalacji gazowej w budynku',
    labels: [...UPDATES],
    summary:
      'Wspólnota Mieszkaniowa Przykładowa informuje o corocznym przeglądzie instalacji gazowej w przyszły wtorek w godzinach 9:00–15:00. Prosi o zapewnienie dostępu do mieszkania lub zostawienie klucza u sąsiada.',
    messages: [
      {
        from: HOUSING,
        to: [ME],
        daysAgo: 5,
        at: '16:10',
        body: 'Szanowni Mieszkańcy,\n\nw przyszły wtorek w godzinach 9:00–15:00 odbędzie się coroczny przegląd instalacji gazowej.\n\nProsimy o zapewnienie dostępu do mieszkania lub pozostawienie klucza u sąsiada.\n\nZarząd Wspólnoty',
      },
    ],
  },
  {
    key: 'parking-question',
    subject: 'Pytanie o miejsce parkingowe',
    labels: [],
    summary:
      'Jan zapytał zarząd wspólnoty, czy w garażu podziemnym jest wolne miejsce parkingowe do wynajęcia i jaki jest miesięczny koszt.',
    messages: [
      {
        from: ME,
        to: [HOUSING],
        daysAgo: 4,
        at: '19:25',
        body: 'Dzień dobry,\n\nczy w garażu podziemnym jest wolne miejsce parkingowe do wynajęcia? Jaki byłby miesięczny koszt?\n\nZ pozdrowieniami,\nJan Kowalski, lokal 14',
      },
    ],
  },
  {
    key: 'car-service',
    subject: 'Przypomnienie o przeglądzie samochodu',
    labels: [...UPDATES],
    summary:
      'Warsztat Testowy przypomina o zbliżającym się przeglądzie technicznym i wymianie oleju. Można umówić termin online lub telefonicznie.',
    messages: [
      {
        from: GARAGE,
        to: [ME],
        daysAgo: 9,
        at: '09:30',
        body: 'Dzień dobry,\n\nzbliża się termin przeglądu technicznego Twojego samochodu oraz wymiany oleju. Zapraszamy do umówienia wizyty online lub telefonicznie.\n\nWarsztat Testowy',
      },
    ],
  },
  {
    key: 'doctor-visit',
    subject: 'Potwierdzenie wizyty',
    labels: [...UPDATES],
    summary:
      'Przychodnia Przykładowa potwierdza wizytę kontrolną u lekarza rodzinnego w przyszły poniedziałek o 8:30, gabinet 12. Wizytę można odwołać do 24 godzin wcześniej.',
    messages: [
      {
        from: CLINIC,
        to: [ME],
        daysAgo: 10,
        at: '13:20',
        body: 'Dzień dobry,\n\npotwierdzamy wizytę kontrolną u lekarza rodzinnego w przyszły poniedziałek o 8:30, gabinet 12.\n\nWizytę można odwołać najpóźniej 24 godziny wcześniej.\n\nPrzychodnia Przykładowa',
      },
    ],
  },
];
