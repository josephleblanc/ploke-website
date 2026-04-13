#![cfg(not(target_arch = "wasm32"))]

use std::{collections::BTreeMap, fs, path::PathBuf};

use color_eyre::eyre::{eyre, Result};
use cozo::{DataValue, NamedRows, Num, ScriptMutability};
use ploke_db::helpers::{self, PrimaryNodeRow};
use ploke_test_utils::{
    fixtures_crates_dir, shared_backup_fixture_db, FIXTURE_NODES_CANONICAL, PLOKE_DB_PRIMARY,
    WS_FIXTURE_01_CANONICAL,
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

#[derive(Debug, Serialize)]
struct SeedNode {
    id: String,
    label: String,
    kind: String,
}

#[derive(Debug)]
struct ResolvedSeed {
    id: String,
    label: String,
    file_path: PathBuf,
}

#[derive(Debug, Serialize)]
struct GraphNode {
    id: String,
    label: String,
    kind: String,
    role: String,
}

#[derive(Debug, Serialize)]
struct GraphEdge {
    source: String,
    target: String,
    relation_kind: String,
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

    let graph_artifact =
        build_seed_artifact(&db, selected.id, selected.path().display().to_string())?;
    let graph_artifact_path = artifact_dir.join(format!("{}-seed-method-new.json", selected.id));
    fs::write(
        &graph_artifact_path,
        serde_json::to_string_pretty(&graph_artifact)?,
    )?;

    println!("Temporary graph extraction workflow");
    println!("fixture      : {}", selected.id);
    println!("database     : {}", selected.path().display());
    println!("probe dir    : {}", probe_dir.display());
    println!("artifact dir : {}", artifact_dir.display());
    println!("overview     : {}", overview_path.display());
    println!("graph        : {}", graph_artifact_path.display());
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

    drop(db);
    Ok(())
}

fn raw_query(db: &ploke_db::Database, query: &str) -> Result<NamedRows, ploke_db::DbError> {
    db.run_script(query, BTreeMap::new(), ScriptMutability::Immutable)
        .map_err(ploke_db::DbError::from)
}

fn build_seed_artifact(
    db: &ploke_db::Database,
    fixture_id: &str,
    database_path: String,
) -> Result<GraphArtifact, ploke_db::DbError> {
    let seed = choose_seed(db, fixture_id)?;
    let seed_row = resolve_seed(db, &seed)?;

    let seed_id = seed_row.id.clone();
    let seed_label = seed_row.label.clone();
    let seed_kind = seed.relation.clone();
    let resolved_edges = helpers::graph_resolve_edges(
        db,
        &seed.relation,
        &seed_row.file_path,
        &seed.module_path,
        &seed.name,
    )?;

    let mut nodes = vec![GraphNode {
        id: seed_id.clone(),
        label: seed_label.clone(),
        kind: seed_kind.clone(),
        role: String::from("seed"),
    }];
    let mut edges = Vec::new();

    for edge in resolved_edges {
        let source_id = edge.source_id.to_string();
        let target_id = edge.target_id.to_string();

        push_node(
            &mut nodes,
            GraphNode {
                id: source_id.clone(),
                label: edge.source_name.clone(),
                kind: role_kind_for_source(&source_id, &seed_id, &seed_kind),
                role: role_for_node(&source_id, &seed_id),
            },
        );
        push_node(
            &mut nodes,
            GraphNode {
                id: target_id.clone(),
                label: edge.target_name.clone(),
                kind: String::from("neighbor"),
                role: role_for_node(&target_id, &seed_id),
            },
        );
        edges.push(GraphEdge {
            source: source_id.to_owned(),
            target: target_id.to_owned(),
            relation_kind: edge.relation_kind,
        });
    }

    Ok(GraphArtifact {
        fixture: fixture_id.to_string(),
        source_database: database_path,
        seed: SeedNode {
            id: seed_id,
            label: seed_label,
            kind: seed_kind.to_owned(),
        },
        nodes,
        edges,
    })
}

fn choose_seed(
    db: &ploke_db::Database,
    fixture_id: &str,
) -> Result<PrimaryNodeRow, ploke_db::DbError> {
    if fixture_id == FIXTURE_NODES_CANONICAL.id {
        return Ok(PrimaryNodeRow {
            relation: String::from("method"),
            name: String::from("new"),
            file_path: fixtures_crates_dir()
                .join("fixture_nodes")
                .join("src/impls.rs"),
            module_path: vec![String::from("crate"), String::from("impls")],
        });
    }

    helpers::list_primary_nodes(db)?
        .into_iter()
        .next()
        .ok_or_else(|| {
            ploke_db::DbError::Cozo(String::from(
                "no primary nodes available for seed selection",
            ))
        })
}

fn resolve_seed(
    db: &ploke_db::Database,
    seed: &PrimaryNodeRow,
) -> Result<ResolvedSeed, ploke_db::DbError> {
    if let Some(row) = helpers::graph_resolve_exact(
        db,
        &seed.relation,
        &seed.file_path,
        &seed.module_path,
        &seed.name,
    )?
    .into_iter()
    .next()
    {
        return Ok(ResolvedSeed {
            id: row.id.to_string(),
            label: row.name,
            file_path: row.file_path,
        });
    }

    helpers::resolve_nodes_by_canon(db, &seed.relation, &seed.module_path, &seed.name)?
        .into_iter()
        .next()
        .map(|row| ResolvedSeed {
            id: row.id.to_string(),
            label: row.name,
            file_path: row.file_path,
        })
        .ok_or_else(|| {
            ploke_db::DbError::Cozo(format!(
                "seed did not resolve by exact path or canonical module path: relation={} name={} module_path={:?}",
                seed.relation, seed.name, seed.module_path
            ))
        })
}

fn push_node(nodes: &mut Vec<GraphNode>, node: GraphNode) {
    if nodes.iter().any(|existing| existing.id == node.id) {
        return;
    }
    nodes.push(node);
}

fn role_for_node(node_id: &str, seed_id: &str) -> String {
    if node_id == seed_id {
        String::from("seed")
    } else {
        String::from("neighbor")
    }
}

fn role_kind_for_source(source_id: &str, seed_id: &str, seed_kind: &str) -> String {
    if source_id == seed_id {
        seed_kind.to_string()
    } else {
        String::from("neighbor")
    }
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
