# Handoff: Structure Reset

Date: `2026-04-11`

## Current Objective

Reset the Ploke website prototyping workflow away from broad visual concept batches and toward a simple one-page structure first. The immediate goal is to establish the outer shell, scrolling page sections, header/footer behavior, and section roles before designing detailed content inside each section.

## Why We Reset

The previous concept/revision batch produced mostly bad visual outcomes. The process over-optimized for reviewer checklists, semantic labels, proof density, and sub-agent completion instead of first-impression quality.

Specific failures to avoid:

- Flashing/highlight animations that read as broken terminal selection.
- ASCII art or “terminal aesthetic” that looks decorative, malformed, or unserious.
- Calling every prototype a `hero_*` even when it is really a follow-up section, proof section, transition, or visual study.
- Dense vertical panel layouts before the overall page structure is working.
- Reviewer feedback that says `revise` when the correct answer is a hard visual rejection.

Useful conclusion:

- The terminal aesthetic should mean precise, stable, high-signal interface design. It should not mean fake dashboards, random boxes, ASCII illustrations, or flickering backgrounds.

## New Prototype

Added a fresh structural prototype:

- `src/ui/prototypes/page_sections_v1.rs`
- Registered in `src/ui/prototypes/mod.rs`
- Added to the browser index in `index.html`

Open locally:

```text
http://localhost:8080/?prototype=page_sections_v1
```

The root index also links it:

```text
http://localhost:8080/
```

Current section placeholders:

- `hero`: hero landing
- `demo`: product demo
- `explanation`: explanation
- `evals`: evals
- `cta`: call to action
- `more-info`: more info

Current interaction:

- Mouse wheel scroll
- `j` / `k`
- `PgUp` / `PgDn`
- `g` / `G`

Current pane ids:

- `header`
- `body`
- `footer`
- `hero`
- `demo`
- `explanation`
- `evals`
- `cta`
- `more-info`

Snapshot examples:

```sh
cargo run -- --prototype page_sections_v1 snapshot full 140 60
cargo run -- --prototype page_sections_v1 snapshot pane 140 60 hero
cargo run -- --prototype page_sections_v1 snapshot pane 140 60 evals
```

## Verification Status

Passed:

```sh
cargo fmt --all
cargo check
```

Known warnings remain from older prototypes and are not caused by `page_sections_v1`:

- Unused `instances_total` in `hero_human_model_correlated_v1.rs`
- Unused `instances_total` in `hero_human_model_v1.rs`
- Unused constants/fields/methods in `hero_llm_session_playback_v1.rs`

## Recommended Next Step

Continue from `page_sections_v1`, not from the failed concept batch.

Recommended next work:

1. Tune the page structure only.
   - Section heights.
   - Header/footer behavior.
   - Whether section boundaries should be explicit, subtle, or blended.
   - Scroll feel.

2. Decide the section taxonomy.
   - `hero_*` should only mean first-screen candidates.
   - `section_*` should mean explanatory/proof/CTA sections.
   - `study_*` should mean isolated visual/component studies.
   - Avoid using `hero_*` for dashboards, proof panels, or transition effects.

3. Only after the structure feels acceptable, design content for one section at a time.
   - Start with the hero landing or product demo.
   - Do not use broad sub-agent batches for freeform visual design.
   - Use small changes, print snapshots, then judge.

## Workflow Rules Going Forward

- Add a checkpoint commit or archive copy before any new large experiment. The repo currently has no commits, so `git restore` cannot recover earlier states.
- For visual review, add a first-pass taste veto:
  - If it looks broken, amateur, noisy, or embarrassing in the first few seconds, stop and reject the visual direction.
  - Do not continue to checklist review.
- Require reviewers to cite exact snapshot files captured with `tee` when doing formal UI review.
- Do not let sub-agents invent broad visual metaphors.
- Prefer one bounded implementation task at a time.
- Keep proof/eval content stable and readable; do not animate proof unless the animation directly improves comprehension.
- Avoid full-row/background flashing unless it represents a deliberate terminal state such as focus or selection.
- Avoid ASCII art unless it is clearly functional and high quality.

## Relevant Prior Art From Failed Batch

Potentially salvageable ideas:

- `hero_symbol_lookup_v1`: concrete product story, not immediately repellent. Could inspire a future product demo or hero, but should not be copied directly without cleanup.
- `hero_context_diff_v1`: useful comparison idea, but better as an explanation section than a hero.

Rejected or quarantined directions:

- `hero_graph_neighborhood_v1`: current animation language is actively bad.
- `hero_codebase_satellite_v1`: malformed ASCII/map metaphor is not acceptable as a hero.
- `hero_static_analysis_dashboard_v1`: product framing is wrong; Ploke is not primarily a dashboard.

Approved only as a transition/atmosphere section:

- `section_black_box_opens_v1`

## Files Changed In This Reset

- `src/ui/prototypes/page_sections_v1.rs`
- `src/ui/prototypes/mod.rs`
- `index.html`
- `agent-runs/handoffs/20260411-structure-reset.md`
