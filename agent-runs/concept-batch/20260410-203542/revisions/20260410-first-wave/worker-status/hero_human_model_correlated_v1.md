Plan:
- Rework the human pane into a tighter tree with no wrapped prose on leaf rows.
- Rebuild the model pane as a graph-centered view that highlights the same active symbol as the human pane.
- Integrate proof into the comparison so the score, batch, and routing stay readable from the first frame.
- Run `cargo fmt` and a targeted `cargo check` after the edit, then capture any useful snapshot results.

Done:
- Tightened the human tree copy so the active rows stay on one line at 140x60.
- Reworked the model pane into connector-based node rows instead of a plain list.
- Split proof into clearer batch, score, and correlation columns with shorter labels.
- Added a shared focus cycle so the same symbol is highlighted in both panes and referenced in the proof strip.

Verification:
- `cargo fmt --all`
- `cargo check` attempted, but the workspace is currently blocked by an unrelated compile error in `src/ui/prototypes/hero_graph_neighborhood_v1.rs`.
- `cargo run -- --prototype hero_human_model_correlated_v1 snapshot full 140 60` succeeded before the later graph tightening; that snapshot is stale relative to the final source in this pass.

Known issues:
- The current workspace build failure is outside this file.
- A fresh snapshot could not be captured after the last graph compacting change because the workspace no longer compiles cleanly.
