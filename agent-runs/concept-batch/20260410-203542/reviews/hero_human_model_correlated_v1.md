# Review: `hero_human_model_correlated_v1`

Reviewer: UX snapshot agent

Snapshot commands:

```sh
cargo run -- --prototype hero_human_model_correlated_v1 snapshot full 140 60
target/debug/ploke-dev --prototype hero_human_model_correlated_v1 snapshot pane 140 60 header
target/debug/ploke-dev --prototype hero_human_model_correlated_v1 snapshot pane 140 60 bridge
target/debug/ploke-dev --prototype hero_human_model_correlated_v1 snapshot pane 140 60 human
target/debug/ploke-dev --prototype hero_human_model_correlated_v1 snapshot pane 140 60 model
target/debug/ploke-dev --prototype hero_human_model_correlated_v1 snapshot pane 140 60 proof
target/debug/ploke-dev --prototype hero_human_model_correlated_v1 snapshot pane 140 60 footer
target/debug/ploke-dev --prototype hero_human_model_correlated_v1 snapshot anim 140 60 bridge 0,250,500,1000,1500
target/debug/ploke-dev --prototype hero_human_model_correlated_v1 snapshot anim 140 60 human 0,250,500,1000,1500
target/debug/ploke-dev --prototype hero_human_model_correlated_v1 snapshot anim 140 60 model 0,250,500,1000,1500
target/debug/ploke-dev --prototype hero_human_model_correlated_v1 snapshot anim 140 60 proof 0,250,500,1000,1500
```

The first snapshot attempt was blocked by an unrelated compile error in `hero_model_context_budget_v1`. After the requested 30 second retry, the snapshot command succeeded.

## General UX Review

This is a stronger version of the earlier human/model concept because the two panes now attempt to describe the same implementation surface. The bridge copy is readable and the main metaphor is immediately understandable: humans read files; models benefit from graph relationships. That is a useful landing-page idea and a useful follow-up explanation section.

The current execution is not ready for approval. The main visual problem is that the page has a large amount of unused vertical space while important text wraps or clips. The human pane wraps several tree item descriptions onto standalone lines without indentation, which breaks the file-tree illusion. The model pane is readable but too list-like; it does not yet feel like a graph or a meaningfully correlated view. The proof strip is present and stable, but it clips the model label and failure word, and the success bar/count relationship is visually awkward.

The animation is safe but subtle. The bridge, human, and proof panes are effectively static. The model pane changes the `active neighborhood` line over time, which is readable and does not damage comprehension, but the motion is too minor to create much product-demo value.

## Role Fit

Landing hero:

- Good candidate after revision. The metaphor is strong enough for a first screen, but the current layout needs more visual confidence and better proof polish.

Product explanation:

- Strong fit. This may be the best role for the concept because it can spend more time comparing a file tree and graph neighborhood.

Proof:

- Medium fit. Proof exists, but it currently feels attached rather than integrated into the human/model comparison.

Demo:

- Weak in current form. The active-neighborhood animation is not enough to feel like a demo.

Transition:

- Not the right role. This is explanatory, not atmospheric.

## Target Audience Review

Rust developers:

- The concept is likely compelling. A Rust developer can understand the repo tree, `render()`, `pane_rect()`, `contracts.rs`, and graph-neighborhood language quickly.
- The current tree wrapping hurts credibility because the file tree no longer looks like a clean terminal artifact.
- The model pane should look more like relationships between symbols, not just a table of labels.

Non-technical investors/operators:

- The bridge sentence is helpful: it explains the value without compiler jargon.
- The two-pane comparison is understandable, but the dense code labels may still read as implementation detail rather than business value.
- The proof score is visible, but clipped text makes it feel less polished.

Commercial evaluators:

- The page communicates technical seriousness and keeps proof visible.
- License/contact routing is not prominent beyond the nav/footer. That is acceptable for a concept page, but a commercial landing hero would need a clearer path.
- The eval proof needs less clipping and a clearer batch/model presentation to feel auditable.

## Snapshot Issues

- Human pane wraps descriptive lines outside the tree indentation, e.g. `shared snapshot`, `stable snapshot panes`, `person reads it`, and `targets isolated and cheap`.
- Model pane has too much dead space and too little graph shape. It reads as a static list more than a model-facing graph.
- Proof pane clips `8 solved / 6 faile`.
- Proof pane clips or truncates the model name to `alibaba/qwen/qwen3.6-p`.
- The success bar is long, but the trailing `8` feels detached from the label `success / 6 failed`.
- At 140x60, the main two-column region is very tall relative to its content.
- Animation is safe, but only the model pane visibly changes, and only by swapping one line of text.

## Approval Recommendation

Recommendation: `revise`.

Reason: approve the concept direction, but not the current implementation. It successfully avoids the earlier pitfalls of text corruption and random noise, and the human/model framing is one of the clearest product explanations. However, the current page has enough wrapping, clipping, dead space, and weak graph visualization that it should not be promoted or used as a serious candidate without another pass.

## Follow-Up Requests

- Shorten or restructure human-pane rows so file-tree descriptions do not wrap outside indentation.
- Make the model pane visually graph-like: centered active symbol, callers/callees/tests/types around it, and explicit correspondence to highlighted human tree rows.
- Integrate the proof with the comparison. For example, show the active graph neighborhood feeding the eval score rather than placing proof as a generic footer strip.
- Fix proof clipping: shorten model label, use `8 pass / 6 fail`, or allocate wider columns.
- Reduce vertical dead space by adding a compact middle explanation, more graph content, or lowering the height of the main panes.
- Make animation show correlation, not just a changing line. Highlight the same symbol in the human pane and model pane across timestamps.

## Approval Request

Please approve one of these paths:

- Revise as a landing hero candidate by making the human/model panes visually correlated and proof-integrated.
- Reclassify as a product explanation section and relax the need for first-screen hero density.
- Park the prototype and reuse only the human/model framing in a different layout.
