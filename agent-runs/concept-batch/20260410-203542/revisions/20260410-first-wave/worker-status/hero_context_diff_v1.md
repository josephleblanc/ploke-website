# `hero_context_diff_v1`

Plan:
- Tighten the comparison panes so they read as a concrete before/after story instead of two sparse text blocks.
- Rework the proof strip to fit the provider/model label, show failures explicitly, and use the space for compact evidence rather than empty padding.
- Add a small contextual visual cue for token/budget differences so the dead vertical space supports the explanation.

Completed:
- Updated `src/ui/prototypes/hero_context_diff_v1.rs` to make the generic/ploke comparison panes denser, add budget bars, and add explicit lookup-loop/result rows.
- Simplified the proof summary so provider and model are split into separate lines, shortened the model label, and surfaced failed instances in the selected-instance list.
- Expanded the proof strip layout so the summary, bars, and selected-instance columns stay readable at 140x60.

Verification:
- `cargo fmt --all`
- `cargo check`
- `cargo run -- --prototype hero_context_diff_v1 snapshot full 140 60`
- `cargo run -- --prototype hero_context_diff_v1 snapshot pane 140 60 compare`
- `cargo run -- --prototype hero_context_diff_v1 snapshot pane 140 60 proof`
- `cargo run -- --prototype hero_context_diff_v1 snapshot pane 140 60 generic`
- `cargo run -- --prototype hero_context_diff_v1 snapshot pane 140 60 ploke`

Known issues:
- A later `cargo check` and `cargo run -- --prototype hero_context_diff_v1 snapshot full 140 60` were blocked by unrelated compile errors in `src/ui/prototypes/hero_static_analysis_dashboard_v1.rs` (`tree_plain`, `tree_highlight`, and `graph_highlight` missing). The changes in this file already compiled before that unrelated break surfaced.
