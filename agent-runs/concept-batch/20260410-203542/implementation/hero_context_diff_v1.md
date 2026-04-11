# hero_context_diff_v1

## Progress

- Created `src/ui/prototypes/hero_context_diff_v1.rs`.
- Kept the layout self-contained with header, comparison strip, generic-context pane, Ploke-context pane, proof strip, and footer.
- Used `data/evals/derived/hero.json` for the proof metrics and selected-instance list.

## Verification

- `cargo fmt --all` passed.
- `cargo check` passed for the current registered workspace.
- Note: this prototype file is not yet registered in `src/ui/prototypes/mod.rs`, so the workspace check did not compile it directly.

## Final

- Changed file: `src/ui/prototypes/hero_context_diff_v1.rs`
- Prototype struct: `HeroContextDiffV1`
- Pane ids: `header`, `compare`, `generic`, `ploke`, `proof`, `footer`
- Status file: `agent-runs/concept-batch/20260410-203542/implementation/hero_context_diff_v1.md`
