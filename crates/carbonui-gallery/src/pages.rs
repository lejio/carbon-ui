//! Catalog pages for the general widgets and node chrome.

use egui::{Frame, Margin, RichText};
use carbonui::{
    crumbs, Badge, Button, Callout, Card, Checkbox, EmptyState, Field, FlowRole, IconButton, Kbd,
    ListItem, NodeCard, Port, Progress, Property, SearchField, Section, Select, Spinner, Tabs,
    Theme, Toggle, Tone,
};

use crate::app::GalleryApp;
use crate::preview::{page_header, specimen};

pub(crate) fn overview(ui: &mut egui::Ui) {
    let theme = Theme::of(ui);
    page_header(
        ui,
        "CarbonUI",
        "egui widgets for a graph IDE, and the ordinary controls those screens are built from.",
    );
    ui.label("Install a theme once. After that, widgets are normal egui widgets.");
    ui.add_space(8.0);
    ui.label(
        RichText::new(
            "Theme::graphite().install(&ctx); // Carbonide dark\nTheme::docs().install(&ctx);     // light catalog\nui.add(Button::primary(\"Run\"));",
        )
        .monospace()
        .size(13.0)
        .color(theme.text),
    );
    ui.add_space(8.0);
    ui.label(RichText::new(
        "B/W neutrals only for primary/secondary — no purple or teal brand accent. Semantic red/amber/green for status. The library depends only on egui.",
    ).color(theme.text_weak));
    ui.add_space(18.0);

    specimen(ui, "Docs", "Light catalog theme (Theme::docs).", |ui| {
        token_swatches(ui, Theme::docs());
    });
    specimen(
        ui,
        "Graphite",
        "Dark Carbonide theme (Theme::graphite). Drawn on a graphite panel so labels stay readable.",
        |ui| {
            let graphite = Theme::graphite();
            Frame::new()
                .fill(graphite.bg)
                .stroke(egui::Stroke::new(1.0_f32, graphite.stroke))
                .corner_radius(graphite.radius)
                .inner_margin(Margin::same(12))
                .show(ui, |ui| {
                    token_swatches(ui, graphite);
                });
        },
    );
    specimen(
        ui,
        "Type",
        "Package B — title Geist SemiBold · UI Geist · terminal/code JetBrains Mono (11 / 13 / 16).",
        |ui| {
            let theme = Theme::of(ui);
            ui.label(
                RichText::new("Display / title")
                    .font(carbonui::title(16.0))
                    .color(theme.text),
            );
            ui.label(
                RichText::new("UI body — buttons, labels, inspector")
                    .font(carbonui::font_ui(13.0))
                    .color(theme.text),
            );
            ui.label(
                RichText::new("Small UI — 11pt chrome")
                    .font(carbonui::font_ui(11.0))
                    .color(theme.text_weak),
            );
            ui.label(
                RichText::new("fn main() { /* code */ }")
                    .font(carbonui::code(13.0))
                    .color(theme.text),
            );
            ui.label(
                RichText::new("$ cargo run -p carbonui-gallery")
                    .font(carbonui::terminal(13.0))
                    .color(theme.text_weak),
            );
        },
    );
}

fn token_swatches(ui: &mut egui::Ui, theme: Theme) {
    let swatches = [
        ("bg", theme.bg),
        ("panel", theme.panel),
        ("raised", theme.raised),
        ("sunken", theme.sunken),
        ("stroke", theme.stroke),
        ("text", theme.text),
        ("text_weak", theme.text_weak),
        ("accent", theme.accent),
        ("on_accent", theme.on_accent),
        ("secondary", theme.secondary),
        ("on_secondary", theme.on_secondary),
        ("danger", theme.danger),
        ("on_danger", theme.on_danger),
        ("warning", theme.warning),
        ("success", theme.success),
    ];
    ui.horizontal_wrapped(|ui| {
        for (name, color) in swatches {
            ui.vertical(|ui| {
                let (rect, _) =
                    ui.allocate_exact_size(egui::vec2(72.0, 36.0), egui::Sense::hover());
                ui.painter().rect(
                    rect,
                    4.0,
                    color,
                    egui::Stroke::new(1.0_f32, theme.stroke),
                    egui::StrokeKind::Inside,
                );
                ui.label(RichText::new(name).small().color(theme.text_weak));
            });
        }
    });
}

pub(crate) fn buttons(app: &mut GalleryApp, ui: &mut egui::Ui) {
    page_header(
        ui,
        "Buttons",
        "Primary, secondary, ghost, and danger. Disable them with ui.add_enabled.",
    );
    specimen(ui, "Kinds", "", |ui| {
        ui.horizontal_wrapped(|ui| {
            if ui.add(Button::primary("Run")).clicked() {
                app.clicks += 1;
            }
            let _ = ui.add(Button::secondary("Fit"));
            let _ = ui.add(Button::ghost("Collapse"));
            let _ = ui.add(Button::danger("Stop"));
        });
        ui.add_space(8.0);
        let weak = Theme::of(ui).text_weak;
        ui.label(
            RichText::new(format!("Run clicked {} times", app.clicks))
                .small()
                .color(weak),
        );
    });
    specimen(ui, "Small and disabled", "", |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.add(Button::ghost("app").small());
            ui.add(Button::ghost("pages").small());
            ui.label(RichText::new("about").strong());
            ui.add(Button::primary("Ship").small());
        });
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.add(Toggle::new("Actions enabled", &mut app.actions_enabled));
            ui.add_enabled(app.actions_enabled, Button::primary("Ship"));
            ui.add_enabled(app.actions_enabled, Button::secondary("Preview"));
        });
    });
    specimen(
        ui,
        "Icon buttons",
        "Short glyphs. CarbonUI does not ship an icon font.",
        |ui| {
            ui.horizontal(|ui| {
                let _ = ui.add(IconButton::new("+"));
                let _ = ui.add(IconButton::new("x"));
                let _ = ui.add(IconButton::new("i").filled());
                let _ = ui.add(IconButton::new("*").selected(true));
            });
        },
    );
}

pub(crate) fn inputs(app: &mut GalleryApp, ui: &mut egui::Ui) {
    page_header(
        ui,
        "Inputs",
        "Fields, search, toggles, checkboxes, and selects. Stock egui sliders pick up the theme.",
    );
    specimen(ui, "Text", "", |ui| {
        ui.horizontal(|ui| {
            ui.add(Field::new("Name", &mut app.name).hint("page name"));
            ui.add(SearchField::new(&mut app.search).width(180.0));
        });
        ui.add_space(8.0);
        ui.add_enabled(false, Field::new("Id", &mut app.locked).hint("read only"));
    });
    specimen(ui, "Choices", "", |ui| {
        ui.add(Toggle::new("Shipped", &mut app.shipped));
        ui.add(Checkbox::new("Include in the route graph", &mut app.agreed));
        ui.add_space(8.0);
        ui.add(Select::new(
            "fruit",
            "Runtime",
            &mut app.fruit,
            &["Node", "Edge", "Browser", "Native"],
        ));
    });
    specimen(
        ui,
        "Slider",
        "egui::Slider, themed, mirrored by Progress on Feedback.",
        |ui| {
            ui.add(egui::Slider::new(&mut app.volume, 0.0..=1.0).text("volume"));
        },
    );
}

pub(crate) fn feedback(app: &mut GalleryApp, ui: &mut egui::Ui) {
    page_header(
        ui,
        "Feedback",
        "Status that is not a button: badges, banners, progress, and empty states.",
    );
    specimen(ui, "Badges", "", |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.add(Badge::neutral("route"));
            ui.add(Badge::accent("page"));
            ui.add(Badge::new("ok", Tone::Success));
            ui.add(Badge::new("draft", Tone::Warning));
            ui.add(Badge::new("error", Tone::Danger));
        });
    });
    specimen(ui, "Callouts", "", |ui| {
        ui.add(Callout::info("Presence is following one file."));
        ui.add_space(6.0);
        ui.add(Callout::success("Layout saved."));
        ui.add_space(6.0);
        ui.add(Callout::warning("This folder has no next dependency."));
        ui.add_space(6.0);
        ui.add(Callout::danger("The dev server exited."));
    });
    specimen(ui, "Progress and spinner", "", |ui| {
        ui.horizontal(|ui| {
            ui.add(Progress::new(app.volume).width(220.0));
            ui.add(Spinner::new());
        });
    });
    specimen(ui, "Keyboard", "", |ui| {
        ui.horizontal(|ui| {
            ui.label("Open");
            ui.add(Kbd::new("Ctrl"));
            ui.add(Kbd::new("O"));
        });
    });
    specimen(ui, "Empty", "", |ui| {
        EmptyState::new(
            "No project open",
            "Import a Next.js project to see its routes, components, and functions.",
        )
        .show(ui, |ui| {
            let _ = ui.add(Button::primary("Open project"));
        });
    });
}

pub(crate) fn structure(app: &mut GalleryApp, ui: &mut egui::Ui) {
    page_header(
        ui,
        "Structure",
        "Tabs, lists, cards, sections, and property rows.",
    );
    specimen(ui, "Tabs", "", |ui| {
        ui.add(Tabs::new(&["Props", "Layout", "Source"], &mut app.tab));
        ui.add_space(8.0);
        ui.label(match app.tab {
            0 => "Properties for the selected node.",
            1 => "Saved positions for this canvas.",
            _ => "The file this node was read from.",
        });
    });
    specimen(ui, "List", "", |ui| {
        let rows = [
            ("about/page.tsx", "page", "tsx"),
            ("Button.tsx", "component", "tsx"),
            ("route.ts", "handler", "ts"),
        ];
        for (index, (title, subtitle, meta)) in rows.iter().enumerate() {
            if ui
                .add(
                    ListItem::new(title)
                        .subtitle(subtitle)
                        .meta(meta)
                        .selected(app.list == index),
                )
                .clicked()
            {
                app.list = index;
            }
        }
    });
    specimen(ui, "Card and properties", "", |ui| {
        Card::new().title("Route").show(ui, |ui| {
            Property::new("Path").show(ui, |ui| {
                ui.label("/about");
            });
            ui.add_space(4.0);
            Property::new("Runtime").show(ui, |ui| {
                ui.add(
                    Select::new(
                        "card-runtime",
                        "",
                        &mut app.fruit,
                        &["Node", "Edge", "Browser"],
                    )
                    .width(160.0),
                );
            });
        });
    });
    specimen(ui, "Section", "Open state is remembered by egui.", |ui| {
        Section::new("Exports").show(ui, |ui| {
            ui.label("default function Page");
        });
        Section::new("Notes").default_open(false).show(ui, |ui| {
            ui.label("Collapsed until you open it.");
        });
    });
    specimen(
        ui,
        "Breadcrumbs",
        "The last crumb is the current location.",
        |ui| {
            if let Some(index) = crumbs(ui, &["app", "pages", "about"]) {
                app.crumb = ["app", "pages", "about"][index].to_string();
            }
            ui.add_space(6.0);
            let weak = Theme::of(ui).text_weak;
            ui.label(
                RichText::new(format!("Last jump: {}", app.crumb))
                    .small()
                    .color(weak),
            );
        },
    );
}

pub(crate) fn nodes(app: &mut GalleryApp, ui: &mut egui::Ui) {
    page_header(
        ui,
        "Nodes",
        "Node cards are the chrome inside a graph node. Flow roles reuse Carbonide's block colors.",
    );
    specimen(ui, "Files", "Click a card to select it.", |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(12.0, 12.0);
            let accent = Theme::of(ui).accent;
            let cards: [(&str, &str, &[&str], &str, Option<egui::Color32>); 3] = [
                ("page", "about", &["route"], "app/about/page.tsx", None),
                (
                    "component",
                    "Button",
                    &["client"],
                    "components/Button.tsx",
                    Some(accent),
                ),
                ("route", "hello", &["GET"], "app/api/hello/route.ts", None),
            ];
            for (index, (kind, title, badges, snippet, tint)) in cards.into_iter().enumerate() {
                let mut card = NodeCard::new(kind, title)
                    .badges(badges)
                    .snippet(snippet)
                    .selected(app.picked_node == index);
                if let Some(tint) = tint {
                    card = card.tint(tint);
                }
                if ui.add(card).clicked() {
                    app.picked_node = index;
                }
            }
        });
    });
    specimen(ui, "Flow roles", "", |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(12.0, 12.0);
            for role in [
                FlowRole::If,
                FlowRole::Loop,
                FlowRole::Try,
                FlowRole::Return,
                FlowRole::Merge,
                FlowRole::Statement,
            ] {
                ui.add(
                    NodeCard::new("flow", role.label())
                        .role(role)
                        .snippet(match role {
                            FlowRole::If => "user != null",
                            FlowRole::Loop => "for (const item of items)",
                            FlowRole::Try => "await fetch(url)",
                            FlowRole::Return => "return NextResponse.json",
                            FlowRole::Merge => "join",
                            _ => "const value = input",
                        }),
                );
            }
        });
    });
    specimen(
        ui,
        "Ports",
        "Drawn on their own when you are not inside a graph widget.",
        |ui| {
            ui.horizontal(|ui| {
                let warning = Theme::of(ui).warning;
                ui.add(Port::new());
                ui.add(Port::new().connected(true));
                ui.add(Port::new().connected(true).color(warning));
            });
        },
    );
}
