# Review: `section_black_box_opens_v1`

Reviewer: UX snapshot sub-agent

Commands run:

- `cargo run -- --prototype section_black_box_opens_v1 snapshot full 140 60`
- `cargo run -- --prototype section_black_box_opens_v1 snapshot pane 140 60 intro`
- `cargo run -- --prototype section_black_box_opens_v1 snapshot pane 140 60 black_box`
- `cargo run -- --prototype section_black_box_opens_v1 snapshot pane 140 60 graph`
- `cargo run -- --prototype section_black_box_opens_v1 snapshot pane 140 60 proof`
- `cargo run -- --prototype section_black_box_opens_v1 snapshot pane 140 60 reveal`
- `cargo run -- --prototype section_black_box_opens_v1 snapshot pane 140 60 footer`
- `cargo run -- --prototype section_black_box_opens_v1 snapshot anim 140 60 reveal 0,250,500,1000,1500,2500`

Snapshot commands completed. The build emitted existing warnings from unrelated prototypes and no fatal errors.

## General UX Review

This concept has the right section-level intent: a compact black-box phrase opens into structure and proof. The line `code graph instead of the fog` works, and by the final sampled frame the reveal communicates the basic idea.

The current execution is not ready for approval. At the full-page 0ms frame, the page reads as broken terminal output rather than a deliberate transition. The black-box, graph, and proof panes all contain unresolved symbolic noise at the same time, which recreates one of the known pitfalls from the earlier noise prototypes.

The transition does resolve substantially by 2500ms, but that is too slow for a scroll section. Even at 2500ms, the proof pane still shows residual corruption/clipping:

- `model: alibaba/qwen/qwen3.6-plu*`
- `signal: 57.1*`

The page also leaves very large empty vertical regions, especially in the left black-box pane and right graph pane. Because the layout is tall and sparse, the incomplete text draws more attention than the intended reveal.

## Role Fit

Landing hero:

- Poor fit. It hides too much meaning at the first frame and does not expose enough immediate proof/action material.

Product explanation:

- Weak fit. It gestures at structure, but does not explain enough of the transformation to teach the product.

Proof:

- Weak fit. Proof is present but delayed and partially corrupted, so it cannot be trusted as the primary proof surface.

Demo:

- Not a demo. There is no user/task flow or interaction being demonstrated.

Transition:

- Best fit. This should remain a transition or section-break concept, not a landing page. It can work if the reveal starts from one readable anchor and finishes faster.

## Target Audience Review

Rust developers:

- Medium potential. The phrase and graph/proof direction are relevant, but the initial symbolic corruption looks like a rendering bug. Terminal-native users will not automatically forgive noise if it obscures meaning.

Non-technical investors/operators:

- Low in current form. At first glance they get little beyond “terminal glitch effect.” The useful statement arrives late, and proof is not clean enough.

Commercial evaluators:

- Low in current form. Commercial users need trust, license/contact clarity, and stable proof. This section currently feels atmospheric rather than decision-supporting.

## Snapshot Issues

- Frame zero has too much unreadable symbolic output across multiple panes.
- The proof pane is unreadable at 0ms and still partly corrupted at 2500ms.
- The model label clips or corrupts at the final sampled frame.
- The success metric appears as `57.1*` instead of a clean rate.
- The graph pane has too much vertical dead space.
- The black-box pane has too much vertical dead space after the first few rows.
- The footer is readable but extremely sparse.
- The isolated `proof` pane is not useful at its default snapshot time because it renders only symbolic noise.

## Approval Recommendation

Recommendation: `revise`

The concept is worth keeping as a transition-section candidate, but it should not be approved in current form. The main fix is not more decoration; it needs better timing and a stronger readable anchor.

## Follow-Up Requests

- Make `code graph instead of the fog` readable from 0ms or within the first 250ms.
- Keep the proof number and model/batch labels clean by 1000ms at the latest.
- Do not corrupt the proof pane at all if it is the only eval evidence on screen.
- Reduce the initial noise to one bounded area instead of spreading it across black-box, graph, and proof panes.
- Use the large dead space for a simple before/after transformation or a compact graph neighborhood.
- Ensure the final frame has no residual corruption in model or success-rate text.
