//! Buttons.

use std::borrow::Cow;

use egui::{
    CornerRadius, Response, Sense, Stroke, StrokeKind, TextWrapMode, Ui, Vec2, Widget, WidgetInfo,
    WidgetText, WidgetType,
};

use crate::paint::{self, fill_for, hand, text_color};
use crate::theme::{mix, Theme};

/// Visual weight of a [`Button`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonKind {
    /// Accent fill. The main action on a toolbar.
    Primary,
    /// Purple fill. The second action next to a primary button.
    Secondary,
    /// No fill until hover. Breadcrumbs, toolbars, and quiet actions.
    Ghost,
    /// Destructive action.
    Danger,
}

/// Clickable text button.
///
/// ```
/// # fn demo(ui: &mut carbonui::egui::Ui) {
/// if ui.add(carbonui::Button::primary("Run")).clicked() {
///     // start the dev server
/// }
/// # }
/// ```
pub struct Button<'a> {
    label: Cow<'a, str>,
    kind: ButtonKind,
    small: bool,
}

impl<'a> Button<'a> {
    pub fn new(kind: ButtonKind, label: impl Into<Cow<'a, str>>) -> Self {
        Self {
            label: label.into(),
            kind,
            small: false,
        }
    }

    pub fn primary(label: impl Into<Cow<'a, str>>) -> Self {
        Self::new(ButtonKind::Primary, label)
    }

    pub fn secondary(label: impl Into<Cow<'a, str>>) -> Self {
        Self::new(ButtonKind::Secondary, label)
    }

    pub fn ghost(label: impl Into<Cow<'a, str>>) -> Self {
        Self::new(ButtonKind::Ghost, label)
    }

    pub fn danger(label: impl Into<Cow<'a, str>>) -> Self {
        Self::new(ButtonKind::Danger, label)
    }

    /// Shorter padding, for breadcrumbs and dense toolbars.
    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }

    pub fn kind(&self) -> ButtonKind {
        self.kind
    }
}

impl Widget for Button<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::of(ui);
        let (rest, hover, pressed, fg, stroke) = colors(self.kind, &theme);
        let size = if self.small { 12.0 } else { 13.5 };
        let pad = if self.small {
            Vec2::new(8.0, 3.0)
        } else {
            Vec2::new(12.0, 6.0)
        };
        let min_h = if self.small { 22.0 } else { 28.0 };
        let fg = text_color(ui, fg);
        let galley = WidgetText::from(
            egui::RichText::new(self.label.as_ref())
                .size(size)
                .color(fg),
        )
        .into_galley(
            ui,
            Some(TextWrapMode::Extend),
            f32::INFINITY,
            egui::FontId::proportional(size),
        );
        let mut desired = galley.size() + pad * 2.0;
        desired.y = desired.y.max(min_h);
        let (rect, response) = ui.allocate_exact_size(desired, Sense::click());
        let fill = fill_for(ui, &response, rest, hover, pressed);
        let stroke = if response.has_focus() && ui.is_enabled() {
            Stroke::new(1.0_f32, theme.accent)
        } else {
            stroke
        };
        ui.painter().rect(
            rect,
            CornerRadius::same(BUTTON_RADIUS),
            fill,
            stroke,
            StrokeKind::Inside,
        );
        let pos = rect.center() - galley.size() * 0.5;
        ui.painter().galley(pos, galley, fg);
        hand(ui, &response);
        response
            .widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), &self.label));
        response
    }
}

/// Buttons stay tighter than fields and cards.
const BUTTON_RADIUS: u8 = 2;

fn colors(
    kind: ButtonKind,
    theme: &Theme,
) -> (
    egui::Color32,
    egui::Color32,
    egui::Color32,
    egui::Color32,
    Stroke,
) {
    match kind {
        ButtonKind::Primary => (
            theme.accent,
            mix(theme.accent, egui::Color32::WHITE, 0.16),
            mix(theme.accent, egui::Color32::BLACK, 0.22),
            theme.on_accent,
            Stroke::NONE,
        ),
        ButtonKind::Secondary => (
            theme.secondary,
            mix(theme.secondary, egui::Color32::WHITE, 0.16),
            mix(theme.secondary, egui::Color32::BLACK, 0.22),
            theme.on_secondary,
            Stroke::NONE,
        ),
        ButtonKind::Ghost => (
            egui::Color32::TRANSPARENT,
            mix(theme.bg, theme.text, 0.06),
            mix(theme.bg, theme.text, 0.12),
            theme.text,
            Stroke::NONE,
        ),
        ButtonKind::Danger => (
            theme.danger,
            mix(theme.danger, egui::Color32::WHITE, 0.12),
            mix(theme.danger, egui::Color32::BLACK, 0.2),
            theme.on_accent,
            Stroke::NONE,
        ),
    }
}

/// Square button for a short glyph such as `+` or `x`.
pub struct IconButton<'a> {
    glyph: &'a str,
    selected: bool,
    filled: bool,
}

impl<'a> IconButton<'a> {
    pub fn new(glyph: &'a str) -> Self {
        Self {
            glyph,
            selected: false,
            filled: false,
        }
    }

    /// Raised fill instead of a ghost button.
    pub fn filled(mut self) -> Self {
        self.filled = true;
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}

impl Widget for IconButton<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::of(ui);
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(28.0), Sense::click());
        let (rest, hover, pressed) = if self.selected {
            (
                crate::theme::with_alpha(theme.accent, 48),
                crate::theme::with_alpha(theme.accent, 72),
                theme.accent,
            )
        } else if self.filled {
            (
                theme.raised,
                mix(theme.raised, theme.text, 0.08),
                mix(theme.raised, egui::Color32::BLACK, 0.18),
            )
        } else {
            (
                egui::Color32::TRANSPARENT,
                mix(theme.bg, theme.text, 0.06),
                mix(theme.bg, theme.text, 0.12),
            )
        };
        let fill = fill_for(ui, &response, rest, hover, pressed);
        let stroke = if self.selected || response.has_focus() {
            Stroke::new(1.0_f32, theme.accent)
        } else if self.filled {
            Stroke::new(1.0_f32, theme.stroke)
        } else {
            Stroke::NONE
        };
        if fill.a() > 0 || stroke.width > 0.0 {
            ui.painter().rect(
                rect,
                CornerRadius::same(BUTTON_RADIUS),
                fill,
                stroke,
                StrokeKind::Inside,
            );
        }
        let fg = text_color(
            ui,
            if self.selected {
                theme.accent
            } else {
                theme.text
            },
        );
        let galley = paint::galley(ui, self.glyph, fg, 14.0);
        ui.painter()
            .galley(rect.center() - galley.size() * 0.5, galley, fg);
        hand(ui, &response);
        response
            .widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), self.glyph));
        response
    }
}
