//! Graph-node chrome: cards, flow-role colors, ports, and breadcrumbs.
//!
//! CarbonUI does not own the graph camera. Drop [`NodeCard`] inside any node
//! widget, including `egui_graph`. Use [`node_frame`] with `framed_with` when
//! sockets should sit on the card border, and [`NodeCard::show_contents`] for
//! the inside.

use egui::{Color32, CornerRadius, Frame, Margin, Response, RichText, Sense, Stroke, Ui, Widget};

use crate::feedback::Badge;
use crate::theme::{with_alpha, Theme};

/// Scratch-like block role. Colors match the blocks Carbonide draws today.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlowRole {
    If,
    Loop,
    Try,
    Catch,
    Finally,
    Return,
    Throw,
    Merge,
    Statement,
    Other,
}

impl FlowRole {
    pub fn from_name(name: &str) -> Self {
        match name {
            "if" => Self::If,
            "loop" => Self::Loop,
            "try" => Self::Try,
            "catch" => Self::Catch,
            "finally" => Self::Finally,
            "return" => Self::Return,
            "throw" => Self::Throw,
            "merge" => Self::Merge,
            "statement" => Self::Statement,
            _ => Self::Other,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::If => "if",
            Self::Loop => "loop",
            Self::Try => "try",
            Self::Catch => "catch",
            Self::Finally => "finally",
            Self::Return => "return",
            Self::Throw => "throw",
            Self::Merge => "merge",
            Self::Statement => "statement",
            Self::Other => "flow",
        }
    }

    /// Fill and stroke for this role.
    pub fn colors(self) -> (Color32, Color32) {
        match self {
            Self::If => (
                Color32::from_rgb(72, 48, 28),
                Color32::from_rgb(232, 148, 72),
            ),
            Self::Loop => (
                Color32::from_rgb(52, 36, 72),
                Color32::from_rgb(176, 132, 220),
            ),
            Self::Try | Self::Catch | Self::Finally => (
                Color32::from_rgb(64, 52, 28),
                Color32::from_rgb(220, 180, 88),
            ),
            Self::Return | Self::Throw => (
                Color32::from_rgb(68, 32, 36),
                Color32::from_rgb(220, 110, 110),
            ),
            Self::Merge => (
                Color32::from_rgb(28, 30, 34),
                Color32::from_rgb(90, 96, 108),
            ),
            Self::Statement => (
                Color32::from_rgb(32, 48, 72),
                Color32::from_rgb(96, 156, 214),
            ),
            Self::Other => (
                Color32::from_rgb(36, 40, 48),
                Color32::from_rgb(120, 128, 144),
            ),
        }
    }
}

/// Frame for a graph node. Pass this to `egui_graph`'s `framed_with`.
pub fn node_frame(
    theme: &Theme,
    role: Option<FlowRole>,
    tint: Option<Color32>,
    selected: bool,
) -> Frame {
    let (mut fill, mut stroke, margin, radius) = if let Some(role) = role {
        let (fill, stroke) = role.colors();
        let margin: i8 = if role == FlowRole::Merge { 4 } else { 8 };
        let radius = if role == FlowRole::Merge { 10 } else { 6 };
        (fill, stroke, margin, radius)
    } else {
        (theme.raised, theme.stroke_strong, 8, theme.radius)
    };
    let mut width: f32 = if role.is_some() { 1.5 } else { 1.0 };
    if let Some(tint) = tint {
        if role.is_none() {
            fill = with_alpha(tint, 90);
        }
        stroke = tint;
        width = 2.0;
    }
    if selected && tint.is_none() {
        stroke = theme.accent;
        width = width.max(1.5);
    }
    Frame::new()
        .inner_margin(Margin::same(margin))
        .corner_radius(CornerRadius::same(radius))
        .fill(fill)
        .stroke(Stroke::new(width, stroke))
}

/// Body of a graph node: kind, title, badges, and a one-line snippet.
pub struct NodeCard<'a> {
    kind: &'a str,
    title: &'a str,
    badges: &'a [&'a str],
    snippet: &'a str,
    role: Option<FlowRole>,
    tint: Option<Color32>,
    selected: bool,
}

impl<'a> NodeCard<'a> {
    pub fn new(kind: &'a str, title: &'a str) -> Self {
        Self {
            kind,
            title,
            badges: &[],
            snippet: "",
            role: None,
            tint: None,
            selected: false,
        }
    }

    pub fn badges(mut self, badges: &'a [&'a str]) -> Self {
        self.badges = badges;
        self
    }

    pub fn snippet(mut self, snippet: &'a str) -> Self {
        self.snippet = snippet;
        self
    }

    pub fn role(mut self, role: FlowRole) -> Self {
        self.role = Some(role);
        self
    }

    /// Agent (or other presence) color. Draws as the border, and tints plain nodes.
    pub fn tint(mut self, tint: Color32) -> Self {
        self.tint = Some(tint);
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Frame that matches this card. Use it as the `egui_graph` node frame.
    pub fn frame(&self, theme: &Theme) -> Frame {
        node_frame(theme, self.role, self.tint, self.selected)
    }

    /// Card contents without the frame, for `framed_with`.
    pub fn show_contents(self, ui: &mut Ui) {
        let theme = Theme::of(ui);
        ui.set_min_width(168.0);
        ui.set_max_width(240.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            if self.role.is_none() && !self.kind.is_empty() {
                ui.add(Badge::accent(self.kind));
            }
            // Flow fills stay dark in every theme, so the type on them stays light.
            let title_color = if self.role == Some(FlowRole::Merge) {
                Color32::from_rgb(170, 176, 188)
            } else if self.role.is_some() {
                Color32::from_rgb(236, 238, 244)
            } else {
                theme.text
            };
            ui.label(RichText::new(self.title).color(title_color).strong());
        });
        if !self.badges.is_empty() {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for badge in self.badges {
                    ui.add(Badge::neutral(badge));
                }
            });
        }
        if !self.snippet.is_empty() {
            ui.add_space(4.0);
            ui.label(
                RichText::new(self.snippet)
                    .small()
                    .monospace()
                    .color(if self.role.is_some() {
                        Color32::from_rgb(186, 194, 208)
                    } else {
                        theme.text_weak
                    }),
            );
        }
    }
}

impl Widget for NodeCard<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::of(ui);
        let frame = self.frame(&theme);
        frame.show(ui, |ui| self.show_contents(ui)).response
    }
}

/// Socket dot drawn outside a graph widget, for catalogs and custom canvases.
pub struct Port {
    connected: bool,
    color: Option<Color32>,
}

impl Port {
    pub fn new() -> Self {
        Self {
            connected: false,
            color: None,
        }
    }

    pub fn connected(mut self, connected: bool) -> Self {
        self.connected = connected;
        self
    }

    pub fn color(mut self, color: Color32) -> Self {
        self.color = Some(color);
        self
    }
}

impl Default for Port {
    fn default() -> Self {
        Self::new()
    }
}

impl Widget for Port {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = Theme::of(ui);
        let color = self.color.unwrap_or(theme.accent);
        let (rect, response) = ui.allocate_exact_size(egui::Vec2::splat(14.0), Sense::hover());
        let center = rect.center();
        ui.painter()
            .circle_stroke(center, 5.0, Stroke::new(1.5_f32, color));
        if self.connected {
            ui.painter().circle_filled(center, 3.0, color);
        }
        response
    }
}

/// Breadcrumb trail. Returns the index of a clicked ancestor. The last crumb is the current page.
pub fn crumbs(ui: &mut Ui, labels: &[&str]) -> Option<usize> {
    let theme = Theme::of(ui);
    let mut clicked = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (index, label) in labels.iter().enumerate() {
            if index > 0 {
                ui.label(RichText::new("/").color(theme.text_weak));
            }
            let last = index + 1 == labels.len();
            if last {
                ui.label(RichText::new(*label).strong().color(theme.text));
            } else if ui.add(crate::Button::ghost(*label).small()).clicked() {
                clicked = Some(index);
            }
        }
    });
    clicked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flow_role_names() {
        assert_eq!(FlowRole::from_name("if"), FlowRole::If);
        assert_eq!(FlowRole::from_name("nope"), FlowRole::Other);
        assert_eq!(FlowRole::Return.label(), "return");
    }
}
