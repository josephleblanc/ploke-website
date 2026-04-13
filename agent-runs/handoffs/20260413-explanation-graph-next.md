# Handoff: Explanation Graph Next

Date: `2026-04-13`

## Current Objective

Continue the production-site `03 / explanation` graph visualizer pass.

The active goal is to keep the section artifact-driven while refining the renderer:

- fixed-frame in, measured-footprint out
- cathedral-style silhouette, not debug diagram
- fixed-capacity / no-heap runtime layout path
- compression as an explicit visual control

## Immediate Next Step

Open the explanation section in the multi-panel page and tune the renderer in context.

Start with:

1. adjust `EXPLANATION_GRAPH_COMPRESSION` in
   [src/site/components/explanation_graph.rs](/home/brasides/code/ploke-dev/src/site/components/explanation_graph.rs)
2. compare the explanation section against the saved cathedral reference snapshot
3. decide whether a second control is needed after compression
   - likely `symmetry` or `branch spread`
4. try at least one more artifact input after `GenericStruct`

## Active Files

- [src/site/components/explanation_graph.rs](/home/brasides/code/ploke-dev/src/site/components/explanation_graph.rs)
- [src/site/components/section.rs](/home/brasides/code/ploke-dev/src/site/components/section.rs)
- [data/graphs/artifacts/fixture_nodes_canonical-candidate-genericstruct.json](/home/brasides/code/ploke-dev/data/graphs/artifacts/fixture_nodes_canonical-candidate-genericstruct.json)
- [agent-runs/eval-playback/20260411-demo-section/20260412-graph-db-access-handoff.md](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/20260412-graph-db-access-handoff.md)

## Current State

Latest commits on this thread:

- `343e718` `Add first explanation graph renderer`
- `852fecc` `Refine explanation graph layout`

The first implementation pass produced a real artifact-backed explanation section.
The second pass moved the runtime layout path to fixed-capacity buffers with `arrayvec`
and added explicit compression.

## Verification Status

Passing:

- `cargo check`
- `cargo run --bin ploke-dev -- snapshot pane 140 60 explanation`

Saved snapshots:

- [cathedral-pane.reference.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/cathedral-pane.reference.140x60.txt)
- [explanation-pane.cathedral-pass.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/explanation-pane.cathedral-pass.140x60.txt)
- [explanation-pane.fixed-buffer-compression.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/explanation-pane.fixed-buffer-compression.140x60.txt)

## Known Warnings / Blockers

- current runtime layout capacity is `32` nodes
- current tuning is based on `GenericStruct`; more artifacts still need to be exercised
- the explanation graph looks materially better than the first debug-style pass, but final occupancy
  and proportional tuning should be judged in the full multi-panel page, not from pane snapshots alone

## Workflow Rules

- Keep artifact loading simple; runtime layout is where performance discipline matters.
- Preserve the cathedral visual reference: spine, diagonals, grouped side branches, low internal label noise.
- Save review snapshots with `tee` into the run directory before drawing UI conclusions.
