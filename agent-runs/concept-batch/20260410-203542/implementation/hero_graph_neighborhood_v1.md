# hero_graph_neighborhood_v1

Progress:

- Implemented `HeroGraphNeighborhoodV1` in `src/ui/prototypes/hero_graph_neighborhood_v1.rs`.
- Pane ids: `header`, `callers`, `focus`, `callees`, `proof`, `footer`.
- Layout centers one function and keeps callers, callees, tests, types, modules readable around it.

Final:

- `cargo fmt --all` passed.
- `cargo check` passed for the current workspace.
- The prototype is not registered in `src/ui/prototypes/mod.rs` yet, by instruction.
