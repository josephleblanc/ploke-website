# Review: `hero_human_model_correlated_v1`

Reviewer: UX snapshot agent

Snapshot captures:

- `[hero_human_model_correlated_v1.full.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/concept-batch/20260410-203542/revisions/20260410-first-wave/snapshots/hero_human_model_correlated_v1.full.140x60.txt)`
- `[hero_human_model_correlated_v1.human.anim.txt](/home/brasides/code/ploke-dev/agent-runs/concept-batch/20260410-203542/revisions/20260410-first-wave/snapshots/hero_human_model_correlated_v1.human.anim.txt)`
- `[hero_human_model_correlated_v1.model.anim.txt](/home/brasides/code/ploke-dev/agent-runs/concept-batch/20260410-203542/revisions/20260410-first-wave/snapshots/hero_human_model_correlated_v1.model.anim.txt)`

## General Review

This is a real improvement over the prior pass. The human pane now stays compact, the model pane reads more like structural context than a flat list, and the proof strip is readable at 140x60. The page now communicates the core idea cleanly: the same repo can be seen as source-tree anatomy on one side and graph neighborhood on the other.

The remaining problem is that the model side still does not feel dynamic enough. The animation only changes the `active neighborhood` line, so the movement is understandable but small. The page also still has a lot of empty vertical area, which makes the comparison feel lighter than the concept deserves. Proof is visible, but it still sits below the fold of the main comparison rather than participating in it.

## Audience Fit

Terminal-native Rust developers:

- Good fit. The file tree, `render()`, `pane_rect()`, `tree_rows()`, and `graph_nodes()` references are concrete and credible.
- The remaining gap is the model pane needs more obvious graph shape so it feels like a real code graph, not just symbolic labels around a center.

Non-technical investors:

- Medium fit. The bridge copy explains the value, but the page still leans on implementation detail.
- A sharper top-line claim and more visible correlation between panes would make the benefit easier to grasp quickly.

Commercial/license prospects:

- Good fit. The proof strip keeps eval data visible, and the page feels technically serious.
- It still needs better proof integration and less dead space if it is meant to support a commercial-license conversation.

## What Works

- The human pane is compact and no longer breaks its tree illusion.
- The model pane is readable and communicates structural context.
- The proof strip is legible immediately and no longer suffers from the earlier clipping problems.
- The overall concept is differentiated and plausible as a product explanation section.

## What Does Not Yet Work

- The model pane is still too static across timestamps.
- The animation does not yet show the same symbol or neighborhood changing in both panes.
- The page has too much unused vertical area for a first-screen concept.
- Proof is present, but it does not yet feel like part of the comparison story.

## Recommendation

`revise`

Next changes:

- Make the model pane visibly graph-like with stronger node/edge emphasis and a clearer highlighted symbol.
- Sync the human and model panes so the same symbol or neighborhood is emphasized at each timestamp.
- Pull proof closer to the comparison so the eval data reads as evidence for the displayed neighborhood, not a detached footer strip.
- Reduce the empty vertical space or repurpose it for a denser, more explicit explanation of the correlation.
