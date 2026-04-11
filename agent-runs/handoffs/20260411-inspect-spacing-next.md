# Handoff: Static Atlas Sizing Next

Date: `2026-04-11`

## Current Objective

Continue the production-site architecture path. The spacing inspector is implemented, and the first multi-surface terminal spike is now in place behind a query flag.

The user wants the site to stay terminal-native, but header/footer/nav text may need a different perceived scale than the main body. We chose the “multiple terminal surfaces” direction:

- header terminal surface
- body terminal surface
- footer terminal surface

This keeps each surface internally uniform while allowing different cell metrics later.

The immediate next topic is static font atlas generation for different text scales while staying on the stable crates.io `ratzilla = "0.3.0"` dependency.

## Git State

Initial commit already exists:

```text
8f6f5d8 Initial Ploke website prototype
```

Current committed history includes:

```text
1314ac9 Add multi-surface terminal site spike
```

This handoff is being updated before committing the static-atlas investigation notes.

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

Browser validation result from user:

- `/?multi_surface=1` looks basically the same as `/`.
- The main visual difference is the removed enclosing outer box around header/body/footer.
- User likes the no-outer-box layout.
- Inspector appears in the top-right of the center/body surface, which is acceptable.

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

The missing enclosing page-wide border in multi-surface mode is expected because there is no longer one terminal buffer spanning header/body/footer.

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

The user wants performance metrics for multiple draw surfaces before committing fully to this direction. `ratzilla 0.3.0` has `WebGl2BackendOptions::measure_performance(true)`, which records browser Performance API measures for backend phases such as:

- `sync-terminal-buffer`
- `webgl-render`

A reasonable next implementation is a query flag such as `?perf=1` that enables `measure_performance(true)` for the default and multi-surface paths without changing normal behavior.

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

## Font Atlas Findings

Stay on crates.io `ratzilla = "0.3.0"` for now. The user is wary of unreleased/local dependency behavior, and that is the correct near-term production posture.

Confirmed with `cargo search` on `2026-04-11`:

```text
ratzilla = "0.3.0"
```

`ratzilla 0.3.0` depends on:

```text
beamterm-renderer = "0.10.0"
beamterm-data = "0.10.0"
```

The crates.io `ratzilla 0.3.0` WebGL backend exposes only:

```rust
WebGl2BackendOptions::font_atlas(FontAtlasData)
```

It does not expose dynamic font atlas support.

The local `web-projects/ratzilla` checkout has newer/unreleased API despite also declaring `version = "0.3.0"`:

```rust
FontAtlasConfig::Dynamic(Vec<String>, f32)
WebGl2BackendOptions::font_atlas_config(...)
```

Do not switch to that local ratzilla unless the user explicitly decides to depend on unreleased/forked behavior.

Adding `beamterm-renderer` directly as a dependency does not configure ratzilla's internal backend. `WebGl2Backend` owns a private Beamterm terminal internally, so a newer direct `beamterm-renderer` dependency would only add a second renderer version unless we bypass or patch ratzilla.

The stable near-term path is static atlas files:

1. Generate `.atlas` files compatible with `beamterm-data 0.10.0`.
2. Commit selected generated files under something like `assets/font-atlases/`.
3. Load them with `FontAtlasData::from_binary(include_bytes!(...))`.
4. Pass them into `WebGl2BackendOptions::font_atlas(...)` per surface.

Current embedded default atlas metadata was checked with a temporary offline helper:

```text
font_name=Hack
font_size=14.94
cell_size=(11, 18)
texture_dimensions=(11, 576, 163)
glyphs=4636
```

So the current font is `Hack`. The user has downloaded/cloned the Hack font repo into `web-projects`.

The user is interested in generating several one-off static atlas binaries for size exploration, then keeping only the ones that survive design selection. Likely first candidates:

```text
assets/font-atlases/hack-14.atlas
assets/font-atlases/hack-16.atlas
assets/font-atlases/hack-18.atlas
assets/font-atlases/hack-22.atlas
```

Possibly later:

```text
assets/font-atlases/hack-nerd-16.atlas
assets/font-atlases/hack-nerd-20.atlas
```

Nerd Fonts are viable conceptually and could give richer terminal-native glyph options, but atlas size will grow with glyph coverage and number of sizes. Do not generate a full matrix before proving one custom atlas loads in crates.io ratzilla.

Generator tooling should be treated as dev/build tooling, not runtime site code. The final production WASM only needs the committed `.atlas` assets. Avoid `build.rs` for now; atlas generation is asset production and should not run on every build.

If adding generator tooling, document that it is temporary/prototyping-only and can be removed after final atlas binaries are committed.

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

Find a compatible static atlas generation workflow for `beamterm-data 0.10.0`:

1. Locate the Hack `.ttf` files in `web-projects`.
2. Determine whether `beamterm-atlas` is published/installable at a version compatible with `beamterm-data 0.10.0`.
3. If available, generate one test atlas first, probably Hack at `18px`.
4. Add an `assets/font-atlases/` directory.
5. Wire the test atlas only to `SurfaceId::Header` in `?multi_surface=1`.
6. Run `cargo check`, `cargo check --target wasm32-unknown-unknown`, and a browser visual check.
7. Only then generate multiple sizes.

Do not use arbitrary latest `beamterm-atlas` unless it is confirmed compatible with the atlas version expected by `beamterm-data 0.10.0`; the deserializer checks atlas version and will reject incompatible binaries.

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
