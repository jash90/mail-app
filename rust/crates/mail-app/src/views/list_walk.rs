//! How high the rows of the list are, and where a key leads from one of them.

use super::keys::Step;
use super::{day_heading, mail_line};
use mail_kernel::mail_rows::MailRow;

pub fn height(row: &MailRow) -> f32 {
    match row {
        MailRow::Day { .. } => day_heading::HEIGHT,
        MailRow::Mail { .. } | MailRow::Bundle { .. } => mail_line::HEIGHT,
    }
}

pub fn key(row: &MailRow) -> &str {
    match row {
        MailRow::Day { key, .. } | MailRow::Mail { key, .. } | MailRow::Bundle { key, .. } => key,
    }
}

pub fn is_line(row: &MailRow) -> bool {
    !matches!(row, MailRow::Day { .. })
}

/// The first line that begins below the upper edge, or the last one.
pub fn first_in_sight(rows: &[MailRow], edge: f32) -> Option<usize> {
    let mut top = 0.0;
    let mut last = None;
    for (index, row) in rows.iter().enumerate() {
        if is_line(row) {
            last = Some(index);
            if top >= edge {
                break;
            }
        }
        top += height(row);
    }
    last
}

/// The line that a key leads to, by its place among the rows. At the ends of
/// the list it is the same one. `page` is how far a page reaches.
pub fn next(rows: &[MailRow], from: usize, step: Step, page: f32) -> usize {
    let is_line = |index: &usize| is_line(&rows[*index]);
    let mut above = (0..from).rev();
    let mut below = from + 1..rows.len();
    let next = match step {
        Step::Up => above.find(is_line),
        Step::Down => below.find(is_line),
        Step::PageUp => a_page_away(rows, above, page),
        Step::PageDown => a_page_away(rows, below, page),
        Step::Start => (0..rows.len()).find(is_line),
        Step::End => (0..rows.len()).rfind(is_line),
    };
    next.unwrap_or(from)
}

/// The last line that is not further away, and at least the next one.
fn a_page_away(
    rows: &[MailRow],
    indices: impl Iterator<Item = usize> + Clone,
    page: f32,
) -> Option<usize> {
    let is_line = |index: &usize| is_line(&rows[*index]);
    let mut way = 0.0;
    let near = indices.clone().take_while(|index| {
        way += height(&rows[*index]);
        way <= page
    });
    let last = near.filter(is_line).last();
    last.or_else(|| indices.clone().find(is_line))
}
