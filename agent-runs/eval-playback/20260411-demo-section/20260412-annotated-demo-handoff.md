# Handoff: Eval Playback Demo, Annotated Layout Next

Date: `2026-04-12`

## Current Objective

Continue shaping the `02 / product demo` section toward the explanatory, non-animated eval playback layout.

The demo now starts from the full raw `145`-event eval artifact, derives a local normalized/display timeline, and renders:

- a left-side stepped event rail
- right-side explanatory callout boxes
- inspector-selectable copy variants for the demo narrative

This is the right structural direction for option `3`, but it still needs one more cleanup pass before commit.

## Immediate Next Step

Refine the annotated layout before committing it.

Highest-value next changes:

1. Reduce duplicate message rows in the left rail.
   - Assistant and user message updates still repeat too often.
   - The next pass should collapse or suppress repeated identical visible states.

2. Make tool result rows consistently compact.
   - One tool completion row still leaks a large JSON preview.
   - Tool/tool-message rows should summarize to short result descriptions.

3. Tighten the right-side explanation boxes.
   - Current version uses 4 medium-strength boxes.
   - Likely improve by collapsing to 3 stronger contrast points.

4. After that, save a fresh snapshot and commit the annotated layout pass.

## Current State

Committed baseline before this uncommitted pass:

- `1eecd9f` `Ignore local ploke symlink`
- `0ff8e45` `Add inspectable hero landing variants`
- `6ed28d3` `Add eval playback import model`
- `f44737d` `Render eval playback demo section`
- `0164f07` `Refine eval playback demo controls`

Current uncommitted work is the annotated layout iteration for the `demo` section.

## Active Files

Main implementation:

- `src/site/components/eval_playback.rs`
- `src/site/components/section.rs`
- `src/site/pages/home.rs`
- `src/site/app.rs`
- `src/main.rs`
- `src/ui/input.rs`

Supporting review/context:

- `agent-runs/eval-playback/20260411-demo-section/ploke-tool-summary.md`
- `agent-runs/eval-playback/20260411-demo-section/demo-pane.annotated-layout.140x60.txt`
- `agent-runs/eval-playback/20260411-demo-section/demo-pane.normalized.140x60.txt`
- `agent-runs/eval-playback/20260411-demo-section/demo-section-inspector.copy.txt`

## Key Design Decisions In Flight

1. Do not import `ploke-tui` or large Ploke crates into the website.
   - We mirrored the semantics locally with a small enum-based display model.

2. The demo should explain the difference from the expected baseline workflow.
   - Not “agents read files and run checks.”
   - Instead: structured code-item resolution, graph expansion, structure-aware edits, bounded verification.

3. Copy should be swappable from the inspector.
   - The `demo` section now has a `copy` inspector property with multiple variants.

4. The left rail should stay grounded in the real eval record.
   - Explanatory boxes are interpretation layered on top, not synthetic fake output.

## Relevant Commands

Verification:

```sh
cargo fmt --all
cargo check
cargo test
```

Useful snapshots:

```sh
cargo run -- snapshot pane 140 60 demo
cargo run -- snapshot inspect 140 60 section.demo 0
```

## Saved Snapshots

- `agent-runs/eval-playback/20260411-demo-section/demo-pane.140x60.txt`
- `agent-runs/eval-playback/20260411-demo-section/demo-pane.full-artifact.140x60.txt`
- `agent-runs/eval-playback/20260411-demo-section/demo-pane.manual-step.140x60.txt`
- `agent-runs/eval-playback/20260411-demo-section/demo-pane.normalized.140x60.txt`
- `agent-runs/eval-playback/20260411-demo-section/demo-pane.annotated-layout.140x60.txt`
- `agent-runs/eval-playback/20260411-demo-section/demo-section-inspector.copy.txt`

## Verification Status

Passing during this run:

- `cargo fmt --all`
- `cargo check`
- `cargo test` (15 passed)

Latest annotated-layout verification confirmed:

- `cargo check`

## Notes On Raw Artifact / Semantics

The full local raw record is:

- `data/evals/raw/ripgrep-2209-agent-turn-summary.json`

Observed important semantic detail:

- tool requests can appear before the visible assistant `Completed` message event
- but the assistant content may already exist in earlier debug commands like `UpdateMessage`

So the current local display model parses some debug commands into higher-level message rows. This is necessary for legible playback.

## Workflow Rules To Preserve

- Start from the full record and filter/transform down. Do not regress to a tiny synthetic subset.
- Keep `agent-runs` snapshots saved with `tee` when evaluating UI iterations.
- Keep `data/evals/raw/` uncommitted for now.
- Use the production site / multi-surface path, not the older prototype-only flow.
- Keep copy variants easy to swap from the inspector.

