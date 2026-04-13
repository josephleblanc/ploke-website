#![cfg(not(target_arch = "wasm32"))]
//! Temporary native-only graph search and artifact extraction tool.
//!
//! What this tool is:
//! - a development-only binary for exploring Ploke graph databases and freezing small subgraph
//!   artifacts for the website
//! - a place to prototype "render contract" driven graph selection without pulling `ploke-db`
//!   into the normal site/wasm runtime
//! - a search pipeline that samples anchor candidates, runs bounded Cozo neighborhood queries,
//!   scores the resulting subgraphs, and persists the best matches to a local registry
//!
//! What this tool is for:
//! - iterating on graph representations for `03 / explanation`
//! - testing what kinds of local graph shapes fit a target visual frame such as `140x40`
//! - building a reusable artifact workflow where the site loads frozen graph payloads instead of
//!   querying live databases
//! - helping define future graph selection and registry concepts that may later be useful
//!   elsewhere in Ploke
//!
//! Current operating model:
//! - treat the database as a search space rather than starting from one user-chosen seed
//! - define a rough target frame through structural and visual constraints
//! - enumerate candidate anchors from the graph
//! - expand bounded neighborhoods around those anchors with Cozo
//! - compute simple fit metrics such as node count, edge count, depth, width estimate, and
//!   branching
//! - persist the best candidates and their metrics into `data/graphs/artifacts/registry.json`
//!
//! Why it exists in this repo:
//! - the website should stay snapshot-driven
//! - the extraction and scoring work is still exploratory and native-only
//! - we want to stabilize the artifact shape before promoting any part of this into longer-lived
//!   shared code
//!
//! Expected usage:
//! - run it against a saved backup fixture or real backup DB snapshot
//! - inspect the resulting artifact JSON and registry metadata
//! - tune the search contract, scoring, and neighborhood queries until the chosen artifacts match
//!   the intended visual language
//! - use the saved artifacts as inputs to the website graph rendering code
//!
//! Current limitations:
//! - candidate enumeration is still simple and only samples a small set of anchor kinds
//! - scoring is intentionally shallow, so multiple candidates can tie
//! - node labels for non-anchor nodes still need a richer resolution pass
//! - the presentation graph is still close to the extraction graph and does not yet do meaningful
//!   grouping or collapsing
//!
//! Likely next steps:
//! - improve candidate enumeration so search is motif-aware, not just sampled by node kind
//! - add label recovery for nodes discovered inside bounded neighborhoods
//! - add better scoring for motifs such as `module -> impl -> methods` and
//!   `module -> struct -> fields`
//! - keep multiple artifact presets keyed by target frame and density
//! - make the registry easier for the website to consume directly
//! - once the artifact shape and selection rules stabilize, remove the temporary extraction path
//!   from the site-facing runtime and keep only the frozen assets
//!
//! This file should be treated as a prototype workflow tool, not as the final architecture.

use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    fs,
    path::PathBuf,
};

use color_eyre::eyre::{eyre, Result};
use cozo::{DataValue, NamedRows, Num, ScriptMutability};
use ploke_test_utils::{
    shared_backup_fixture_db, FIXTURE_NODES_CANONICAL, PLOKE_DB_PRIMARY, WS_FIXTURE_01_CANONICAL,
};
use serde::Serialize;

#[derive(Debug, Serialize)]
struct GraphOverviewArtifact {
    fixture: String,
    database_path: String,
    relation_count: usize,
    relations_preview: Vec<String>,
    node_relation_counts: Vec<CountRow>,
    edge_relation_kind_counts: Vec<CountRow>,
    sample_method_names: Vec<String>,
}

#[derive(Debug, Serialize)]
struct GraphArtifact {
    fixture: String,
    source_database: String,
    seed: SeedNode,
    nodes: Vec<GraphNode>,
    edges: Vec<GraphEdge>,
}

#[derive(Debug, Clone, Serialize)]
struct SubgraphSpec {
    id: String,
    source: GraphSourceSpec,
    seed_strategy: SeedStrategy,
    expansion: ExpansionSpec,
    structural: StructuralConstraints,
    visual: VisualConstraints,
    scoring: ScoringWeights,
}

#[derive(Debug, Clone, Serialize)]
struct GraphSourceSpec {
    fixture_id: String,
    database_path: String,
    snapshot_label: String,
}

#[derive(Debug, Clone, Serialize)]
struct SeedStrategy {
    kind: String,
    detail: String,
}

#[derive(Debug, Clone, Serialize)]
struct ExpansionSpec {
    max_depth: usize,
    max_branching_per_node: Option<usize>,
    edge_kinds: Vec<String>,
    direction: String,
}

#[derive(Debug, Clone, Serialize)]
struct StructuralConstraints {
    min_nodes: usize,
    max_nodes: usize,
    min_edges: usize,
    max_edges: usize,
    max_depth: usize,
}

#[derive(Debug, Clone, Serialize)]
struct VisualConstraints {
    target_width_chars: usize,
    target_height_chars: usize,
    max_parallel_siblings: usize,
    preferred_shape: String,
    density_target: String,
}

#[derive(Debug, Clone, Serialize)]
struct ScoringWeights {
    node_count: f32,
    edge_count: f32,
    width_overflow: f32,
    depth_overflow: f32,
    branching_overflow: f32,
}

#[derive(Debug, Clone, Serialize)]
struct SubgraphMetrics {
    node_count: usize,
    edge_count: usize,
    measured_depth: usize,
    estimated_width: usize,
    max_branching: usize,
    density_ratio: f32,
    final_score: f32,
}

#[derive(Debug, Clone, Serialize)]
struct CountMetric {
    key: String,
    count: usize,
}

#[derive(Debug, Clone, Serialize)]
struct ExtractionNode {
    id: String,
    label: String,
    kind: String,
}

#[derive(Debug, Clone, Serialize)]
struct ExtractionEdge {
    source: String,
    target: String,
    relation_kind: String,
}

#[derive(Debug, Clone, Serialize)]
struct ExtractionGraph {
    nodes: Vec<ExtractionNode>,
    edges: Vec<ExtractionEdge>,
}

#[derive(Debug, Clone, Serialize)]
struct PresentationNode {
    id: String,
    label: String,
    kind: String,
    role: String,
}

#[derive(Debug, Clone, Serialize)]
struct PresentationEdge {
    source: String,
    target: String,
    kind: String,
}

#[derive(Debug, Clone, Serialize)]
struct PresentationGraph {
    nodes: Vec<PresentationNode>,
    edges: Vec<PresentationEdge>,
}

#[derive(Debug, Clone, Serialize)]
struct SubgraphArtifact {
    artifact_id: String,
    generated_at: String,
    spec_id: String,
    source: GraphSourceSpec,
    seed: SeedNode,
    metrics: SubgraphMetrics,
    extraction_graph: ExtractionGraph,
    presentation_graph: PresentationGraph,
    tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
struct RegistryEntry {
    artifact_id: String,
    spec_id: String,
    fixture_id: String,
    database_path: String,
    seed_label: String,
    seed_kind: String,
    node_count: usize,
    edge_count: usize,
    measured_depth: usize,
    estimated_width: usize,
    density_ratio: f32,
    final_score: f32,
    tags: Vec<String>,
    artifact_path: String,
}

#[derive(Debug, Serialize)]
struct ArtifactRegistry {
    generated_at: String,
    entries: Vec<RegistryEntry>,
}

#[derive(Debug, Clone, Serialize)]
struct SeedNode {
    id: String,
    label: String,
    kind: String,
}

#[derive(Debug, Clone, Serialize)]
struct GraphNode {
    id: String,
    label: String,
    kind: String,
    role: String,
}

#[derive(Debug, Clone, Serialize)]
struct GraphEdge {
    source: String,
    target: String,
    relation_kind: String,
}

#[derive(Debug, Clone)]
struct CandidateSeed {
    id: String,
    label: String,
    kind: String,
}

#[derive(Debug, Clone)]
struct NeighborhoodEdge {
    source: String,
    target: String,
    relation_kind: String,
    source_kind: String,
    target_kind: String,
}

#[derive(Debug, Serialize)]
struct CountRow {
    key: String,
    count: usize,
}

fn main() -> Result<()> {
    color_eyre::install()?;

    let fixture = std::env::args()
        .nth(1)
        .unwrap_or_else(|| String::from("primary"));
    let probe_dir = PathBuf::from("data/graphs/probes");
    let artifact_dir = PathBuf::from("data/graphs/artifacts");

    let selected = match fixture.as_str() {
        "primary" => &PLOKE_DB_PRIMARY,
        "fixture-nodes" => &FIXTURE_NODES_CANONICAL,
        "workspace" => &WS_FIXTURE_01_CANONICAL,
        other => {
            return Err(eyre!(
                "unknown fixture `{other}`; expected one of: primary, fixture-nodes, workspace"
            ));
        }
    };

    let db = shared_backup_fixture_db(selected)?;
    fs::create_dir_all(&probe_dir)?;
    fs::create_dir_all(&artifact_dir)?;

    let relation_names = db.relations_vec().map_err(|err| eyre!(err.to_string()))?;
    let node_relation_counts = count_rows(
        &raw_query(
            &db,
            r#"
?[relation, count(id)] :=
    *module { id @ 'NOW' },
    relation = "module"
?[relation, count(id)] :=
    *struct { id @ 'NOW' },
    relation = "struct"
?[relation, count(id)] :=
    *enum { id @ 'NOW' },
    relation = "enum"
?[relation, count(id)] :=
    *trait { id @ 'NOW' },
    relation = "trait"
?[relation, count(id)] :=
    *function { id @ 'NOW' },
    relation = "function"
?[relation, count(id)] :=
    *method { id @ 'NOW' },
    relation = "method"
?[relation, count(id)] :=
    *file_mod { owner_id: id @ 'NOW' },
    relation = "file_mod"
"#,
        )?,
        0,
        1,
    );
    let edge_relation_kind_counts = count_rows(
        &raw_query(
            &db,
            r#"
?[relation_kind, count(source_id)] :=
    *syntax_edge { source_id, target_id, relation_kind @ 'NOW' }
:order -count(source_id)
"#,
        )?,
        0,
        1,
    );
    let sample_method_names = extract_string_column(
        &raw_query(
            &db,
            r#"
?[name] := *method { id, name @ 'NOW' }
:limit 12
"#,
        )?,
        "name",
    );

    let artifact = GraphOverviewArtifact {
        fixture: selected.id.to_string(),
        database_path: selected.path().display().to_string(),
        relation_count: relation_names.len(),
        relations_preview: relation_names.iter().take(24).cloned().collect(),
        node_relation_counts,
        edge_relation_kind_counts,
        sample_method_names,
    };
    let overview_path = probe_dir.join(format!("{}-overview.json", selected.id));
    fs::write(&overview_path, serde_json::to_string_pretty(&artifact)?)?;

    let subgraph_spec = default_subgraph_spec(selected.id, selected.path().display().to_string());
    let subgraph_artifacts = search_subgraph_candidates(&db, &subgraph_spec)?;
    let mut registry_entries = Vec::new();
    let mut written_paths = Vec::new();

    for artifact in &subgraph_artifacts {
        let path = artifact_dir.join(format!("{}-{}.json", selected.id, artifact.artifact_id));
        fs::write(&path, serde_json::to_string_pretty(artifact)?)?;
        written_paths.push(path.clone());
        registry_entries.push(RegistryEntry {
            artifact_id: artifact.artifact_id.clone(),
            spec_id: artifact.spec_id.clone(),
            fixture_id: artifact.source.fixture_id.clone(),
            database_path: artifact.source.database_path.clone(),
            seed_label: artifact.seed.label.clone(),
            seed_kind: artifact.seed.kind.clone(),
            node_count: artifact.metrics.node_count,
            edge_count: artifact.metrics.edge_count,
            measured_depth: artifact.metrics.measured_depth,
            estimated_width: artifact.metrics.estimated_width,
            density_ratio: artifact.metrics.density_ratio,
            final_score: artifact.metrics.final_score,
            tags: artifact.tags.clone(),
            artifact_path: path.display().to_string(),
        });
    }
    let registry = ArtifactRegistry {
        generated_at: String::from("2026-04-12"),
        entries: registry_entries,
    };
    let registry_path = artifact_dir.join("registry.json");
    fs::write(&registry_path, serde_json::to_string_pretty(&registry)?)?;
    let best_artifact = subgraph_artifacts
        .first()
        .ok_or_else(|| eyre!("candidate search returned no subgraph artifacts"))?;
    let best_path = written_paths
        .first()
        .ok_or_else(|| eyre!("candidate search returned no artifact paths"))?;

    println!("Temporary graph extraction workflow");
    println!("fixture      : {}", selected.id);
    println!("database     : {}", selected.path().display());
    println!("probe dir    : {}", probe_dir.display());
    println!("artifact dir : {}", artifact_dir.display());
    println!("overview     : {}", overview_path.display());
    println!("best graph   : {}", best_path.display());
    println!("registry     : {}", registry_path.display());
    println!();
    println!("This binary is intentionally temporary. It exists so we can inspect real Ploke");
    println!("graph databases, experiment with neighborhood selection, and export compact");
    println!("website snapshots for `03 / explanation`.");
    println!();
    println!("The long-term target is to remove the `graph-extract` feature and its Ploke");
    println!("database dependencies once the site is rendering frozen graph snapshot assets.");
    println!();
    println!("Schema overview");
    println!("relations    : {}", artifact.relation_count);
    for relation in &artifact.relations_preview {
        println!("  - {relation}");
    }
    if artifact.relation_count > artifact.relations_preview.len() {
        println!(
            "  ... {} more",
            artifact.relation_count - artifact.relations_preview.len()
        );
    }
    println!();
    println!("Node relation counts");
    for row in &artifact.node_relation_counts {
        println!("  - {:<12} {}", row.key, row.count);
    }
    println!();
    println!("Syntax edge relation kinds");
    for row in artifact.edge_relation_kind_counts.iter().take(12) {
        println!("  - {:<24} {}", row.key, row.count);
    }
    println!();
    println!("Sample method names");
    for name in &artifact.sample_method_names {
        println!("  - {name}");
    }
    println!();
    println!("Candidate search");
    println!("  - spec              {}", best_artifact.spec_id);
    println!("  - candidates kept   {}", subgraph_artifacts.len());
    println!("  - best anchor       {}", best_artifact.seed.label);
    println!("  - nodes             {}", best_artifact.metrics.node_count);
    println!("  - edges             {}", best_artifact.metrics.edge_count);
    println!(
        "  - depth/width       {}/{}",
        best_artifact.metrics.measured_depth, best_artifact.metrics.estimated_width
    );
    println!(
        "  - branching/density {}/{}",
        best_artifact.metrics.max_branching, best_artifact.metrics.density_ratio
    );
    println!(
        "  - score             {:.2}",
        best_artifact.metrics.final_score
    );

    drop(db);
    Ok(())
}

fn raw_query(db: &ploke_db::Database, query: &str) -> Result<NamedRows, ploke_db::DbError> {
    db.run_script(query, BTreeMap::new(), ScriptMutability::Immutable)
        .map_err(ploke_db::DbError::from)
}

fn default_subgraph_spec(fixture_id: &str, database_path: String) -> SubgraphSpec {
    SubgraphSpec {
        id: format!("{fixture_id}-compact-explanation"),
        source: GraphSourceSpec {
            fixture_id: fixture_id.to_string(),
            database_path,
            snapshot_label: String::from("compact explanation"),
        },
        seed_strategy: SeedStrategy {
            kind: String::from("candidate-search"),
            detail: String::from("sample method/struct anchors, bounded cozo neighborhoods"),
        },
        expansion: ExpansionSpec {
            max_depth: 2,
            max_branching_per_node: Some(8),
            edge_kinds: vec![
                String::from("Contains"),
                String::from("ImplAssociatedItem"),
                String::from("TraitAssociatedItem"),
                String::from("StructField"),
            ],
            direction: String::from("undirected"),
        },
        structural: StructuralConstraints {
            min_nodes: 5,
            max_nodes: 14,
            min_edges: 4,
            max_edges: 16,
            max_depth: 3,
        },
        visual: VisualConstraints {
            target_width_chars: 140,
            target_height_chars: 40,
            max_parallel_siblings: 8,
            preferred_shape: String::from("narrow"),
            density_target: String::from("medium"),
        },
        scoring: ScoringWeights {
            node_count: 1.5,
            edge_count: 1.0,
            width_overflow: 3.0,
            depth_overflow: 2.0,
            branching_overflow: 2.5,
        },
    }
}

fn search_subgraph_candidates(
    db: &ploke_db::Database,
    spec: &SubgraphSpec,
) -> Result<Vec<SubgraphArtifact>, ploke_db::DbError> {
    let candidates = enumerate_candidate_seeds(db)?;
    let mut artifacts = Vec::new();

    for candidate in candidates {
        if let Some(artifact) = build_candidate_artifact(db, spec, &candidate)? {
            artifacts.push(artifact);
        }
    }

    artifacts.sort_by(|left, right| {
        right
            .metrics
            .final_score
            .partial_cmp(&left.metrics.final_score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    artifacts.truncate(6);
    Ok(artifacts)
}

fn enumerate_candidate_seeds(
    db: &ploke_db::Database,
) -> Result<Vec<CandidateSeed>, ploke_db::DbError> {
    let rows = raw_query(
        db,
        r#"
?[id, name, kind] := *struct { id, name @ 'NOW' }, kind = "struct"
?[id, name, kind] := *method { id, name @ 'NOW' }, kind = "method"
:limit 48
"#,
    )?;
    let id_index = rows
        .headers
        .iter()
        .position(|header| header == "id")
        .unwrap_or(0);
    let name_index = rows
        .headers
        .iter()
        .position(|header| header == "name")
        .unwrap_or(1);
    let kind_index = rows
        .headers
        .iter()
        .position(|header| header == "kind")
        .unwrap_or(2);
    let mut candidates = Vec::new();

    for row in &rows.rows {
        let Some(id) = row.get(id_index).map(render_data_value) else {
            continue;
        };
        let Some(label) = row.get(name_index).map(render_data_value) else {
            continue;
        };
        let Some(kind) = row.get(kind_index).map(render_data_value) else {
            continue;
        };
        candidates.push(CandidateSeed { id, label, kind });
    }

    Ok(candidates)
}

fn build_candidate_artifact(
    db: &ploke_db::Database,
    spec: &SubgraphSpec,
    candidate: &CandidateSeed,
) -> Result<Option<SubgraphArtifact>, ploke_db::DbError> {
    let neighborhood_edges = query_bounded_neighborhood(db, candidate, spec)?;
    if neighborhood_edges.is_empty() {
        return Ok(None);
    }

    let graph = build_graph_from_edges(spec, candidate, &neighborhood_edges);
    let metrics = compute_metrics(&graph, spec);
    let tags = build_tags(&graph, &metrics, spec);

    Ok(Some(SubgraphArtifact {
        artifact_id: format!("candidate-{}", slugify(&graph.seed.label)),
        generated_at: String::from("2026-04-12"),
        spec_id: spec.id.clone(),
        source: spec.source.clone(),
        seed: graph.seed.clone(),
        metrics,
        extraction_graph: ExtractionGraph {
            nodes: graph
                .nodes
                .iter()
                .map(|node| ExtractionNode {
                    id: node.id.clone(),
                    label: node.label.clone(),
                    kind: node.kind.clone(),
                })
                .collect(),
            edges: graph
                .edges
                .iter()
                .map(|edge| ExtractionEdge {
                    source: edge.source.clone(),
                    target: edge.target.clone(),
                    relation_kind: edge.relation_kind.clone(),
                })
                .collect(),
        },
        presentation_graph: PresentationGraph {
            nodes: graph
                .nodes
                .iter()
                .map(|node| PresentationNode {
                    id: node.id.clone(),
                    label: node.label.clone(),
                    kind: node.kind.clone(),
                    role: node.role.clone(),
                })
                .collect(),
            edges: graph
                .edges
                .iter()
                .map(|edge| PresentationEdge {
                    source: edge.source.clone(),
                    target: edge.target.clone(),
                    kind: edge.relation_kind.clone(),
                })
                .collect(),
        },
        tags,
    }))
}

fn query_bounded_neighborhood(
    db: &ploke_db::Database,
    candidate: &CandidateSeed,
    spec: &SubgraphSpec,
) -> Result<Vec<NeighborhoodEdge>, ploke_db::DbError> {
    let edge_kinds = spec
        .expansion
        .edge_kinds
        .iter()
        .map(|kind| format!("\"{kind}\""))
        .collect::<Vec<_>>()
        .join(", ");
    let query = format!(
        r#"
seed[id] := id = to_uuid("{seed_id}")

selected_edge[src, dst, rel, source_kind, target_kind] :=
  *syntax_edge {{
    source_id: src,
    target_id: dst,
    relation_kind: rel,
    source_kind,
    target_kind @ 'NOW'
  }},
  rel in [{edge_kinds}]

frontier[node, min(depth)] := seed[node], depth = 0
frontier[dst, min(depth)] := frontier[src, prev], selected_edge[src, dst, _, _, _], depth = prev + 1, depth <= {max_depth}
frontier[src, min(depth)] := frontier[dst, prev], selected_edge[src, dst, _, _, _], depth = prev + 1, depth <= {max_depth}

bounded_edge[src, dst, rel, source_kind, target_kind] :=
  selected_edge[src, dst, rel, source_kind, target_kind],
  frontier[src, _],
  frontier[dst, _]

?[src, dst, rel, source_kind, target_kind] := bounded_edge[src, dst, rel, source_kind, target_kind]
:limit 200
"#,
        seed_id = candidate.id,
        edge_kinds = edge_kinds,
        max_depth = spec.expansion.max_depth
    );
    let rows = raw_query(db, &query)?;
    let src_index = rows
        .headers
        .iter()
        .position(|header| header == "src")
        .unwrap_or(0);
    let dst_index = rows
        .headers
        .iter()
        .position(|header| header == "dst")
        .unwrap_or(1);
    let rel_index = rows
        .headers
        .iter()
        .position(|header| header == "rel")
        .unwrap_or(2);
    let source_kind_index = rows
        .headers
        .iter()
        .position(|header| header == "source_kind")
        .unwrap_or(3);
    let target_kind_index = rows
        .headers
        .iter()
        .position(|header| header == "target_kind")
        .unwrap_or(4);

    Ok(rows
        .rows
        .iter()
        .filter_map(|row| {
            Some(NeighborhoodEdge {
                source: row.get(src_index).map(render_data_value)?,
                target: row.get(dst_index).map(render_data_value)?,
                relation_kind: row.get(rel_index).map(render_data_value)?,
                source_kind: row.get(source_kind_index).map(render_data_value)?,
                target_kind: row.get(target_kind_index).map(render_data_value)?,
            })
        })
        .collect())
}

fn build_graph_from_edges(
    spec: &SubgraphSpec,
    candidate: &CandidateSeed,
    neighborhood_edges: &[NeighborhoodEdge],
) -> GraphArtifact {
    let mut nodes = vec![GraphNode {
        id: candidate.id.clone(),
        label: candidate.label.clone(),
        kind: candidate.kind.clone(),
        role: String::from("anchor"),
    }];
    let mut edges = Vec::new();

    for edge in neighborhood_edges {
        push_node(
            &mut nodes,
            GraphNode {
                id: edge.source.clone(),
                label: fallback_node_label(&edge.source, &edge.source_kind, candidate),
                kind: edge.source_kind.clone(),
                role: role_for_node(&edge.source, &candidate.id),
            },
        );
        push_node(
            &mut nodes,
            GraphNode {
                id: edge.target.clone(),
                label: fallback_node_label(&edge.target, &edge.target_kind, candidate),
                kind: edge.target_kind.clone(),
                role: role_for_node(&edge.target, &candidate.id),
            },
        );
        edges.push(GraphEdge {
            source: edge.source.clone(),
            target: edge.target.clone(),
            relation_kind: edge.relation_kind.clone(),
        });
    }

    GraphArtifact {
        fixture: spec.source.fixture_id.clone(),
        source_database: spec.source.database_path.clone(),
        seed: SeedNode {
            id: candidate.id.clone(),
            label: candidate.label.clone(),
            kind: candidate.kind.clone(),
        },
        nodes,
        edges,
    }
}

fn push_node(nodes: &mut Vec<GraphNode>, node: GraphNode) {
    if nodes.iter().any(|existing| existing.id == node.id) {
        return;
    }
    nodes.push(node);
}

fn role_for_node(node_id: &str, seed_id: &str) -> String {
    if node_id == seed_id {
        String::from("anchor")
    } else {
        String::from("neighbor")
    }
}

fn fallback_node_label(node_id: &str, node_kind: &str, candidate: &CandidateSeed) -> String {
    if node_id == candidate.id {
        candidate.label.clone()
    } else {
        format!("{}:{}", node_kind.to_ascii_lowercase(), short_id(node_id))
    }
}

fn compute_metrics(graph: &GraphArtifact, spec: &SubgraphSpec) -> SubgraphMetrics {
    let node_count = graph.nodes.len();
    let edge_count = graph.edges.len();
    let adjacency = build_undirected_adjacency(graph);
    let depth_map = bfs_depths(&graph.seed.id, &adjacency);
    let measured_depth = depth_map.values().copied().max().unwrap_or(0);

    let mut layer_counts = BTreeMap::<usize, usize>::new();
    for depth in depth_map.values().copied() {
        *layer_counts.entry(depth).or_default() += 1;
    }
    let estimated_width = layer_counts.values().copied().max().unwrap_or(node_count);
    let max_branching = adjacency
        .values()
        .map(|neighbors| neighbors.len())
        .max()
        .unwrap_or(0);
    let density_ratio = if node_count <= 1 {
        0.0
    } else {
        edge_count as f32 / (node_count.saturating_sub(1) as f32)
    };
    let final_score = score_candidate(
        node_count,
        edge_count,
        measured_depth,
        estimated_width,
        max_branching,
        spec,
    );

    SubgraphMetrics {
        node_count,
        edge_count,
        measured_depth,
        estimated_width,
        max_branching,
        density_ratio,
        final_score,
    }
}

fn build_undirected_adjacency(graph: &GraphArtifact) -> BTreeMap<String, BTreeSet<String>> {
    let mut adjacency = BTreeMap::<String, BTreeSet<String>>::new();
    for node in &graph.nodes {
        adjacency.entry(node.id.clone()).or_default();
    }
    for edge in &graph.edges {
        adjacency
            .entry(edge.source.clone())
            .or_default()
            .insert(edge.target.clone());
        adjacency
            .entry(edge.target.clone())
            .or_default()
            .insert(edge.source.clone());
    }
    adjacency
}

fn bfs_depths(
    root_id: &str,
    adjacency: &BTreeMap<String, BTreeSet<String>>,
) -> BTreeMap<String, usize> {
    let mut depths = BTreeMap::<String, usize>::new();
    let mut queue = VecDeque::<String>::new();
    depths.insert(root_id.to_string(), 0);
    queue.push_back(root_id.to_string());

    while let Some(node) = queue.pop_front() {
        let depth = depths.get(&node).copied().unwrap_or(0);
        if let Some(neighbors) = adjacency.get(&node) {
            for neighbor in neighbors {
                if depths.contains_key(neighbor) {
                    continue;
                }
                depths.insert(neighbor.clone(), depth + 1);
                queue.push_back(neighbor.clone());
            }
        }
    }

    depths
}

fn score_candidate(
    node_count: usize,
    edge_count: usize,
    measured_depth: usize,
    estimated_width: usize,
    max_branching: usize,
    spec: &SubgraphSpec,
) -> f32 {
    let mut score = 100.0;
    score -= overflow_penalty(
        node_count,
        spec.structural.min_nodes,
        spec.structural.max_nodes,
        spec.scoring.node_count,
    );
    score -= overflow_penalty(
        edge_count,
        spec.structural.min_edges,
        spec.structural.max_edges,
        spec.scoring.edge_count,
    );
    score -= overflow_penalty(
        measured_depth,
        0,
        spec.structural.max_depth,
        spec.scoring.depth_overflow,
    );
    score -= overflow_penalty(
        estimated_width,
        0,
        spec.visual.max_parallel_siblings,
        spec.scoring.width_overflow,
    );
    score -= overflow_penalty(
        max_branching,
        0,
        spec.expansion
            .max_branching_per_node
            .unwrap_or(spec.visual.max_parallel_siblings),
        spec.scoring.branching_overflow,
    );
    score.max(0.0)
}

fn overflow_penalty(value: usize, min: usize, max: usize, weight: f32) -> f32 {
    if value < min {
        (min - value) as f32 * weight
    } else if value > max {
        (value - max) as f32 * weight
    } else {
        0.0
    }
}

fn build_tags(
    graph: &GraphArtifact,
    metrics: &SubgraphMetrics,
    spec: &SubgraphSpec,
) -> Vec<String> {
    let mut tags = vec![
        spec.visual.preferred_shape.clone(),
        spec.visual.density_target.clone(),
        String::from("temporary-extractor"),
    ];
    let relation_kinds: BTreeSet<_> = graph
        .edges
        .iter()
        .map(|edge| edge.relation_kind.as_str())
        .collect();
    if relation_kinds.contains("ImplAssociatedItem") {
        tags.push(String::from("impl-cluster"));
    }
    if relation_kinds.contains("StructField") {
        tags.push(String::from("struct-field"));
    }
    if metrics.estimated_width <= spec.visual.max_parallel_siblings {
        tags.push(String::from("frame-fit"));
    }
    tags
}

fn short_id(id: &str) -> String {
    id.chars().take(8).collect()
}

fn slugify(label: &str) -> String {
    let mut slug = String::new();
    let mut prev_dash = false;
    for ch in label.chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() {
            slug.push(lower);
            prev_dash = false;
        } else if !prev_dash {
            slug.push('-');
            prev_dash = true;
        }
    }
    slug.trim_matches('-').to_string()
}

fn extract_string_column(rows: &NamedRows, column_name: &str) -> Vec<String> {
    let Some(index) = rows.headers.iter().position(|header| header == column_name) else {
        return Vec::new();
    };

    rows.rows
        .iter()
        .filter_map(|row| row.get(index))
        .map(render_data_value)
        .collect()
}

fn count_rows(rows: &NamedRows, key_index: usize, count_index: usize) -> Vec<CountRow> {
    rows.rows
        .iter()
        .filter_map(|row| {
            let key = row.get(key_index).map(render_data_value)?;
            let count = row.get(count_index).and_then(data_value_to_usize)?;
            Some(CountRow { key, count })
        })
        .collect()
}

fn data_value_to_usize(value: &DataValue) -> Option<usize> {
    match value {
        DataValue::Num(Num::Int(n)) => usize::try_from(*n).ok(),
        _ => None,
    }
}

fn render_data_value(value: &DataValue) -> String {
    if let Some(text) = value.get_str() {
        return text.to_string();
    }

    match value {
        DataValue::Uuid(uuid) => uuid.0.to_string(),
        other => format!("{other:?}"),
    }
}

fn print_raw_query(db: &ploke_db::Database, query: &str) -> Result<(), ploke_db::DbError> {
    let result = db.raw_query(query)?;
    println!("headers: {:?}", result.headers);
    for (idx, row) in result.rows.iter().enumerate() {
        println!("row {idx}: {:?}", row);
    }
    Ok(())
}
