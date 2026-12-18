//! Toolbar, console, inspector, and the application shell.

use egui::{Frame, Id, Margin, RichText, ScrollArea, Sense, Stroke, StrokeKind, Ui, UiBuilder};

use crate::paint::capped_width;
use crate::theme::Theme;

/// Horizontal bar. The closure is a normal horizontal layout.
pub struct Toolbar;

impl Toolbar {
    pub fn show<R>(ui: &mut Ui, contents: impl FnOnce(&mut Ui) -> R) -> R {
        let theme = Theme::of(ui);
        Frame::new()
            .fill(theme.panel)
            .stroke(Stroke::new(1.0_f32, theme.stroke))
            .corner_radius(theme.radius)
            .inner_margin(Margin::symmetric(8, 6))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    contents(ui)
                })
                .inner
            })
            .inner
    }

    /// Short vertical rule for separating groups inside a toolbar.
    pub fn separator(ui: &mut Ui) {
        let theme = Theme::of(ui);
        let height = ui.spacing().interact_size.y;
        let (rect, _) = ui.allocate_exact_size(egui::vec2(1.0, height), Sense::hover());
        ui.painter().vline(
            rect.center().x,
            rect.y_range(),
            Stroke::new(1.0_f32, theme.stroke),
        );
    }
}

/// Weak status line. Draws nothing when `text` is empty.
pub fn status(ui: &mut Ui, text: &str) {
    if text.is_empty() {
        return;
    }
    let theme = Theme::of(ui);
    ui.label(RichText::new(text).small().color(theme.text_weak));
}

/// Monospace log that sticks to the bottom.
pub struct Console<'a> {
    text: &'a str,
    placeholder: &'a str,
    id: Id,
    height: Option<f32>,
}

impl<'a> Console<'a> {
    pub fn new(text: &'a str) -> Self {
        Self {
            text,
            placeholder: "",
            id: Id::new("carbonui.console"),
            height: None,
        }
    }

    pub fn placeholder(mut self, placeholder: &'a str) -> Self {
        self.placeholder = placeholder;
        self
    }

    /// Stable scroll id when more than one console is on screen.
    pub fn id_salt(mut self, salt: impl std::hash::Hash) -> Self {
        self.id = Id::new(salt);
        self
    }

    /// Fixed height. When unset, the console fills the available height.
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }

    pub fn show(self, ui: &mut Ui) {
        let theme = Theme::of(ui);
        let available = ui.available_size();
        let width = if available.x.is_finite() {
            available.x
        } else {
            capped_width(ui, 480.0)
        };
        let height = self.height.unwrap_or(if available.y.is_finite() {
            available.y.max(48.0)
        } else {
            120.0
        });
        let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
        ui.painter().rect(
            rect,
            theme.radius,
            theme.sunken,
            Stroke::new(1.0_f32, theme.stroke),
            StrokeKind::Inside,
        );
        let mut child = ui.new_child(UiBuilder::new().max_rect(rect.shrink(8.0)).id_salt(self.id));
        let body = if self.text.is_empty() {
            self.placeholder
        } else {
            self.text
        };
        ScrollArea::vertical()
            .id_salt(self.id)
            .auto_shrink([false, false])
            .stick_to_bottom(true)
            .show(&mut child, |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(
                    RichText::new(body)
                        .monospace()
                        .size(12.0)
                        .color(theme.text_weak),
                );
            });
    }
}

/// Heading block for a side inspector. The closure is the body under the rule.
pub struct Inspector<'a> {
    eyebrow: &'a str,
    title: &'a str,
    subtitle: &'a str,
}

impl<'a> Inspector<'a> {
    pub fn new(title: &'a str) -> Self {
        Self {
            eyebrow: "",
            title,
            subtitle: "",
        }
    }

    pub fn eyebrow(mut self, eyebrow: &'a str) -> Self {
        self.eyebrow = eyebrow;
        self
    }

    pub fn subtitle(mut self, subtitle: &'a str) -> Self {
        self.subtitle = subtitle;
        self
    }

    pub fn show<R>(self, ui: &mut Ui, body: impl FnOnce(&mut Ui) -> R) -> R {
        let theme = Theme::of(ui);
        if !self.eyebrow.is_empty() {
            ui.label(RichText::new(self.eyebrow).small().color(theme.text_weak));
        }
        ui.label(
            RichText::new(self.title)
                .strong()
                .size(16.0)
                .color(theme.text),
        );
        if !self.subtitle.is_empty() {
            ui.label(RichText::new(self.subtitle).small().color(theme.text_weak));
        }
        ui.add_space(8.0);
        ui.separator();
        ui.add_space(8.0);
        body(ui)
    }
}

/// Top, bottom, and side panels around a center canvas.
///
/// Call [`ShellUi::top`], [`ShellUi::bottom`], [`ShellUi::left`], and
/// [`ShellUi::right`] before [`ShellUi::center`]. egui measures side panels
/// against whatever center space is left, so the center has to be last.
pub struct Shell {
    id: &'static str,
}

impl Shell {
    pub fn new(id: &'static str) -> Self {
        Self { id }
    }

    pub fn show(self, ui: &mut Ui, build: impl FnOnce(&mut ShellUi<'_>)) {
        let mut shell = ShellUi {
            ui,
            id: self.id,
            centered: false,
        };
        build(&mut shell);
        if !shell.centered {
            shell.center(|_| {});
        }
    }
}

/// Panels belonging to one [`Shell`].
pub struct ShellUi<'a> {
    ui: &'a mut Ui,
    id: &'static str,
    centered: bool,
}

impl ShellUi<'_> {
    pub fn top(&mut self, contents: impl FnOnce(&mut Ui)) {
        let frame = chrome_frame(self.ui);
        let id = Id::new((self.id, "top"));
        egui::Panel::top(id)
            .resizable(false)
            .frame(frame)
            .show_inside(self.ui, contents);
    }

    pub fn bottom(&mut self, height: f32, contents: impl FnOnce(&mut Ui)) {
        let frame = chrome_frame(self.ui);
        let id = Id::new((self.id, "bottom"));
        egui::Panel::bottom(id)
            .resizable(true)
            .default_size(height)
            .size_range((height * 0.5).max(64.0)..=(height * 3.0))
            .frame(frame)
            .show_inside(self.ui, contents);
    }

    pub fn left(&mut self, width: f32, contents: impl FnOnce(&mut Ui)) {
        self.side(true, "left", width, contents);
    }

    pub fn right(&mut self, width: f32, contents: impl FnOnce(&mut Ui)) {
        self.side(false, "right", width, contents);
    }

    pub fn center(&mut self, contents: impl FnOnce(&mut Ui)) {
        self.centered = true;
        let theme = Theme::of(self.ui);
        let frame = Frame::new().fill(theme.bg).inner_margin(Margin::same(0));
        egui::CentralPanel::default()
            .frame(frame)
            .show_inside(self.ui, contents);
    }

    fn side(&mut self, left: bool, name: &str, width: f32, contents: impl FnOnce(&mut Ui)) {
        let frame = chrome_frame(self.ui);
        let id = Id::new((self.id, name));
        let panel = if left {
            egui::Panel::left(id)
        } else {
            egui::Panel::right(id)
        };
        panel
            .resizable(true)
            .default_size(width)
            .size_range((width * 0.7).max(140.0)..=(width * 2.0).max(width + 80.0))
            .frame(frame)
            .show_inside(self.ui, contents);
    }
}

fn chrome_frame(ui: &mut Ui) -> Frame {
    let theme = Theme::of(ui);
    Frame::new()
        .fill(theme.panel)
        .inner_margin(Margin::symmetric(10, 8))
}
