# Handoff: Explanation Graph Next

Date: `2026-04-13`

## Current Objective

Continue the production-site `03 / explanation` section from the new interactive explanation pass, not from the older static-render or pre-inspector state.

The explanation graph is now:

- artifact-driven
- fixed-capacity / no-heap in the runtime layout path
- parameterized by `compression`, `width_fill`, and `height_fill`
- wired for dynamic graph-node click targets under the stable explanation section
- inspectable in the dev/site inspector
- snapshot-capable in selected-node states for both pane and full-page inspector views

## Immediate Next Step

Debug the live browser click path for explanation nodes, then fix overlapping selected-edge paint so selected paths read continuously without changing the silhouette.

Recommended order:

1. debug why explanation-node clicks appear broken in the live multi-surface/browser build even though the app-side click path now passes a direct test
2. fix selected-edge overlap/paint priority so highlighted ancestry stays continuous through shared segments
3. retune `width_fill` / `height_fill` once live clicking works again
4. only after that, decide whether to soften selection color further or add richer node metadata

## Active Files

- [src/site/components/explanation_graph.rs](/home/brasides/code/ploke-dev/src/site/components/explanation_graph.rs)
- [src/site/components/section.rs](/home/brasides/code/ploke-dev/src/site/components/section.rs)
- [src/site/pages/home.rs](/home/brasides/code/ploke-dev/src/site/pages/home.rs)
- [src/site/app.rs](/home/brasides/code/ploke-dev/src/site/app.rs)
- [src/site/graph.rs](/home/brasides/code/ploke-dev/src/site/graph.rs)
- [src/main.rs](/home/brasides/code/ploke-dev/src/main.rs)
- [src/ui/input.rs](/home/brasides/code/ploke-dev/src/ui/input.rs)
- [docs/site/explanation/next-steps.md](/home/brasides/code/ploke-dev/docs/site/explanation/next-steps.md)
- [docs/site/explanation/deferred-concepts.md](/home/brasides/code/ploke-dev/docs/site/explanation/deferred-concepts.md)

## Current State

Last committed checkpoints before this uncommitted pass:

- `343e718` `Add first explanation graph renderer`
- `852fecc` `Refine explanation graph layout`
- `8e313e1` `Update explanation graph handoff`

Current uncommitted work on top of `8e313e1`:

- explanation graph now has explicit state:
  - `selected_node`
  - `compression`
  - `width_fill`
  - `height_fill`
- runtime child ids for explanation graph nodes now use a compact dynamic prototype-node path instead of the rejected hardcoded `0..31` match
- explanation node hit regions are emitted from the current layout
- `HomePage` stores explanation graph state and consumes node-click targets
- explanation section now has a minimal inspector surface for:
  - `compression`
  - `width_fill`
  - `height_fill`
  - selected node cycling/reset
- snapshot CLI now supports explanation selected-node state:
  - `cargo run --bin ploke-dev -- snapshot pane 140 60 explanation 4`
  - `cargo run --bin ploke-dev -- snapshot inspect 140 60 section.explanation 0 4`
- explanation inspector snapshots now auto-scroll the page to the explanation section
- site input handling was loosened so non-inspector clicks can flow through to page logic instead of always being consumed by inspector clearing
- router hit-testing now prefers the smallest containing region, so node hitboxes can win over the larger section/body regions
- direct test coverage now exists for:
  - region specificity in `src/ui/input.rs`
  - explanation pane selected-node snapshot state in `src/main.rs`
  - app-side explanation-node click selection in `src/site/app.rs`
- selection routing no longer changes edge geometry; selection is now color-only emphasis on top of stable routing
- remaining visual bug: selected paths can still look broken through shared segments because later edge paints overwrite highlighted cells

## Verification Status

Passing:

- `cargo check`
- `cargo test`
- `cargo run --bin ploke-dev -- snapshot pane 140 60 explanation`
- `cargo run --bin ploke-dev -- snapshot pane 140 60 explanation 4`
- `cargo run --bin ploke-dev -- snapshot inspect 140 60 section.explanation 0 4`

Latest saved snapshots:

- [explanation-pane.interaction-inspector.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/explanation-pane.interaction-inspector.140x60.txt)
- [explanation-pane.selected-node-4.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/explanation-pane.selected-node-4.140x60.txt)
- [explanation-pane.selected-node-4.color-only.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/explanation-pane.selected-node-4.color-only.140x60.txt)
- [explanation-inspector.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/explanation-inspector.140x60.txt)
- [explanation-inspector.selected-node-4.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/explanation-inspector.selected-node-4.140x60.txt)

Older useful snapshots:

- [cathedral-pane.reference.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/cathedral-pane.reference.140x60.txt)
- [explanation-pane.context-tuned-a.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/explanation-pane.context-tuned-a.140x60.txt)

## Known Warnings / Blockers

- live browser/multi-surface explanation-node clicking appears broken again even though the direct app-side click test now passes
- selected paths can still look disconnected near shared branch segments because edge paint order lets non-selected edges overwrite highlighted cells
- the occupancy refactor regressed the measured footprint relative to the earlier tuned pass
  - earlier tuned snapshot: `used 49x21`
  - current selected/interactor snapshots still show `used 43x15`
- current runtime layout capacity is still `32` nodes
- current artifact input is still only `GenericStruct`

## Workflow Rules

- Keep the stable section id / runtime child id split. Do not go back to hardcoded static per-node enum arms.
- Keep artifact loading simple; performance discipline belongs in the runtime layout/render path.
- Preserve the cathedral visual reference: spine, diagonals, grouped side branches, low internal label noise.
- Save review snapshots with `tee` into the run directory before drawing UI conclusions.
