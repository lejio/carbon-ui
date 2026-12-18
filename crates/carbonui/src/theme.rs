//! Themes shared by every CarbonUI widget.

use egui::{Color32, CornerRadius, Margin, Stroke, Visuals};

const THEME_ID: &str = "carbonui.theme";

/// Colors and radii for CarbonUI widgets.
///
/// Install one on the egui context before drawing. Widgets read it back from
/// egui memory, so call sites stay `ui.add(Button::primary("Run"))`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    /// Application background, including the graph canvas.
    pub bg: Color32,
    /// Toolbars, side panels, and menus.
    pub panel: Color32,
    /// Cards and node bodies.
    pub raised: Color32,
    /// Text fields and the console.
    pub sunken: Color32,
    /// Hairline borders.
    pub stroke: Color32,
    /// Hover and focus borders.
    pub stroke_strong: Color32,
    /// Primary text.
    pub text: Color32,
    /// Secondary text.
    pub text_weak: Color32,
    /// Primary actions, selection, and links (B/W neutrals only — not a tinted brand accent).
    pub accent: Color32,
    /// Text drawn on top of [`Self::accent`].
    pub on_accent: Color32,
    /// Quiet secondary fills (mid neutrals, not tinted).
    pub secondary: Color32,
    /// Text drawn on top of [`Self::secondary`].
    pub on_secondary: Color32,
    pub danger: Color32,
    /// Text drawn on top of [`Self::danger`] fills (danger buttons).
    pub on_danger: Color32,
    pub warning: Color32,
    pub success: Color32,
    /// Corner radius for fields and cards. Buttons use a 2px radius.
    pub radius: u8,
}

impl Theme {
    /// Dark graphite theme aimed at Carbonide (B/W neutrals only).
    pub fn graphite() -> Self {
        Self {
            bg: Color32::from_rgb(16, 17, 20),
            panel: Color32::from_rgb(24, 26, 30),
            raised: Color32::from_rgb(32, 34, 40),
            sunken: Color32::from_rgb(14, 15, 18),
            stroke: Color32::from_rgb(58, 62, 72),
            stroke_strong: Color32::from_rgb(110, 118, 134),
            text: Color32::from_rgb(226, 228, 234),
            text_weak: Color32::from_rgb(148, 154, 168),
            // Primary: off-white fill on dark chrome
            accent: Color32::from_rgb(244, 245, 247),
            on_accent: Color32::from_rgb(18, 19, 22),
            // Secondary: mid graphite fill
            secondary: Color32::from_rgb(58, 62, 72),
            on_secondary: Color32::from_rgb(226, 228, 234),
            danger: Color32::from_rgb(196, 84, 84),
            on_danger: Color32::from_rgb(255, 255, 255),
            warning: Color32::from_rgb(214, 164, 72),
            success: Color32::from_rgb(110, 176, 130),
            radius: 6,
        }
    }

    /// Light theme for the catalog (B/W neutrals only).
    pub fn docs() -> Self {
        Self {
            bg: Color32::from_rgb(246, 247, 250),
            panel: Color32::from_rgb(255, 255, 255),
            raised: Color32::from_rgb(255, 255, 255),
            sunken: Color32::from_rgb(241, 242, 246),
            stroke: Color32::from_rgb(216, 219, 228),
            stroke_strong: Color32::from_rgb(148, 154, 170),
            text: Color32::from_rgb(28, 30, 38),
            text_weak: Color32::from_rgb(96, 102, 118),
            // Primary: near-black fill on light chrome
            accent: Color32::from_rgb(18, 19, 22),
            on_accent: Color32::from_rgb(255, 255, 255),
            // Secondary: light gray fill
            secondary: Color32::from_rgb(232, 233, 238),
            on_secondary: Color32::from_rgb(28, 30, 38),
            danger: Color32::from_rgb(190, 58, 68),
            on_danger: Color32::from_rgb(255, 255, 255),
            warning: Color32::from_rgb(168, 112, 20),
            success: Color32::from_rgb(36, 132, 82),
            radius: 6,
        }
    }

    /// Store this theme, install Package B fonts, and push colors into egui visuals.
    ///
    /// Safe to call on every frame. Fonts register once per context; see
    /// [`crate::install_fonts`].
    pub fn install(self, ctx: &egui::Context) {
        crate::fonts::install_fonts(ctx);
        ctx.data_mut(|data| data.insert_temp(egui::Id::new(THEME_ID), self));
        let visuals = self.visuals();
        ctx.all_styles_mut(|style| {
            style.visuals = visuals.clone();
            style.spacing.button_padding = egui::vec2(12.0, 6.0);
            style.spacing.item_spacing = egui::vec2(8.0, 8.0);
            style.spacing.interact_size.y = 28.0;
            style.spacing.window_margin = Margin::same(8);
            style.spacing.menu_margin = Margin::same(6);
            style.spacing.slider_rail_height = 4.0;
        });
    }

    /// Theme previously installed on this context, or [`Theme::graphite`].
    pub fn from_ctx(ctx: &egui::Context) -> Self {
        ctx.data(|data| data.get_temp(egui::Id::new(THEME_ID)))
            .unwrap_or_else(Self::graphite)
    }

    /// Theme for the context this `Ui` belongs to.
    ///
    /// Settles pending Package B Heading styles once egui fonts are live, so a
    /// single startup [`Self::install`] still upgrades to Geist SemiBold on
    /// first paint (safe: only called with a live `Ui`). Syncs this `Ui`'s
    /// style when settlement demotes or activates Heading.
    pub fn of(ui: &mut egui::Ui) -> Self {
        crate::fonts::settle_named_styles(ui);
        Self::from_ctx(ui.ctx())
    }

    /// egui visuals matching this theme, so stock widgets sit next to CarbonUI ones.
    pub fn visuals(&self) -> Visuals {
        let mut visuals = if self.dark() {
            Visuals::dark()
        } else {
            Visuals::light()
        };
        visuals.weak_text_alpha = 0.62;
        visuals.hyperlink_color = self.accent;
        visuals.faint_bg_color = mix(self.bg, self.raised, 0.45);
        visuals.extreme_bg_color = self.sunken;
        visuals.code_bg_color = self.sunken;
        visuals.warn_fg_color = self.warning;
        visuals.error_fg_color = self.danger;
        visuals.window_fill = self.panel;
        visuals.window_stroke = Stroke::new(1.0_f32, self.stroke);
        visuals.window_corner_radius = CornerRadius::same(self.radius);
        visuals.menu_corner_radius = CornerRadius::same(self.radius);
        visuals.panel_fill = self.bg;
        visuals.selection.bg_fill = with_alpha(self.accent, 56);
        visuals.selection.stroke = Stroke::new(1.0_f32, self.accent);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, self.text);
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, self.stroke);
        visuals.widgets.noninteractive.bg_fill = self.bg;
        visuals.widgets.noninteractive.weak_bg_fill = self.panel;
        visuals.widgets.noninteractive.corner_radius = CornerRadius::same(self.radius);
        visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, self.text);
        visuals.widgets.inactive.bg_fill = self.raised;
        visuals.widgets.inactive.weak_bg_fill = self.raised;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, self.stroke);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(self.radius);
        visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, self.text);
        visuals.widgets.hovered.bg_fill = mix(self.raised, self.text, 0.08);
        visuals.widgets.hovered.weak_bg_fill = mix(self.raised, self.text, 0.08);
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, self.stroke_strong);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(self.radius);
        visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, self.on_accent);
        visuals.widgets.active.bg_fill = self.accent;
        visuals.widgets.active.weak_bg_fill = self.accent;
        visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, self.accent);
        visuals.widgets.active.corner_radius = CornerRadius::same(self.radius);
        visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, self.text);
        visuals.widgets.open.bg_fill = self.panel;
        visuals.widgets.open.weak_bg_fill = self.panel;
        visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, self.stroke);
        visuals.widgets.open.corner_radius = CornerRadius::same(self.radius);
        visuals
    }

    fn dark(self) -> bool {
        let [r, g, b, _] = self.bg.to_array();
        u32::from(r) + u32::from(g) + u32::from(b) < 384
    }
}

/// Semantic color used by badges and callouts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    Accent,
    Success,
    Warning,
    Danger,
}

impl Tone {
    /// Foreground and translucent background for this tone.
    pub fn colors(self, theme: &Theme) -> (Color32, Color32) {
        let fg = match self {
            Self::Neutral => theme.text_weak,
            Self::Accent => theme.accent,
            Self::Success => theme.success,
            Self::Warning => theme.warning,
            Self::Danger => theme.danger,
        };
        (fg, with_alpha(fg, 42))
    }
}

pub(crate) fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let channel = |from: u8, to: u8| -> u8 {
        (f32::from(from) + (f32::from(to) - f32::from(from)) * t).round() as u8
    };
    Color32::from_rgb(
        channel(a.r(), b.r()),
        channel(a.g(), b.g()),
        channel(a.b(), b.b()),
    )
}

pub(crate) fn with_alpha(color: Color32, alpha: u8) -> Color32 {
    let [r, g, b, _] = color.to_array();
    Color32::from_rgba_unmultiplied(r, g, b, alpha)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn install_roundtrip() {
        let ctx = egui::Context::default();
        let theme = Theme::graphite();
        theme.install(&ctx);
        assert_eq!(Theme::from_ctx(&ctx).accent, theme.accent);
        assert_eq!(Theme::from_ctx(&ctx).bg, theme.bg);
    }

    #[test]
    fn docs_is_light_bw_neutrals() {
        let docs = Theme::docs();
        let graphite = Theme::graphite();
        assert!(!docs.dark());
        assert!(graphite.dark());
        assert_ne!(docs.secondary, docs.accent);
        // No purple brand accent: channels stay near-neutral (max channel delta small).
        for theme in [docs, graphite] {
            let spread = |c: Color32| {
                let r = i16::from(c.r());
                let g = i16::from(c.g());
                let b = i16::from(c.b());
                (r - g).abs().max((g - b).abs()).max((r - b).abs())
            };
            assert!(spread(theme.accent) <= 8, "accent must stay neutral");
            assert!(spread(theme.secondary) <= 16, "secondary must stay neutral");
        }
    }
}
