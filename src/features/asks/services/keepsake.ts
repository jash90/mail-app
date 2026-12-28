import type { EmailThread } from '@/src/shared/types';

/** Words of mail that people look for years later, in Polish and English. */
const KEEPSAKE =
  /faktur|rachunek|rachunk|paragon|potwierdzeni|zamówieni|kupiłeś|kupiłaś|zwrot|reklamacj|umow|polis[aęy]|bilet|rezerwacj|gwarancj|wyciąg|przelew|\b(invoices?|receipts?|orders?|bookings?|reservations?|tickets?|itinerary|boarding pass|statements?|contracts?|refund(ed|s)?|payments?|warranty)\b/i;

/**
 * Whether a subject looks like a bill, a ticket or an order. A guard for mail
 * the AI has never read: better to leave too much than to delete a bill.
 */
export const isKeepsake = (subject: string): boolean => KEEPSAKE.test(subject);

/** What may be deleted together, even when the AI took a bill for news. */
export const withoutKeepsakes = (threads: EmailThread[]): EmailThread[] =>
  threads.filter(({ subject }) => !isKeepsake(subject));
