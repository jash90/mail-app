//! Something is going on. egui's own spinner shrinks to nothing twice a second.

use crate::theme::ACCENT;
use egui::emath::Rot2;
use egui::{Role, Sense, Shape, Stroke, Ui, Vec2, WidgetInfo, vec2};
use std::f32::consts::TAU;
use std::time::Duration;

/// Three quarters of a ring, once around in a second.
pub fn show(ui: &mut Ui, size: f32) {
    const POINTS: u8 = 32;

    let (rect, response) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    response.widget_info(|| WidgetInfo::new(Role::ProgressIndicator));
    if !ui.is_rect_visible(rect) {
        return;
    }
    let width = size / 10.0;
    let radius = (size - width) / 2.0;
    let start = (ui.input(|input| input.time) % 1.0) as f32;
    let arc = (0..=POINTS).map(|point| {
        let turn = start + 0.75 * f32::from(point) / f32::from(POINTS);
        rect.center() + Rot2::from_angle(turn * TAU) * vec2(radius, 0.0)
    });
    let stroke = Stroke::new(width, ACCENT);
    ui.painter().add(Shape::line(arc.collect(), stroke));
    // Half of the usual rate is enough, and the model needs the processor
    ui.request_repaint_after(Duration::from_millis(33));
}
