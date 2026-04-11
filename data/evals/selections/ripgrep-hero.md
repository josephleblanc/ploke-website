# ripgrep Hero Candidate

This is the current strongest seed dataset for the landing-page hero.

Why this set:

- It already exists locally in `~/.ploke-eval/`.
- It has both batch-level summary data and per-run records.
- It is Rust-focused and aligned with the audience we want to impress first.

Primary source artifact:

- `~/.ploke-eval/batches/ripgrep-all/batch-run-summary.json`

Observed summary at the time of scaffolding:

- `instances_total`: `14`
- `instances_attempted`: `14`
- `instances_succeeded`: `8`
- `instances_failed`: `6`
- `selected_model`: `qwen/qwen3.6-plus`
- `selected_provider`: `alibaba`

Supporting source artifacts:

- selected per-run `run.json` files under `~/.ploke-eval/runs/`
- selected `repo-state.json` files for grounding repo/base-sha context

Open questions:

- Whether the hero should show only the batch outcome or also a curated subset of runs.
- Whether provider/model names belong in the hero or in a deeper details panel.
- Whether the batch numbers are final enough for prominent public presentation.

Next step:

- Copy the chosen source files into `data/evals/raw/` and derive a compact hero-facing summary under `data/evals/derived/`.
