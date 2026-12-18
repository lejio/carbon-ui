//! Shared CarbonUI typefaces (Foundation Package B).
//!
//! - **Title / display:** Geist SemiBold (+ Bold fallback)
//! - **UI / body:** Geist Regular (+ Medium fallback)
//! - **Terminal / code:** JetBrains Mono
//!
//! Font files and OFL notices live under `crates/carbonui/fonts/`.

use std::sync::Arc;

use egui::{FontData, FontDefinitions, FontFamily, FontId, Id, TextStyle};

/// Display / title family (`FontFamily::Name`).
pub const FAMILY_TITLE: &str = "carbonui_title";
/// Terminal chrome family (`FontFamily::Name`). Same faces as code for now.
pub const FAMILY_TERMINAL: &str = "carbonui_terminal";

const INSTALLED_ID: &str = "carbonui.fonts";

const GEIST_REGULAR: &[u8] = include_bytes!("../fonts/geist/Geist-Regular.ttf");
const GEIST_MEDIUM: &[u8] = include_bytes!("../fonts/geist/Geist-Medium.ttf");
const GEIST_SEMIBOLD: &[u8] = include_bytes!("../fonts/geist/Geist-SemiBold.ttf");
const GEIST_BOLD: &[u8] = include_bytes!("../fonts/geist/Geist-Bold.ttf");
const JB_REGULAR: &[u8] = include_bytes!("../fonts/jetbrains-mono/JetBrainsMono-Regular.ttf");
const JB_MEDIUM: &[u8] = include_bytes!("../fonts/jetbrains-mono/JetBrainsMono-Medium.ttf");
const JB_BOLD: &[u8] = include_bytes!("../fonts/jetbrains-mono/JetBrainsMono-Bold.ttf");

/// Register Package B fonts and map egui text styles to type roles.
///
/// Safe to call every frame. Registration runs once per context.
/// Prefer [`crate::Theme::install`], which calls this automatically.
pub fn install_fonts(ctx: &egui::Context) {
    let id = Id::new(INSTALLED_ID);
    let already = ctx.data(|data| data.get_temp::<bool>(id).unwrap_or(false));
    if already {
        apply_text_styles(ctx);
        return;
    }

    let mut fonts = FontDefinitions::default();
    insert(&mut fonts, "GeistRegular", GEIST_REGULAR);
    insert(&mut fonts, "GeistMedium", GEIST_MEDIUM);
    insert(&mut fonts, "GeistSemiBold", GEIST_SEMIBOLD);
    insert(&mut fonts, "GeistBold", GEIST_BOLD);
    insert(&mut fonts, "JetBrainsMonoRegular", JB_REGULAR);
    insert(&mut fonts, "JetBrainsMonoMedium", JB_MEDIUM);
    insert(&mut fonts, "JetBrainsMonoBold", JB_BOLD);

    // UI / body — Proportional
    fonts.families.insert(
        FontFamily::Proportional,
        vec![
            "GeistRegular".into(),
            "GeistMedium".into(),
            "GeistSemiBold".into(),
            "GeistBold".into(),
        ],
    );

    // Code — Monospace
    fonts.families.insert(
        FontFamily::Monospace,
        vec![
            "JetBrainsMonoRegular".into(),
            "JetBrainsMonoMedium".into(),
            "JetBrainsMonoBold".into(),
        ],
    );

    // Title / display
    fonts.families.insert(
        FontFamily::Name(FAMILY_TITLE.into()),
        vec!["GeistSemiBold".into(), "GeistBold".into(), "GeistRegular".into()],
    );

    // Terminal chrome (same mono stack; separate name for role clarity)
    fonts.families.insert(
        FontFamily::Name(FAMILY_TERMINAL.into()),
        vec![
            "JetBrainsMonoRegular".into(),
            "JetBrainsMonoMedium".into(),
            "JetBrainsMonoBold".into(),
        ],
    );

    ctx.set_fonts(fonts);
    ctx.data_mut(|data| data.insert_temp(id, true));
    apply_text_styles(ctx);
}

fn insert(fonts: &mut FontDefinitions, key: &str, bytes: &'static [u8]) {
    fonts
        .font_data
        .insert(key.to_owned(), Arc::new(FontData::from_static(bytes)));
}

fn apply_text_styles(ctx: &egui::Context) {
    let title = FontFamily::Name(FAMILY_TITLE.into());
    ctx.all_styles_mut(|style| {
        style
            .text_styles
            .insert(TextStyle::Small, FontId::new(11.0, FontFamily::Proportional));
        style
            .text_styles
            .insert(TextStyle::Body, FontId::new(13.0, FontFamily::Proportional));
        style
            .text_styles
            .insert(TextStyle::Button, FontId::new(13.0, FontFamily::Proportional));
        style
            .text_styles
            .insert(TextStyle::Heading, FontId::new(16.0, title.clone()));
        style
            .text_styles
            .insert(TextStyle::Monospace, FontId::new(13.0, FontFamily::Monospace));
    });
}

/// Title / display [`FontId`] (Geist SemiBold family).
pub fn title(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(FAMILY_TITLE.into()))
}

/// UI / body [`FontId`] (Geist via Proportional).
pub fn ui(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

/// Code buffer [`FontId`] (JetBrains Mono).
pub fn code(size: f32) -> FontId {
    FontId::monospace(size)
}

/// Terminal chrome [`FontId`] (JetBrains Mono named family).
pub fn terminal(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(FAMILY_TERMINAL.into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn geist_and_jetbrains_are_truetype() {
        for bytes in [GEIST_REGULAR, GEIST_SEMIBOLD, JB_REGULAR] {
            let magic = u32::from_be_bytes(bytes[..4].try_into().unwrap());
            assert_eq!(magic, 0x0001_0000);
        }
    }

    #[test]
    fn install_is_idempotent() {
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        install_fonts(&ctx);
        assert!(ctx.data(|d| d.get_temp::<bool>(Id::new(INSTALLED_ID)).unwrap_or(false)));
    }
}
