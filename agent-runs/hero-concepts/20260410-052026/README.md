# Hero Concept Run 20260410-052026

This run tracks parallel hero-page prototype exploration based on `docs/concepts/hero.md`.

Rules for sub-agents:
- Own exactly one prototype file at a time under `src/ui/prototypes/`.
- Append progress updates only to the assigned status file under `status/`.
- Do not edit `src/ui/prototypes/mod.rs`; registry integration is coordinated centrally.
- Prefer self-contained prototype files; only promote shared pieces if strictly necessary.
- Verification target is `cargo check`.

Concept to prototype-file mapping:
- `code_graph_cathedral` -> `src/ui/prototypes/hero_code_graph_cathedral_v1.rs`
- `noise_to_signal_reveal` -> `src/ui/prototypes/hero_noise_to_signal_v1.rs`
- `minimal_black_box` -> `src/ui/prototypes/hero_minimal_black_box_v1.rs`
- `cellular_automata_background` -> `src/ui/prototypes/hero_cellular_automata_v1.rs`
- `parse_pipeline` -> `src/ui/prototypes/hero_parse_pipeline_v1.rs`
- `repo_dissection_table` -> `src/ui/prototypes/hero_repo_dissection_v1.rs`
- `side_by_side_human_model` -> `src/ui/prototypes/hero_human_model_v1.rs`
- `llm_session_playback` -> `src/ui/prototypes/hero_llm_session_playback_v1.rs`

Status file mapping:
- `status/code_graph_cathedral.md`
- `status/noise_to_signal_reveal.md`
- `status/minimal_black_box.md`
- `status/cellular_automata_background.md`
- `status/parse_pipeline.md`
- `status/repo_dissection_table.md`
- `status/side_by_side_human_model.md`
- `status/llm_session_playback.md`
- `status/qa_review.md`
- `status/monitor.md`
