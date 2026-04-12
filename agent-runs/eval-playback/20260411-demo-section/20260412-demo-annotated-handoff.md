# Handoff: Demo Section, Shared Inspector + Note Anchor Cleanup

Date: `2026-04-12`

## Current Objective

Continue refining the `02 / product demo` section as a staged, explanatory eval playback, while pushing both connector routing and inspector behavior toward shared website infra instead of demo-only hacks.

The current demo now:

- uses a curated staged sequence from the full local eval artifact
- keeps the interpreted row types `user`, `prompt`, `assistant`, `tool`
- uses a shared annotation graph / bind / route / paint pipeline
- binds connector sources to explicit anchor points inside the playback rows
- supports connector-style switching from the demo inspector
- supports note-level layout tuning from the demo inspector
- dims explanatory callout boxes until their anchor row appears
- reserves a real left-hand anchor lane inside each callout box instead of routing to `rect.x - 1`
- computes callout height from wrapped content instead of using a fixed `7`-row note box
- renders demo inspector rows through the shared inspector panel renderer
- allows the `demo` section to be selected by mouse for inspection again; the old click-to-clear workaround in `SiteApp` is gone

## Immediate Next Step

Keep working on the design/content pass, not data import plumbing:

1. Establish explicit target widths for demo review and tune against them.
   - the CLI snapshots at `140x60`, `120x60`, and `110x60` no longer clip the callout copy
   - the browser still appears to hit a narrower effective layout case, so the next pass should define concrete review widths instead of relying on one roomy snapshot

2. Revisit the replay content itself using the raw artifact.
   - current default playback is still a very curated `11`-row slice
   - the raw trace clearly contains stronger middle-arc material: `code_item_lookup`, edit attempts, patch application, cargo verification, and final readback
   - likely outcome: keep one shorter default replay and expose alternate replay variants in the inspector

3. Normalize tool-result text further.
   - request-side path shortening is already decent
   - completed `read_file`/tool rows can still leak host-specific path details through UI payload summaries in some cases
   - probably switch those summaries to `.ploke-eval` or repo-relative forms consistently

## Current State

Recent committed baseline:

- `484efce` `Refine annotated demo playback`
- `d490c31` `Refine demo connector layout controls`
- `c016c99` `Extract annotation graph routing`

This committed pass adds:

- reusable `Anchor::rect_edge` and `Anchor::offset` helpers in the shared annotation layer
- note-side anchor lanes inside callout boxes, with connector targets bound to those lanes
- dynamic callout heights based on wrapped title/body content, which fixes the visible box-text cutoff in CLI snapshots
- a shared `render_property_inspector` path used by both spacing inspectors and the demo inspector
- taller inspector panel sizing so multi-line property rows fit
- removal of the demo click/focus workaround that prevented selecting `section.demo` for inspection by mouse

Current outstanding design concern:

- the browser still seems to hit a narrower effective layout than the current CLI review baseline; next work should treat width targets as a first-class design constraint

## Active Files

Main implementation:

- `src/site/app.rs`
- `src/site/components/annotation.rs`
- `src/site/components/eval_playback.rs`
- `src/site/components/section.rs`
- `src/site/inspector.rs`

Supporting artifacts:

- `agent-runs/eval-playback/20260411-demo-section/demo-pane.anchor-layout-v9.140x60.txt`
- `agent-runs/eval-playback/20260411-demo-section/demo-pane.anchor-layout-step11-v10.140x60.txt`
- `agent-runs/eval-playback/20260411-demo-section/demo-inspector.shared-panel-v2.txt`

## Key Decisions In Flight

1. Treat the connector system as shared geometry/routing infra, not demo-specific drawing code.
2. Use a graph-transform shape:
   - annotation graph
   - bind semantic targets to anchors
   - route over geometry
   - paint with connector style
3. Keep the router geometry-only.
   - page/component code owns semantics and note rendering
4. The demo inspector should now follow the shared inspector structure rather than staying a bespoke panel.
   - broadening inspector coverage to more UI elements is still desired, but the demo should no longer be the special-case outlier
5. Keep the explanatory focus on Ploke-specific differences:
   - seeded prompt context
   - graph/context expansion
   - bounded verification
6. Prefer a shorter default `02 / product demo` and let it transition toward `03 / explanation`.
   - if a longer story is needed, use an alternate replay variant instead of bloating the default path

## Inspector / Input Notes

Demo inspector now has `8` properties:

- `copy`
- `line`
- `note`
- `x`
- `y`
- `width`
- `hint`
- `step`

Current route hint labels:

- `auto`
- `h-first`
- `v-first`
- `above`
- `below`

Important behavior notes:

- `step` now reflects the staged demo row count (`11` in the current sequence), not the full imported event count
- note tuning is stored in page state, not hard-coded in the section renderer
- demo inspector rendering now goes through the shared property-row renderer in `src/site/inspector.rs`
- demo section clicks should once again select the inspector target in the live app
- the inspector snapshot command for `section.demo` still renders the app shell + inspector view, not the demo pane alone

## Relevant Commands

Verification:

```sh
cargo fmt --all
cargo check
```

Useful snapshots:

```sh
cargo run -- --demo-step 10 snapshot pane 140 60 demo
cargo run -- snapshot inspect 140 60 section.demo 4
cargo run -- snapshot pane 140 60 demo
cargo run -- snapshot pane 120 60 demo
cargo run -- snapshot pane 110 60 demo
```

## Saved Snapshots

- `agent-runs/eval-playback/20260411-demo-section/demo-pane.anchor-layout-v9.140x60.txt`
- `agent-runs/eval-playback/20260411-demo-section/demo-pane.anchor-layout-step11-v10.140x60.txt`
- `agent-runs/eval-playback/20260411-demo-section/demo-inspector.shared-panel-v2.txt`

## Verification Status

Passing at handoff:

- `cargo fmt --all`
- `cargo check`

## Known Warnings / Blockers

- `src/site/app.rs` still has an existing unused `with_hero_preset` warning
- CLI snapshots no longer show callout text clipping, but the browser appears to hit a narrower effective case than the current CLI review baseline
- replay content is still hand-curated in `EvalPlaybackRun::demo_rows()` and should be revisited before calling the section structurally done

## Workflow Rules To Preserve

- Start from the full local eval record and transform/filter downward.
- Keep `data/evals/raw/` uncommitted.
- Save review snapshots with `tee` into the run directory.
- Treat layout iteration and semantic/tool-row refinement as separate passes.
- Prefer exposing layout controls in the inspector before doing more hard-coded chat-guided layout tweaks.
