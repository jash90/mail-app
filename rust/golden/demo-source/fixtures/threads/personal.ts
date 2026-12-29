import type { DemoThreadFixture } from '../../types';
import { ANNA, MAGDALENA, MAREK, ME } from '../contacts';

const PERSONAL = ['INBOX', 'CATEGORY_PERSONAL'] as const;

export const PERSONAL_THREADS: DemoThreadFixture[] = [
  {
    key: 'trip-photos',
    subject: 'Zdjęcia z Mazur 📸',
    labels: [...PERSONAL, 'Label_travel'],
    unread: true,
    starred: true,
    summary:
      'Anna przesłała zdjęcia z wyjazdu na Mazury — zachód słońca nad jeziorem, rejs żaglówką i wspólne ognisko. Pyta, czy w przyszłym roku powtórzyć wyjazd w tym samym składzie, i proponuje termin na początku lipca.',
    messages: [
      {
        from: ANNA,
        to: [ME],
        daysAgo: 1,
        at: '18:20',
        body: 'Cześć Janku!\n\nW końcu przejrzałam zdjęcia z Mazur. Wysyłam te najlepsze: zachód słońca nad jeziorem, nasz rejs żaglówką i ognisko ostatniego wieczoru.\n\nCo myślisz o tym, żeby za rok powtórzyć wyjazd w tym samym składzie? Może początek lipca?\n\nAnia',
        attachments: [
          {
            filename: 'zachod-slonca.jpg',
            mimeType: 'image/jpeg',
            size: 2_481_220,
          },
          {
            filename: 'rejs-zaglowka.jpg',
            mimeType: 'image/jpeg',
            size: 3_105_874,
          },
          { filename: 'ognisko.jpg', mimeType: 'image/jpeg', size: 1_962_431 },
        ],
      },
      {
        from: ME,
        to: [ANNA],
        daysAgo: 1,
        at: '20:05',
        body: 'Piękne zdjęcia! Zachód słońca nadaje się na tapetę. Lipiec brzmi świetnie, jestem za.\n\nJan',
      },
      {
        from: ANNA,
        to: [ME],
        daysAgo: 0,
        at: '07:10',
        body: 'Super! W takim razie zrobię ankietę z terminami i wyślę wszystkim. Mam jeszcze kilka zdjęć z kajaków, podeślę wieczorem.\n\nA.',
      },
    ],
  },
  {
    key: 'cinema-saturday',
    subject: 'Kino w sobotę?',
    labels: [...PERSONAL],
    summary:
      'Anna proponuje wspólne wyjście do kina w sobotę na seans o 19:30. Jan się zgodził, bilety są już kupione, spotkanie 15 minut wcześniej przy wejściu.',
    messages: [
      {
        from: ANNA,
        to: [ME],
        daysAgo: 5,
        at: '12:15',
        body: 'Hej, idziemy w sobotę do kina? Jest seans o 19:30.',
      },
      {
        from: ME,
        to: [ANNA],
        daysAgo: 5,
        at: '12:40',
        body: 'Chętnie! Kupić bilety?',
      },
      {
        from: ANNA,
        to: [ME],
        daysAgo: 5,
        at: '13:02',
        body: 'Już kupiłam, rząd 7. Spotkajmy się 15 minut wcześniej przy wejściu.',
      },
      {
        from: ME,
        to: [ANNA],
        daysAgo: 5,
        at: '13:10',
        body: 'Świetnie, do zobaczenia!',
      },
    ],
  },
  {
    key: 'birthday-gift',
    subject: 'Urodziny Ani – składka na prezent',
    labels: [...PERSONAL],
    summary:
      'Magdalena organizuje składkę na urodzinowy prezent dla Ani: zestaw do malowania akwarelami i kwiaty, po 40 zł od osoby. Jan dołączył i zaproponował dopisanie kartki od całej grupy.',
    messages: [
      {
        from: MAGDALENA,
        to: [ME, MAREK],
        daysAgo: 3,
        at: '19:30',
        body: 'Hej!\n\nZbliżają się urodziny Ani. Proponuję zestaw do malowania akwarelami i kwiaty — wychodzi po 40 zł od osoby. Kto się dorzuca?\n\nMagda',
      },
      {
        from: ME,
        to: [MAGDALENA, MAREK],
        daysAgo: 3,
        at: '20:15',
        body: 'Wchodzę! Dorzućmy jeszcze kartkę z podpisami od całej grupy.\n\nJan',
      },
      {
        from: MAREK,
        to: [MAGDALENA, ME],
        daysAgo: 3,
        at: '21:00',
        body: 'Ja też się dokładam. Kartkę mogę kupić po drodze.\n\nMarek',
      },
    ],
  },
  {
    key: 'old-friend',
    subject: 'Dawno się nie widzieliśmy!',
    labels: [...PERSONAL],
    summary:
      'Marek pisze po dłuższej przerwie i proponuje spotkanie na kawę w przyszłym tygodniu. Jan zaproponował czwartek po pracy w kawiarni w centrum.',
    messages: [
      {
        from: MAREK,
        to: [ME],
        daysAgo: 9,
        at: '21:40',
        body: 'Cześć Janek!\n\nKopę lat! Może wyskoczymy na kawę w przyszłym tygodniu? Chętnie posłucham, co u Ciebie.\n\nMarek',
      },
      {
        from: ME,
        to: [MAREK],
        daysAgo: 8,
        at: '08:20',
        body: 'Hej Marek! Świetny pomysł. Czwartek po pracy, kawiarnia w centrum?\n\nJan',
      },
    ],
  },
  {
    key: 'cheesecake-recipe',
    subject: 'Przepis na sernik, o który pytałeś',
    labels: [...PERSONAL],
    summary:
      'Anna przesyła przepis na sernik: 1 kg twarogu, 5 jajek, 200 g cukru, budyń waniliowy i spód z herbatników. Piec godzinę w 170°C i zostawić w uchylonym piekarniku do ostygnięcia.',
    messages: [
      {
        from: ANNA,
        to: [ME],
        daysAgo: 12,
        at: '17:05',
        body: 'Obiecany przepis:\n\n• 1 kg twarogu sernikowego\n• 5 jajek\n• 200 g cukru\n• budyń waniliowy\n• spód z herbatników\n\nPiec godzinę w 170°C, potem zostawić w uchylonym piekarniku do ostygnięcia. Smacznego!\n\nAnia',
      },
      {
        from: ME,
        to: [ANNA],
        daysAgo: 12,
        at: '19:45',
        body: 'Dzięki! Upiekę w weekend i dam znać, jak wyszedł.\n\nJan',
      },
    ],
  },
];
