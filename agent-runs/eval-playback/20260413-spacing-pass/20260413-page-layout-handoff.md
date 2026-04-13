# Handoff: Page Layout Rhythm vs. Section Content

Date: `2026-04-13`

## Current Objective

Finish the production site page rhythm for every section except `04 / evals`, with emphasis on getting `03 / explanation` and `05 / call to action` into a final, content-led state.

The main lesson from this pass:

- local spacing tweaks inside `03` are not converging cleanly
- the real issue is the page layout model versus content-driven section measurement
- `03 / explanation` should be derived from its content bounds instead of viewport-percentage height heuristics

## Immediate Next Step

Implement content-derived height calculation for `03 / explanation` before doing any more micro-spacing work inside that section.

Recommended order:

1. add a measurement path for `03 / explanation`
2. make `section_height("explanation", ...)` use that measured height instead of the current percentage heuristic
3. make the renderer reuse the same measured values so measurement and rendering do not drift
4. only after that, reassess whether `05 / call to action` still needs shortening or reframing

## Current State

### Overall Page Model

The page is:

- fixed header
- scrollable body document
- fixed footer

The body document is built in [src/site/pages/home.rs](/home/brasides/code/ploke-dev/src/site/pages/home.rs) by stacking section rectangles using `section_layout(...)`, `section_height(...)`, and cumulative offsets.

Current section order:

- `01 / hero`
- `02 / product demo`
- `03 / explanation`
- `04 / evals`
- `05 / call to action`

### Why `03 / explanation` is unstable

`03` currently has three independent layout layers:

1. page-level section height in [src/site/pages/home.rs](/home/brasides/code/ploke-dev/src/site/pages/home.rs)
2. section-level intro/lower-band split in [src/site/components/section.rs](/home/brasides/code/ploke-dev/src/site/components/section.rs)
3. summary-block and graph-frame sizing in [src/site/components/explanation_graph.rs](/home/brasides/code/ploke-dev/src/site/components/explanation_graph.rs)

This means we have been tuning:

- outer section height
- left/right split
- summary spacing

all separately, which is why the layout keeps feeling wrong after each local fix.

### Intended Better Direction for `03`

Do not keep using:

- viewport-percentage heuristics like `base.saturating_sub(base / 10)`

Instead:

- measure the explanation intro height
- measure the claim block height
- measure each summary subsection height
- add explicit between-block gaps
- derive the graph frame height from the summary stack
- set the explanation section height from those measured values

The key design principle:

- the editorial left column should drive the height
- the graph should fit the editorial column
- the page layout should place the resulting measured section rectangle

### `05 / call to action`

Current direction is better than the earlier stacked-menu version, but still not settled.

What currently works:

- the section reads more like a closing panel than a utility menu
- the copy is simpler and less awkward than the earlier “commercial path” phrasing

What is still unresolved:

- whether `05` should be shortened further after `03` is fixed
- whether it should remain a compact closing panel or become even more minimal

Do not finalize `05` before `03` is moved onto content-derived height, because page rhythm may change again.

## Active Files

- [src/site/pages/home.rs](/home/brasides/code/ploke-dev/src/site/pages/home.rs)
- [src/site/components/section.rs](/home/brasides/code/ploke-dev/src/site/components/section.rs)
- [src/site/components/explanation_graph.rs](/home/brasides/code/ploke-dev/src/site/components/explanation_graph.rs)
- [src/site/app.rs](/home/brasides/code/ploke-dev/src/site/app.rs)
- [src/main.rs](/home/brasides/code/ploke-dev/src/main.rs)

## Useful Artifacts

Saved in [agent-runs/eval-playback/20260413-spacing-pass](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260413-spacing-pass):

- [full-page.before.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260413-spacing-pass/full-page.before.140x60.txt)
- [full-page.after.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260413-spacing-pass/full-page.after.140x60.txt)
- [explanation-pane.rebalanced.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260413-spacing-pass/explanation-pane.rebalanced.140x60.txt)
- [explanation-pane.spaced.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260413-spacing-pass/explanation-pane.spaced.140x60.txt)
- [explanation-pane.block-spaced.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260413-spacing-pass/explanation-pane.block-spaced.140x60.txt)
- [cta-pane.reframed.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260413-spacing-pass/cta-pane.reframed.140x60.txt)
- [cta-pane.shorter.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260413-spacing-pass/cta-pane.shorter.140x60.txt)
- [surface-header.fixed.140x8.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260413-spacing-pass/surface-header.fixed.140x8.txt)
- [surface-footer.fixed.140x6.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260413-spacing-pass/surface-footer.fixed.140x6.txt)

## Verification Status

Verified during this pass:

- `cargo check -p ploke-dev`
- multi-surface regression test after scroll:
  `cargo test -p ploke-dev multi_surface_render_survives_scroll_on_small_body_viewport -- --nocapture`
- explanation pane snapshot selected-node test:
  `cargo test -p ploke-dev explanation_pane_snapshot_supports_selected_node_state -- --nocapture`

## Known Warnings / Blockers

- `03 / explanation` still does not feel finalized
- current context is exhausted; restart from page-model reasoning, not from the latest local text-spacing tweak
- current compile warning in [src/site/components/explanation_graph.rs](/home/brasides/code/ploke-dev/src/site/components/explanation_graph.rs):
  unused `artifact` local in `render_explanation_summary(...)`
- pre-existing warning-level dead code / unused metric fields remain in:
  - [src/site/app.rs](/home/brasides/code/ploke-dev/src/site/app.rs)
  - [src/site/pages/home.rs](/home/brasides/code/ploke-dev/src/site/pages/home.rs)
  - [src/site/components/explanation_graph.rs](/home/brasides/code/ploke-dev/src/site/components/explanation_graph.rs)

## Workflow Rules

- Do not keep iterating on `03` by only changing local blank lines or per-block constants.
- Treat `03` as a page-layout measurement problem first.
- Reuse the same measurement values for both section-height calculation and rendering.
- Keep `04 / evals` out of scope unless a shared page-layout change forces an adjustment.
- Re-evaluate `05` only after `03` is content-derived.
