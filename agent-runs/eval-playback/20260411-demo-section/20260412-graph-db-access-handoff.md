# Handoff: Graph DB Access For Explanation Snapshots

Date: `2026-04-12`

## Current Objective

Support `03 / explanation` with a real graph artifact derived from Ploke database data, while keeping the website runtime itself snapshot-driven.

The temporary native-only extraction path is now in place in this repo. The immediate next work should focus on:

- probing real saved backup snapshots, not just tiny fixtures
- selecting visually useful real seeds
- traversing bounded neighborhoods with Cozo
- freezing compact subgraph snapshots for the site

## Current State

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
- writes first artifact attempts under `data/graphs/artifacts/`
- helper-based seed resolution works
- bounded extraction is still exploratory and not yet site-ready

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
2. Resolve useful seeds with the existing `ploke_db::helpers` layer where possible.
3. Traverse bounded neighborhoods with Cozo recursive rules.
4. Post-process in Rust into a compact website snapshot schema.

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

- No single generic “node id -> full typed node record” API across all node kinds
- `paths_from_id` gives path context, not a full typed neighborhood
- traversal helpers today are optimized more for embeddings and exact lookup than arbitrary neighborhood extraction
- likely needs one new Cozo recursive helper that returns:
  - bounded nodes
  - bounded edges
  - relation kinds
  - depth
  - optional child/fanout cap metadata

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

Resume with real saved backup snapshot exploration, not `merged_graph.json`:

1. open `ploke_db_primary_2026-03-22.sqlite` with:
   `cozoq --db-path /home/brasides/code/ploke/tests/backup_dbs/ploke_db_primary_2026-03-22.sqlite ...`
2. run the saved probe queries from `docs/research/cozo-graph-probes/`
3. compare node-family counts, edge-kind counts, and candidate seeds against the fixture outputs
4. choose one real seed that yields a compact but non-trivial local neighborhood
5. adapt the bounded recursive neighborhood query to that real seed
6. only after the real neighborhood looks good, wire that shape back into `extract_graph_snapshots`

This should still be treated as a data-shaping pass, not a website rendering pass.

## Resume Progress Update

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

Immediate next thread from here:

1. enrich the real-seed neighborhood with readable node labels in Rust snapshot output
2. decide whether to keep impl blocks as explicit intermediate nodes or collapse them during serialization
3. wire this seed-specific shape into `extract_graph_snapshots` as the first real website artifact candidate

## Known Working Commands For Restart

```sh
cargo build --features graph-extract --bin cozo-query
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
