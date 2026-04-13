# Explanation Section

Scope:

- production-site `03 / explanation`
- artifact-driven graph presentation in the website, not extractor work

Current direction:

- render bounded AST-like DAG artifacts as a cathedral-style silhouette
- keep artifact loading flexible, but keep layout/render hot paths performance-aware
- tune in-context with snapshots and inspector controls rather than isolated code edits

Active files:

- [`src/site/components/explanation_graph.rs`](/home/brasides/code/ploke-dev/src/site/components/explanation_graph.rs)
- [`src/site/components/section.rs`](/home/brasides/code/ploke-dev/src/site/components/section.rs)
- [`data/graphs/artifacts/fixture_nodes_canonical-candidate-genericstruct.json`](/home/brasides/code/ploke-dev/data/graphs/artifacts/fixture_nodes_canonical-candidate-genericstruct.json)

Snapshots:

- `cargo run --bin ploke-dev -- snapshot pane 140 60 explanation`
- `cargo run --bin ploke-dev -- snapshot full 140 60`
- `cargo run --bin ploke-dev -- snapshot surface body 140 60`

Contents:

- [`next-steps.md`](/home/brasides/code/ploke-dev/docs/site/explanation/next-steps.md)
  Short dependency map for the next implementation passes, ordered by priority and blockers.
- [`deferred-concepts.md`](/home/brasides/code/ploke-dev/docs/site/explanation/deferred-concepts.md)
  Promising ideas to preserve without treating them as current implementation commitments.
