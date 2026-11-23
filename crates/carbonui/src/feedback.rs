//! Badges, banners, progress, and empty states.

use egui::{CornerRadius, Response, RichText, Sense, Stroke, StrokeKind, Ui, Vec2, Widget};

use crate::paint::{self, capped_width};
use crate::theme::{with_alpha, Theme, Tone};

/// Small status pill.
pub struct Badge<'a> {
    text: &'a str,
    tone: Tone,
}

impl<'a> Badge<'a> {
    pub fn new(text: &'a str, tone: Tone) -> Self {
        Self { text, tone }
    }

    pub fn neutral(text: &'a str) -> Self {
        Self::new(text, Tone::Neutral)
    }

    pub fn accent(text: &'a str) -> Self {
        Self::new(text, Tone::Accent)
    }
}

impl Widget for Badge<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::of(ui);
        let (fg, bg) = self.tone.colors(&theme);
        let galley = paint::galley(ui, self.text, fg, 11.0);
        let pad = Vec2::new(7.0, 2.0);
        let (rect, response) = ui.allocate_exact_size(galley.size() + pad * 2.0, Sense::hover());
        ui.painter().rect(
            rect,
            CornerRadius::same(theme.radius),
            bg,
            Stroke::new(1.0_f32, with_alpha(fg, 90)),
            StrokeKind::Inside,
        );
        ui.painter()
            .galley(rect.center() - galley.size() * 0.5, galley, fg);
        response
    }
}

/// One-line notice with a colored bar on the left.
pub struct Callout<'a> {
    tone: Tone,
    text: &'a str,
}

impl<'a> Callout<'a> {
    pub fn info(text: &'a str) -> Self {
        Self {
            tone: Tone::Accent,
            text,
        }
    }

    pub fn success(text: &'a str) -> Self {
        Self {
            tone: Tone::Success,
            text,
        }
    }

    pub fn warning(text: &'a str) -> Self {
        Self {
            tone: Tone::Warning,
            text,
        }
    }

    pub fn danger(text: &'a str) -> Self {
        Self {
            tone: Tone::Danger,
            text,
        }
    }
}

impl Widget for Callout<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::of(ui);
        let (fg, bg) = self.tone.colors(&theme);
        let width = capped_width(ui, 560.0);
        let galley = egui::WidgetText::from(RichText::new(self.text).color(theme.text).size(13.0))
            .into_galley(
                ui,
                Some(egui::TextWrapMode::Wrap),
                (width - 28.0).max(40.0),
                egui::FontId::proportional(13.0),
            );
        let height = galley.size().y.max(18.0) + 16.0;
        let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
        ui.painter().rect(
            rect,
            CornerRadius::same(theme.radius),
            bg,
            Stroke::NONE,
            StrokeKind::Inside,
        );
        let bar = egui::Rect::from_min_size(rect.min, Vec2::new(3.0, rect.height()));
        ui.painter().rect_filled(bar, CornerRadius::ZERO, fg);
        ui.painter().galley(
            egui::pos2(rect.left() + 14.0, rect.center().y - galley.size().y * 0.5),
            galley,
            theme.text,
        );
        response
    }
}

/// Horizontal progress bar. `fraction` is clamped to `0.0..=1.0`.
pub struct Progress {
    fraction: f32,
    width: Option<f32>,
}

impl Progress {
    pub fn new(fraction: f32) -> Self {
        Self {
            fraction,
            width: None,
        }
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
}

impl Widget for Progress {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::of(ui);
        let fraction = self.fraction.clamp(0.0, 1.0);
        let width = self.width.unwrap_or_else(|| capped_width(ui, 280.0));
        let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 6.0), Sense::hover());
        ui.painter().rect_filled(rect, 3.0, theme.sunken);
        let fill =
            egui::Rect::from_min_size(rect.min, Vec2::new(rect.width() * fraction, rect.height()));
        if fraction > 0.0 {
            ui.painter().rect_filled(fill, 3.0, theme.accent);
        }
        response
    }
}

/// Indeterminate spinner. Requests a repaint while it is on screen.
pub struct Spinner {
    size: f32,
}

impl Spinner {
    pub fn new() -> Self {
        Self { size: 16.0 }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

impl Widget for Spinner {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::of(ui);
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(self.size), Sense::hover());
        ui.ctx().request_repaint();
        let center = rect.center();
        let radius = self.size * 0.36;
        ui.painter()
            .circle_stroke(center, radius, Stroke::new(1.5_f32, theme.stroke));
        let angle = ui.input(|input| input.time) as f32 * 5.0;
        ui.painter().circle_filled(
            center + Vec2::angled(angle) * radius,
            (self.size * 0.12).max(2.0),
            theme.accent,
        );
        response
    }
}

/// Keyboard hint, such as `Ctrl` or `K`.
pub struct Kbd<'a> {
    label: &'a str,
}

impl<'a> Kbd<'a> {
    pub fn new(label: &'a str) -> Self {
        Self { label }
    }
}

impl Widget for Kbd<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::of(ui);
        let galley = paint::galley(ui, self.label, theme.text, 11.0);
        let (rect, response) =
            ui.allocate_exact_size(galley.size() + Vec2::new(12.0, 4.0), Sense::hover());
        ui.painter().rect(
            rect,
            CornerRadius::same(4),
            theme.sunken,
            Stroke::new(1.0_f32, theme.stroke),
            StrokeKind::Inside,
        );
        ui.painter()
            .galley(rect.center() - galley.size() * 0.5, galley, theme.text);
        response
    }
}

/// Centered title, explanation, and optional action.
pub struct EmptyState<'a> {
    title: &'a str,
    body: &'a str,
}

impl<'a> EmptyState<'a> {
    pub fn new(title: &'a str, body: &'a str) -> Self {
        Self { title, body }
    }

    pub fn show<R>(self, ui: &mut Ui, action: impl FnOnce(&mut Ui) -> R) -> R {
        let theme = Theme::of(ui);
        ui.vertical_centered(|ui| {
            ui.add_space(8.0);
            ui.label(
                RichText::new(self.title)
                    .strong()
                    .size(16.0)
                    .color(theme.text),
            );
            ui.add_space(4.0);
            ui.label(RichText::new(self.body).color(theme.text_weak));
            ui.add_space(10.0);
            action(ui)
        })
        .inner
    }
}
