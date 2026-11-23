//! Small painting helpers shared by widgets.

use std::sync::Arc;

use egui::{Color32, FontId, Galley, Response, RichText, TextWrapMode, WidgetText};

pub(crate) fn galley(ui: &egui::Ui, text: &str, color: Color32, size: f32) -> Arc<Galley> {
    let rich = RichText::new(text).size(size).color(color);
    WidgetText::from(rich).into_galley(
        ui,
        Some(TextWrapMode::Extend),
        f32::INFINITY,
        FontId::proportional(size),
    )
}

pub(crate) fn fill_for(
    ui: &egui::Ui,
    response: &Response,
    rest: Color32,
    hover: Color32,
    pressed: Color32,
) -> Color32 {
    if !ui.is_enabled() {
        return rest.gamma_multiply(0.45);
    }
    if response.is_pointer_button_down_on() {
        pressed
    } else if response.hovered() || response.has_focus() {
        hover
    } else {
        rest
    }
}

pub(crate) fn hand(ui: &egui::Ui, response: &Response) {
    if ui.is_enabled() && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
}

pub(crate) fn text_color(ui: &egui::Ui, color: Color32) -> Color32 {
    if ui.is_enabled() {
        color
    } else {
        color.gamma_multiply(0.45)
    }
}

pub(crate) fn capped_width(ui: &egui::Ui, cap: f32) -> f32 {
    let width = ui.available_width();
    if width.is_finite() {
        width.min(cap).max(64.0)
    } else {
        cap
    }
}
