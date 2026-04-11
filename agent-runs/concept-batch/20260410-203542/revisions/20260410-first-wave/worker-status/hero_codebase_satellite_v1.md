# hero_codebase_satellite_v1 Worker Status

Plan:
- Make hotspots concrete by tying each one to a real code neighborhood, route, and proof anchor.
- Add an early visible scanline/trace so the animation reads before the delayed hotspot swap.
- Fill the map/detail/proof dead space with compact neighborhood and evidence rows, then verify with snapshots.

Completed:
- Added concrete hotspot neighborhoods and route traces.
- Added an early scanline plus denser map/detail/proof rows tied to the active hotspot.
- Removed the stray terrain `0` marker so the numbered terrain matches the legend better.

Verification:
- `cargo fmt --all` passed.
- `cargo check` passed once, then a later rerun was blocked by an unrelated lifetime error in `src/ui/prototypes/hero_professional_terminal_v1.rs`.
- Captured a full snapshot at `140x60` before the final minor terrain-text cleanup; the revised layout was visually confirmed there.

Known issue:
- Global `cargo check` / `cargo run` are currently blocked by the unrelated `hero_professional_terminal_v1.rs` compile error, so I could not re-snapshot after the last one-character terrain fix.
