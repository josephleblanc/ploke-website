# Review: `hero_graph_neighborhood_v1`

Prototype:

- `hero_graph_neighborhood_v1`

Snapshot captures:

- Full page: [`hero_graph_neighborhood_v1.full.140x60.txt`](/home/brasides/code/ploke-dev/agent-runs/concept-batch/20260410-203542/revisions/20260410-first-wave/snapshots/hero_graph_neighborhood_v1.full.140x60.txt)
- Animation: [`hero_graph_neighborhood_v1.focus.anim.txt`](/home/brasides/code/ploke-dev/agent-runs/concept-batch/20260410-203542/revisions/20260410-first-wave/snapshots/hero_graph_neighborhood_v1.focus.anim.txt)

Note:

- The prototype does not expose a `graph` pane id. The moving graph state is in `focus`, so that is the pane I reviewed.

## General Review

This is a strong revision. The concept now reads clearly as a graph-neighborhood product story rather than a generic terminal dashboard. The headline is specific, the nav is intact, and the proof panel is readable immediately.

The biggest improvement is that the center pane finally feels like the conceptual anchor. The graph neighborhood framing is legible, and the surrounding callers/callees/proof rails support the product claim instead of fighting it.

The remaining weakness is motion and density. The full page still leaves a lot of unused vertical space in the central area, so the hero feels a little too airy for a landing screen. More importantly, the animation only changes the phase labels. The visual graph itself does not materially change, so the motion reads as status text rather than a meaningful graph interaction.

## Audience Fit

Rust developers:

- Good fit.
- `collect_neighborhood()`, `callers`, `tests`, `callees`, `types`, and `modules` are concrete enough to feel real.
- They will still want the graph itself to react more visibly to the phase changes.

Non-technical investors:

- Medium fit.
- The page now communicates “graph neighborhood” quickly, but the plain-English value claim could be sharper.
- The current motion is not yet strong enough to create the kind of immediate “this is impressive” reaction you want from a non-technical viewer.

Commercial/license prospects:

- Good fit.
- Proof is visible, the product is clearly serious, and the contact/license routes remain present.
- This is credible enough to keep someone reading, but it would benefit from denser evidence in the proof rail.

## Specific Issues

- The animation in [`hero_graph_neighborhood_v1.focus.anim.txt`](/home/brasides/code/ploke-dev/agent-runs/concept-batch/20260410-203542/revisions/20260410-first-wave/snapshots/hero_graph_neighborhood_v1.focus.anim.txt) only changes the `phase` text. The graph artifact itself does not visibly shift.
- The full-page snapshot in [`hero_graph_neighborhood_v1.full.140x60.txt`](/home/brasides/code/ploke-dev/agent-runs/concept-batch/20260410-203542/revisions/20260410-first-wave/snapshots/hero_graph_neighborhood_v1.full.140x60.txt) still has a lot of dead vertical space under the main graph.
- The proof rail is readable, but it is not yet strongly tied to the selected neighborhood beyond labels.

## Recommendation

`revise`

Next changes:

- Make the phase change visibly alter the center graph, not just the label.
- Use the remaining vertical space for selected-instance detail or a more explicit proof/eval tie-in.
- Add one sharper plain-English claim for non-technical readers near the top.
