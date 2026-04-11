# UX Review: `hero_symbol_lookup_v1`

Review date: 2026-04-10

Snapshot commands used:

- `cargo run -- --prototype hero_symbol_lookup_v1 snapshot full 140 60`
- `cargo run -- --prototype hero_symbol_lookup_v1 snapshot pane 140 60 header`
- `cargo run -- --prototype hero_symbol_lookup_v1 snapshot pane 140 60 query`
- `cargo run -- --prototype hero_symbol_lookup_v1 snapshot pane 140 60 lookup`
- `cargo run -- --prototype hero_symbol_lookup_v1 snapshot pane 140 60 graph`
- `cargo run -- --prototype hero_symbol_lookup_v1 snapshot pane 140 60 proof`
- `cargo run -- --prototype hero_symbol_lookup_v1 snapshot pane 140 60 footer`
- `cargo run -- --prototype hero_symbol_lookup_v1 snapshot anim 140 60 query 0,250,500,1000,1500`
- `cargo run -- --prototype hero_symbol_lookup_v1 snapshot anim 140 60 lookup 0,250,500,1000,1500`
- `cargo run -- --prototype hero_symbol_lookup_v1 snapshot anim 140 60 graph 0,250,500,1000,1500`
- `cargo run -- --prototype hero_symbol_lookup_v1 snapshot anim 140 60 proof 0,250,500,1000,1500`

Build status:

- Snapshot commands completed successfully.
- Build emitted pre-existing warnings in unrelated/current prototype files.

## General UX Review

This is a credible direction. The concept is concrete: a user asks about a symbol, Ploke routes from query to definition, callers, tests, docs, graph neighborhood, and eval evidence. It avoids the earlier pitfall of corrupting important text, and the full-page composition is easy to scan at `140x60`.

The strongest piece is the product story. A symbol lookup is a specific developer action, and the page makes the product benefit clear: Ploke gives the model a compact graph neighborhood instead of raw file sprawl. That is more persuasive than a generic code graph diagram.

The current execution is too static outside the query/proof panes. The `lookup` and `graph` panes show the final state from `0ms`, while `query` types in over time. This creates a mismatch: the answer is already visible before the query has finished. The proof panel also delays key values at early frames, which weakens first-impression credibility.

## Role Fit

Landing hero:

- Medium-high potential.
- The concept is specific, readable, and developer-facing.
- Needs stronger frame-zero proof and a clearer primary claim to work as the first screen.

Product explanation:

- Strong fit.
- It explains how structural context is selected from a codebase through one concrete action.

Proof section:

- Medium fit.
- The proof panel is present, but the values should be fully readable from `0ms`.

Demo:

- Strong potential.
- It should become a sequential symbol lookup demo where each pane advances in sync.

Transition:

- Not the best role.
- This is too semantically useful to spend as an atmospheric transition.

## Target Audience Review

Rust developers:

- Strong concept fit. Symbol lookup, definitions, callers, tests, and docs are familiar objects.
- The graph neighborhood pane is direct and understandable.
- The demo needs synchronized progression to feel like an actual tool rather than a static brochure.

Non-technical investors/operators:

- Medium. They can understand that Ploke turns a question into a relevant code neighborhood.
- Some labels are technical, but the before/after implication is clear enough.
- A stronger plain-English headline would help: for example, "Ploke finds the code relationships the model needs."

Commercial evaluators:

- Medium-high. The proof panel, model, batch, and license/contact routes are visible.
- The proof panel should not hide batch/model/rate during the first second, because evaluators will treat delayed proof as weaker proof.

## Snapshot Issues

Clipping:

- `proof` animation at `1500ms` still truncates model to `alibaba/qwen/qwen3.6`.
- `query` route at `1500ms` stops at `definition -> cal`, which looks unfinished.

Spacing:

- Full page has a large unused lower-middle region between the main grid and footer.
- `lookup` has significant empty vertical space after `batch: ripgrep-all`.
- `graph` has unused lower space but is less problematic because the visual tree is compact.

Unreadable text:

- No text corruption problem.
- Early proof values are intentionally partial, but that still makes the proof less useful at first glance.

Weak hierarchy:

- The page lacks a dominant hero statement. `SYMBOL QUERY` is useful, but it does not carry the top-level product claim.
- The proof bar reads as `█░` at `0ms`, which undersells the actual 8/14 result.
- The lookup path and graph panes should not be fully populated before the typed query reaches them.

Animation:

- `query` animates typing clearly.
- `proof` animates value reveal and bar fill.
- `lookup` and `graph` appear static across sampled frames.
- The current animation order should be revised so panes advance together: query -> definition -> callers/tests/docs -> graph neighborhood -> proof.

## Approval Recommendation

Recommendation: `revise`

Reasons:

- The core concept is strong enough to keep.
- It avoids the major known failure modes: no full-page noise, no corrupted nav/actions, no heavy background effect.
- It is not ready to approve because the animation sequence is semantically inconsistent and proof is under-readable at early frames.

## Follow-Up Requests

- Add a stronger top-level product claim, preferably in or above the `query` pane.
- Keep batch/model/pass/fail/rate readable from `0ms`; animate the bar fill if desired, not the labels.
- Synchronize pane state with query progress so `lookup` and `graph` do not show the final answer before the query finishes.
- Use the empty lower page area for either selected instance evidence, one compact explanation line, or a stronger CTA strip.
- Fix truncation in the `query` route and `proof` model fields.
- Consider making this a reusable demo widget if the sequential lookup interaction survives the next revision.

## Approval Request

Please review this prototype in browser and decide whether to approve a revision pass focused on synchronized lookup progression and first-frame proof readability.
