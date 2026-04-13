# Handoff: Graph DB Access For Explanation Snapshots

Date: `2026-04-13`

## Current Objective

Continue the `03 / explanation` production-site pass from the new interaction foundation.

DB probing and first-pass artifact consumption are no longer the active bottleneck. The current website work is:

- keep the explanation section driven by frozen graph artifacts
- keep artifact loading/parsing simple
- keep runtime layout fixed-capacity / no-heap
- preserve the cathedral silhouette
- add dynamic graph-node interaction on top of the stable explanation section id
- keep the explanation graph tunable via inspector and stateful via snapshots while debugging the live browser click path

## Immediate Next Step

Debug the live browser/surface click path for explanation nodes.

Recommended next actions:

1. confirm why explanation-node clicks appear broken in the live site even though the app-side click path now passes a direct test
2. fix selected-edge overlap/paint priority so selected ancestry reads continuously through shared segments
3. retune occupancy after live clicking is working again
4. only after that, revisit additional artifacts, guided-story variants, or richer node metadata

## Current State

Latest committed checkpoints on this thread:

- `343e718` `Add first explanation graph renderer`
- `852fecc` `Refine explanation graph layout`

Current production-site explanation state:

- `src/site/components/section.rs` renders the real explanation section and now threads explanation graph state through it
- `src/site/components/explanation_graph.rs` now owns:
  - explanation graph params
  - explanation graph state
  - node hit-region emission
  - selected-path highlight
  - external node annotation card
- `src/site/components/explanation_graph.rs` also now renders the explanation inspector and exposes:
  - property count
  - inspector key handling
  - node count helper for snapshot-state setup
- `src/site/pages/home.rs` now stores explanation graph state and handles explanation-node clicks
- `src/site/pages/home.rs` now also supports:
  - explanation selected-node setter/getter
  - scroll-to-section for snapshot setup
- `src/site/graph.rs` / `src/ui/input.rs` now have a compact dynamic prototype-node path for runtime graph children
- `src/site/app.rs` now lets non-inspector clicks flow through instead of clearing inspector state first, and can configure explanation snapshot state / auto-scroll inspector snapshots to the explanation section
- `src/main.rs` snapshot CLI now supports optional explanation selected-node state for both `pane` and `inspect`
- runtime layout still uses `arrayvec` and a fixed-capacity iterative path
- runtime layout capacity is still intentionally bounded to `32` nodes
- current param defaults:
  - `compression = 0.42`
  - `width_fill = 0.76`
  - `height_fill = 0.72`
- router hit-testing now prefers the smallest containing region so graph node hitboxes can beat larger section/body regions
- selected-edge routing no longer changes geometry; selection is now color-only emphasis over the stable cathedral routes
- direct test coverage now exists for:
  - region specificity in `src/ui/input.rs`
  - explanation pane selected-node snapshot state in `src/main.rs`
  - app-side explanation-node click selection in `src/site/app.rs`

Latest saved review snapshots:

- [cathedral-pane.reference.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/cathedral-pane.reference.140x60.txt)
- [explanation-pane.graph-first-pass.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/explanation-pane.graph-first-pass.140x60.txt)
- [explanation-pane.cathedral-pass.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/explanation-pane.cathedral-pass.140x60.txt)
- [explanation-pane.fixed-buffer-compression.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/explanation-pane.fixed-buffer-compression.140x60.txt)
- [explanation-pane.interaction-foundation.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/explanation-pane.interaction-foundation.140x60.txt)
- [explanation-pane.interaction-inspector.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/explanation-pane.interaction-inspector.140x60.txt)
- [explanation-pane.selected-node-4.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/explanation-pane.selected-node-4.140x60.txt)
- [explanation-pane.selected-node-4.color-only.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/explanation-pane.selected-node-4.color-only.140x60.txt)
- [explanation-inspector.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/explanation-inspector.140x60.txt)
- [explanation-inspector.selected-node-4.140x60.txt](/home/brasides/code/ploke-dev/agent-runs/eval-playback/20260411-demo-section/explanation-inspector.selected-node-4.140x60.txt)

Files currently most relevant:

- [src/site/components/explanation_graph.rs](/home/brasides/code/ploke-dev/src/site/components/explanation_graph.rs)
- [src/site/components/section.rs](/home/brasides/code/ploke-dev/src/site/components/section.rs)
- [src/site/pages/home.rs](/home/brasides/code/ploke-dev/src/site/pages/home.rs)
- [src/site/app.rs](/home/brasides/code/ploke-dev/src/site/app.rs)
- [src/site/graph.rs](/home/brasides/code/ploke-dev/src/site/graph.rs)
- [src/main.rs](/home/brasides/code/ploke-dev/src/main.rs)
- [src/ui/input.rs](/home/brasides/code/ploke-dev/src/ui/input.rs)
- [data/graphs/artifacts/fixture_nodes_canonical-candidate-genericstruct.json](/home/brasides/code/ploke-dev/data/graphs/artifacts/fixture_nodes_canonical-candidate-genericstruct.json)

Temporary extraction workflow added in `ploke-dev`:

- feature: `graph-extract`
- bin: `extract_graph_snapshots`
- ad hoc query bin: `cozo-query`
- probe query docs:
  [docs/research/cozo-graph-probes/README.md](/home/brasides/code/ploke-dev/docs/research/cozo-graph-probes/README.md)

Verified commands:

```sh
cargo check
cargo check --features graph-extract --bin extract_graph_snapshots
cargo run --features graph-extract --bin extract_graph_snapshots -- primary
cargo build --features graph-extract --bin cozo-query
target/debug/cozo-query --list-targets
target/debug/cozo-query fixture_nodes_local_embeddings --query "::relations"
target/debug/cozo-query --db-path /home/brasides/code/ploke/tests/backup_dbs/ploke_db_primary_2026-03-22.sqlite --query "::relations"
```

Current extractor status:

- opens and probes selected backup DBs successfully
- writes temporary probe JSON under `data/graphs/probes/`
- writes ranked candidate artifact JSON under `data/graphs/artifacts/`
- writes a local registry index at `data/graphs/artifacts/registry.json`
- now treats the graph as a search space instead of requiring one user-chosen seed up front
- candidate search and scoring are working, but ranking and labels are still early

Current query-tool status:

- `cozoq '<query>'` works for default `fixture-nodes`
- `cozoq <fixture-id> '<query>'` works for registered backup fixture ids
- `cozoq --db-path /abs/path/to/backup.sqlite '<query>'` works for arbitrary saved Cozo backups
- `cozoq --list-targets` prints the registered backup fixture ids and their paths

Important scope correction from this turn:

- the saved `xtask/debug_corpus_runs/run-1774867607815/` data is JSON stage output, not saved Cozo SQLite backups
- this means `cozo-query` can target the saved real backup snapshots we have, but it cannot query `merged_graph.json` directly as Cozo
- `merged_graph.json` is explicitly tabled for now

## Real Snapshot Inventory

Saved backup DBs confirmed in sibling repo:

- `/home/brasides/code/ploke/tests/backup_dbs/fixture_nodes_canonical_2026-04-01.sqlite`
- `/home/brasides/code/ploke/tests/backup_dbs/fixture_nodes_local_embeddings_2026-04-01.sqlite`
- `/home/brasides/code/ploke/tests/backup_dbs/ploke_db_primary_2026-03-22.sqlite`
- `/home/brasides/code/ploke/tests/backup_dbs/ws_fixture_01_canonical_2026-03-21.sqlite`
- `/home/brasides/code/ploke/tests/backup_dbs/ws_fixture_01_member_single_2026-04-03.sqlite`

Most relevant real target to probe next:

- `ploke_db_primary_2026-03-22.sqlite`

Why this matters:

- it is a real saved backup snapshot, not just a tiny synthetic fixture
- it is immediately queryable through `cozo-query`
- it avoids reopening the separate `merged_graph.json` path before needed

Corpus sweep context that should *not* be confused with DB backups:

- run root:
  `/home/brasides/code/ploke/xtask/debug_corpus_runs/run-1774867607815/`
- checkout root:
  `/home/brasides/code/ploke/tests/fixture_github_clones/corpus/`
- these contain `summary.json`, `discovery.json`, `resolve.json`, `merged_graph.json`, workspace probe summaries, and triage reports
- they do not currently provide a saved Cozo SQLite DB to point `cozo-query` at directly

Relevant docs:

- [docs/testing/BACKUP_DB_FIXTURES.md](/home/brasides/code/ploke/docs/testing/BACKUP_DB_FIXTURES.md)
- [docs/how-to/recreate-backup-db-fixtures.md](/home/brasides/code/ploke/docs/how-to/recreate-backup-db-fixtures.md)
- [2026-03-30_run-1774867607815-post-run-writeup.md](/home/brasides/code/ploke/docs/active/agents/2026-03-29_corpus-triage/2026-03-30_run-1774867607815-post-run-writeup.md)

## Recommended Access Path

Most realistic implementation path remains hybrid:

1. Use `cozo-query` to learn graph shape on real saved backups.
2. Search the graph for bounded candidate neighborhoods that fit a render contract.
3. Traverse bounded neighborhoods with Cozo recursive rules.
4. Post-process in Rust into compact persisted graph artifact payloads plus registry metadata.

This is still preferred over a pure Rust traversal because recursive, depth-bounded graph expansion is a better fit for CozoScript than the current Rust helper surface.

## Best Current Entry Points

Primary node-resolution helpers:

- `ploke_db::helpers::graph_resolve_exact`
  - [helpers.rs](/home/brasides/code/ploke/crates/ploke-db/src/helpers.rs:29)
  - resolves by `relation + file_path + module_path + item_name`
- `ploke_db::helpers::graph_resolve_edges`
  - [helpers.rs](/home/brasides/code/ploke/crates/ploke-db/src/helpers.rs:85)
  - returns source/target ids, names, canon path, file path, and edge kind for a known item
- `GetNodeInfo::paths_from_id`
  - [get_by_id/mod.rs](/home/brasides/code/ploke/crates/ploke-db/src/get_by_id/mod.rs:120)
  - reconstructs `name + canon_path + file_path` from a node id

Useful query entry point added in this repo:

- [src/bin/query_graph_db.rs](/home/brasides/code/ploke-dev/src/bin/query_graph_db.rs)
  - default shorthand for fixture probing
  - supports registered backup fixture ids
  - supports `--db-path` for arbitrary backups
  - supports `--list-targets`

Probe query set added in this repo:

- [docs/research/cozo-graph-probes/README.md](/home/brasides/code/ploke-dev/docs/research/cozo-graph-probes/README.md)
- includes working `.cozo` files for:
  - relation inventory
  - node-family counts
  - edge-kind counts
  - seed sampling
  - one direct incident-edge probe
  - one bounded recursive neighborhood probe

## Traversal Schema To Care About

Canonical edge relation:

- `syntax_edge`
- [edges.rs](/home/brasides/code/ploke/crates/ingest/ploke-transform/src/schema/edges.rs:1)

Important fields:

- `source_id`
- `target_id`
- `relation_kind`
- `source_kind`
- `target_kind`

Useful relation kinds for a bounded website graph:

- `Contains`
- `ImplAssociatedItem`
- `TraitAssociatedItem`

Secondary relation kinds worth considering later:

- `ModuleImports`
- `ReExports`
- `ResolvesToDefinition`

Warning:

- `get_mod_info` currently ignores its `mod_id` argument, so do not treat it as a reliable traversal API without fixing or replacing it

## Known Gaps / Blockers

- live browser/multi-surface explanation-node clicking appears broken even though the app-side click path now passes a direct test
- selected paths can still look disconnected at shared branch segments because later edge paints overwrite highlighted cells
- current artifact labels for non-anchor nodes often fall back to short ids instead of readable names
- interaction refactor reduced current measured footprint versus the earlier tuned pass; occupancy needs another tuning pass in context
- scoring is intentionally shallow, so multiple candidates currently tie at the same score
- presentation graphs are still close to extraction graphs and do not yet include grouping/collapse logic

## Best First Targets

Best fixture for first traversal experiments:

- `FIXTURE_NODES_CANONICAL`
- [fixture_dbs.rs](/home/brasides/code/ploke/crates/test-utils/src/fixture_dbs.rs:165)
- database:
  [fixture_nodes_canonical_2026-04-01.sqlite](/home/brasides/code/ploke/tests/backup_dbs/fixture_nodes_canonical_2026-04-01.sqlite)

Known good seed candidates:

- method `new` from `impl SimpleStruct`
  - [method_embeddable.rs](/home/brasides/code/ploke/crates/ploke-db/tests/unit/method_embeddable.rs:116)
- `SampleStruct`
  - [test_queries.rs](/home/brasides/code/ploke/crates/ploke-db/tests/unit/test_queries.rs:63)

Useful workspace-shaped fixture later:

- `WS_FIXTURE_01_MEMBER_SINGLE`
- [fixture_dbs.rs](/home/brasides/code/ploke/crates/test-utils/src/fixture_dbs.rs:267)

Best real Ploke DB snapshot to probe after fixture work:

- `PLOKE_DB_PRIMARY`
- [fixture_dbs.rs](/home/brasides/code/ploke/crates/test-utils/src/fixture_dbs.rs:231)
- direct backup path:
  `/home/brasides/code/ploke/tests/backup_dbs/ploke_db_primary_2026-03-22.sqlite`

Additional useful non-tiny targets:

- `fixture_nodes_local_embeddings`
  - confirms embedding-related relations are present
- `ws_fixture_01_member_single`
  - may give a more workspace-shaped but still manageable graph than `fixture_nodes`

## Immediate Next Step
This older section is superseded by the `2026-04-13` update above. The current thread is already
in the graph presentation / artifact-consumption pass and is now iterating on the renderer itself.

## Resume Progress Update

Completed on `2026-04-13` after the earlier handoff:

- built the first production-site explanation graph renderer on top of the saved artifact input
- confirmed the first pass was directionally right but visually too much like a debug diagram
- compared it directly against the `hero_code_graph_cathedral_v1` cathedral pane reference
- rebuilt the renderer around the cathedral visual language:
  - central spine / nave
  - broken diagonal edges
  - grouped side branches
  - low label noise inside the silhouette
- then refactored the runtime layout path to fixed-capacity buffers with `arrayvec`
- added an explicit compression control so silhouette density can be tuned

Current known renderer caveats:

- the fixed-capacity layout path currently caps at `32` nodes
- malformed or disconnected artifact shapes return `unable to fit graph`
- the new layout is much closer to the cathedral reference, but still needs live in-page tuning for
  occupancy and proportion
- additional artifact shapes still need to be exercised; current tuning is centered on `GenericStruct`

Completed on `2026-04-12` after handoff:

- baseline probes run and saved under
  `agent-runs/eval-playback/20260411-demo-section/graph-probes-primary/`
- comparison fixture probes saved under
  `agent-runs/eval-playback/20260411-demo-section/graph-probes-fixture/`
- real primary counts show:
  - node families: `method=391`, `function=149`, `module=76`, `struct=52`, `trait=12`, `enum=9`
  - edge kinds: `ModuleImports=548`, `Contains=369`, `ImplAssociatedItem=313`, `StructField=207`, `TraitAssociatedItem=78`

Best compact real seed so far:

- method `embeddable_nodes`
  - id: `bef5f3ea-89ad-5036-8ad9-553e5d8a9791`
  - module: `crate::query::builder`
  - saved bounded query:
    [08-bounded-neighborhood-primary-embeddable_nodes.cozo](/home/brasides/code/ploke-dev/docs/research/cozo-graph-probes/08-bounded-neighborhood-primary-embeddable_nodes.cozo)

Why this seed currently wins:

- `CodeEditProposal` expanded to `32` edges because the parent module fans out heavily
- `with_active_set` expanded to `82` edges because its impl block is very large
- `embeddable_nodes` expanded to `6` edges:
  - module `crate::query::builder` contains one impl block
  - that impl block connects to:
    - `embeddable_nodes`
    - `all_variants`
    - `is_primary`
    - `primary_nodes`
    - `embeddable_nodes_now`

Presentation-track update completed on `2026-04-12`:

- [extract_graph_snapshots.rs](/home/brasides/code/ploke-dev/src/bin/extract_graph_snapshots.rs)
  now contains:
  - a file-level tool description
  - a render-contract oriented search scaffold
  - graph-wide candidate enumeration over sampled `struct` and `method` anchors
  - bounded Cozo neighborhood search per candidate
  - first-pass metrics:
    - node count
    - edge count
    - measured depth
    - estimated width
    - max branching
    - density ratio
  - a file-based artifact registry writer

- verified commands:
  - `cargo check --features graph-extract --bin extract_graph_snapshots`
  - `cargo run --features graph-extract --bin extract_graph_snapshots -- fixture-nodes`

Current fixture artifact outputs that are usable as prototype graph inputs:

- registry:
  [registry.json](/home/brasides/code/ploke-dev/data/graphs/artifacts/registry.json)
- top candidate artifacts:
  - [fixture_nodes_canonical-candidate-unitstruct.json](/home/brasides/code/ploke-dev/data/graphs/artifacts/fixture_nodes_canonical-candidate-unitstruct.json)
  - [fixture_nodes_canonical-candidate-private-method.json](/home/brasides/code/ploke-dev/data/graphs/artifacts/fixture_nodes_canonical-candidate-private-method.json)
  - [fixture_nodes_canonical-candidate-genericstruct.json](/home/brasides/code/ploke-dev/data/graphs/artifacts/fixture_nodes_canonical-candidate-genericstruct.json)
  - [fixture_nodes_canonical-candidate-new.json](/home/brasides/code/ploke-dev/data/graphs/artifacts/fixture_nodes_canonical-candidate-new.json)
  - [fixture_nodes_canonical-candidate-cfgonlystruct.json](/home/brasides/code/ploke-dev/data/graphs/artifacts/fixture_nodes_canonical-candidate-cfgonlystruct.json)
  - [fixture_nodes_canonical-candidate-public-method.json](/home/brasides/code/ploke-dev/data/graphs/artifacts/fixture_nodes_canonical-candidate-public-method.json)

Best current candidate by the simple scorer:

- `UnitStruct`
  - nodes: `8`
  - edges: `7`
  - estimated width: `6`
  - measured depth: `2`
  - score: `100.0`

Important caveat for the restart:

- these outputs are good enough for graph visualizer prototyping
- they are not yet polished website payloads
- non-anchor labels still fall back to abbreviated ids in many cases
- current scoring over-rewards anything that fits the numeric frame, even if the resulting graph is visually flat

Immediate next thread from here:

1. load one or two of the artifact JSON files directly into the graph presentation prototype
2. assess whether `presentation_graph.nodes` and `presentation_graph.edges` are enough for layout experiments
3. decide what extra presentation fields are needed:
   - readable labels
   - grouping
   - explicit columns/layers
   - collapsed impl/module structures
4. only after presentation needs are clearer, return to the extractor to refine ranking and payload shape

## Known Working Commands For Restart

```sh
cargo build --features graph-extract --bin cozo-query
cargo check --features graph-extract --bin extract_graph_snapshots
cargo run --features graph-extract --bin extract_graph_snapshots -- fixture-nodes
target/debug/cozo-query --list-targets
target/debug/cozo-query --db-path /home/brasides/code/ploke/tests/backup_dbs/ploke_db_primary_2026-03-22.sqlite --file docs/research/cozo-graph-probes/00-relations.cozo
target/debug/cozo-query --db-path /home/brasides/code/ploke/tests/backup_dbs/ploke_db_primary_2026-03-22.sqlite --file docs/research/cozo-graph-probes/02-edge-kind-counts.cozo
target/debug/cozo-query --db-path /home/brasides/code/ploke/tests/backup_dbs/ploke_db_primary_2026-03-22.sqlite --file docs/research/cozo-graph-probes/03-sample-methods.cozo
target/debug/cozo-query --db-path /home/brasides/code/ploke/tests/backup_dbs/ploke_db_primary_2026-03-22.sqlite --file docs/research/cozo-graph-probes/08-bounded-neighborhood-primary-embeddable_nodes.cozo
target/debug/cozo-query fixture_nodes_local_embeddings --query "::relations"
```

## Active Files / Directories

- [src/bin/query_graph_db.rs](/home/brasides/code/ploke-dev/src/bin/query_graph_db.rs)
- [src/bin/extract_graph_snapshots.rs](/home/brasides/code/ploke-dev/src/bin/extract_graph_snapshots.rs)
- [docs/research/subgraph-selection-contract.md](/home/brasides/code/ploke-dev/docs/research/subgraph-selection-contract.md)
- [docs/research/cozo-graph-probes/README.md](/home/brasides/code/ploke-dev/docs/research/cozo-graph-probes/README.md)
- `docs/research/cozo-graph-probes/*.cozo`
- `data/graphs/probes/`
- `data/graphs/artifacts/`
- `/home/brasides/code/ploke/tests/backup_dbs/`
- `/home/brasides/code/ploke/xtask/debug_corpus_runs/run-1774867607815/`

## Workflow Rules To Preserve

- Keep `graph-extract` temporary and native-only.
- Do not route `ploke-db` into the normal site/wasm path.
- Use the extractor to discover and freeze compact snapshots.
- Remove the temporary dependency path once the site is rendering stable snapshot assets.
- Table `merged_graph.json` exploration for now; focus on real saved SQLite backup snapshots first.
