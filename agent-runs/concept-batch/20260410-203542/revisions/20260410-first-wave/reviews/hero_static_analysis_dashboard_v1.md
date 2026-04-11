# hero_static_analysis_dashboard_v1 Review

Reviewer: UX sub-agent

Snapshot commands:

- `cargo run -- --prototype hero_static_analysis_dashboard_v1 snapshot full 140 60 | tee agent-runs/concept-batch/20260410-203542/revisions/20260410-first-wave/snapshots/hero_static_analysis_dashboard_v1.full.140x60.txt`
- `cargo run -- --prototype hero_static_analysis_dashboard_v1 snapshot pane 140 60 syntax-tree | tee agent-runs/concept-batch/20260410-203542/revisions/20260410-first-wave/snapshots/hero_static_analysis_dashboard_v1.syntax-tree.txt`
- `cargo run -- --prototype hero_static_analysis_dashboard_v1 snapshot pane 140 60 eval-result | tee agent-runs/concept-batch/20260410-203542/revisions/20260410-first-wave/snapshots/hero_static_analysis_dashboard_v1.eval-result.txt`

Note: `dashboard` and `proof` are not valid pane ids for this prototype; the actual pane ids are `syntax-tree` and `eval-result`.

## General UX Review

This is a credible proof-first page. It avoids the batch's failure modes: no noise field, no decorative filler, no corrupted proof text, and no obvious interaction gimmick. The full-page snapshot reads like an auditable technical artifact.

The remaining weakness is hierarchy. The page is still more like a dense dashboard than a landing hero, and the top-level claim is not yet strong enough to carry the first screen by itself. The `syntax-tree` pane also still wraps the `hero_static_` / `analysis_dashboard_v1.rs` path, which breaks the tree shape.

The `eval-result` pane is the strongest part. It shows real pass/fail balance, surfaces failures honestly, and uses the selected-instance space well enough to feel like evidence rather than marketing.

## Role Fit

Landing hero:

- `revise`. It is credible, but not focal enough.

Product explanation:

- `approve as a section with tightening`. The syntax tree, symbol, call graph, model context, and proof rail do explain the product model.

Proof section:

- `approve`. This is where the concept is strongest.

Demo:

- weak fit. It is mostly static, which is fine for proof but not for a wow-first hero.

## Target Audience Review

Rust developers:

- Strong fit. The static-analysis framing, `hero.json` proof source, and call-graph/model-context language feel technically grounded.
- The remaining wrap in `syntax-tree` is the main quality issue here.

Non-technical investors:

- Moderate fit. The page signals that the system is real and evidence-backed, but the headline needs to say more plainly why the numbers matter.

Commercial/license prospects:

- Strong fit. The footer and proof rail make the licensing posture and auditability obvious enough to keep reading.

## Approval Recommendation

`revise`

## Next Changes

- Fix the `syntax-tree` wrapping so the tree shape stays intact at 140 width.
- Add one stronger top-line claim that explains the product value in plain language.
- If this stays a proof section, keep the current restraint and use any extra space for more selected instances or tighter evidence grouping.
