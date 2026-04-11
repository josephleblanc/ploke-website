## Plan

- Tighten the layout so the graph pane dominates the center and the top row no longer reads as empty.
- Make callers, tests, callees, types, and modules visibly react to the current phase instead of only changing a label.
- Shorten the module path in the callee pane and tie proof text more directly to the selected neighborhood.

## Completed

- Reworked the center pane into a denser neighborhood graph with an explicit claim, legend, and phase-specific detail rows.
- Made the callers and tests side pane phase-aware, with highlighted ingress/proof paths instead of a mostly static checklist.
- Made the callees/types/modules pane use shorter labels and a two-line file reference so it no longer wraps awkwardly.
- Updated the proof pane to name the selected neighborhood and connect it to the eval batch and proof rail.

## Verification

- `cargo fmt --all`
- `cargo check`
- `cargo run -- --prototype hero_graph_neighborhood_v1 snapshot full 140 60`

## Known Issues

- Workspace warnings in other prototypes still exist and were left untouched.
