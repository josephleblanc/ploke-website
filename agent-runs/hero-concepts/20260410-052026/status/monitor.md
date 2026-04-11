# monitor

2026-04-10 05:47:30 PDT
status: run looks healthy overall; no repeated build churn or file ownership conflicts observed
ready_for_central_integration:
- code_graph_cathedral (`src/ui/prototypes/hero_code_graph_cathedral_v1.rs`)
- noise_to_signal_reveal (`src/ui/prototypes/hero_noise_to_signal_v1.rs`)
- minimal_black_box (`src/ui/prototypes/hero_minimal_black_box_v1.rs`)
- parse_pipeline (`src/ui/prototypes/hero_parse_pipeline_v1.rs`)
- cellular_automata_background (`src/ui/prototypes/hero_cellular_automata_v1.rs`)
watch_items:
- `repo_dissection_table` has only a start heartbeat so far; not stalled yet, just early
- `side_by_side_human_model` has no status update yet
- `llm_session_playback` has no status update yet
integration_caveat:
- completed prototypes are reporting the same expected limitation: workspace `cargo check` passed, but the new files are not typechecked through normal prototype selection until they are registered centrally in `src/ui/prototypes/mod.rs`
