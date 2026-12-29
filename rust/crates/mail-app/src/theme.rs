//! The look of the current app: white on black, with the colours and the text
//! sizes of Tailwind under the names they have there.

use egui::epaint::text::VariationCoords;
use egui::style::{ScrollFadeStyle, ScrollStyle, Selection};
use egui::text::{LayoutJob, TextWrapping};
use egui::{
    Color32, CursorIcon, FontData, FontDefinitions, FontFamily, FontId, FontTweak, Stroke,
    TextFormat, TextStyle, Vec2,
};
use std::sync::Arc;

pub const ZINC_300: Color32 = Color32::from_rgb(0xd4, 0xd4, 0xd8);
pub const ZINC_400: Color32 = Color32::from_rgb(0x9f, 0x9f, 0xa9);
pub const ZINC_500: Color32 = Color32::from_rgb(0x71, 0x71, 0x7b);
pub const ZINC_600: Color32 = Color32::from_rgb(0x52, 0x52, 0x5c);
pub const ZINC_700: Color32 = Color32::from_rgb(0x3f, 0x3f, 0x46);
pub const ZINC_800: Color32 = Color32::from_rgb(0x27, 0x27, 0x2a);
pub const ZINC_900: Color32 = Color32::from_rgb(0x18, 0x18, 0x1b);
pub const GRAY_400: Color32 = Color32::from_rgb(0x99, 0xa1, 0xaf);
pub const INDIGO_200: Color32 = Color32::from_rgb(0xc6, 0xd2, 0xff);
pub const INDIGO_300: Color32 = Color32::from_rgb(0xa3, 0xb3, 0xff);
pub const INDIGO_400: Color32 = Color32::from_rgb(0x7c, 0x86, 0xff);
pub const INDIGO_600: Color32 = Color32::from_rgb(0x4f, 0x39, 0xf6);
pub const INDIGO_900: Color32 = Color32::from_rgb(0x31, 0x2c, 0x85);
pub const AMBER_300: Color32 = Color32::from_rgb(0xff, 0xd2, 0x30);
pub const AMBER_900: Color32 = Color32::from_rgb(0x7b, 0x33, 0x06);
pub const RED_400: Color32 = Color32::from_rgb(0xff, 0x64, 0x67);
pub const RED_600: Color32 = Color32::from_rgb(0xe7, 0x00, 0x0b);
pub const BLUE_400: Color32 = Color32::from_rgb(0x51, 0xa2, 0xff);
pub const BLUE_500: Color32 = Color32::from_rgb(0x2b, 0x7f, 0xff);

/// Icons and spinners have the colours of Tailwind 3, which the current app
/// writes out.
pub const ACCENT: Color32 = Color32::from_rgb(0x81, 0x8c, 0xf8);
pub const INACTIVE: Color32 = Color32::from_rgb(0x71, 0x71, 0x7a);
pub const DONE: Color32 = Color32::from_rgb(0x4a, 0xde, 0x80);

/// Quieter than the line of the open mail, which is `ZINC_900`.
pub const HOVERED: Color32 = Color32::from_rgb(0x0f, 0x0f, 0x11);

/// A font size and the height of a line, in points.
#[derive(Clone, Copy, Debug)]
pub struct Size(pub f32, pub f32);

pub const XS: Size = Size(12.0, 16.0);
pub const SM: Size = Size(14.0, 20.0);
pub const BASE: Size = Size(16.0, 24.0);
pub const LG: Size = Size(18.0, 28.0);
pub const XL: Size = Size(20.0, 28.0);
pub const XL2: Size = Size(24.0, 32.0);
pub const XL3: Size = Size(30.0, 36.0);
pub const XL4: Size = Size(36.0, 40.0);

/// How bold a text is.
#[derive(Clone, Copy, Debug)]
pub struct Weight(f32);

pub const NORMAL: Weight = Weight(400.0);
pub const MEDIUM: Weight = Weight(500.0);
pub const SEMIBOLD: Weight = Weight(600.0);
pub const BOLD: Weight = Weight(700.0);

pub const ICONS: &str = "Simple Line Icons";

pub fn format(size: Size, weight: Weight, color: Color32) -> TextFormat {
    TextFormat {
        font_id: FontId::proportional(size.0),
        line_height: Some(size.1),
        color,
        coords: VariationCoords::new([(b"wght", weight.0)]),
        ..Default::default()
    }
}

pub fn text(text: impl Into<String>, size: Size, weight: Weight, color: Color32) -> LayoutJob {
    LayoutJob::single_section(text.into(), format(size, weight, color))
}

/// The same text in one line, with an ellipsis where it does not fit.
pub fn one_line(text: LayoutJob, width: f32) -> LayoutJob {
    LayoutJob {
        wrap: TextWrapping::truncate_at_width(width.max(0.0)),
        ..text
    }
}

pub fn apply(ctx: &egui::Context) {
    ctx.set_fonts(fonts());
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|style| {
        // The screens keep every distance themselves
        style.spacing.item_spacing = Vec2::ZERO;
        style.spacing.scroll = ScrollStyle {
            bar_width: 8.0,
            fade: ScrollFadeStyle {
                strength: 0.0,
                ..Default::default()
            },
            ..ScrollStyle::floating()
        };
        style.interaction.selectable_labels = false;
        style.text_styles = [
            (TextStyle::Small, XS),
            (TextStyle::Body, SM),
            (TextStyle::Button, SM),
            (TextStyle::Heading, XL2),
        ]
        .map(|(style, size)| (style, FontId::proportional(size.0)))
        .into_iter()
        .chain([(TextStyle::Monospace, FontId::monospace(SM.0))])
        .collect();

        let visuals = &mut style.visuals;
        visuals.panel_fill = Color32::BLACK;
        visuals.window_fill = ZINC_900;
        visuals.window_stroke = Stroke::new(1.0, ZINC_800);
        visuals.interact_cursor = Some(CursorIcon::PointingHand);
        visuals.selection = Selection {
            bg_fill: INDIGO_900,
            stroke: Stroke::new(1.0, Color32::WHITE),
        };
    });
}

/// Inter for text, then the fonts of egui for what it lacks, such as emoji.
///
/// `Inter.ttf` is `InterVariable.ttf` of Inter 4.1, from its releases on GitHub,
/// with one optical size, the weights in use and the characters below. This
/// makes it again, byte for byte, with fontTools:
///
/// ```text
/// fonttools varLib.instancer InterVariable.ttf opsz=14 wght=300:700 \
///   --no-recalc-timestamp -o instance.ttf
/// pyftsubset instance.ttf --output-file=Inter.ttf --notdef-outline \
///   --layout-features=kern,liga,calt,ccmp,mark,mkmk \
///   --unicodes=U+0020-007E,U+00A0-024F,U+02B0-02FF,U+0300-036F,U+0370-03FF,\
/// U+0400-045F,U+1E00-1EFF,U+2000-206F,U+20A0-20C0,U+2100-214F,U+2190-21FF,\
/// U+2200-22FF,U+25A0-25FF,U+2713,U+2714,U+FB00-FB04
/// ```
///
/// Without `--notdef-outline` a character that no font has would leave a gap
/// instead of a box.
fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let mut add = |name: &str, data: FontData| fonts.font_data.insert(name.into(), Arc::new(data));
    add(
        "Inter",
        FontData::from_static(include_bytes!("../assets/Inter.ttf")),
    );
    // The middle of an icon is 448 units above the base line of 1024 to the em,
    // the middle of a line of text 408.5
    add(
        ICONS,
        FontData::from_static(include_bytes!("../assets/SimpleLineIcons.ttf")).tweak(FontTweak {
            y_offset_factor: (448.0 - 408.5) / 1024.0,
            ..Default::default()
        }),
    );
    if let Some(family) = fonts.families.get_mut(&FontFamily::Proportional) {
        family.insert(0, "Inter".into());
    }
    let icons = FontFamily::Name(ICONS.into());
    fonts.families.insert(icons, vec![ICONS.into()]);
    fonts
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Context, RawInput};

    /// The fonts of the app alone, as on a system whose fonts egui does not know.
    #[test]
    fn a_character_that_no_font_has_leaves_a_box() {
        let ctx = Context::default();
        apply(&ctx);
        let mut widths = Vec::new();
        let mut output = ctx.run_ui(RawInput::default(), |ui| {
            widths = ["日本語", "עברית", "ไทย", "Zażółć", "   "]
                .map(|word| {
                    let job = text(word, SM, NORMAL, Color32::WHITE);
                    let galley = ui.painter().layout_job(job);
                    (word, galley.mesh_bounds.width() / galley.size().x)
                })
                .into();
        });
        output.textures_delta.clear();
        let (space, words) = widths.split_last().expect("widths");
        assert!(space.1 <= 0.0, "{space:?}");
        for (word, inked) in words {
            assert!(*inked > 0.7, "{word}: {inked}");
        }
    }
}
