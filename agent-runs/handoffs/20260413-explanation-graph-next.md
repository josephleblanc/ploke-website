# Handoff: Site Framing Pass

Date: `2026-04-13`

## Current Objective

Get the production site into a coherent, finalized framing/layout state before starting an animation-focused pass.

The immediate emphasis is no longer input debugging. It is:

- stabilize section framing and copy shape
- make `03 / explanation` and `05 / call to action` read coherently in the page
- keep the site shippable under time pressure
- defer deeper interaction/debugging work unless it blocks visible progress

## Immediate Next Step

Resume with a reframing-focused pass.

Recommended order:

1. review the current CTA layout variants from the new stateful snapshots
2. pick one CTA family to refine instead of keeping 3 equal candidates alive
3. do a page-level framing pass so `03 / explanation`, `04 / evals`, and `05 / call to action` feel like one story
4. only after the page feels coherent, start an animation/polish pass

## Current State

### Explanation

`03 / explanation` is back in the intended editorial shape:

- the left panel has been restored to the earlier 5-section version
- the graph pane remains artifact-backed and cathedral-styled
- the `dev-ui` footer/debug strip remains hidden in normal prod flow

Key file:

- [src/site/components/explanation_graph.rs](/home/brasides/code/ploke-dev/src/site/components/explanation_graph.rs)

Reference snapshot:

- [explanation-pane.restored-five-sections.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/explanation-pane.restored-five-sections.140x60.txt)

Important note:

- the explanation regression to the later 3-bullet summary was real
- it was not caused by the latest CTA salvage
- it came from the current `explanation_graph.rs` state already present before this turn

### CTA

`05 / call to action` is now salvageable again:

- CTA inspector plumbing still works
- CTA layout families are now genuinely different again
- stateful CTA snapshots now work, so variants can be compared honestly

Key files:

- [src/site/components/section.rs](/home/brasides/code/ploke-dev/src/site/components/section.rs)
- [src/main.rs](/home/brasides/code/ploke-dev/src/main.rs)
- [src/site/app.rs](/home/brasides/code/ploke-dev/src/site/app.rs)
- [src/site/pages/home.rs](/home/brasides/code/ploke-dev/src/site/pages/home.rs)

Current CTA families:

- `menu`
- `rail`
- `launcher`

Useful CTA comparison snapshots:

- [cta-pane.layout-menu.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/cta-pane.layout-menu.140x60.txt)
- [cta-pane.layout-rail.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/cta-pane.layout-rail.140x60.txt)
- [cta-pane.layout-launcher.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/cta-pane.layout-launcher.140x60.txt)
- [cta-pane.copy-business-launcher.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/cta-pane.copy-business-launcher.140x60.txt)

Important note:

- the earlier “round3” CTA artifacts were misleading because they only changed inspector-property focus, not actual CTA state values
- that has now been fixed in the snapshot path

## Verification Status

Verified this turn:

- `cargo check`
- explanation pane snapshot after restoring the 5-section summary
- CTA pane snapshots for real `layout/copy/footer` state values

Latest useful artifacts:

- [explanation-pane.restored-five-sections.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/explanation-pane.restored-five-sections.140x60.txt)
- [cta-pane.layout-menu.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/cta-pane.layout-menu.140x60.txt)
- [cta-pane.layout-rail.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/cta-pane.layout-rail.140x60.txt)
- [cta-pane.layout-launcher.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/cta-pane.layout-launcher.140x60.txt)

## Known Warnings / Blockers

- CTA is compareable again, but not yet “good”
- explanation summary restore introduced only warning-level cleanup needs:
  - unused `state` arg in `render_explanation_summary(...)`
  - dormant artifact metric fields now unused in non-`dev-ui` flow
- unrelated extractor/artifact worktree changes are still present and were left alone
- live browser input/debugging remains deferred unless it blocks the framing pass

## Workflow Rules

- Do not reopen the browser-input rabbit hole unless it is blocking visible site progress.
- Prefer page-level framing coherence over adding new controls or new effects.
- Use pane snapshots to compare section compositions before judging them.
- Keep CTA variant exploration honest by snapshotting real state values, not just inspector focus.
- After the framing pass feels coherent, the next dedicated phase should be animation/polish, not more structural churn.
