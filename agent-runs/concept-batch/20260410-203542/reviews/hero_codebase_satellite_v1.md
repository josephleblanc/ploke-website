# hero_codebase_satellite_v1 Review

Review date: 2026-04-10

Commands used:

- `cargo run -- --prototype hero_codebase_satellite_v1 snapshot full 140 60`
- `cargo run -- --prototype hero_codebase_satellite_v1 snapshot pane 140 60 header`
- `cargo run -- --prototype hero_codebase_satellite_v1 snapshot pane 140 60 map`
- `cargo run -- --prototype hero_codebase_satellite_v1 snapshot pane 140 60 detail`
- `cargo run -- --prototype hero_codebase_satellite_v1 snapshot pane 140 60 proof`
- `cargo run -- --prototype hero_codebase_satellite_v1 snapshot pane 140 60 footer`
- `cargo run -- --prototype hero_codebase_satellite_v1 snapshot anim 140 60 map 0,250,500,1000,1500`
- `cargo run -- --prototype hero_codebase_satellite_v1 snapshot anim 140 60 detail 0,250,500,1000,1500`
- `cargo run -- --prototype hero_codebase_satellite_v1 snapshot anim 140 60 proof 0,250,500,1000,1500`

## General UX Review

The concept is distinctive and mostly avoids the known failure modes. It does not corrupt text, the nav and proof remain readable, and the terrain map is bounded to one pane instead of becoming a full-page visual texture. The page also keeps a clear proof rail, which helps it feel grounded rather than purely decorative.

The main issue is that the satellite metaphor is not yet self-evident. The map is visually interesting, but the relationship between terrain regions and real code graph structure is still abstract. Labels like `parser ridge`, `graph mesa`, and `proof basin` are evocative, but they do not immediately tell a Rust developer what is being parsed, selected, or proven.

At 140x60 the composition has a lot of unused vertical space, especially inside the map pane and detail pane. The map itself occupies only the upper third of its pane, so the lower half feels empty. The proof pane is more complete, but it also leaves dead space at the bottom.

The animation is safe but underpowered. Across `0ms`, `250ms`, `500ms`, and `1000ms`, the map appears unchanged. At `1500ms`, the active hotspot/detail switches from `parser ridge` to `graph mesa`. That is readable, but sparse snapshots make the animation feel like a delayed state swap rather than an active satellite scan.

## Role Fit

Landing hero: medium potential, not approved yet. The concept is memorable and terminal-native, but the first impression needs a stronger product claim and a clearer connection between the map and code graph context.

Product explanation: medium-high potential. If each hotspot corresponded to an explicit graph neighborhood, symbol, module, test, or eval case, this could explain how Ploke turns a repo into navigable structure.

Proof: medium. The proof panel is readable and uses real snapshot data, but the map does not yet make the proof more convincing.

Demo: low in current form. It shows state changes, but not a user/product workflow.

Transition: high. This would work well as an atmospheric follow-up section between a plain hero and a deeper proof/demo section.

## Target Audience Review

Rust developers: likely intrigued by the map, but skeptical unless the terrain maps to concrete Rust/code concepts. The current detail pane mentions `render_pane`, `pane_rect`, `Layout`, and `RenderContext`, which is good, but the terrain language still feels like metaphor first and tooling second.

Non-technical investors/operators: visually approachable and more memorable than a dashboard. They will understand that regions become evidence, but may not understand why this proves Ploke is useful unless the claim is made more explicit.

Commercial evaluators: proof and license routing are visible, but the page does not yet feel audit-oriented. The proof panel is credible; the map needs more concrete evidence or selected-case linkage before it supports commercial confidence.

## Snapshot Issues

- The map pane has significant dead vertical space below the legend and signal lines.
- The detail pane has significant dead vertical space after the provider/model line.
- The proof pane is readable, but it could use the lower space for failures, selected cases, or a direct licensing/contact cue.
- The map labels are uneven: numeric markers `0`, `1`, `2`, `3`, `4` appear around the terrain, but the legend starts at `1`; this makes the markers feel accidental.
- The active marker `X 2` is visible, but the terrain does not visibly shift or scan between `0ms` and `1000ms`.
- The animation changes content at `1500ms`, but sparse frames do not communicate progression before that point.
- The central claim is mostly implicit. The user sees “low-resolution terrain,” but not enough of “Ploke gives the LLM graph neighborhoods from your codebase.”

## Approval Recommendation

Recommendation: `revise`.

This should not be approved as a landing hero yet. It is visually distinct, readable, and safer than the previous full-page noise/automata experiments, but it needs stronger semantic mapping and better use of space.

It is worth keeping as a prototype direction because the core metaphor can work if the terrain becomes a code graph inspection surface instead of a decorative map.

## Follow-Up Requests

- Add a direct product claim near the top of the map or detail pane: for example, `Ploke maps a repo into graph neighborhoods the model can use`.
- Make each hotspot correspond to a concrete entity type: module, symbol, caller set, test, eval case, license route.
- Remove or explain the stray `0` marker if the legend starts at `1`.
- Use the lower map-pane space for a route trace, scanline, mini legend, or selected neighborhood stack.
- Use the detail-pane dead space for a compact neighborhood table: `symbol`, `callers`, `callees`, `tests`, `files`, `eval instance`.
- Make animation visible earlier than `1500ms`, preferably by moving a cursor/scanline or highlighting the active route while keeping text stable.
- Tie the proof panel to the active hotspot, such as showing which eval instance or graph neighborhood the active hotspot represents.
