# CarbonUI

CarbonUI is an egui component library and a sister project to [Carbonide](https://github.com/lejio/carbonide). It is a standalone crate: Carbonide is not a dependency. The first widgets are the ones a graph IDE needs (node cards, breadcrumbs, an inspector, a console, a shell). The rest are ordinary controls those screens are made of.

The gallery is an eframe app. The same binary runs natively and in the browser.

## Run it on localhost

From this directory, with [Trunk](https://trunkrs.dev/) installed:

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk
cd crates/carbonui-gallery
trunk serve
```

Trunk serves the gallery at <http://127.0.0.1:8734>.

The native window is:

```bash
cargo run -p carbonui-gallery
```

## Use a widget

```rust
carbonui::Theme::docs().install(&ctx);

if ui.add(carbonui::Button::primary("Run")).clicked() {
    // ...
}
```

`Theme::docs` is the light catalog theme. `Theme::graphite` is the dark theme aimed at Carbonide. Both use **black / white / graphite neutrals only** — no purple or teal brand accent. Primary actions are high-contrast neutrals (off-white on dark, near-black on light). Secondary buttons use quieter mid neutrals. Red / amber / green are status-only.

`Theme::install` also loads **Package B** fonts: Geist (title/UI) and JetBrains Mono (terminal/code). Sisters can call `carbonui::install_fonts` alone if they manage theme separately.

Graph cards do not include a camera or edge router. Put `NodeCard` inside whatever node widget you already use. With `egui_graph`, pass `card.frame()` to `framed_with` and draw `card.show_contents(ui)` inside it so sockets land on the border. `FlowRole::from_name` maps the role strings Carbonide already stores (`"if"`, `"loop"`, `"return"`, …).

## Layout

- `crates/carbonui` — the library. Depends only on egui.
- `crates/carbonui-gallery` — the catalog, native and wasm.
# carbonui
