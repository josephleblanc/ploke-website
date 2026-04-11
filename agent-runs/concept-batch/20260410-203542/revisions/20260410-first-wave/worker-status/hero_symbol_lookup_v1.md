# `hero_symbol_lookup_v1` Revision Status

Plan:

1. Rework the query/lookup/graph/proof timing so the panes advance in order instead of showing the answer too early.
2. Add a clearer top-level claim and compact the model label so it stays readable at `140x60`.
3. Verify the prototype with formatting/checks and record any remaining caveats.

Done:

- Reworked the query pane with a stronger top-level claim and shorter route copy.
- Slowed and reordered lookup/graph reveals so the semantic progression is query -> lookup -> graph -> proof.
- Kept proof labels readable from frame zero, compacted the model label, and added a selected-instance line to use the lower proof space.

Verification:

- `cargo fmt --all`
- `cargo check`
- `cargo run -- --prototype hero_symbol_lookup_v1 snapshot full 140 60`
- `cargo run -- --prototype hero_symbol_lookup_v1 snapshot pane 140 60 proof`
- `cargo run -- --prototype hero_symbol_lookup_v1 snapshot anim 140 60 query 0,800,1600,2400,3200,4200`
- `cargo run -- --prototype hero_symbol_lookup_v1 snapshot anim 140 60 proof 0,800,1600,2400,3200,4200`

Notes:

- `cargo check` still reports the pre-existing warnings in other prototype files.
- The query animation intentionally leaves the later stages blank until their delays elapse; proof remains readable at frame zero.
