# UX Review: `hero_model_context_budget_v1`

Review date: 2026-04-10

Snapshot commands used:

- `cargo run -- --prototype hero_model_context_budget_v1 snapshot full 140 60`
- `cargo run -- --prototype hero_model_context_budget_v1 snapshot pane 140 60 header`
- `cargo run -- --prototype hero_model_context_budget_v1 snapshot pane 140 60 claim`
- `cargo run -- --prototype hero_model_context_budget_v1 snapshot pane 140 60 compare`
- `cargo run -- --prototype hero_model_context_budget_v1 snapshot pane 140 60 proof`
- `cargo run -- --prototype hero_model_context_budget_v1 snapshot pane 140 60 footer`
- `cargo run -- --prototype hero_model_context_budget_v1 snapshot anim 140 60 claim 0,250,500,1000,1500`
- `cargo run -- --prototype hero_model_context_budget_v1 snapshot anim 140 60 compare 0,250,500,1000,1500`
- `cargo run -- --prototype hero_model_context_budget_v1 snapshot anim 140 60 proof 0,250,500,1000,1500`

Build status:

- Snapshot commands completed successfully.
- The build reports existing warnings, including unused fields in this prototype, but no errors.

## General UX Review

The concept is strong. “Context budget” is a clear, developer-relevant framing for why graph-selected context matters, and the page avoids the known failure modes from earlier prototypes: no corrupted text, no full-screen noise, no hidden proof, and no distracting background effect.

The current execution is readable and credible, but it does not yet feel visually complete. At `140x60`, the central comparison area dominates the page while containing only a few lines of content. The result is a large empty terminal dashboard rather than a strong product artifact. The page says “budget,” but it does not yet show a meaningful budget visualization beyond short text rows.

The strongest pieces are the headline and direct before/after comparison:

- raw file stuffing burns context on unrelated text
- graph-selected context spends budget on symbols, callers, tests, and proof

That message is immediately understandable and worth keeping.

## Role Fit

Landing hero:

- Medium potential.
- The claim is clear and differentiated, but the page is too static and sparse for a strong first impression.
- It needs a more dominant visual proof/budget artifact before it can compete with the graph-centered hero concepts.

Product explanation:

- Strong fit.
- This is probably the best current role. It explains one important reason Ploke matters without requiring the visitor to understand compiler internals.

Proof section:

- Medium fit.
- The eval numbers are visible and readable, but the proof panel is more of a static receipt than a persuasive proof visualization.

Demo:

- Low fit in current form.
- The page explains an idea but does not demonstrate Ploke doing anything.

Transition:

- Low fit.
- This is explanatory content, not atmosphere.

## Target Audience Review

Rust developers:

- Likely positive on the framing. Rust developers already understand that context, dependencies, symbols, tests, and call relationships matter.
- The current copy is credible, but the empty central space may make it feel unfinished.
- This audience would benefit from more concrete Rust/code examples: module paths, function names, tests, trait impls, call sites.

Non-technical investors/operators:

- Medium-high potential.
- “Spend the model’s context budget on structure, not irrelevant files” is understandable without deep technical context.
- The before/after comparison is accessible, but the page needs a stronger visual meter or compression story so the point lands faster.

Commercial evaluators:

- Medium.
- The proof is visible, license/contact are present, and the tone is serious.
- The current evidence is too thin for a commercial buyer. Add selected instance rows, failure visibility, or model/batch context that feels auditable.

## Snapshot Issues

- The comparison pane has too much dead vertical space at `140x60`.
- The page lacks a dominant budget visualization despite being centered on “context budget.”
- The proof panel is readable but underpowered; it does not include selected instances or a success/failure bar.
- The footer omits `License` as an explicit action even though it mentions GPL-3.0 and business licensing.
- Animation snapshots for `claim`, `compare`, and `proof` show no semantic progression. Any animation appears to be color/style-only, which the text snapshot cannot evaluate.
- The comparison content is generic. It should include concrete Rust/code-graph artifacts such as `impl`, `trait`, `caller`, `callee`, `test`, module paths, or symbol names.

## Approval Recommendation

`revise`

Reason:

The concept is worth keeping and may be one of the better product-explanation sections, but it is not ready for approval as a landing hero or polished page. The information hierarchy is clear, but the central visual area is under-filled and the budget metaphor needs a real visual treatment.

## Follow-Up Requests

- Replace the empty central space with a visible budget meter or token/context allocation graphic.
- Add side-by-side bars showing raw file stuffing vs graph-selected context, with labels such as irrelevant text, related symbols, callers, tests, docs, and proof.
- Make the right side feel more Ploke/Rust-specific with concrete symbol/module/test names.
- Strengthen the proof panel with a compact pass/fail bar and 2-3 selected instance rows.
- Add `License` as an explicit footer action alongside GitHub, Blog, and Contact.
- If animation remains, make it semantically visible in snapshots: budget reallocates, bars fill, or selected graph-context categories advance over time.
