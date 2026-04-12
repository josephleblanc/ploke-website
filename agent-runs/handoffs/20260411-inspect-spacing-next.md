# Handoff: Header Inspector Accepted, Content Next

Date: `2026-04-12`

## Current Objective

Move from header/inspector setup into real production-site content.

The project has moved away from broad throwaway hero prototypes for now. The current production path is:

- one terminal-native website
- optional multi-surface browser mode for independent header/body/footer terminal canvases
- spacing inspector retained for tuning
- static font atlas proof completed for header text scale

The top bar/header and inspector loop are accepted as good enough for now. The next pass should be
content-focused and can be very different from the header work.

## Git State

Committed history includes:

```text
8f6f5d8 Initial Ploke website prototype
1314ac9 Add multi-surface terminal site spike
fc2ad44 Document static atlas sizing path
ce62463 Add static header font atlas proof
547db65 Ignore local Codex state
69ece1a Track multi-surface resize workaround
d8e209f Refine production header nav inspector
262b72d Tighten header inspector controls
fa451b6 Center header nav row by default
```

Current uncommitted work at handoff:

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

## Header Nav Accepted State

The user wanted to explore a Rust/type-state flavored design that borrows from web design concepts
without recreating CSS. The chosen experiment is "Option 11": a phantom-typed style scope.

Current user verdict:

- The two-row header can stay for now.
- The inspector pattern is good.
- The old enclosing shell title should stay removed.
- `dev build` should stay removed.
- `site::shell::header::nav` should default to `align_y 1`.
- Color swapping/options will matter later, but it is not the current focus.

Current production header nav shape:

```rust
pub type SiteHeaderNav = HeaderNav<PlokeHeaderNavScope>;
```

Main implementation file:

```text
src/site/components/header_nav.rs
```

Core pieces now present:

- `HeaderNav<S: HeaderNavScope>`
- `HeaderButton<S: HeaderNavScope>`
- `PlokeHeaderNavScope`
- `HeaderNavScope`
- `HeaderButtonVisuals`
- `HeaderButtonState`
- `AlignX`
- `AlignY`

The scope defines compile-time defaults:

```rust
trait HeaderNavScope {
    const ALIGN_X: AlignX;
    const ALIGN_Y: AlignY;
    const OFFSET_Y: u16;
    const ROW_HEIGHT: u16;
    const BUTTON_PADDING_X: u16;
    const BUTTON_PADDING_Y: u16;
    const GAP_X: u16;

    type ButtonVisuals: HeaderButtonVisuals;
}
```

Runtime inspector tuning is stored locally in `HeaderNav` as a `Spacing` value initialized from the
scope defaults. This is intentionally not a global style registry or selector engine.

Important tradeoff:

- Shared button visual/layout style now belongs to the typed nav scope and nav-level inspector
  fields.
- Individual header buttons are currently mostly identity/control nodes.
- Per-button spacing overrides are deliberately not implemented in this pass.
- `HeaderButton<S>` implements `InspectSpacing` with no fields, so selecting a button still shows
  its identity/control relation, but shared padding/gap tuning should happen by selecting the nav
  row.

Why this tradeoff was intentional:

- It keeps the Option 11 experiment focused on parent scope defaults plus narrow local runtime
  overrides.
- It answers the user's immediate need: change all nav buttons together and align the logical row.
- It avoids inventing a general cascade before seeing whether typed scopes are ergonomic.

Migration path if this feels too restrictive:

- Add `HeaderButtonOverrides` for narrow per-button override fields.
- Keep resolution order simple:

```text
HeaderNavScope defaults
-> HeaderNav inspector overrides
-> HeaderButton override fields
-> HeaderButtonState visual style
```

Do not jump directly to a global CSS-like style registry unless repeated components prove the need.

Header rendering also changed:

- The old `HeaderNav::spans` / `HeaderButton::span` path was removed.
- Production header nav no longer builds padded label strings with `format!` and `" ".repeat(...)`.
- Render computes explicit button rects and renders labels into those rects.
- Render and hit-testing share the same row layout calculation.

New typed graph/id additions:

- `HeaderNavId`
- `graph::HEADER_NAV`
- `ElementId::HEADER_NAV`
- `CanContain<HeaderNavId> for HeaderId`
- `CanContain<HeaderButtonId> for HeaderNavId`
- local `Contains<HeaderNavId, HeaderButtonId>` values inside `HeaderNav`

Nav inspector target:

```sh
cargo run -- snapshot inspect 100 24 nav
```

Inspectable nav fields:

- `align_x` (`0` left, `1` center, `2` right)
- `align_y` (`0` top, `1` middle, `2` bottom)
- `offset_y`
- `row_height`
- `button_padding_x`
- `button_padding_y`
- `gap_x`

Current limitation:

- Enum fields are represented as numeric spacing fields because the inspector currently only
  understands `u16` spacing-like fields.
- A later inspector pass could add typed enum fields, but do not block content work on that.

Current browser behavior:

- Clicking a nav button shows that button's id and `controls` relation.
- The editable fields are still the shared nav-row fields, not per-button fields.
- Clicking blank header/nav space selects the nav scope.
- `PageUp` / `PageDown` move the inspector panel vertically while it is open.
- `esc` closes the inspector.

Current header details:

- `src/ui/chrome.rs` no longer renders the outer shell title.
- `HeaderNav` renders the product rail: `PLOKE  code graph context / terminal-native`.
- The `dev build` status label was removed.
- `PlokeHeaderNavScope` defaults:
  - `ALIGN_X = AlignX::Right`
  - `ALIGN_Y = AlignY::Middle`
  - `OFFSET_Y = 0`
  - `ROW_HEIGHT = 1`
  - `BUTTON_PADDING_X = 1`
  - `BUTTON_PADDING_Y = 0`
  - `GAP_X = 1`
- Middle y alignment intentionally biases downward for even-height header areas so `align_y 1`
  keeps the nav row below the product rail.

Regression test added:

```text
site::components::header_nav::tests::header_nav_row_alignment_drives_button_regions
```

It verifies that row alignment affects both the nav row region and child button regions.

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
- `PageUp` / `PageDown`: move inspector panel vertically
- `esc`: close inspector

Inspectable production elements:

- header nav scope: blank header/nav space or `snapshot inspect ... nav`
- header nav buttons: Product, Demo, Evals, GitHub, License, Contact; shows button identity but edits shared nav fields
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

- header nav row: `align_x`, `align_y`, `offset_y`, `row_height`, `button_padding_x`,
  `button_padding_y`, `gap_x`
- header nav buttons: no spacing fields for now; see Option 11 tradeoff above
- header chrome: `height`
- footer chrome: `height`

The header inspector is accepted for now. Do not spend the next pass expanding it unless content work
reveals a concrete need.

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

New local relation in `HeaderNav`:

```rust
Contains<HeaderNavId, HeaderButtonId>
```

Do not recreate a central table of UI edges.

## Zero-Copy Review

The user explicitly asked for a read-only sub-agent to analyze the multi-surface version for
zero-copy/allocation issues while the Option 11 implementation continued.

Report file:

```text
agent-runs/reviews/20260411-multi-surface-zero-copy.md
```

Important caveat:

- The report was written while the Option 11 refactor was in progress.
- Its old finding about `HeaderNav::spans`, `HeaderButton::span`, `format!`, and `" ".repeat(...)`
  in production header rendering has now been mostly addressed by the Option 11 implementation.
- The report's resize/lifecycle concerns still apply.

Still relevant high-impact findings:

- `register_surface_rebuild_on_resize` / `start_multi_surface_terminals` recreate the full
  multi-surface stack after resize settles.
- Old RAF and forgotten DOM listener closures may remain resident until page unload.
- `set_document_class` still rebuilds class strings during resize.

Lower-priority remaining allocation findings:

- `render_footer`
- `render_section`
- `render_spacing_inspector`

Do not treat the report as a mandate to optimize everything immediately. It is a reference for the
next cleanup pass after the header direction is evaluated.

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
cargo test
cargo test multi_surface_restarts_do_not_register_persistent_listeners
cargo test header_nav_row_alignment_drives_button_regions
env -u NO_COLOR trunk build
cargo run -- snapshot inspect 100 24 nav
cargo run -- snapshot inspect 140 40 nav
cargo run -- snapshot inspect 140 40 product
cargo run -- snapshot full 140 60
cargo run -- snapshot surface header 100 6
```

Latest full `cargo test` passed with 11 tests, including:

```text
site::components::header_nav::tests::header_nav_row_alignment_drives_button_regions
tests::multi_surface_restarts_do_not_register_persistent_listeners
site::font_atlas::tests::hack_18_atlas_deserializes_with_runtime_beamterm_data
```

## Immediate Next Step

Start real content work.

The user explicitly said the next move should be "something very different with content." Do not
continue polishing the header unless content work exposes a concrete blocker.

Recommended next pass:

1. Read the current page placeholders in `src/site/components/section.rs` and
   `src/site/pages/home.rs`.
2. Pick one production content slice to make real first, preferably the hero landing or product demo.
3. Keep the header/inspector available for layout tuning, but avoid turning this into another
   inspector infrastructure pass.
4. Preserve the structure-first production path:
   - one terminal-native page
   - readable copy
   - proof and product claims grounded in Ploke's actual role
   - no broad hero-prototype batch unless the user asks

Likely first content targets:

- hero landing: explain what Ploke is and why graph context matters
- product demo: show a readable terminal-native collaboration loop
- evals/proof: replace placeholder language with compact evidence structure
- call to action: route to GitHub, blog, license/contact without sounding like a placeholder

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
