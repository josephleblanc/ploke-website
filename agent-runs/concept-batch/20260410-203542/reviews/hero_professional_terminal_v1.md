# UX Review: `hero_professional_terminal_v1`

## General UX Review

This is a credible restrained landing page direction. It avoids the major failure modes from the earlier batch: no corrupted text, no full-page noise, no CPU-heavy background, and the primary navigation/actions remain readable. The page immediately communicates Ploke as a terminal-native, Rust/WASM, code-graph product with eval proof visible on the first screen.

The layout is conservative and understandable, but currently too static and under-filled. At `140x60`, the left claim pane and the lower eval pane leave large empty regions. The right proof area has a simple pipeline line and bar, but not enough visual identity to feel like a polished landing hero. It reads more like a clean baseline than a final concept.

The biggest strength is trust: nothing feels broken, and the important labels are readable. The biggest weakness is memorability: the visual artifact is too generic compared with the stronger graph-centered prototypes.

## Role Fit

- Landing hero: good baseline candidate, but needs a stronger central artifact or denser proof treatment before approval.
- Product explanation: moderate fit; the copy explains Ploke clearly, though the diagram is too shallow.
- Proof section: partial fit; the proof is visible, but the bar does not explain what changed or why the result matters.
- Demo: not a demo.
- Transition: not a transition.

## Target Audience Review

- Rust developers: likely to find it credible and not embarrassing. It needs more technical specificity or a more interesting graph/proof artifact to make them pause.
- Non-technical investors/operators: strong enough to understand the basic claim and proof number. The line “code graph parser that gives an LLM the right repository context” is accessible enough, though the graph proof pane may not explain why that matters.
- Commercial evaluators: good direction. License/contact routes are visible, eval data is not hidden, and the presentation feels serious. It should make the commercial path more explicit somewhere above the footer if used as a real landing page.

## Snapshot Issues

- The left claim pane uses only the top quarter of a very tall region, leaving a lot of dead space.
- The eval metric pane has a very large empty lower area.
- The graph proof pane is visually thin: `repo -> code graph -> model` is understandable but too generic.
- The progress bars are readable but ambiguous; the top graph bar does not clearly map to a metric.
- The animation is effectively static. Only `focus: neighborhood` changes to `focus: proof loop` by 1500ms in the sampled proof pane.
- No clipping observed at `140x60`.
- The build reports an unused `ctx` warning in this prototype.

## Approval Recommendation

`revise`

Reason: this is a useful baseline and should stay in the set, but it is not strong enough to approve as a finished hero. It succeeds at restraint, readability, and trust. It needs stronger use of space, more specific proof, and a more distinctive graph/eval visual.

## Follow-Up Requests

- Use the empty left-pane space for one concrete mini-example, such as “raw grep context” vs “graph neighborhood.”
- Make the right proof artifact more specific: show nodes, relationships, selected instance, or pass/fail split rather than a generic pipeline.
- Replace the ambiguous graph bar with a labeled metric or remove it.
- Make the eval area denser: selected instance rows, pass/fail compact chart, or a short “why this matters” line.
- Either remove the tiny focus-label animation or make it visibly meaningful.
- Fix the unused `ctx` warning by renaming it to `_ctx` or using it.

## Approval Request

Please approve whether this prototype should continue as the restrained/professional terminal baseline. Recommended decision: revise and keep as a baseline candidate, not a final hero.
