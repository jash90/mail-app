import type { DemoContact } from '../types';

/**
 * Fictional people and organisations. Every address uses the reserved `example.com`
 * domain (RFC 2606), so nothing here can reach or identify a real mailbox.
 */
export const ME: DemoContact = {
  name: 'Jan Kowalski',
  email: 'jan.kowalski@example.com',
};

export const ANNA: DemoContact = {
  name: 'Anna Nowak',
  email: 'anna.nowak@example.com',
};
export const KATARZYNA: DemoContact = {
  name: 'Katarzyna Zielińska',
  email: 'katarzyna.zielinska@firma-testowa.example.com',
};
export const PIOTR: DemoContact = {
  name: 'Piotr Wiśniewski',
  email: 'piotr.wisniewski@firma-testowa.example.com',
};
export const TOMASZ: DemoContact = {
  name: 'Tomasz Lewandowski',
  email: 'tomasz.lewandowski@example.com',
};
export const MAGDALENA: DemoContact = {
  name: 'Magdalena Wójcik',
  email: 'magdalena.wojcik@example.com',
};
export const MAREK: DemoContact = {
  name: 'Marek Kamiński',
  email: 'marek.kaminski@example.com',
};

export const SHOP: DemoContact = {
  name: 'Sklep Przykładowy',
  email: 'zamowienia@sklep-przykladowy.example.com',
};
export const BANK: DemoContact = {
  name: 'Bank Przykładowy',
  email: 'powiadomienia@bank-przykladowy.example.com',
};
export const INVOICES: DemoContact = {
  name: 'Firma Testowa sp. z o.o.',
  email: 'faktury@firma-testowa.example.com',
};
export const LIBRARY: DemoContact = {
  name: 'Miejska Biblioteka Przykładowa',
  email: 'wypozyczenia@biblioteka.example.com',
};
export const NEWSLETTER: DemoContact = {
  name: 'Przykładowy Tygodnik Tech',
  email: 'newsletter@tygodnik-tech.example.com',
};
export const COURIER: DemoContact = {
  name: 'Kurier Przykładowy',
  email: 'no-reply@kurier.example.com',
};
export const ENERGY: DemoContact = {
  name: 'Energia Przykładowa',
  email: 'rachunki@energia.example.com',
};
export const TELECOM: DemoContact = {
  name: 'Sieć Testowa',
  email: 'faktury@siec-testowa.example.com',
};
export const FITNESS: DemoContact = {
  name: 'Klub Fitness Przykład',
  email: 'recepcja@fitness.example.com',
};
export const TRAVEL: DemoContact = {
  name: 'Biuro Podróży Testowe',
  email: 'rezerwacje@podroze.example.com',
};
export const HOUSING: DemoContact = {
  name: 'Wspólnota Mieszkaniowa Przykładowa',
  email: 'zarzad@wspolnota.example.com',
};
export const FORUM: DemoContact = {
  name: 'Forum Programistów Przykład',
  email: 'powiadomienia@forum.example.com',
};
export const GARAGE: DemoContact = {
  name: 'Warsztat Testowy',
  email: 'serwis@warsztat.example.com',
};
export const ACADEMY: DemoContact = {
  name: 'Akademia Testowa',
  email: 'szkolenia@akademia.example.com',
};
export const CLINIC: DemoContact = {
  name: 'Przychodnia Przykładowa',
  email: 'rejestracja@przychodnia.example.com',
};

/** Contacts offered by compose autocomplete (People API stub). */
export const ADDRESS_BOOK: DemoContact[] = [
  ANNA,
  KATARZYNA,
  PIOTR,
  TOMASZ,
  MAGDALENA,
  MAREK,
];
