//! Shared layout for catalog pages.

use egui::{Frame, Margin, RichText, ScrollArea};
use carbonui::Theme;

pub(crate) fn scroll_page(ui: &mut egui::Ui, body: impl FnOnce(&mut egui::Ui)) {
    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            Frame::new()
                .inner_margin(Margin::symmetric(24, 20))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.set_max_width(720.0);
                    body(ui);
                });
        });
}

pub(crate) fn page_header(ui: &mut egui::Ui, title: &str, lede: &str) {
    let theme = Theme::of(ui);
    ui.label(RichText::new(title).strong().size(22.0).color(theme.text));
    ui.add_space(4.0);
    ui.label(RichText::new(lede).color(theme.text_weak));
    ui.add_space(18.0);
}

pub(crate) fn specimen(
    ui: &mut egui::Ui,
    title: &str,
    note: &str,
    body: impl FnOnce(&mut egui::Ui),
) {
    let theme = Theme::of(ui);
    ui.label(RichText::new(title).strong().size(14.0).color(theme.text));
    if !note.is_empty() {
        ui.add_space(2.0);
        ui.label(RichText::new(note).small().color(theme.text_weak));
    }
    ui.add_space(8.0);
    Frame::new()
        .fill(theme.raised)
        .stroke(egui::Stroke::new(1.0_f32, theme.stroke))
        .corner_radius(theme.radius)
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            body(ui);
        });
    ui.add_space(18.0);
}
