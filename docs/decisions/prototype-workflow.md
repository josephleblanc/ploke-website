# Prototype Workflow

## Goal

Keep experimentation cheap without sacrificing render discipline or testability.

The website work in this crate should support two things at once:

- rapid visual exploration with low ceremony
- stable render and snapshot contracts that survive across experiments

## Workflow summary

- Treat each major design concept as a self-contained prototype file.
- Keep render contracts and snapshot tooling stable and shared.
- Prefer copying a prototype file to start a new concept rather than refactoring too early.
- Promote pieces into shared code only after they survive multiple prototypes with little change.

## Prototype shape

One prototype should usually live in one file.

That file can own:

- page composition
- layout math
- pane ids
- pane implementations
- local animation behavior
- local copy and one-off experiments

This is intentionally redundant. Early duplication is cheaper than premature abstraction.

## Stable shared layer

Keep these outside individual prototypes:

- pane render traits
- timed render traits for animation snapshots
- render context types
- snapshot/test harness
- shell chrome or theme helpers that are clearly shared

The snapshot harness must not depend on any one prototype design.

## Promotion rule

Do not move a piece into shared code just because it looks reusable.

Promote it only when it is:

- used in at least two prototypes, and
- reused with little or no conceptual change

Good candidates for promotion later:

- chart widgets that survive multiple concepts
- the outer `PLOKE` frame
- header and footer chrome
- theme tokens
- snapshot utilities

Keep these local longer:

- experimental copy
- prototype-specific layout math
- one-off interactions
- prototype-specific pane ids
- early animation treatments

## Snapshot-first iteration

Every prototype should be inspectable from the shell.

The baseline workflow is:

- render the full page at a fixed viewport
- render one pane in isolation using the rect it receives from the real page layout
- render sparse animation frames at a few timestamps for timed panes
- save review snapshots with `tee` into a dated `agent-runs/reviews/...` directory before drawing conclusions

Use a small fixed width matrix instead of improvising widths every run:

- wide desktop review: `140x60` for pane snapshots, `120x52` for body-surface snapshots
- laptop-tight review: `120x60` for pane snapshots
- mobile-portrait review: `80x80` for pane snapshots, then tighten further only if the layout already survives there

These are review buckets, not pixel-perfect device emulation. The point is to keep comparisons stable across passes and to make narrow-width regressions obvious early.

Current CLI shape:

- `cargo run -- snapshot full <width> <height>`
- `cargo run -- snapshot pane <width> <height> <pane-id>`
- `cargo run -- snapshot anim <width> <height> <pane-id> <ms,ms,ms>`

Examples:

- `cargo run -- snapshot full 100 52`
- `cargo run -- snapshot pane 100 32 proof-chart`
- `cargo run -- snapshot anim 100 32 proof-chart 0,250,500`

## Decision rule for new work

Use a new prototype when:

- the page concept changes materially
- the information hierarchy changes a lot
- you want to compare two genuinely different design directions
- the same visual idea is being tested in a different site role, such as landing hero, proof section, product explanation, demo, or transition

Stay inside one prototype when:

- you are swapping one or two panes
- you are revising layout within the same overall concept
- you are testing local visual alternatives

Before starting a new concept batch, classify each idea using [`site-role-framing.md`](/home/brasides/code/ploke-dev/docs/decisions/site-role-framing.md). A section prototype can be more explanatory or experimental than a landing hero, but it still needs readable proof, stable actions, and measurable performance.

## Naming guidance

Use copy-friendly names.

Examples:

- `dashboard_hero_v1`
- `dashboard_hero_dense`
- `dashboard_hero_wide_strip`
- `proof_strip_v1`

The point is to make experimentation easy to branch and easy to revisit.
