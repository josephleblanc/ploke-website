# Handoff: Demo Section Site Push

Date: `2026-04-13`

## Current Objective

Finish a coherent framing/layout pass on the production site before starting a dedicated animation pass.

The active website work is now:

- keep `03 / explanation` in its editorial/product-facing form
- salvage `05 / call to action` into one credible closing composition
- keep the rest of the page coherent enough to ship
- defer deeper debug/infrastructure work unless it blocks visible progress

## Immediate Next Step

Use the new CTA stateful snapshots to pick one family, then refine the page around it.

Recommended order:

1. compare the CTA layout snapshots
2. choose one base family: `menu`, `rail`, or `launcher`
3. refine copy hierarchy and spacing around that one family
4. do a page-level framing pass across explanation/evals/cta
5. only then move to animation/polish

## Current State

### Explanation section

`03 / explanation` has been restored to the intended 5-section left-panel version.

Key file:

- [src/site/components/explanation_graph.rs](/home/brasides/code/ploke-dev/src/site/components/explanation_graph.rs)

Reference snapshot:

- [explanation-pane.restored-five-sections.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/explanation-pane.restored-five-sections.140x60.txt)

Important context:

- the later 3-bullet explanation summary was not introduced by the latest CTA salvage
- that state was already present in `explanation_graph.rs`
- this turn restored the earlier 5-section editorial summary directly

### CTA section

`05 / call to action` now has working inspector/state plumbing again, and the broken round-3 compare problem is fixed.

Key files:

- [src/site/components/section.rs](/home/brasides/code/ploke-dev/src/site/components/section.rs)
- [src/main.rs](/home/brasides/code/ploke-dev/src/main.rs)
- [src/site/app.rs](/home/brasides/code/ploke-dev/src/site/app.rs)
- [src/site/pages/home.rs](/home/brasides/code/ploke-dev/src/site/pages/home.rs)

CTA state now supports:

- `layout_variant`
- `copy_variant`
- `footer_variant`

The current layout families are genuinely different again:

- `menu`
- `rail`
- `launcher`

Useful snapshots:

- [cta-pane.layout-menu.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/cta-pane.layout-menu.140x60.txt)
- [cta-pane.layout-rail.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/cta-pane.layout-rail.140x60.txt)
- [cta-pane.layout-launcher.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/cta-pane.layout-launcher.140x60.txt)
- [cta-pane.copy-business-launcher.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/cta-pane.copy-business-launcher.140x60.txt)

Important context:

- earlier `cta-inspector.round3.*` artifacts were misleading
- they only changed inspector-property focus, not actual CTA state values
- snapshot support for real CTA state values was added this turn

## Verification Status

Verified this turn:

- `cargo check`
- explanation snapshot after summary restore
- CTA pane snapshots for real layout/copy/footer combinations

## Known Warnings / Blockers

- CTA is inspectable and comparable again, but still needs taste-level refinement
- explanation restore currently leaves warning-only cleanup:
  - unused `state` arg in `render_explanation_summary(...)`
  - non-`dev-ui` artifact metric fields currently unused
- unrelated dirty worktree items still exist:
  - `.gitignore`
  - `src/bin/extract_graph_snapshots.rs`
  - graph artifact JSON files
  - assessment docs / README updates
- do not confuse those unrelated changes with the website framing work

## Workflow Rules

- Use pane snapshots to judge layout families; do not trust inspector-property snapshots alone.
- Prefer narrowing CTA to one chosen family over keeping multiple half-good families alive.
- Keep explanation/editorial framing intact while refining the rest of the page.
- Treat the next pass as framing/coherence, not animation or micro-interaction work.
