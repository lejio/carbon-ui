//! Gallery chrome: navigation and page dispatch.

use egui::{Frame, Margin, RichText, ScrollArea};
use carbonui::{ListItem, Theme};

use crate::pages;
use crate::preview::scroll_page;
use crate::workspace::{self, NODES};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Page {
    Overview,
    Buttons,
    Inputs,
    Feedback,
    Structure,
    Nodes,
    Workspace,
}

const NAV: &[(&str, &[(Page, &str)])] = &[
    (
        "General",
        &[
            (Page::Overview, "Overview"),
            (Page::Buttons, "Buttons"),
            (Page::Inputs, "Inputs"),
            (Page::Feedback, "Feedback"),
            (Page::Structure, "Structure"),
        ],
    ),
    (
        "Graph IDE",
        &[(Page::Nodes, "Nodes"), (Page::Workspace, "Workspace")],
    ),
];

pub struct GalleryApp {
    pub(crate) page: Page,
    pub(crate) clicks: u32,
    pub(crate) actions_enabled: bool,
    pub(crate) name: String,
    pub(crate) locked: String,
    pub(crate) search: String,
    pub(crate) agreed: bool,
    pub(crate) shipped: bool,
    pub(crate) fruit: usize,
    pub(crate) volume: f32,
    pub(crate) tab: usize,
    pub(crate) list: usize,
    pub(crate) crumb: String,
    pub(crate) picked_node: usize,
    pub(crate) ws_search: String,
    pub(crate) running: bool,
    pub(crate) status: String,
    pub(crate) log: String,
    pub(crate) fit: bool,
    pub(crate) selected: &'static str,
    pub(crate) titles: Vec<String>,
    pub(crate) paths: Vec<String>,
    pub(crate) exports: Vec<bool>,
    pub(crate) view: egui_graph::View,
    pub(crate) edge_sel: [bool; 4],
}

impl GalleryApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        Theme::docs().install(&cc.egui_ctx);
        Self {
            page: Page::Overview,
            clicks: 0,
            actions_enabled: true,
            name: "about".into(),
            locked: "route-id".into(),
            search: String::new(),
            agreed: true,
            shipped: false,
            fruit: 0,
            volume: 0.35,
            tab: 0,
            list: 0,
            crumb: "about".into(),
            picked_node: 0,
            ws_search: String::new(),
            running: false,
            status: "Idle".into(),
            log: "Dev server output will show up here.\n".into(),
            fit: true,
            selected: NODES[0].id,
            titles: NODES.iter().map(|node| node.title.to_string()).collect(),
            paths: NODES.iter().map(|node| node.file.to_string()).collect(),
            exports: NODES.iter().map(|_| true).collect(),
            view: workspace::fresh_view(),
            edge_sel: [false; 4],
        }
    }

    fn nav(&mut self, ui: &mut egui::Ui) {
        let theme = Theme::of(ui);
        ui.add_space(4.0);
        ui.label(
            RichText::new("CarbonUI")
                .strong()
                .size(18.0)
                .color(theme.text),
        );
        ui.label(
            RichText::new("egui components")
                .small()
                .color(theme.text_weak),
        );
        ui.add_space(14.0);
        for (group, items) in NAV {
            ui.label(RichText::new(*group).small().color(theme.text_weak));
            ui.add_space(4.0);
            for (page, label) in *items {
                if ui
                    .add(ListItem::new(label).selected(self.page == *page))
                    .clicked()
                {
                    self.page = *page;
                }
            }
            ui.add_space(12.0);
        }
    }
}

impl eframe::App for GalleryApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        Theme::docs().install(ui.ctx());
        let theme = Theme::of(ui);
        egui::Panel::left("carbonui.nav")
            .resizable(true)
            .default_size(216.0)
            .size_range(180.0..=280.0)
            .frame(
                Frame::new()
                    .fill(theme.panel)
                    .inner_margin(Margin::symmetric(10, 12)),
            )
            .show_inside(ui, |ui| {
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.nav(ui));
            });

        egui::CentralPanel::default()
            .frame(Frame::new().fill(theme.bg).inner_margin(Margin::same(0)))
            .show_inside(ui, |ui| match self.page {
                Page::Workspace => workspace::show(self, ui),
                page => scroll_page(ui, |ui| match page {
                    Page::Overview => pages::overview(ui),
                    Page::Buttons => pages::buttons(self, ui),
                    Page::Inputs => pages::inputs(self, ui),
                    Page::Feedback => pages::feedback(self, ui),
                    Page::Structure => pages::structure(self, ui),
                    Page::Nodes => pages::nodes(self, ui),
                    Page::Workspace => {}
                }),
            });
    }
}
