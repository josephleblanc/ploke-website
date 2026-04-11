## Plan

- Rework the page into a clearer evidence-first layout with a stronger top claim, denser proof rail, and fewer dead zones.
- Tighten the syntax tree and call graph so the `hero.json` evidence source stays readable without awkward wrapping.
- Surface real failing instances in the proof pane and keep the commercial/license signal visible from the first frame.

## Completed

- Reworked the page into a two-row evidence layout with a stronger header claim, a compacted syntax tree, a visible `hero.json` thread, and paired symbol/model panes.
- Tightened the call graph and model context so `hero.json` is the shared highlighted proof source instead of a detached label.
- Updated the eval pane to show both pass and fail counts, a compact bar for each, and paired pass/fail instances pulled from the real snapshot data.

## Verification

- `cargo fmt --all`
- `cargo check`
- `cargo run -- --prototype hero_static_analysis_dashboard_v1 snapshot full 140 60`

## Known Issues

- Workspace warnings in other prototypes still exist and were left untouched.
