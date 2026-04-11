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
ce62463 Add static header font atlas proof
```

Current uncommitted work at handoff:

- `Cargo.toml`
- `index.html`
- `src/main.rs`
- `docs/decisions/open-issues.md`
- `docs/decisions/README.md`
- `agent-runs/handoffs/20260411-inspect-spacing-next.md`

Current browser behavior: multi-surface resize no longer leaves a persistently squished canvas. It
uses a debounce + hide + rebuild workaround. This is acceptable as a temporary unblocker, but it is
now tracked as an open architecture issue in:

```text
docs/decisions/open-issues.md
```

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

## Multi-Surface Resize State

The user observed that resizing the browser in multi-surface mode does not behave like a real terminal
resize. Text appears squeezed/stretched instead of reflowing cleanly.

Important browser target:

```text
http://localhost:8080/?multi_surface=1
```

Relevant current CSS in `index.html`:

```css
#ploke-header canvas,
#ploke-body canvas,
#ploke-footer canvas {
  width: 100%;
  height: 100%;
  display: block;
}
```

Ratzilla/ratatui behavior confirmed from crates.io source:

- `Terminal::draw_web` runs a continuous `requestAnimationFrame` loop.
- `Terminal::draw` calls `autoresize()` before rendering the frame.
- `WebGl2Backend::flush()` calls `check_canvas_resize()`.
- `check_canvas_resize()` compares `canvas.client_width/client_height` with `canvas.width/height`.
- If those differ, it sets the canvas backing size and calls `resize_canvas()`.

Likely ordering problem:

- ratatui computes the frame size before WebGl2Backend's `flush()` checks the canvas size.
- in multi-surface mode, CSS grid/container size changes immediately while each WebGL canvas catches up independently.
- this can show stretched canvas content, and in practice the user says it does not resize correctly.

Attempted fix 1:

- Added a shared `resize_generation` counter in `src/main.rs`.
- Registered a `window.resize` listener.
- On each surface's next frame after resize, called `terminal.backend_mut().flush()` before `terminal.draw(...)`.
- Result: user said it still did not work.

Attempted fix 2:

- Changed the resize-generation path to explicitly query each surface container's `get_bounding_client_rect()`.
- Found the child `<canvas>`, set `canvas.width` / `canvas.height` to the container dimensions, then called
  `WebGl2Backend::resize_canvas()` before `terminal.draw(...)`.
- Result: user said this was a step forward because refresh then showed the resized layout, but resizing itself blacked
  the screen until refresh.

Attempted fix 3:

- After an actual canvas resize, called `terminal.clear()` to force ratatui to redraw the full buffer rather than only a diff.
- Result: user said it still blacked the screen.

Attempted fix 4:

- Reverted direct canvas mutation.
- Kept ratzilla's own `draw_web`/`flush()` resize path.
- Added an early `html.has-multi-surface-pending` class so the multi-surface grid is visible before wasm creates canvases.
- Result: page rendered, but resize still visibly squished the canvases.

Attempted fix 5:

- Rebuilt the three WebGL terminals after resize settles.
- Old render loops stop via a `surface_epoch`.
- Old canvases are hidden with `html.rebuilding-surfaces` during the resize debounce.
- Surface mounts are cleared, then new terminals are created with explicit current container pixel sizes.
- Result: user said this fixed the visible resize issue, but noted the workaround is not ideal.

Follow-up inspector bug:

- The first rebuild implementation registered `body_terminal.on_key_event(...)` every time surfaces were recreated.
- Ratzilla registers document-level keydown listeners and forgets the closure, so each rebuild duplicated key handling.
- Symptom: inspector padding changed by about 6 instead of 1 after several rebuilds.
- Fix: register multi-surface keydown once during startup, outside the terminal rebuild path.
- Regression test added: `multi_surface_restarts_do_not_register_persistent_listeners`.

Current working-tree state:

- `?multi_surface=1` uses the debounce + hide + rebuild workaround.
- This is tracked as an open issue, not a final architecture decision.
- Deeper options remain: one WebGL canvas, DOM/CSS header/footer plus WebGL body, or upstream/fork ratzilla/beamterm resize behavior.

Known cleanup risk:

- The rebuild workaround can leave old RAF and forgotten mouse/wheel closures resident until page unload.
- Old RAF loops stop on epoch mismatch, and old mouse/wheel listeners are attached to removed surface nodes, so duplicate input dispatch should not recur.
- Treat this as lifecycle cleanup debt if multi-surface mode becomes permanent.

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

Passed after the Hack 18 atlas proof and current resize workaround:

```sh
cargo fmt --all
cargo check
cargo check --target wasm32-unknown-unknown
cargo test multi_surface_restarts_do_not_register_persistent_listeners
env -u NO_COLOR trunk build
cargo run -- snapshot surface header 100 6
```

The targeted regression test confirms multi-surface restarts do not register persistent listeners again.

`cargo test` previously had 9 passing tests, including:

```text
site::font_atlas::tests::hack_18_atlas_deserializes_with_runtime_beamterm_data
```

## Immediate Next Step

Return to formatting the top bar/header.

The header/font-atlas direction is visually promising. Multi-surface resize is temporarily unblocked
with a rebuild workaround and documented as an open issue.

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
