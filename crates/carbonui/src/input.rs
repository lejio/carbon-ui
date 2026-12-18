//! Text fields, toggles, checkboxes, and selects.

use egui::{Response, RichText, Sense, Stroke, Ui, Vec2, Widget, WidgetInfo, WidgetType};

use crate::paint::{capped_width, fill_for, hand};
use crate::theme::{mix, Theme};

/// Labelled single-line text field.
pub struct Field<'a> {
    label: &'a str,
    text: &'a mut String,
    hint: &'static str,
    width: Option<f32>,
}

impl<'a> Field<'a> {
    pub fn new(label: &'a str, text: &'a mut String) -> Self {
        Self {
            label,
            text,
            hint: "",
            width: None,
        }
    }

    /// Placeholder. Must be `'static` because egui stores the hint text.
    pub fn hint(mut self, hint: &'static str) -> Self {
        self.hint = hint;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
}

impl Widget for Field<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::of(ui);
        ui.vertical(|ui| {
            ui.label(RichText::new(self.label).size(12.0).color(theme.text_weak));
            let width = self.width.unwrap_or_else(|| capped_width(ui, 320.0));
            let mut edit = egui::TextEdit::singleline(self.text).desired_width(width);
            if !self.hint.is_empty() {
                edit = edit.hint_text(self.hint);
            }
            ui.add(edit)
        })
        .inner
    }
}

/// Compact search box without a title.
pub struct SearchField<'a> {
    text: &'a mut String,
    hint: &'static str,
    width: Option<f32>,
}

impl<'a> SearchField<'a> {
    pub fn new(text: &'a mut String) -> Self {
        Self {
            text,
            hint: "Search",
            width: None,
        }
    }

    pub fn hint(mut self, hint: &'static str) -> Self {
        self.hint = hint;
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
}

impl Widget for SearchField<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let width = self.width.unwrap_or_else(|| capped_width(ui, 220.0));
        ui.add(
            egui::TextEdit::singleline(self.text)
                .desired_width(width)
                .hint_text(self.hint),
        )
    }
}

/// On/off switch with a label.
pub struct Toggle<'a> {
    label: &'a str,
    on: &'a mut bool,
}

impl<'a> Toggle<'a> {
    pub fn new(label: &'a str, on: &'a mut bool) -> Self {
        Self { label, on }
    }
}

impl Widget for Toggle<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::of(ui);
        let on = *self.on;
        let response = ui
            .horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let (rect, response) =
                    ui.allocate_exact_size(Vec2::new(36.0, 20.0), Sense::click());
                let t = ui.ctx().animate_bool(response.id, on);
                let track = if on { theme.accent } else { theme.sunken };
                let track = fill_for(
                    ui,
                    &response,
                    track,
                    mix(track, egui::Color32::WHITE, 0.12),
                    mix(track, egui::Color32::BLACK, 0.15),
                );
                ui.painter().rect_filled(rect, 10.0, track);
                ui.painter().rect_stroke(
                    rect,
                    10.0,
                    Stroke::new(1.0_f32, if on { theme.accent } else { theme.stroke }),
                    egui::StrokeKind::Inside,
                );
                let knob_x = egui::lerp((rect.left() + 10.0)..=(rect.right() - 10.0), t);
                // On: dark knob on light accent track. Off: light knob on dark sunken track.
                let knob = if on { theme.on_accent } else { theme.text };
                ui.painter().circle_filled(
                    egui::pos2(knob_x, rect.center().y),
                    6.0,
                    knob,
                );
                let label = ui.add(egui::Label::new(self.label).sense(Sense::click()));
                hand(ui, &response);
                response.widget_info(|| {
                    WidgetInfo::selected(WidgetType::Checkbox, ui.is_enabled(), on, self.label)
                });
                response | label
            })
            .inner;
        if response.clicked() {
            *self.on = !on;
        }
        response
    }
}

/// Checkbox plus label. Uses egui's checkbox so it picks up the theme.
pub struct Checkbox<'a> {
    label: &'a str,
    checked: &'a mut bool,
}

impl<'a> Checkbox<'a> {
    pub fn new(label: &'a str, checked: &'a mut bool) -> Self {
        Self { label, checked }
    }
}

impl Widget for Checkbox<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        ui.add(egui::Checkbox::new(self.checked, self.label))
    }
}

/// Labelled drop-down. `selected` is an index into `options`.
pub struct Select<'a> {
    id: egui::Id,
    label: &'a str,
    selected: &'a mut usize,
    options: &'a [&'a str],
    width: Option<f32>,
}

impl<'a> Select<'a> {
    pub fn new(
        id_salt: impl std::hash::Hash,
        label: &'a str,
        selected: &'a mut usize,
        options: &'a [&'a str],
    ) -> Self {
        Self {
            id: egui::Id::new(id_salt),
            label,
            selected,
            options,
            width: None,
        }
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
}

impl Widget for Select<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::of(ui);
        ui.vertical(|ui| {
            if !self.label.is_empty() {
                ui.label(RichText::new(self.label).size(12.0).color(theme.text_weak));
            }
            let width = self.width.unwrap_or_else(|| capped_width(ui, 320.0));
            let current = self.options.get(*self.selected).copied().unwrap_or("—");
            let mut changed = false;
            let mut response = egui::ComboBox::from_id_salt(self.id)
                .selected_text(current)
                .width(width)
                .show_ui(ui, |ui| {
                    for (index, option) in self.options.iter().enumerate() {
                        if ui.selectable_value(self.selected, index, *option).clicked() {
                            changed = true;
                        }
                    }
                })
                .response;
            if changed {
                response.mark_changed();
            }
            response
        })
        .inner
    }
}
