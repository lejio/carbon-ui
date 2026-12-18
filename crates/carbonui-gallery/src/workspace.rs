//! A small graph workspace built only from CarbonUI chrome plus egui_graph.

use egui::{Layout, RichText};
use egui_graph::edge::Edge;
use egui_graph::node::{Node, NodeId};
use egui_graph::{Graph, View};
use carbonui::{
    crumbs, status, Button, Console, FlowRole, Inspector, ListItem, NodeCard, Property,
    SearchField, Shell, Toggle,
};

use crate::app::GalleryApp;

pub(crate) struct NodeSpec {
    pub id: &'static str,
    pub kind: &'static str,
    pub title: &'static str,
    pub file: &'static str,
    pub badges: &'static [&'static str],
    pub snippet: &'static str,
    pub role: Option<FlowRole>,
    pub tint: bool,
    pub pos: [f32; 2],
}

pub(crate) const NODES: &[NodeSpec] = &[
    NodeSpec {
        id: "about",
        kind: "page",
        title: "about",
        file: "app/(marketing)/about/page.tsx",
        badges: &["route"],
        snippet: "export default function Page",
        role: None,
        tint: false,
        pos: [0.0, 0.0],
    },
    NodeSpec {
        id: "button",
        kind: "component",
        title: "Button",
        file: "components/Button.tsx",
        badges: &["client"],
        snippet: "export function Button",
        role: None,
        tint: true,
        pos: [300.0, 30.0],
    },
    NodeSpec {
        id: "hello",
        kind: "route",
        title: "hello",
        file: "app/api/hello/route.ts",
        badges: &["GET"],
        snippet: "export async function GET",
        role: None,
        tint: false,
        pos: [0.0, 210.0],
    },
    NodeSpec {
        id: "gate",
        kind: "flow",
        title: "if user",
        file: "app/api/hello/route.ts",
        badges: &[],
        snippet: "user != null",
        role: Some(FlowRole::If),
        tint: false,
        pos: [300.0, 230.0],
    },
    NodeSpec {
        id: "reply",
        kind: "flow",
        title: "return json",
        file: "app/api/hello/route.ts",
        badges: &[],
        snippet: "return NextResponse.json",
        role: Some(FlowRole::Return),
        tint: false,
        pos: [560.0, 320.0],
    },
];

const EDGES: &[(&str, &str)] = &[
    ("about", "button"),
    ("about", "hello"),
    ("hello", "gate"),
    ("gate", "reply"),
];

pub(crate) fn fresh_view() -> View {
    let mut view = View {
        scene_rect: egui::Rect::from_min_size(egui::pos2(-220.0, -60.0), egui::vec2(1100.0, 720.0)),
        layout: Default::default(),
    };
    for node in NODES {
        view.layout
            .insert(NodeId::new(node.id), egui::pos2(node.pos[0], node.pos[1]));
    }
    view
}

pub(crate) fn index_of(id: &str) -> usize {
    NODES.iter().position(|node| node.id == id).unwrap_or(0)
}

pub(crate) fn show(app: &mut GalleryApp, ui: &mut egui::Ui) {
    let selected = app.selected;
    let mut next_selected = selected;
    let mut fit = app.fit;
    let mut running = app.running;
    let mut status_text = app.status.clone();
    let mut log = app.log.clone();

    Shell::new("carbonui.workspace").show(ui, |shell| {
        shell.top(|ui| {
            ui.horizontal(|ui| {
                let kind = NODES[index_of(selected)].kind;
                if let Some(index) = crumbs(ui, &["app", kind, selected]) {
                    status_text = format!("Jumped to {}", ["app", kind, selected][index]);
                }
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    if running {
                        if ui.add(Button::danger("Stop")).clicked() {
                            running = false;
                            status_text = "Idle".into();
                            log.push_str("\n$ stopped\n");
                        }
                    } else if ui.add(Button::primary("Run")).clicked() {
                        running = true;
                        status_text = "Dev server running".into();
                        log.push_str("\n$ next dev\nready on http://localhost:3000\n");
                    }
                    if ui.add(Button::secondary("Fit")).clicked() {
                        fit = true;
                    }
                });
            });
            status(ui, &status_text);
        });
        shell.bottom(150.0, |ui| {
            Console::new(&log)
                .id_salt("workspace.log")
                .placeholder("Dev server output will show up here.")
                .show(ui);
        });
        shell.left(230.0, |ui| {
            let width = ui.available_width();
            ui.add(SearchField::new(&mut app.ws_search).width(width));
            ui.add_space(8.0);
            let query = app.ws_search.trim().to_lowercase();
            for (index, node) in NODES.iter().enumerate() {
                let title = app.titles[index].clone();
                let title_l = title.to_lowercase();
                if !query.is_empty()
                    && !title_l.contains(&query)
                    && !node.kind.contains(&query)
                    && !node.id.contains(&query)
                {
                    continue;
                }
                let is_selected = node.id == app.selected;
                if ui
                    .add(
                        ListItem::new(&title)
                            .subtitle(node.kind)
                            .selected(is_selected),
                    )
                    .clicked()
                {
                    app.selected = node.id;
                    next_selected = node.id;
                }
            }
        });
        shell.right(280.0, |ui| {
            let index = index_of(app.selected);
            let eyebrow = NODES[index].kind;
            let subtitle = NODES[index].id;
            let snippet = NODES[index].snippet;
            let title = app.titles[index].clone();
            Inspector::new(&title)
                .eyebrow(eyebrow)
                .subtitle(subtitle)
                .show(ui, |ui| {
                    Property::new("Title").show(ui, |ui| {
                        let width = ui.available_width();
                        ui.add(
                            egui::TextEdit::singleline(&mut app.titles[index]).desired_width(width),
                        );
                    });
                    ui.add_space(6.0);
                    Property::new("File").show(ui, |ui| {
                        let width = ui.available_width();
                        ui.add(
                            egui::TextEdit::singleline(&mut app.paths[index]).desired_width(width),
                        );
                    });
                    ui.add_space(6.0);
                    Property::new("Export").show(ui, |ui| {
                        ui.add(Toggle::new("included", &mut app.exports[index]));
                    });
                    ui.add_space(10.0);
                    let weak = carbonui::Theme::of(ui).text_weak;
                    ui.label(
                        RichText::new(snippet)
                            .monospace()
                            .small()
                            .color(weak),
                    );
                });
        });
        shell.center(|ui| {
            draw_graph(app, ui, fit, &mut next_selected);
        });
    });

    app.selected = next_selected;
    app.running = running;
    app.status = status_text;
    app.log = log;
    app.fit = false;
}

fn draw_graph(app: &mut GalleryApp, ui: &mut egui::Ui, fit: bool, selected: &mut &'static str) {
    for node in NODES {
        app.view
            .layout
            .entry(NodeId::new(node.id))
            .or_insert(egui::pos2(node.pos[0], node.pos[1]));
    }
    let theme = carbonui::Theme::of(ui);
    let accent = theme.accent;
    let titles = app.titles.clone();
    let mut edge_sel = app.edge_sel;
    Graph::new("carbonui.workspace")
        .snap(None)
        .zoom_range(0.2..=2.4)
        .center_view(fit)
        .show(&mut app.view, ui, |ui, show| {
            show.nodes(ui, |nctx, ui| {
                for (index, node) in NODES.iter().enumerate() {
                    let title = &titles[index];
                    let tint = node.tint.then_some(accent);
                    let response = Node::new(node.id)
                        .inputs(1)
                        .outputs(1)
                        .flow(egui::Direction::TopDown)
                        .show(nctx, ui, |node_ctx| {
                            let card = NodeCard::new(node.kind, title)
                                .badges(node.badges)
                                .snippet(node.snippet)
                                .selected(node.id == *selected);
                            let card = if let Some(role) = node.role {
                                card.role(role)
                            } else {
                                card
                            };
                            let card = if let Some(tint) = tint {
                                card.tint(tint)
                            } else {
                                card
                            };
                            let frame = card.frame(&theme);
                            node_ctx.framed_with(frame, |ui, _| {
                                card.show_contents(ui);
                            })
                        });
                    if response.clicked() || response.selection() == Some(true) {
                        *selected = node.id;
                    }
                }
            })
            .edges(ui, |ectx, ui| {
                for (index, (from, to)) in EDGES.iter().enumerate() {
                    Edge::new(
                        (NodeId::new(from), 0),
                        (NodeId::new(to), 0),
                        &mut edge_sel[index],
                    )
                    .show(ectx, ui);
                }
            });
        });
    app.edge_sel = edge_sel;
}
