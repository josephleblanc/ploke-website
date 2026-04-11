Plan:
- Tighten the central comparison into a real budget visual with raw-file vs graph-context bars.
- Add selected instance rows and a compact pass/fail bar to the proof pane.
- Add an explicit License action in the footer and then verify the prototype with fmt/check and a snapshot.

Update:
- Implemented a three-column compare layout with a dedicated budget meter between raw-file stuffing and graph-selected context.
- Expanded proof with pass/fail bars, structure-cost text, and the first three selected eval instances.
- Added `License` to the footer actions.

Verification:
- `cargo fmt --all` passed.
- `cargo check` is blocked by an unrelated compile error in `src/ui/prototypes/hero_context_diff_v1.rs`.

Known issues:
- Snapshot commands were not run after the code change because the workspace check is currently blocked outside this file.
