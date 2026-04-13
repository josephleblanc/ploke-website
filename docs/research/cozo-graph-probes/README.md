# Cozo Graph Probe Queries

These are small working Cozo queries for exploring the Ploke graph databases while we figure out the right extraction strategy for website graph artifacts.

Default usage assumes the `fixture-nodes` database via the local launcher:

```bash
cozoq --file docs/research/cozo-graph-probes/00-relations.cozo
```

Use another target by putting it first:

```bash
cozoq primary --file docs/research/cozo-graph-probes/02-edge-kind-counts.cozo
cozoq workspace --file docs/research/cozo-graph-probes/05-sample-modules.cozo
```

## Query set

- `00-relations.cozo`
  - Basic schema inventory.
  - Use first when you need to confirm which stored relations exist.

- `01-node-family-counts.cozo`
  - Counts the main node families we care about for rendering.
  - Use to judge whether a database is structurally rich enough for a cathedral-style graph.

- `02-edge-kind-counts.cozo`
  - Counts `syntax_edge` relation kinds.
  - Use to identify which edge kinds are dominant and visually promising.

- `03-sample-methods.cozo`
  - Samples method ids, names, and visibility.
  - Use for choosing method seeds and verifying that seed ids are stable enough to inspect.

- `04-sample-structs.cozo`
  - Samples struct ids, names, and visibility.
  - Use for choosing struct seeds, which are often better than methods for visual subgraphs.

- `05-sample-modules.cozo`
  - Samples module ids plus canonical path.
  - Use to find broad structural anchors like `crate`, `impls`, `structs`, `imports`.

- `06-incident-method-create_output.cozo`
  - Direct incident-edge probe for one known working method seed from `fixture-nodes`.
  - Use as a reference pattern for “what touches this node directly?”
  - Seed id is fixture-specific.

- `07-bounded-neighborhood-simplestruct.cozo`
  - Bounded recursive neighborhood around `SimpleStruct` in `fixture-nodes`.
  - Uses a filtered edge set and `depth <= 2`.
  - This is the closest current query to the kind of subgraph we likely want to freeze into a site artifact.

- `08-bounded-neighborhood-primary-embeddable_nodes.cozo`
  - Bounded recursive neighborhood around a real primary graph database method `embeddable_nodes`.
  - Current best compact real-backup seed found on `2026-04-12`.
  - Returns a 6-edge subgraph: module `crate::query::builder`, one impl block, and five impl-associated methods.

## What worked

These were verified against `fixture-nodes` on `2026-04-12`.

The two most useful results so far were:

- `02-edge-kind-counts.cozo`
  - shows `Contains`, `ModuleImports`, `EnumVariant`, `TraitAssociatedItem`, `ImplAssociatedItem` as the strongest candidates

- `07-bounded-neighborhood-simplestruct.cozo`
  - returns a compact, interpretable local subgraph rather than a flat count table

- `08-bounded-neighborhood-primary-embeddable_nodes.cozo`
  - confirms the real primary backup can produce a compact explanation-sized neighborhood without falling back to fixture-only seeds

## Recommended workflow

1. Start with `00`, `01`, `02`.
2. Pick seeds with `03`, `04`, `05`.
3. Inspect a candidate with `06`.
4. Expand with `07` or `08`, depending on whether you are probing the fixture or the real primary backup.
5. Once a neighborhood shape is clearly useful, either:
   - adapt `07` into a seed-specific extraction query, or
   - move the logic into Rust helper code and serialize a compact graph artifact.

## Notes

- The hardcoded ids in `06` and `07` are from the `fixture-nodes` backup DB and are not expected to generalize to other DBs.
- `08` is intentionally specific to the primary graph snapshot `2026-03-22.sqlite`.
- The failed `:explain` attempt was not saved here; the useful path for now is working data-returning queries rather than planner introspection.
