import type { DemoThreadFixture } from '../../types';
import { ACADEMY, FITNESS, FORUM, ME, NEWSLETTER, SHOP } from '../contacts';

const PROMOTIONS = ['INBOX', 'CATEGORY_PROMOTIONS'] as const;

export const NEWSLETTER_THREADS: DemoThreadFixture[] = [
  {
    key: 'tech-weekly-latest',
    subject: 'Tydzień w technologii: AI na urządzeniu i bezpieczne hasła',
    labels: [...PROMOTIONS],
    unread: true,
    newsletter: true,
    summary:
      'Nowe wydanie Przykładowego Tygodnika Tech: modele AI działające w całości na telefonie, poradnik menedżerów haseł i kluczy dostępu oraz zestawienie najciekawszych bibliotek do aplikacji mobilnych. Na końcu krótka ankieta dla czytelników.',
    messages: [
      {
        from: NEWSLETTER,
        to: [ME],
        daysAgo: 2,
        at: '07:00',
        body: 'Cześć!\n\nW tym tygodniu:\n\n1. AI na urządzeniu — jak małe modele językowe działają w całości na telefonie, bez wysyłania danych do chmury.\n2. Bezpieczne hasła — poradnik menedżerów haseł i kluczy dostępu.\n3. Biblioteki tygodnia — najciekawsze narzędzia do aplikacji mobilnych.\n\nNa koniec krótka ankieta: co chcesz czytać w kolejnych wydaniach?\n\nRedakcja Przykładowego Tygodnika Tech',
      },
    ],
  },
  {
    key: 'tech-weekly-previous',
    subject: 'Tydzień w technologii: szybsze aplikacje i dostępność',
    labels: [...PROMOTIONS],
    newsletter: true,
    summary:
      'Poprzednie wydanie Przykładowego Tygodnika Tech: jak przyspieszyć start aplikacji mobilnej, dobre praktyki dostępności i wywiad z zespołem budującym otwartą bibliotekę wykresów.',
    messages: [
      {
        from: NEWSLETTER,
        to: [ME],
        daysAgo: 9,
        at: '07:00',
        body: 'Cześć!\n\nW tym wydaniu: jak przyspieszyć start aplikacji mobilnej, dobre praktyki dostępności oraz wywiad z zespołem budującym otwartą bibliotekę wykresów.\n\nMiłej lektury!\nRedakcja',
      },
    ],
  },
  {
    key: 'shop-sale',
    subject: 'Weekendowa wyprzedaż – do -30% na elektronikę',
    labels: [...PROMOTIONS],
    newsletter: true,
    summary:
      'Sklep Przykładowy ogłasza weekendową wyprzedaż: do 30% taniej na elektronikę i akcesoria, darmowa dostawa od 99 zł. Promocja trwa do niedzieli.',
    messages: [
      {
        from: SHOP,
        to: [ME],
        daysAgo: 12,
        at: '10:00',
        body: 'Weekendowa wyprzedaż w Sklepie Przykładowym!\n\nDo -30% na elektronikę i akcesoria. Darmowa dostawa od 99 zł. Promocja trwa do niedzieli.',
      },
    ],
  },
  {
    key: 'fitness-schedule',
    subject: 'Nowy grafik zajęć od poniedziałku',
    labels: [...PROMOTIONS],
    newsletter: true,
    summary:
      'Klub Fitness Przykład wprowadza nowy grafik zajęć: poranna joga o 7:00, dodatkowy trening obwodowy we wtorki i czwartki oraz zajęcia z pilatesu w soboty.',
    messages: [
      {
        from: FITNESS,
        to: [ME],
        daysAgo: 4,
        at: '18:00',
        body: 'Od poniedziałku nowy grafik!\n\n• Poranna joga — codziennie o 7:00\n• Trening obwodowy — wtorki i czwartki o 18:30\n• Pilates — soboty o 10:00\n\nDo zobaczenia na sali!\nKlub Fitness Przykład',
      },
    ],
  },
  {
    key: 'accessibility-training',
    subject: 'Zaproszenie: szkolenie z dostępności aplikacji mobilnych',
    labels: [...PROMOTIONS],
    newsletter: true,
    summary:
      'Akademia Testowa zaprasza na bezpłatne, dwugodzinne szkolenie online z dostępności aplikacji mobilnych: czytniki ekranu, kontrast i rozmiary elementów dotykowych. Liczba miejsc ograniczona.',
    messages: [
      {
        from: ACADEMY,
        to: [ME],
        daysAgo: 10,
        at: '11:00',
        body: 'Zapraszamy na bezpłatne szkolenie online „Dostępność aplikacji mobilnych w praktyce”.\n\nCzas trwania: 2 godziny\nTematy: czytniki ekranu, kontrast, rozmiary elementów dotykowych.\n\nLiczba miejsc ograniczona — zapisz się już dziś.\n\nAkademia Testowa',
      },
    ],
  },
  {
    key: 'forum-reply',
    subject: 'Nowa odpowiedź w wątku: Jak testować hooki w React Native?',
    labels: ['INBOX', 'CATEGORY_SOCIAL'],
    newsletter: true,
    summary:
      'Forum Programistów Przykład: w obserwowanym wątku o testowaniu hooków w React Native pojawiła się nowa odpowiedź z przykładem użycia renderHook i mockowania modułów natywnych.',
    messages: [
      {
        from: FORUM,
        to: [ME],
        daysAgo: 6,
        at: '22:10',
        body: 'Użytkownik „kodujacy_kot” odpowiedział w obserwowanym wątku „Jak testować hooki w React Native?”:\n\n„Najprościej użyć renderHook i zamockować moduły natywne w pliku setup. Wrzucam przykład poniżej…”\n\nForum Programistów Przykład',
      },
    ],
  },
];
