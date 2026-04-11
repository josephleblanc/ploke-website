# Review: `hero_graph_neighborhood_v1`

Reviewer: sub-agent

Prototype:

- `hero_graph_neighborhood_v1`

Snapshot commands:

- `cargo run -- --prototype hero_graph_neighborhood_v1 snapshot full 140 60`
- `cargo run -- --prototype hero_graph_neighborhood_v1 snapshot pane 140 60 header`
- `cargo run -- --prototype hero_graph_neighborhood_v1 snapshot pane 140 60 callers`
- `cargo run -- --prototype hero_graph_neighborhood_v1 snapshot pane 140 60 focus`
- `cargo run -- --prototype hero_graph_neighborhood_v1 snapshot pane 140 60 callees`
- `cargo run -- --prototype hero_graph_neighborhood_v1 snapshot pane 140 60 proof`
- `cargo run -- --prototype hero_graph_neighborhood_v1 snapshot pane 140 60 footer`
- `target/debug/ploke-dev --prototype hero_graph_neighborhood_v1 snapshot anim 140 60 focus 0,250,500,1000,1500`
- `target/debug/ploke-dev --prototype hero_graph_neighborhood_v1 snapshot anim 140 60 callers 0,250,500,1000,1500`
- `target/debug/ploke-dev --prototype hero_graph_neighborhood_v1 snapshot anim 140 60 callees 0,250,500,1000,1500`
- `target/debug/ploke-dev --prototype hero_graph_neighborhood_v1 snapshot anim 140 60 proof 0,250,500,1000,1500`

Build status:

- Snapshot commands completed successfully.
- The workspace currently emits pre-existing warnings in other prototypes, plus one warning in `hero_model_context_budget_v1`; no source edits were made during this review.

## General UX Review

This is a strong concept with a readable first impression. The page communicates the core Ploke idea more directly than several earlier prototypes: one focused symbol, its callers, callees, tests, types, and modules are gathered into an LLM-ready graph neighborhood.

The hero avoids the major pitfalls from the prior batch. It does not corrupt important text, does not rely on full-page noise, and keeps the proof panel readable. The navigation and footer actions are visible. The language is specific enough to feel like a Rust/code-tool product rather than generic terminal decoration.

The main weakness is composition. At `140x60`, the top three panes are tall but mostly empty. The content occupies the first 10-12 rows and then leaves a large blank terminal slab. That makes the page feel unfinished even though the concept itself is solid.

The central graph also reads more like a labeled diagram than a graph artifact. It explains the neighborhood verbally, but it does not yet give the satisfying visual density or structural specificity that made the earlier code-graph prototype compelling.

## Role Fit

Landing hero:

- Good candidate after revision.
- The claim is understandable and product-specific.
- It needs stronger hierarchy and a more compelling central graph before it should be approved as the first screen.

Product explanation:

- Strong fit.
- The concept naturally explains why graph context matters.
- It would work well as a follow-up section even with modest polish.

Proof:

- Medium fit.
- The eval proof is readable and honest, but the proof is not deeply connected to the graph neighborhood yet.

Demo:

- Medium potential.
- If the highlighted phase drove visible changes in callers/callees/tests/types/modules, it could become a lightweight demo.

Transition:

- Poor fit.
- This is explanatory content, not atmosphere.

## Target Audience Review

Rust developers:

- Likely positive on concept.
- `collect_neighborhood()`, callers/callees/tests/types/modules, and graph context are concrete enough to be credible.
- The current central pane is too sparse to impress terminal-native developers visually.

Non-technical investors/operators:

- Medium.
- They can infer that Ploke gives the model relevant surrounding code instead of unrelated text.
- The page needs a sharper plain-English claim near the top to explain why this improves LLM-human collaboration.

Commercial evaluators:

- Medium-high.
- Proof is visible, license/contact routes are visible, and the page feels serious.
- Needs more evidence density or selected instance detail to feel audit-ready.

## Snapshot Issues

- The right pane wraps `src/ui/prototypes/hero_graph_neighborhood_v1.rs` awkwardly across two lines.
- The top three panes leave excessive blank vertical space at `140x60`.
- The side panes are static across all sampled animation frames.
- The `focus` animation only changes `phase: callers/tests/callees/types`; the graph itself does not visibly respond.
- The proof pane is readable but underfilled for its height.
- The hierarchy is clear, but not visually compelling enough yet for a landing hero.

## Animation Review

The only visible timed behavior is the `focus` pane phase label:

- `0ms`: `phase: callers`
- `250ms`: `phase: callers`
- `500ms`: `phase: tests`
- `1000ms`: `phase: callees`
- `1500ms`: `phase: types`

This is safe because it keeps text readable, but it is too weak to matter. The phase label should either be removed or made meaningful by changing the highlighted edge/node/category in the central graph and corresponding side panes.

## Approval Recommendation

Recommendation: `revise`.

Reason:

The concept is worth continuing and avoids the known failure modes, but the current execution is not strong enough to approve as a landing hero. It is readable and credible, but visually underfilled and semantically under-animated.

## Follow-Up Requests For Implementer

- Replace the long wrapped module path with a shorter label or manually truncated path.
- Use the unused vertical space for selected instance evidence, a richer graph neighborhood, or explanatory bullets.
- Make the phase animation visibly highlight the relevant edge/category in the central graph.
- Add a direct top-level claim such as: `Ploke gives the model the graph neighborhood around the code you care about.`
- Tie the proof panel to the neighborhood concept, for example by showing `selected neighborhood -> eval task -> pass/fail`.
- Consider making the central pane wider or the side panes shorter so the graph artifact feels dominant.

## Approval Request

Please approve one of:

- `revise`: continue this concept with the follow-up requests above.
- `promote to section`: keep it as a product explanation section rather than a landing hero.
- `reject`: archive the prototype and reuse only the graph-neighborhood language.
