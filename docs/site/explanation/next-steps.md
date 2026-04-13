# Explanation Next Steps

Priority map for the next implementation passes.

```text
High
 |
 +-- 1. Explanation graph state model
 |      selected node
 |      active graph
 |      layout params
 |      animation phase
 |
 +-- 2. Click targeting and event routing
 |      graph node hit-testing
 |      final-site click path
 |      dev-inspector click path
 |      blocked by 1
 |
 +-- 3. Interaction snapshot/testing support
 |      click-then-snapshot flow
 |      verify graph clicks are not misrouted
 |      blocked by 2
 |
 +-- 4. Occupancy-targeted layout controls
 |      width fill
 |      height fill
 |      compression
 |      blocked by 1
 |
Medium
 |
 +-- 5. External annotation cards
 |      tight cards in upper side voids
 |      selected-node driven
 |      blocked by 1, 2
 |
 +-- 6. Selected-path highlighting
 |      root/spine-to-node highlight
 |      blocked by 1, 2
 |
 +-- 7. Dev inspector controls
 |      live tuning for layout params/state
 |      blocked by 1, 4
 |
Low
 |
 +-- 8. Graph switching
 |      more artifacts needed for real value
 |      blocked by 1
 |
 +-- 9. Reveal and transition animation
 |      switch/focus reveal
 |      blocked by 1, 5, 6
 |
 +-- 10. Guided story steps
        card-driven authored sequence
        can compose with interactive mode later
        blocked by 5, 6
```
