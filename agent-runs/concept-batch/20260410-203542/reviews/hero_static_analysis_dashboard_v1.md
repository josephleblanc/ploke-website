# hero_static_analysis_dashboard_v1 Review

Reviewer: UX sub-agent

Snapshot commands:

- `cargo run -- --prototype hero_static_analysis_dashboard_v1 snapshot full 140 60`
- `cargo run -- --prototype hero_static_analysis_dashboard_v1 snapshot pane 140 60 header`
- `cargo run -- --prototype hero_static_analysis_dashboard_v1 snapshot pane 140 60 syntax-tree`
- `cargo run -- --prototype hero_static_analysis_dashboard_v1 snapshot pane 140 60 symbol-table`
- `cargo run -- --prototype hero_static_analysis_dashboard_v1 snapshot pane 140 60 call-graph`
- `cargo run -- --prototype hero_static_analysis_dashboard_v1 snapshot pane 140 60 model-context`
- `cargo run -- --prototype hero_static_analysis_dashboard_v1 snapshot pane 140 60 eval-result`
- `cargo run -- --prototype hero_static_analysis_dashboard_v1 snapshot pane 140 60 footer`
- `cargo run -- --prototype hero_static_analysis_dashboard_v1 snapshot anim 140 60 eval-result 0,250,500,1000,1500`
- `cargo run -- --prototype hero_static_analysis_dashboard_v1 snapshot anim 140 60 call-graph 0,250,500,1000,1500`

## General UX Review

This is one of the more credible concepts in the batch. It avoids the known failure modes: no unreadable noise, no text corruption, no CPU-heavy visual field, and no meaningless atmospheric animation. The page reads like a serious technical artifact rather than a generic marketing screen.

The core issue is that it currently feels like a static diagnostics dashboard, not a compelling hero. At 140x60, the layout has a lot of vertical dead space, especially in `symbol-table`, `model-context`, and `eval-result`. The dashboard gives useful evidence, but it does not yet have a strong first-impression focal point.

The proof pane is readable and useful, but it is visually treated as just another dashboard panel. If this is intended as a landing hero, the eval result needs stronger hierarchy. If this is intended as a proof/commercial section, the calmer dashboard tone works better.

## Role Fit

Landing hero:

- `revise`. It is credible and clear, but not memorable enough yet. It needs a stronger central artifact or headline treatment before it can be the first screen.

Product explanation:

- `revise / possible approve after tightening`. The syntax tree, symbol table, call graph, and model context panes do explain the product model, but they need stronger relationships between panes.

Proof section:

- `approve with revisions`. The eval result is readable and grounded in snapshot data. It should show more selected instances or use the blank area for a better proof visualization.

Demo:

- weak fit. It is mostly static and does not show Ploke in motion.

Transition:

- weak fit. It is too information-dense and practical to serve as atmosphere.

## Target Audience Review

Rust developers:

- Likely positive on credibility. The static-analysis framing, syntax tree, call graph, pane isolation, and snapshot references feel technically grounded.
- Risk: the page currently references the website prototype internals more than Ploke's actual code graph value. It may read as a demo of the website renderer instead of Ploke the product.

Non-technical investors/operators:

- Medium. They can see that there is a technical system and a proof number, but the screen may feel too much like an internal engineering tool.
- The page needs a plain-language claim near the top explaining why syntax/call/model context improves LLM-human collaboration.

Commercial evaluators:

- Stronger than most concepts. The evidence-backed, auditable framing is appropriate for buyers who care about licensing and trust.
- The footer is clear enough, but the license/contact route should be more visually intentional if this becomes a commercial proof section.

## Snapshot Issues

- `syntax-tree` wraps `hero_static_analysis_dashboard_v1.rs` onto its own line, breaking the tree structure.
- `call-graph` wraps multiple right-hand labels, making the arrows less clean.
- `symbol-table` has substantial empty vertical space after the first 10 lines.
- `model-context` has substantial empty vertical space after the first 8 lines.
- `eval-result` has substantial empty vertical space after the first 15 lines.
- The proof pane shows only four selected passing instances; failures are not surfaced in the visible list, which weakens honesty and auditability.
- The page has no visible motion across sampled animation frames for `eval-result` or `call-graph`. This is acceptable for a static proof page but weak for a hero.
- The dashboard lacks a dominant focal point; all panes have similar visual weight.

## Approval Recommendation

Recommendation: `revise`.

Reason:

The concept is credible and avoids the known pitfalls, but it is not ready for approval as a landing hero. It is better categorized as a proof/commercial evidence section or a serious product-explanation section. The next pass should reduce dead space, strengthen the eval proof, and make the panes feel like parts of one code-graph pipeline rather than adjacent static panels.

## Follow-Up Requests

- Add a stronger top-level claim that explains the value in one sentence.
- Make the eval result more visually dominant or move it into a wider proof strip.
- Use the empty vertical space for more selected instances, including failures.
- Tighten `syntax-tree` so file paths do not break the tree structure.
- Tighten `call-graph` labels so arrows remain visually intact.
- Add visible relationships between panes, such as highlighting one symbol through syntax tree, symbol table, call graph, model context, and eval proof.
- If used as a hero, add one restrained animation tied to product state, such as a symbol moving through the analysis pipeline.
- If used as a proof section, keep it mostly static but make the evidence denser and more audit-oriented.
