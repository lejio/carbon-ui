//! CarbonUI is a component library on top of [egui](https://github.com/emilk/egui).
//!
//! Widgets are ordinary egui widgets that share one [`Theme`]. Graph-IDE pieces
//! (node cards, breadcrumbs, an inspector, a console, an application shell) sit
//! next to general controls (buttons, fields, tabs, lists).
//!
//! Call [`Theme::install`] once when the app starts. Widgets read that theme
//! back from egui memory.
//!
//! ```
//! # fn demo(ui: &mut carbonui::egui::Ui) {
//! ui.add(carbonui::Button::primary("Run"));
//! # }
//! ```

mod button;
mod chrome;
mod feedback;
mod graph;
mod input;
mod layout;
mod paint;
mod theme;

pub use button::{Button, ButtonKind, IconButton};
pub use chrome::{status, Console, Inspector, Shell, ShellUi, Toolbar};
pub use feedback::{Badge, Callout, EmptyState, Kbd, Progress, Spinner};
pub use graph::{crumbs, node_frame, FlowRole, NodeCard, Port};
pub use input::{Checkbox, Field, SearchField, Select, Toggle};
pub use layout::{Card, ListItem, Property, Section, Tabs};
pub use theme::{Theme, Tone};

pub use egui;
