# QA stream

[2026-04-10 04:22] 80x80 static pass
- Cards 01-08 fit cleanly at 80 columns; no clipping in titles or labels.
- Dense capsule rail is visually heavy at this width and starts to feel like a wall of noise relative to the other cards.
- Ladder comparison has too much vertical dead space between success and failure rows.

[2026-04-10 04:23] 100x120 animated pass
- Animated cards 09-12 are visible and the frame snapshots change over time as expected.
- Card 10 (animated rise columns) reads well in motion, but its final state is close enough to card 08 that it needs a stronger caption or secondary cue.
- Card 12 currently works as a deterministic sweep-band study, but without a real overlay effect it reads as another bar variant rather than a distinct effects experiment.
