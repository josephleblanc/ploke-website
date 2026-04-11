# hero_codebase_satellite_v1

Progress:
- Drafted a satellite-map layout with a timed hotspot cycle.
- Kept the map low-noise and readable: static terrain, visible hotspot legend, right-side reveal panel, and proof rail grounded in `data/evals/derived/hero.json`.
- Chose pane ids intended for snapshot inspection: `header`, `map`, `detail`, `proof`, `footer`.

Final:
- Implemented `src/ui/prototypes/hero_codebase_satellite_v1.rs` as `HeroCodebaseSatelliteV1`.
- Verification passed: `cargo fmt --all` and `cargo check`.
- Registration was not touched, per instruction. The orchestrator still needs to add the module to `src/ui/prototypes/mod.rs`.
