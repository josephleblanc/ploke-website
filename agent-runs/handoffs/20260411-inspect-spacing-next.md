# Handoff: Multi-Surface Terminal Spike Implemented

Date: `2026-04-11`

## Current Objective

Continue the production-site architecture path. The spacing inspector is implemented, and the first multi-surface terminal spike is now in place behind a query flag.

The user wants the site to stay terminal-native, but header/footer/nav text may need a different perceived scale than the main body. We chose the “multiple terminal surfaces” direction:

- header terminal surface
- body terminal surface
- footer terminal surface

This keeps each surface internally uniform while allowing different cell metrics later.

## Git State

Initial commit already exists:

```text
8f6f5d8 Initial Ploke website prototype
```

This handoff was updated immediately before committing the multi-surface spike.

## Runtime State

Default production site remains:

```text
http://localhost:8080/
```

Multi-surface production spike:

```text
http://localhost:8080/?multi_surface=1
```

Prototype index remains explicit:

```text
http://localhost:8080/?index=1
```

Old prototypes remain explicit:

```text
http://localhost:8080/?prototype=page_sections_v1
http://localhost:8080/?prototype=bar_chart_studies_v1
```

## Multi-Surface Implementation

New file:

- `src/site/surface.rs`

Defines:

```rust
pub enum SurfaceId {
    Header,
    Body,
    Footer,
}
```

DOM mounts were added in `index.html`:

- `#ploke-header`
- `#ploke-body`
- `#ploke-footer`

The query flag `?multi_surface=1` adds `body.has-multi-surface`, which switches the page to a three-row CSS grid:

- header: `80px`
- body: `minmax(0, 1fr)`
- footer: `40px`

Current multi-surface mode still uses the same WebGL font atlas for all three surfaces. This proves the architecture split only. It does not yet prove different cell metrics.

## Render Path

`src/site/app.rs` now has:

```rust
pub fn render_surface(&mut self, surface: SurfaceId, frame: &mut Frame, elapsed: Duration)
```

Behavior:

- `SurfaceId::Header` renders header nav only.
- `SurfaceId::Body` renders the home page body and inspector.
- `SurfaceId::Footer` renders footer only.

The existing single-surface `SiteApp::render(...)` remains intact for default runtime and snapshots.

## Multi-Surface Startup

Implemented in `src/main.rs`.

When running in WASM and `?multi_surface=1` is present, startup uses:

- one `Terminal<WebGl2Backend>` for `#ploke-header`
- one `Terminal<WebGl2Backend>` for `#ploke-body`
- one `Terminal<WebGl2Backend>` for `#ploke-footer`

Each terminal owns its own `draw_web` loop. This is acceptable for the spike. If it becomes costly later, consider a custom scheduler, but do not optimize prematurely.

## Input Routing

`src/ui/input.rs` now supports surface-local coordinate modes:

- browser-window pixel mapping for old single-surface mode
- local-cell mapping
- local-pixel mapping for multi-surface browser events

New public methods:

```rust
InputRouter::viewport()
InputRouter::handle_input_in_cells(...)
InputRouter::handle_input_in_pixels(...)
```

The multi-surface WASM path registers mouse and wheel events per DOM surface and maps browser coordinates through each surface element's `get_bounding_client_rect()`.

Important performance note:

- Mouse event conversion avoids cloning the `web_sys::MouseEvent`.
- Keep this path allocation-conscious.

## Inspector State

Spacing inspector behavior remains:

- click inspectable element
- `]` or down arrow: next property
- `[` or up arrow: previous property
- `+`, `=`, right arrow: increase selected property
- `-`, left arrow: decrease selected property
- `r`: reset selected property
- `esc`: close inspector

Inspectable production elements:

- header nav buttons: Product, Demo, Evals, GitHub, License, Contact
- header chrome
- footer chrome

In multi-surface mode, the inspector currently renders in the body surface, not as a cross-surface overlay. That is probably acceptable for now, but may need UX reconsideration.

## Shared Spacing Model

The shared spacing model is still in:

- `src/site/spacing.rs`

Core:

```rust
pub struct Spacing {
    pub margin: Edges,
    pub padding: Edges,
    pub gap: Gap,
    pub size: SizeHints,
}
```

Current exposed fields:

- header nav buttons: `padding_x`, `padding_left`, `padding_right`, `gap_x`
- header chrome: `height`
- footer chrome: `height`

The likely next layout/editor work is still sizing, but the user shifted immediate attention toward text scale and multi-surface terminals.

## Typed Id / Graph Direction

Keep this rule:

- Types constrain valid relationships.
- Relation values live locally in the components that use them.
- Do not add `SITE_EDGES`, `UiEdge`, or a global relationship registry.

Relevant files:

- `src/site/graph.rs`
- `src/site/components/header_nav.rs`

Existing useful local relation:

```rust
Controls<HeaderButtonId, SectionId>
```

Do not recreate a central table of UI edges.

## Snapshot Commands

Current commands:

```sh
cargo run -- snapshot full <width> <height>
cargo run -- snapshot inspect <width> <height> <target> [property-index]
cargo run -- snapshot pane <width> <height> <pane-id>
cargo run -- snapshot surface <header|body|footer> <width> <height>
cargo run -- snapshot anim <width> <height> <pane-id> <ms,ms,ms>
```

Surface snapshot examples:

```sh
cargo run -- snapshot surface header 100 6
cargo run -- snapshot surface body 100 30
cargo run -- snapshot surface footer 100 4
```

These render surface-specific snapshots using the test backend. They do not prove browser canvas sizing, but they do prove the surface render paths.

## Verification Status

Recently passed warning-free:

```sh
cargo fmt --all
cargo check
cargo check --target wasm32-unknown-unknown
cargo test
cargo run -- snapshot surface header 100 6
cargo run -- snapshot surface body 100 30
cargo run -- snapshot surface footer 100 4
```

## Likely Next Step

Validate `http://localhost:8080/?multi_surface=1` in the browser.

Then decide between:

- keep same atlas and first tune header/body/footer surface heights
- generate/import a second `FontAtlasData` with larger cell metrics for the header
- make multi-surface mode the default production runtime after browser validation

The key unknown is the font atlas pipeline. `WebGl2BackendOptions::font_atlas(...)` supports custom atlases, but we still need to locate or build a clean way to generate/import one.

## Future Persistence Direction

The user likes TOML.

Expected eventual model:

```text
Rust defaults
+ committed design/site.toml
+ local dev/browser overrides
= current editable site state
```

Use `OnceLock`/`OnceCell` only for immutable parsed defaults. Live editable values should remain normal mutable state owned by `SiteApp` or its components.

Do not auto-edit Rust source from the inspector. Start with serializable design state and later promote stable values into Rust constants if useful.

## Workflow Rules

- Use `apply_patch` for manual edits.
- Use shell snapshots to verify visual behavior.
- When reviewing UI snapshots, capture output with `tee` into a relevant run/review directory and cite the saved file path.
- Keep the production path focused; do not restart broad hero prototype generation.
- The user is sensitive to overbuilt/global abstractions. Keep abstractions local, type-safe, and useful.
- Avoid central giant `match` routing tables when a component-local implementation is clearer.
- Use borrowed/static labels and stack values where possible.
- Avoid per-event heap allocation in shared input/render infrastructure unless there is a clear reason.
