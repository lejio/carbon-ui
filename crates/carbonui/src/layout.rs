//! Tabs, lists, cards, and property rows.

use egui::{Response, RichText, Sense, Ui, Widget};

use crate::paint::{self, hand};
use crate::theme::{with_alpha, Theme};

/// Corner radius for sidebar and list rows.
const ITEM_RADIUS: u8 = 2;

/// Horizontal tab strip. `selected` is an index into `labels`.
pub struct Tabs<'a> {
    labels: &'a [&'a str],
    selected: &'a mut usize,
}

impl<'a> Tabs<'a> {
    pub fn new(labels: &'a [&'a str], selected: &'a mut usize) -> Self {
        Self { labels, selected }
    }
}

impl Widget for Tabs<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::of(ui);
        let mut selected_rect = None;
        let row = ui
            .horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for (index, label) in self.labels.iter().enumerate() {
                    let on = *self.selected == index;
                    let color = if on { theme.text } else { theme.text_weak };
                    let galley = paint::galley(ui, label, color, 13.0);
                    let (rect, response) = ui.allocate_exact_size(
                        egui::vec2(galley.size().x + 16.0, 30.0),
                        Sense::click(),
                    );
                    if response.hovered() && !on {
                        ui.painter()
                            .rect_filled(rect, theme.radius, with_alpha(theme.text, 12));
                    }
                    ui.painter()
                        .galley(rect.center() - galley.size() * 0.5, galley, color);
                    if response.clicked() {
                        *self.selected = index;
                    }
                    if on {
                        selected_rect = Some(rect);
                    }
                    hand(ui, &response);
                }
            })
            .response;
        let y = row.rect.bottom();
        ui.painter().hline(
            row.rect.x_range(),
            y,
            egui::Stroke::new(1.0_f32, theme.stroke),
        );
        if let Some(rect) = selected_rect {
            let underline = egui::Rect::from_min_max(
                egui::pos2(rect.left() + 6.0, rect.bottom() - 2.0),
                egui::pos2(rect.right() - 6.0, rect.bottom()),
            );
            ui.painter().rect_filled(underline, 1.0, theme.accent);
        }
        row
    }
}

/// Selectable row for sidebars and lists. The fill marks hover and selection; the row has no border.
pub struct ListItem<'a> {
    title: &'a str,
    subtitle: &'a str,
    meta: &'a str,
    selected: bool,
}

impl<'a> ListItem<'a> {
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            subtitle: "",
            meta: "",
            selected: false,
        }
    }

    pub fn subtitle(mut self, subtitle: &'a str) -> Self {
        self.subtitle = subtitle;
        self
    }

    pub fn meta(mut self, meta: &'a str) -> Self {
        self.meta = meta;
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}

impl Widget for ListItem<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::of(ui);
        let title = paint::galley(ui, self.title, theme.text, 13.5);
        let subtitle = if self.subtitle.is_empty() {
            None
        } else {
            Some(paint::galley(ui, self.subtitle, theme.text_weak, 11.5))
        };
        let meta = if self.meta.is_empty() {
            None
        } else {
            Some(paint::galley(ui, self.meta, theme.text_weak, 11.0))
        };
        let title_h = title.size().y;
        let gap = if subtitle.is_some() { 2.0 } else { 0.0 };
        let text_h = title_h
            + subtitle
                .as_ref()
                .map(|galley| galley.size().y)
                .unwrap_or(0.0)
            + gap;
        let height = (text_h + 14.0).max(32.0);
        let available = ui.available_width();
        let width = if available.is_finite() {
            available
        } else {
            240.0
        };
        let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), Sense::click());
        let fill = if self.selected {
            with_alpha(theme.accent, 42)
        } else if response.hovered() {
            with_alpha(theme.text, 14)
        } else {
            egui::Color32::TRANSPARENT
        };
        if fill.a() > 0 {
            ui.painter().rect_filled(rect, ITEM_RADIUS, fill);
        }
        let text_x = rect.left() + 10.0;
        let mut y = rect.center().y - text_h * 0.5;
        ui.painter()
            .galley(egui::pos2(text_x, y), title, theme.text);
        if let Some(subtitle) = subtitle {
            y += title_h + gap;
            ui.painter()
                .galley(egui::pos2(text_x, y), subtitle, theme.text_weak);
        }
        if let Some(meta) = meta {
            ui.painter().galley(
                egui::pos2(
                    rect.right() - 10.0 - meta.size().x,
                    rect.center().y - meta.size().y * 0.5,
                ),
                meta,
                theme.text_weak,
            );
        }
        hand(ui, &response);
        response
    }
}

/// Framed group with an optional heading.
pub struct Card<'a> {
    title: &'a str,
}

impl Card<'static> {
    pub fn new() -> Self {
        Self { title: "" }
    }
}

impl Default for Card<'static> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> Card<'a> {
    pub fn title<'b>(self, title: &'b str) -> Card<'b> {
        let _ = self;
        Card { title }
    }

    pub fn show<R>(self, ui: &mut Ui, body: impl FnOnce(&mut Ui) -> R) -> R {
        let theme = Theme::of(ui);
        egui::Frame::new()
            .fill(theme.raised)
            .stroke(egui::Stroke::new(1.0_f32, theme.stroke))
            .corner_radius(theme.radius)
            .inner_margin(egui::Margin::same(12))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                if !self.title.is_empty() {
                    ui.label(RichText::new(self.title).strong().color(theme.text));
                    ui.add_space(8.0);
                }
                body(ui)
            })
            .inner
    }
}

/// Collapsing section. Open state is remembered by egui under the title.
pub struct Section<'a> {
    title: &'a str,
    default_open: bool,
}

impl<'a> Section<'a> {
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            default_open: true,
        }
    }

    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    pub fn show(self, ui: &mut Ui, body: impl FnOnce(&mut Ui)) {
        let theme = Theme::of(ui);
        egui::CollapsingHeader::new(RichText::new(self.title).strong().color(theme.text))
            .default_open(self.default_open)
            .show(ui, |ui| {
                body(ui);
            });
    }
}

/// A label on the left and a value widget on the right.
pub struct Property<'a> {
    label: &'a str,
}

impl<'a> Property<'a> {
    pub fn new(label: &'a str) -> Self {
        Self { label }
    }

    pub fn show<R>(self, ui: &mut Ui, value: impl FnOnce(&mut Ui) -> R) -> R {
        let theme = Theme::of(ui);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            ui.allocate_ui_with_layout(
                egui::vec2(112.0, 0.0),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.label(RichText::new(self.label).color(theme.text_weak).size(13.0));
                },
            );
            value(ui)
        })
        .inner
    }
}
