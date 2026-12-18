//! Shared CarbonUI typefaces (Foundation Package B).
//!
//! - **Title / display:** Geist SemiBold (+ Bold fallback)
//! - **UI / body:** Geist Regular (+ Medium fallback)
//! - **Terminal / code:** JetBrains Mono
//!
//! Font files and OFL notices live under `crates/carbonui/fonts/`.
//!
//! # Lifecycle
//!
//! [`install_fonts`] (also called from [`crate::Theme::install`]) is safe every
//! frame. Font definitions are queued with egui and become active on the next
//! pass. Named title Heading styles stay on Proportional until those fonts are
//! live; [`crate::Theme::of`] then runs [`settle_named_styles`] so a single
//! startup `Theme::install` still ends on Geist SemiBold once widgets paint.
//!
//! This installer starts from [`FontDefinitions::default`] and **prepends**
//! Package B faces so egui emoji / symbol fallbacks remain. Hosts that already
//! replaced the registry should merge their custom faces into a complete
//! [`FontDefinitions`] themselves; repeating `install_fonts` after a full
//! host replace will not restore Package B definitions (the install marker
//! stays set).

use std::sync::Arc;

use egui::{FontData, FontDefinitions, FontFamily, FontId, Id, TextStyle};

/// Display / title family (`FontFamily::Name`).
pub const FAMILY_TITLE: &str = "carbonui_title";
/// Terminal chrome family (`FontFamily::Name`). Same faces as code for now.
pub const FAMILY_TERMINAL: &str = "carbonui_terminal";

const INSTALLED_ID: &str = "carbonui.fonts";
/// Set after definitions are queued; cleared once settlement finishes (ok or give-up).
const NAMED_STYLES_PENDING_ID: &str = "carbonui.fonts.named_pending";
/// True only after settlement confirmed `carbonui_title` in the live atlas.
const NAMED_STYLES_ACTIVE_ID: &str = "carbonui.fonts.named_active";
/// Settle probes while pending (bounded so a host replace cannot loop forever).
const SETTLE_ATTEMPTS_ID: &str = "carbonui.fonts.settle_attempts";
/// Last `cumulative_pass_nr` that consumed a settle attempt.
const SETTLE_PASS_ID: &str = "carbonui.fonts.settle_pass";
const MAX_SETTLE_ATTEMPTS: u8 = 3;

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
///
/// Named title Heading styles activate once fonts are live and
/// [`settle_named_styles`] runs (from [`crate::Theme::of`] during paint).
pub fn install_fonts(ctx: &egui::Context) {
    let id = Id::new(INSTALLED_ID);
    let already = ctx.data(|data| data.get_temp::<bool>(id).unwrap_or(false));
    if already {
        // Do not probe `Context::fonts` here — that panics before the first
        // `run` (and aborts on wasm). Named Heading is applied only after a
        // successful settle (`named_styles_active`); failed settle must not
        // look like success via `!pending`.
        apply_text_styles(ctx, named_styles_active(ctx));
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

    // Prepend Package B faces; keep egui emoji / symbol fallbacks.
    prepend(
        &mut fonts,
        FontFamily::Proportional,
        &[
            "GeistRegular",
            "GeistMedium",
            "GeistSemiBold",
            "GeistBold",
        ],
    );
    prepend(
        &mut fonts,
        FontFamily::Monospace,
        &[
            "JetBrainsMonoRegular",
            "JetBrainsMonoMedium",
            "JetBrainsMonoBold",
        ],
    );

    let prop_tail = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let mono_tail = fonts
        .families
        .get(&FontFamily::Monospace)
        .cloned()
        .unwrap_or_default();

    fonts.families.insert(
        FontFamily::Name(FAMILY_TITLE.into()),
        with_fallbacks(
            &["GeistSemiBold", "GeistBold", "GeistRegular"],
            &prop_tail,
        ),
    );
    fonts.families.insert(
        FontFamily::Name(FAMILY_TERMINAL.into()),
        with_fallbacks(
            &[
                "JetBrainsMonoRegular",
                "JetBrainsMonoMedium",
                "JetBrainsMonoBold",
            ],
            &mono_tail,
        ),
    );

    ctx.set_fonts(fonts);
    ctx.data_mut(|data| {
        data.insert_temp(id, true);
        data.insert_temp(Id::new(NAMED_STYLES_PENDING_ID), true);
        data.insert_temp(Id::new(NAMED_STYLES_ACTIVE_ID), false);
        data.insert_temp(Id::new(SETTLE_ATTEMPTS_ID), 0_u8);
    });
    // Named families are not active until the next pass — keep Heading on Proportional for now.
    apply_text_styles(ctx, false);
    // Ensure a follow-up pass so [`settle_named_styles`] can upgrade Heading.
    ctx.request_repaint();
}

fn named_styles_pending(ctx: &egui::Context) -> bool {
    ctx.data(|data| {
        data.get_temp::<bool>(Id::new(NAMED_STYLES_PENDING_ID))
            .unwrap_or(false)
    })
}

fn named_styles_active(ctx: &egui::Context) -> bool {
    ctx.data(|data| {
        data.get_temp::<bool>(Id::new(NAMED_STYLES_ACTIVE_ID))
            .unwrap_or(false)
    })
}

fn title_family_registered(ctx: &egui::Context) -> bool {
    let title = FontFamily::Name(FAMILY_TITLE.into());
    ctx.fonts(|f| f.definitions().families.contains_key(&title))
}

/// If Package B fonts are live and named Heading is still pending, activate it.
///
/// Call only from a UI pass where egui fonts are initialized (e.g.
/// [`crate::Theme::of`]) — never from [`install_fonts`] / [`crate::Theme::from_ctx`],
/// which may run before the first `Context::run` (panics / aborts on wasm).
///
/// Retries a few **passes** while `set_fonts` catches up (not per widget call).
/// If the atlas still lacks `carbonui_title` (host replaced the queue), pending
/// clears and Heading stays on Proportional — no infinite `request_repaint` loop.
/// Also demotes Heading if a later host replace drops the title family after
/// a successful activation, and syncs the **current** [`egui::Ui`] style (egui
/// keeps a copy-on-write `Arc<Style>` per Ui).
pub fn settle_named_styles(ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    if settle_named_styles_on_ctx(&ctx) {
        // `all_styles_mut` does not rewrite Uis that already hold a Style Arc.
        let text_styles = ctx.global_style().text_styles.clone();
        ui.style_mut().text_styles = text_styles;
    }
}

/// Returns `true` when context text styles changed and open Uis must sync.
fn settle_named_styles_on_ctx(ctx: &egui::Context) -> bool {
    let has_title = title_family_registered(ctx);

    if !named_styles_pending(ctx) {
        // Host may replace fonts after a successful settle — never leave Heading
        // pointing at an unbound Name family.
        if named_styles_active(ctx) && !has_title {
            apply_text_styles(ctx, false);
            ctx.data_mut(|data| data.insert_temp(Id::new(NAMED_STYLES_ACTIVE_ID), false));
            return true;
        }
        return false;
    }

    if has_title {
        apply_text_styles(ctx, true);
        finish_settle(ctx, true);
        return true;
    }

    let attempts_id = Id::new(SETTLE_ATTEMPTS_ID);
    let pass_id = Id::new(SETTLE_PASS_ID);
    let pass = ctx.cumulative_pass_nr();
    let last_pass = ctx.data(|data| data.get_temp::<u64>(pass_id));
    if last_pass == Some(pass) {
        // Already counted this pass; other Theme::of calls must not burn retries.
        ctx.request_repaint();
        return false;
    }

    let attempts = ctx
        .data(|data| data.get_temp::<u8>(attempts_id).unwrap_or(0))
        .saturating_add(1);
    if attempts >= MAX_SETTLE_ATTEMPTS {
        // Host replaced the queued registry before activation.
        apply_text_styles(ctx, false);
        finish_settle(ctx, false);
        return true;
    }
    ctx.data_mut(|data| {
        data.insert_temp(attempts_id, attempts);
        data.insert_temp(pass_id, pass);
    });
    ctx.request_repaint();
    false
}

fn finish_settle(ctx: &egui::Context, activated: bool) {
    ctx.data_mut(|data| {
        data.insert_temp(Id::new(NAMED_STYLES_PENDING_ID), false);
        data.insert_temp(Id::new(NAMED_STYLES_ACTIVE_ID), activated);
        data.insert_temp(Id::new(SETTLE_ATTEMPTS_ID), 0_u8);
    });
}

fn insert(fonts: &mut FontDefinitions, key: &str, bytes: &'static [u8]) {
    fonts
        .font_data
        .insert(key.to_owned(), Arc::new(FontData::from_static(bytes)));
}

fn prepend(fonts: &mut FontDefinitions, family: FontFamily, keys: &[&str]) {
    let list = fonts.families.entry(family).or_default();
    for key in keys.iter().rev() {
        list.retain(|k| k != key);
        list.insert(0, (*key).to_owned());
    }
}

fn with_fallbacks(primary: &[&str], tail: &[String]) -> Vec<String> {
    let mut out: Vec<String> = primary.iter().map(|s| (*s).to_owned()).collect();
    for name in tail {
        if !out.iter().any(|k| k == name) {
            out.push(name.clone());
        }
    }
    out
}

fn apply_text_styles(ctx: &egui::Context, named_roles: bool) {
    let heading_family = if named_roles {
        FontFamily::Name(FAMILY_TITLE.into())
    } else {
        FontFamily::Proportional
    };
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
            .insert(TextStyle::Heading, FontId::new(16.0, heading_family.clone()));
        style
            .text_styles
            .insert(TextStyle::Monospace, FontId::new(13.0, FontFamily::Monospace));
    });
}

/// Title / display [`FontId`] (Geist SemiBold family).
///
/// Requires [`install_fonts`] to have run on a prior pass (or every frame) so
/// the named family is registered and active.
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
        // Named Heading stays pending until a real UI pass loads fonts.
        assert!(named_styles_pending(&ctx));
    }

    #[test]
    fn proportional_keeps_emoji_fallback() {
        let mut fonts = FontDefinitions::default();
        let before = fonts
            .families
            .get(&FontFamily::Proportional)
            .cloned()
            .unwrap_or_default();
        assert!(
            before.iter().any(|n| n.to_ascii_lowercase().contains("emoji")),
            "egui default proportional should include an emoji face"
        );
        insert(&mut fonts, "GeistRegular", GEIST_REGULAR);
        prepend(&mut fonts, FontFamily::Proportional, &["GeistRegular"]);
        let after = fonts.families.get(&FontFamily::Proportional).unwrap();
        assert_eq!(after.first().map(String::as_str), Some("GeistRegular"));
        assert!(after.iter().any(|n| n.to_ascii_lowercase().contains("emoji")));
    }
}
