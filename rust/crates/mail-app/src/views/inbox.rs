//! The Inbox tab: all mail by day.

use super::keys::Step;
use super::mail_list::MailList;
use super::{all_mail_bar, inbox_header};
use egui::{Rect, Ui};
use mail_app_core::{Inbox, Intent, ThreadView};

/// The thread is the one that stands beside the list.
pub fn show(
    ui: &mut Ui,
    rect: Rect,
    list: &mut MailList,
    inbox: &Inbox,
    thread: ThreadView<'_>,
    steps: &[Step],
    intents: &mut Vec<Intent>,
) {
    let (header, rest) = rect.split_top_bottom_at_y(rect.top() + inbox_header::HEIGHT);
    let (bar, rest) = rest.split_top_bottom_at_y(rest.top() + all_mail_bar::HEIGHT);
    inbox_header::show(ui, header);
    all_mail_bar::show(ui, bar, inbox.total());
    let open = match thread {
        ThreadView::Open(thread) => Some(thread.id),
        _ => None,
    };
    list.show(ui, rest, inbox, open, steps, intents);
}
