# Eval Scripts

This directory is reserved for small utilities that import, normalize, or validate website-facing eval data.

Intended jobs:

- snapshot selected files from `~/.ploke-eval/`
- convert batch or run artifacts into compact hero metrics JSON
- validate that a curated dataset matches the claims shown on the site

Keep scripts narrow and reproducible. They should operate on files committed under `data/evals/`, not on ambient machine state during normal site builds.
