# Handoff: Product Demo Done For Now, Move To Explanation

Date: `2026-04-12`

## Current Objective

Treat `02 / product demo` as good for now and start the next pass on `03 / explanation`.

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
- uses the settled note `y` defaults the user requested:
  - note `0` -> `0`
  - note `1` -> `3`
  - note `2` -> `4`

## Immediate Next Step

Begin `03 / explanation` as the next self-contained section pass.

Likely starting direction:

1. Use the `hero_code_graph_cathedral_v1` center graph animation as the visual seed.
2. Make it larger and section-scaled instead of hero-scaled.
3. Replace decorative/made-up graph motion with a graph that reads as an actual code graph or neighborhood expansion.
4. Keep the explanation specific to Ploke:
   - native Rust parsing
   - structural graph traversal
   - why this is stronger than flat file stuffing or grep-heavy context assembly

Do not reopen demo infra unless the explanation pass exposes a transition problem between sections.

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

- the explanation section still needs a concrete production implementation; the strongest prior reference is the cathedral-style center graph, but it should become more semantically legible in this new role

## Active Files

Main implementation:

- `src/site/components/section.rs`
- `src/ui/prototypes/hero_code_graph_cathedral_v1.rs`
- `src/ui/prototypes/page_sections_v1.rs`
- `docs/decisions/site-role-framing.md`

Supporting artifacts:

- `agent-runs/eval-playback/20260411-demo-section/demo-pane.note-y-pass.140x60.txt`
- `docs/concepts/reviews/hero-prototype-ui-review.md`
- `docs/decisions/site-role-framing.md`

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
6. `02 / product demo` can stay short if it hands off cleanly into a stronger `03 / explanation` section.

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
cargo check
```

Useful snapshots:

```sh
cargo run -- snapshot pane 140 60 demo
cargo run -- snapshot pane 140 60 explanation
```

## Saved Snapshots

- `agent-runs/eval-playback/20260411-demo-section/demo-pane.note-y-pass.140x60.txt`

## Verification Status

Passing at handoff:

- `cargo check`
- `cargo run -- snapshot pane 140 60 demo | tee agent-runs/eval-playback/20260411-demo-section/demo-pane.note-y-pass.140x60.txt`

## Known Warnings / Blockers

- `src/site/app.rs` still has an existing unused `with_hero_preset` warning
- the explanation section has not been built yet in production-site form
- if the next section borrows the cathedral motion, it needs a more literal graph/data model than the original atmospheric hero treatment

## Workflow Rules To Preserve

- Start from the full local eval record and transform/filter downward.
- Keep `data/evals/raw/` uncommitted.
- Save review snapshots with `tee` into the run directory.
- Treat major design directions as self-contained prototype files before promoting shared abstractions.
- Prefer moving forward into `03 / explanation` rather than reopening `02 / product demo` unless a clear regression appears.
