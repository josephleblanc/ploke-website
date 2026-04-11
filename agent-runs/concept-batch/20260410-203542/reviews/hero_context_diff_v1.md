# UX Review: `hero_context_diff_v1`

Reviewer: subagent

Snapshot commands run:

- `cargo run -- --prototype hero_context_diff_v1 snapshot full 140 60`
- `cargo run -- --prototype hero_context_diff_v1 snapshot pane 140 60 header`
- `cargo run -- --prototype hero_context_diff_v1 snapshot pane 140 60 compare`
- `cargo run -- --prototype hero_context_diff_v1 snapshot pane 140 60 generic`
- `cargo run -- --prototype hero_context_diff_v1 snapshot pane 140 60 ploke`
- `cargo run -- --prototype hero_context_diff_v1 snapshot pane 140 60 proof`
- `cargo run -- --prototype hero_context_diff_v1 snapshot pane 140 60 footer`
- `cargo run -- --prototype hero_context_diff_v1 snapshot anim 140 60 compare 0,250,500,1000,1500`
- `cargo run -- --prototype hero_context_diff_v1 snapshot anim 140 60 generic 0,250,500,1000,1500`
- `cargo run -- --prototype hero_context_diff_v1 snapshot anim 140 60 ploke 0,250,500,1000,1500`
- `cargo run -- --prototype hero_context_diff_v1 snapshot anim 140 60 proof 0,250,500,1000,1500`

Build status:

- Snapshot commands completed.
- Cargo emitted existing warnings from unrelated prototypes and one warning in `hero_professional_terminal_v1`, but no blocking error.

## General UX Review

This is one of the clearer explanatory concepts. The before/after split communicates the value proposition directly: generic agents spend context on raw file chunks and repeated lookup, while Ploke provides structured graph relationships and evidence. The page avoids the major failure mode from the previous batch: important text is readable immediately and does not pass through corrupted/noisy states.

The concept is strong as a product explanation page and plausible as a conservative landing hero. It is less visually memorable than the graph-heavy concepts, but it is easier to understand quickly.

The main UX weakness is density distribution. The top comparison panes contain useful text but leave a large amount of empty vertical space. The proof row is squeezed vertically, which causes the selected model to wrap awkwardly and makes the proof feel less polished than the explanation above it.

## Role Fit

Landing hero:

- Moderate fit. It explains the core value quickly and keeps navigation/actions readable.
- It lacks a strong visual artifact or emotional hook compared with the graph-based heroes.
- Could work as a restrained landing page if the proof strip is polished and the before/after contrast becomes more visual.

Product explanation:

- Strong fit. This is probably the best role for it.
- The before/after structure is easy to scan and directly addresses why Ploke exists.

Proof section:

- Moderate fit. It includes real eval proof, bars, and selected instances.
- The proof area needs more space and cleaner model/batch treatment before it can carry a proof section.

Demo:

- Weak fit. It describes behavior rather than replaying it.

Transition:

- Weak fit. It is explanatory, not atmospheric.

## Target Audience Review

Rust developers:

- Strong conceptual fit. The left side names familiar agent behaviors like `read_file`, `grep`, and raw chunks; the right side names graph relationships and tests.
- The current right pane would be stronger with more Rust-specific relationships, such as modules, traits, impls, callers, callees, and tests.

Non-technical investors/operators:

- Medium-high fit. The before/after framing is understandable without needing compiler knowledge.
- The proof metric is visible, but the technical labels may still need a sharper plain-English claim above the panes.

Commercial evaluators:

- Medium fit. The page feels credible and evidence-oriented.
- License/contact actions are visible, but commercial routing is not emphasized beyond the footer.

## Snapshot Issues

- The proof summary clips/wraps the model label as `alibaba/qwen/qwen3` and `.6-plus`, which looks unpolished.
- The proof row is too short relative to its content.
- The generic and Ploke panes have large dead vertical regions after the first 14-15 lines.
- The side-by-side panes are readable, but they are text-heavy and not visually differentiated enough beyond headings and border color.
- The `Selected instances` proof pane only shows completed examples in the visible rows, which weakens honesty because failures are part of the claim.
- The animation snapshots are static across `0,250,500,1000,1500`. That is acceptable for this concept, but there is no motion-based reinforcement of the comparison.

## Approval Recommendation

Recommendation: `revise`

Reason:

- Approve the concept direction as a product explanation candidate.
- Do not approve the current implementation as a final landing hero.
- The copy is readable and the information architecture is sound, but the proof clipping, dead space, and weak visual contrast need revision.

## Follow-up Requests

- Give the proof row more height or simplify the model/provider display so it does not wrap awkwardly.
- Add failed or mixed-status selected instances so the proof feels honest and audit-oriented.
- Use the empty vertical space to add a compact visual comparison, such as token budget bars, repeated lookup count, or graph neighborhood sketch.
- Make the Ploke side more product-specific with Rust/code-graph relationships: modules, traits, impls, callers, callees, tests.
- If adding animation, animate highlights or counters only; do not corrupt text.
- Consider using this as a follow-up product-explanation section rather than the primary hero unless the visual hierarchy becomes stronger.
