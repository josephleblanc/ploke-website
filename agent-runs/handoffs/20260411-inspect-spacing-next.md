# Handoff: Top Bar Formatting And Content Next

Date: `2026-04-11`

## Current Objective

Continue the production-site architecture path for the Ploke website.

The project has moved away from broad throwaway hero prototypes for now. The current production path is:

- one terminal-native website
- optional multi-surface browser mode for independent header/body/footer terminal canvases
- spacing inspector retained for tuning
- static font atlas proof completed for header text scale

The next pass should focus on formatting the top bar/header, then filling out actual page content.

## Git State

Committed history includes:

```text
8f6f5d8 Initial Ploke website prototype
1314ac9 Add multi-surface terminal site spike
fc2ad44 Document static atlas sizing path
```

Current uncommitted work at handoff:

- `assets/font-atlases/hack-18.atlas`
- `assets/font-atlases/README.md`
- `src/site/font_atlas.rs`
- `src/site/mod.rs`
- `src/main.rs`

This work should probably be committed next if the user wants a checkpoint.

## Runtime URLs

Default production site:

```text
http://localhost:8080/
```

Multi-surface production site with the larger Hack 18 header atlas:

```text
http://localhost:8080/?multi_surface=1
```

Multi-surface plus backend performance marks:

```text
http://localhost:8080/?multi_surface=1&perf=1
```

Prototype index:

```text
http://localhost:8080/?index=1
```

Old prototypes remain explicit:

```text
http://localhost:8080/?prototype=page_sections_v1
http://localhost:8080/?prototype=bar_chart_studies_v1
```

## User Visual Feedback

The user viewed the Hack 18 header atlas in multi-surface mode and said:

```text
It's funny, the difference is subtle but at the same time profound.
```

Interpretation: the multi-surface/font-atlas direction is worth keeping. The visual change is not loud, but it gives the header a separate typographic role while staying inside the terminal model.

## Multi-Surface State

`?multi_surface=1` creates three independent WebGL terminal surfaces:

- `#ploke-header`
- `#ploke-body`
- `#ploke-footer`

Implementation files:

- `index.html`
- `src/main.rs`
- `src/site/surface.rs`
- `src/site/app.rs`

`src/site/surface.rs` defines:

```rust
pub enum SurfaceId {
    Header,
    Body,
    Footer,
}
```

`src/site/app.rs` exposes:

```rust
pub fn render_surface(&mut self, surface: SurfaceId, frame: &mut Frame, elapsed: Duration)
```

Current behavior:

- `SurfaceId::Header` renders header nav only.
- `SurfaceId::Body` renders page body and inspector.
- `SurfaceId::Footer` renders footer only.

Default `/` still uses the original single-surface render path.

## Static Atlas State

Stay on crates.io:

```toml
ratzilla = "0.3.0"
```

Do not switch to `web-projects/ratzilla` unless the user explicitly chooses unreleased/local API. The local checkout exposes newer dynamic atlas APIs, but crates.io `ratzilla 0.3.0` does not.

`ratzilla 0.3.0` depends on:

```text
beamterm-renderer = 0.10.0
beamterm-data = 0.10.0
```

The compatible static atlas format uses header/version bytes:

```text
ba b1 f0 a7 03
```

Generated asset:

```text
assets/font-atlases/hack-18.atlas
```

Metadata from generation:

```text
Font family: Hack
Font size: 18.270
Texture size: 13x672x163
Cell size: 13x21
Total glyph count: 4636
```

The default embedded atlas metadata for comparison was:

```text
font_name=Hack
font_size=14.94
cell_size=(11, 18)
texture_dimensions=(11, 576, 163)
glyphs=4636
```

Loader:

- `src/site/font_atlas.rs`

It includes:

```rust
pub fn hack_18() -> ratzilla::backend::webgl2::FontAtlasData
```

and a test confirming it deserializes with the runtime `beamterm-data 0.10.0`.

The header surface in multi-surface mode is currently the only place using `hack_18`.

## Atlas Generation Notes

The matching generator was sourced from:

```text
https://github.com/junkdog/beamterm.git
tag: beamterm-v0.10.0
```

Temporary checkout used during the run:

```text
/tmp/beamterm-v0.10.0
```

Hack TTFs are in:

```text
web-projects/Hack/build/ttf/Hack-Regular.ttf
web-projects/Hack/build/ttf/Hack-Bold.ttf
web-projects/Hack/build/ttf/Hack-Italic.ttf
web-projects/Hack/build/ttf/Hack-BoldItalic.ttf
```

The v0.10 generator only sees system fonts via fontconfig. A temporary fontconfig file pointed it at the local Hack directory:

```text
/tmp/ploke-hack-fonts.conf
```

Content:

```xml
<?xml version="1.0"?>
<!DOCTYPE fontconfig SYSTEM "fonts.dtd">
<fontconfig>
  <dir>/home/brasides/code/ploke-dev/web-projects/Hack/build/ttf</dir>
</fontconfig>
```

Generation command is documented in:

```text
assets/font-atlases/README.md
```

Important caveat:

- `Noto Color Emoji` was not available in the current environment.
- The proof atlas used `--emoji-font Hack`.
- Revisit emoji/Nerd Font support later only if the visual language needs those glyphs.

## Performance Flag

`src/main.rs` now supports:

```text
?perf=1
```

When present in WASM browser mode, `webgl_options` enables:

```rust
WebGl2BackendOptions::measure_performance(true)
```

Use browser Performance API to inspect backend marks/measures. Expected names include:

- `sync-terminal-buffer`
- `webgl-render`

Possible console helper:

```js
const avg = (name) => {
  const xs = performance.getEntriesByName(name).slice(-300);
  return xs.reduce((s, e) => s + e.duration, 0) / Math.max(xs.length, 1);
};
avg("webgl-render");
avg("sync-terminal-buffer");
```

## Inspector State

Spacing inspector behavior:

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

In multi-surface mode the inspector renders in the body surface. This is acceptable for now.

## Spacing Model

Shared spacing model:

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

The next header formatting pass should probably use this inspector/spacing system rather than hardcoding every nudge.

## Typed Id / Graph Direction

Keep this rule:

- Types constrain valid relationships.
- Relation values live locally in the components that use them.
- Do not add `SITE_EDGES`, `UiEdge`, or a global relationship registry.

Relevant files:

- `src/site/graph.rs`
- `src/site/components/header_nav.rs`

Existing local relation:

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

Important limitation:

- Shell snapshots use the test backend, so they do not show WebGL atlas/font-size differences.
- Use the browser for visual checks of font atlas changes.

## Verification Status

Passed after the Hack 18 atlas proof:

```sh
cargo fmt --all
cargo check
cargo check --target wasm32-unknown-unknown
cargo test
cargo run -- snapshot surface header 100 6
```

`cargo test` currently has 9 passing tests, including:

```text
site::font_atlas::tests::hack_18_atlas_deserializes_with_runtime_beamterm_data
```

## Immediate Next Step

Format the top bar/header.

Recommended first pass:

1. Use `http://localhost:8080/?multi_surface=1` as the primary visual target.
2. Tune header height, nav button spacing, and left/right alignment.
3. Decide whether the top bar should include a product mark such as `PLOKE` separate from nav items.
4. Keep it restrained: avoid flashing, random ASCII art, fake dashboard language, or busy status noise.
5. Use the spacing inspector where possible, then move stable values into defaults.

After the top bar feels right, start replacing placeholder page-section content with real copy:

- hero landing
- product demo
- explanation
- evals/proof
- call to action
- more info/contact/license

## Workflow Rules

- Use `apply_patch` for manual edits.
- Use shell snapshots to verify structural layout.
- Use browser checks for WebGL atlas and multi-surface visual differences.
- When reviewing UI snapshots, capture output with `tee` into a relevant run/review directory and cite the saved file path.
- Keep the production path focused; do not restart broad hero prototype generation unless the user asks.
- Avoid overbuilt/global abstractions.
- Keep abstractions local, type-safe, and useful.
- Use borrowed/static labels and stack values where possible.
- Avoid per-event heap allocation in shared input/render infrastructure unless there is a clear reason.
