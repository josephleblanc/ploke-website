# Orchestration Summary

Run: `20260410-203542`

## Handoff After Compaction

Current objective:

- Revise the nine newly implemented prototypes using their reviewer feedback before spinning up new page concepts.
- The user wants to avoid discarding potentially good concepts just because the first implementation was weak.

Immediate next step:

- Spawn worker sub-agents to revise existing prototype files according to the review docs.
- Keep the same orchestration pattern: one worker owns one prototype file, writes progress to the run directory, then a separate reviewer tests the revised page.
- For review agents, require `tee`-captured snapshot output in the review/run directory before writing UX conclusions.

Important active directories:

- Concept batch doc: `docs/concepts/batches/20260410-next-page-concepts.md`
- Run directory: `agent-runs/concept-batch/20260410-203542/`
- Implementation notes: `agent-runs/concept-batch/20260410-203542/implementation/`
- Review notes: `agent-runs/concept-batch/20260410-203542/reviews/`
- This handoff summary: `agent-runs/concept-batch/20260410-203542/orchestration-summary.md`

Registered prototypes from this batch:

- `hero_human_model_correlated_v1`
- `hero_professional_terminal_v1`
- `section_black_box_opens_v1`
- `hero_symbol_lookup_v1`
- `hero_context_diff_v1`
- `hero_static_analysis_dashboard_v1`
- `hero_codebase_satellite_v1`
- `hero_model_context_budget_v1`
- `hero_graph_neighborhood_v1`

Recommended revision order:

- First: `hero_graph_neighborhood_v1`, `hero_human_model_correlated_v1`, `hero_symbol_lookup_v1`.
- Second: `hero_context_diff_v1`, `hero_model_context_budget_v1`, `hero_static_analysis_dashboard_v1`.
- Third: `hero_professional_terminal_v1`, `hero_codebase_satellite_v1`, `section_black_box_opens_v1`.

Why this order:

- The first group has the strongest landing/demo potential.
- The second group is likely valuable as follow-up explanation or proof sections.
- The third group is useful, but probably lower priority unless the user wants more restrained/transition variants.

Verification commands:

- `cargo fmt --all`
- `cargo check`
- `cargo check --target wasm32-unknown-unknown`
- Snapshot examples: `cargo run -- --prototype <name> snapshot full 140 60`
- Pane example: `cargo run -- --prototype <name> snapshot pane 140 60 <pane-id>`
- Animation example: `cargo run -- --prototype <name> snapshot anim 140 60 <pane-id> 0,250,500,1000,1500`

Reviewer snapshot capture rule:

- Reviews should save raw snapshot output with `tee`, for example:

```sh
cargo run -- --prototype hero_graph_neighborhood_v1 snapshot full 140 60 | tee agent-runs/concept-batch/20260410-203542/reviews/snapshots/hero_graph_neighborhood_v1.full.140x60.txt
```

- Review docs should cite the saved snapshot paths.
- If animation is reviewed, save each pane/timestamp command or combined animation output similarly.

Known current build state:

- `cargo fmt --all` passed.
- `cargo check` passed.
- Current warnings include unused variables/fields in existing prototypes, including `hero_professional_terminal_v1`, `hero_human_model_correlated_v1`, `hero_llm_session_playback_v1`, and `hero_model_context_budget_v1`.
- The warnings are not currently blocking prototype review, but cleanup is acceptable if touching the related file.

## Completed Prototypes

- `hero_human_model_correlated_v1`
- `hero_professional_terminal_v1`
- `section_black_box_opens_v1`
- `hero_symbol_lookup_v1`
- `hero_context_diff_v1`
- `hero_static_analysis_dashboard_v1`
- `hero_codebase_satellite_v1`
- `hero_model_context_budget_v1`
- `hero_graph_neighborhood_v1`

All nine were implemented as self-contained prototype files and registered in `src/ui/prototypes/mod.rs`.

## Review Status

All nine reviewer agents recommended `revise`.

No prototype was approved as-is, and none was recommended for rejection. The consistent pattern is that the concepts are mostly sound, but first-pass executions need stronger hierarchy, denser meaningful evidence, and more semantically connected animation.

## Strongest Concept Directions

- `hero_graph_neighborhood_v1`: strong product explanation, needs a more dominant graph and visibly meaningful phase animation.
- `hero_human_model_correlated_v1`: strong human/model framing, needs real visual correlation between the same highlighted code entity in both panes.
- `hero_symbol_lookup_v1`: strong demo direction, needs synchronized sequential state so lookup/graph/proof progress together.
- `hero_context_diff_v1`: strong product-explanation section, needs sharper before/after visuals and more Rust/code-graph specificity.
- `hero_model_context_budget_v1`: strong explanation metaphor, needs a real context-budget visualization.

## Likely Section Roles

- Landing hero candidates: `hero_graph_neighborhood_v1`, `hero_human_model_correlated_v1`, `hero_symbol_lookup_v1`, `hero_professional_terminal_v1`.
- Product explanation candidates: `hero_context_diff_v1`, `hero_model_context_budget_v1`, `hero_human_model_correlated_v1`, `hero_graph_neighborhood_v1`.
- Proof/commercial evidence candidates: `hero_static_analysis_dashboard_v1`, `hero_context_diff_v1`.
- Transition/atmosphere candidates: `section_black_box_opens_v1`, `hero_codebase_satellite_v1`.

## Cross-Cutting Follow-Up Instructions

- Keep proof labels, pass/fail numbers, model/batch labels, nav, and primary CTAs readable from the first frame.
- Do not corrupt text unless it is clearly decorative and bounded away from proof/action surfaces.
- Use dead vertical space for evidence, selected instances, graph neighborhoods, or concrete product examples.
- Tie animation to product state: active symbol, graph edge, query step, context allocation, eval case, or hotspot.
- Prefer one dominant visual artifact per page.
- Add explicit top-level claims to pages that currently rely too much on visual interpretation.
- Use failures in proof displays so the eval data feels honest.
- Fix clipping/wrapping before judging aesthetics.

## Specific Follow-Up Instructions

- `hero_professional_terminal_v1`: keep as restrained baseline; add a concrete mini-example, denser proof, and a more specific graph/eval artifact.
- `hero_symbol_lookup_v1`: synchronize query, lookup, graph, and proof timeline; keep proof readable at `0ms`.
- `hero_context_diff_v1`: treat as product explanation unless hierarchy improves; add stronger before/after visual and Rust-specific graph relationships.
- `hero_human_model_correlated_v1`: make both panes show the same highlighted symbol/function; make the model pane graph-like instead of list-like.
- `section_black_box_opens_v1`: keep as transition; make the key line readable immediately and stop corrupting proof.
- `hero_static_analysis_dashboard_v1`: treat as proof/commercial section; densify eval evidence and connect panes through one highlighted symbol.
- `hero_codebase_satellite_v1`: make hotspots correspond to concrete code entities and animate inspection earlier.
- `hero_model_context_budget_v1`: replace empty middle space with visible context-budget allocation bars.
- `hero_graph_neighborhood_v1`: make graph animation visibly highlight callers/callees/tests/types and tie proof to the selected neighborhood.

## Review Files

- `reviews/hero_codebase_satellite_v1.md`
- `reviews/hero_context_diff_v1.md`
- `reviews/hero_graph_neighborhood_v1.md`
- `reviews/hero_human_model_correlated_v1.md`
- `reviews/hero_model_context_budget_v1.md`
- `reviews/hero_professional_terminal_v1.md`
- `reviews/hero_static_analysis_dashboard_v1.md`
- `reviews/hero_symbol_lookup_v1.md`
- `reviews/section_black_box_opens_v1.md`
