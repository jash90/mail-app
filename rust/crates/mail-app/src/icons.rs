//! The icons of the current app, from the font Simple Line Icons.

use crate::theme::ICONS;
use egui::{Color32, FontFamily, FontId, Painter, Pos2};

/// By the names they have there.
#[derive(Clone, Copy, Debug)]
pub enum Icon {
    Check,
    Close,
    Envelope,
    Folder,
    MagicWand,
    Refresh,
}

impl Icon {
    const fn character(self) -> char {
        match self {
            Icon::Check => '\u{e080}',
            Icon::Close => '\u{e082}',
            Icon::Envelope => '\u{e086}',
            Icon::Folder => '\u{e089}',
            Icon::MagicWand => '\u{e017}',
            Icon::Refresh => '\u{e098}',
        }
    }

    /// Paints a square of this size around the point.
    pub fn paint(self, painter: &Painter, center: Pos2, size: f32, color: Color32) {
        let font = FontId::new(size, FontFamily::Name(ICONS.into()));
        let galley = painter.layout_no_wrap(self.character().into(), font, color);
        let corner = center - galley.size() / 2.0;
        painter.galley(corner, galley, color);
    }
}
