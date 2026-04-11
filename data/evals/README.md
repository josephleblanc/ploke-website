# Eval Data Staging

This directory is the boundary between external Ploke eval artifacts and website-friendly data.

Layout:

- `raw/` for copied or hand-selected source artifacts from `~/.ploke-eval/`.
- `derived/` for transformed JSON or compact records prepared for UI consumption.
- `selections/` for human-curated manifests that define which runs or summaries a prototype should use.

Working rule:

- Do not point prototype code directly at `~/.ploke-eval/`.
- Copy or normalize the specific artifacts we want to present so each prototype remains stable and reviewable.

Suggested flow:

1. Pick a run or batch summary from `~/.ploke-eval/`.
2. Record that choice in `selections/`.
3. Copy the minimal source files into `raw/`.
4. Produce a small, presentation-oriented record in `derived/`.

Initial likely inputs:

- `~/.ploke-eval/batches/ripgrep-all/batch-run-summary.json`
- selected per-run `run.json` files under `~/.ploke-eval/runs/`

Starter selection note:

- [`selections/ripgrep-hero.md`](/home/brasides/code/ploke-dev/data/evals/selections/ripgrep-hero.md)
