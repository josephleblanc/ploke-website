# Handoff: Page Sections Inspector First Pass

Date: `2026-04-11`

## Current Objective

Continue work on `page_sections_v1`, the structure-first one-page Ploke website prototype:

```text
http://localhost:8080/?prototype=page_sections_v1
```

The user wants a Bevy/egui-style debug inspector for tuning terminal UI elements directly in the browser: click an element, show a fixed inspector panel, then adjust properties live.

## What Was Added

Implemented the smallest useful inspector loop on one element:

- Inspectable element: `nav.product`
- Click target: the `Product` chip in the header
- Inspector panel: fixed upper-right panel
- Editable property: `padding_x`
- Controls:
  - click `Product`: select `nav.product`
  - `+`, `=`, or right arrow: increase `padding_x`
  - `-` or left arrow: decrease `padding_x`
  - `r`: reset `padding_x`
  - `esc`: close inspector
  - click elsewhere: close inspector

This validates the click -> select -> inspect -> edit loop without committing to a broad shared inspector framework yet.

## Active Files

Changed:

- `src/ui/prototypes/page_sections_v1.rs`
- `src/ui/input.rs`

Important previous handoff:

- `agent-runs/handoffs/20260411-structure-reset.md`

## Implementation Notes

`page_sections_v1.rs` now has prototype-local inspector state:

- `InspectorState`
- `InspectableElement`
- `NavProductInspectable`
- `INSPECT_NAV_PRODUCT`
- local `nav_chip` / `inspectable_nav_chip`
- `render_inspector_panel`

The inspector is intentionally local for now. If this feels useful after testing, the next step is to promote a small shared inspector module, probably something like:

- `src/ui/inspector.rs`
- `InspectableElement`
- `InspectorState`
- `InspectorProperty`
- `InspectorValue`
- registration helpers for render-time rects

Do not overbuild that yet. First verify the interaction feels useful in the browser.

## Mouse Coordinate Fix

`src/ui/input.rs` was updated because ratzilla mouse events arrive as browser pixel coordinates, while our `InteractiveRegion` rects are terminal cell coordinates.

Added normalization:

- native/snapshot path keeps raw coordinates as cell coordinates
- wasm path converts browser pixels to terminal cells using `window.inner_width()` / `window.inner_height()` and current viewport cell dimensions

This is approximate but enough for the current full-window WebGL terminal. If clicks feel offset in the browser, investigate canvas bounds instead of window bounds.

Likely better future fix:

- derive coordinates from the canvas bounding rect rather than full window dimensions
- or use beamterm/ratzilla cell-coordinate mouse support if exposed by the backend

## Verification Status

Passed:

```sh
cargo fmt --all
cargo check
cargo check --target wasm32-unknown-unknown
cargo run -- --prototype page_sections_v1 snapshot full 140 60
```

Known warnings remain from older prototypes and were not introduced by this change:

- unused `instances_total` in `hero_human_model_correlated_v1.rs`
- unused `instances_total` in `hero_human_model_v1.rs`
- unused constants/fields/methods in `hero_llm_session_playback_v1.rs`

## Git/Repo State

The repo still appears to have no commits; `git status --short` showed all files untracked.

Do not assume `git restore` can recover previous prototype states. Before larger experiments, make a checkpoint commit or archive copy if the user agrees.

## Recommended Next Step

After compaction:

1. Ask the user to try the browser interaction at:

```text
http://localhost:8080/?prototype=page_sections_v1
```

2. Confirm whether clicking `Product` opens the inspector and whether `+` / `-` changes the chip size.

3. If the click target is offset, fix the wasm coordinate conversion to use the actual canvas bounding rect.

4. If the interaction works, add one more inspectable structural element, preferably `section.hero`, with one useful layout property such as content vertical offset or content x margin.

Keep this incremental. The user wants a tuning tool, but the process recently failed from broad overbuilding and visual drift.

## Workflow Rules To Preserve

- Continue from `page_sections_v1`.
- Keep this structure-first for now; do not redesign content yet.
- Avoid broad sub-agent visual batches.
- Use small changes, browser checks, and terminal snapshots.
- Use `apply_patch` for manual edits.
- Keep shared infra performance-aware: borrowed/static ids and no unnecessary heap churn in hot input paths.
