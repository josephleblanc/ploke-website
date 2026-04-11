# Revision Wave Summary

Run: `20260410-first-wave`

## Objective

Revise the nine newly implemented concept prototypes using their first review pass, then review each revised page using `tee`-captured terminal snapshots.

## Verification

- `cargo fmt --all`: passed
- `cargo check`: passed
- `cargo check --target wasm32-unknown-unknown`: passed

Remaining warnings are currently non-blocking and come from unused fields/constants in existing prototype files:

- `hero_human_model_correlated_v1.rs`
- `hero_human_model_v1.rs`
- `hero_llm_session_playback_v1.rs`

## Review Outcomes

Approved:

- `section_black_box_opens_v1`

Revise:

- `hero_graph_neighborhood_v1`
- `hero_human_model_correlated_v1`
- `hero_symbol_lookup_v1`
- `hero_context_diff_v1`
- `hero_model_context_budget_v1`
- `hero_static_analysis_dashboard_v1`
- `hero_professional_terminal_v1`
- `hero_codebase_satellite_v1`

No prototype was rejected.

## Current Role Assessment

Best landing hero candidates:

- `hero_graph_neighborhood_v1`: strong and readable, but graph animation still needs to materially change the graph and use dead vertical space better.
- `hero_symbol_lookup_v1`: proof readability is fixed, but lookup and graph panes still need to synchronize with the query timeline.
- `hero_human_model_correlated_v1`: layout is improved, but human/model panes still need visible synchronized correlation and better proof integration.

Best product-explanation sections:

- `hero_context_diff_v1`: now clearly explains generic context vs Ploke graph context, but still has unused space and proof feels footer-like.
- `hero_model_context_budget_v1`: concept is strong for Rust developers, but the central budget visualization still feels underfilled.

Best proof/commercial section:

- `hero_static_analysis_dashboard_v1`: credible audit/proof section, but not hero-grade; fix remaining path wrapping and improve hierarchy.

Best atmosphere/transition section:

- `section_black_box_opens_v1`: approved as a transition. It now keeps the key line readable from frame zero and confines noise away from graph/proof/action surfaces.

Lower-priority experimental direction:

- `hero_professional_terminal_v1`: credible baseline, but too restrained and not memorable enough as a final hero.
- `hero_codebase_satellite_v1`: more concrete than before, but still too metaphor-driven and not explicit enough for a landing hero.

## Next Recommended Work

Run a second targeted revision pass on the three strongest landing candidates:

1. `hero_graph_neighborhood_v1`
   - Make the graph itself visibly change across animation frames.
   - Use phase-specific highlighted edges/nodes for callers, callees, tests, and types.
   - Fill dead vertical space with selected neighborhood evidence instead of more chrome.

2. `hero_symbol_lookup_v1`
   - Synchronize `query`, `lookup`, `graph`, and `proof` state changes.
   - Avoid showing final lookup/graph state before the query reaches that step.
   - Add one plain-English top claim for non-technical readers.

3. `hero_human_model_correlated_v1`
   - Make both panes track the same symbol/function at the same time.
   - Make the model pane visually graph-like and animate its active path.
   - Integrate proof into the correlation story instead of leaving it as a detached strip.

Defer deeper work on the other revised prototypes until after we decide whether these three can become viable hero directions.

## Snapshot Review Rule

Future reviews should continue to capture raw snapshot output with `tee` and cite the saved files in the review. This worked well for this wave and made reviewer claims auditable.
