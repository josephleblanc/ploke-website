#![cfg(not(target_arch = "wasm32"))]

use std::{env, fs, path::PathBuf};

use color_eyre::eyre::{eyre, Result};
use ploke_db::Database;
use ploke_db::QueryResult;
use ploke_test_utils::{backup_db_fixture, shared_backup_fixture_db, FIXTURE_NODES_CANONICAL};
use std::sync::Arc;

#[derive(Debug, Clone, Copy)]
enum OutputFormat {
    Rows,
    Debug,
}

#[derive(Debug)]
struct Cli {
    target: Target,
    query: String,
    mutable: bool,
    at_timestamp_micros: Option<i64>,
    format: OutputFormat,
}

#[derive(Debug)]
enum Target {
    FixtureId(String),
    BackupPath(PathBuf),
}

#[derive(Debug)]
enum OpenedDb {
    Shared(Arc<Database>),
    Owned(Database),
}

fn main() -> Result<()> {
    color_eyre::install()?;

    let cli = parse_args(env::args().skip(1).collect())?;
    let (target_label, database_path, db) = open_target(&cli)?;
    let result = run_query(db.as_db(), &cli)?;

    println!("target   : {target_label}");
    println!("database : {}", database_path.display());
    println!("rows     : {}", result.rows.len());
    println!("headers  : {:?}", result.headers);
    println!();

    match cli.format {
        OutputFormat::Rows => print_rows(&result),
        OutputFormat::Debug => print!("{}", result.debug_string_all()),
    }

    Ok(())
}

fn parse_args(args: Vec<String>) -> Result<Cli> {
    let mut target = Target::FixtureId(String::from("fixture-nodes"));
    let mut inline_query: Option<String> = None;
    let mut query_file: Option<PathBuf> = None;
    let mut backup_path: Option<PathBuf> = None;
    let mut mutable = false;
    let mut at_timestamp_micros = None;
    let mut format = OutputFormat::Rows;

    let mut idx = 0;
    if let Some(first) = args.first() {
        match first.as_str() {
            other if !other.starts_with('-') => {
                target = Target::FixtureId(normalize_fixture_id(other));
                idx = 1;

                if let Some(second) = args.get(1) {
                    if !second.starts_with('-') {
                        inline_query = Some(second.clone());
                        idx = 2;
                    }
                }
            }
            _ => {}
        }
    }

    while idx < args.len() {
        match args[idx].as_str() {
            "--db-path" => {
                idx += 1;
                let value = args
                    .get(idx)
                    .ok_or_else(|| eyre!("expected backup path after --db-path"))?;
                backup_path = Some(PathBuf::from(value));
            }
            "--list-targets" => {
                print_targets();
                std::process::exit(0);
            }
            "--query" => {
                idx += 1;
                let value = args
                    .get(idx)
                    .ok_or_else(|| eyre!("expected query text after --query"))?;
                inline_query = Some(value.clone());
            }
            "--file" => {
                idx += 1;
                let value = args
                    .get(idx)
                    .ok_or_else(|| eyre!("expected path after --file"))?;
                query_file = Some(PathBuf::from(value));
            }
            "--mut" => mutable = true,
            "--at" => {
                idx += 1;
                let value = args
                    .get(idx)
                    .ok_or_else(|| eyre!("expected timestamp after --at"))?;
                at_timestamp_micros = Some(
                    value
                        .parse::<i64>()
                        .map_err(|_| eyre!("invalid timestamp `{value}`; expected i64 micros"))?,
                );
            }
            "--format" => {
                idx += 1;
                let value = args
                    .get(idx)
                    .ok_or_else(|| eyre!("expected format after --format"))?;
                format = match value.as_str() {
                    "rows" => OutputFormat::Rows,
                    "debug" => OutputFormat::Debug,
                    other => {
                        return Err(eyre!(
                            "unknown format `{other}`; expected one of: rows, debug"
                        ));
                    }
                };
            }
            "--help" | "-h" => {
                print_usage();
                std::process::exit(0);
            }
            other => {
                return Err(eyre!("unknown argument `{other}`"));
            }
        }
        idx += 1;
    }

    if inline_query.is_some() && query_file.is_some() {
        return Err(eyre!("use either --query or --file, not both"));
    }

    if backup_path.is_some() {
        target = Target::BackupPath(backup_path.unwrap());
    }

    if mutable && at_timestamp_micros.is_some() {
        return Err(eyre!("--mut cannot be combined with --at"));
    }

    let query = match (inline_query, query_file) {
        (Some(query), None) => query,
        (None, Some(path)) => fs::read_to_string(&path)
            .map_err(|err| eyre!("failed to read query file `{}`: {err}", path.display()))?,
        (None, None) => {
            print_usage();
            return Err(eyre!("missing query; provide --query or --file"));
        }
        (Some(_), Some(_)) => unreachable!(),
    };

    Ok(Cli {
        target,
        query,
        mutable,
        at_timestamp_micros,
        format,
    })
}

fn normalize_fixture_id(value: &str) -> String {
    match value {
        "fixture-nodes" => String::from("fixture_nodes_canonical"),
        "primary" => String::from("ploke_db_primary"),
        "workspace" => String::from("ws_fixture_01_canonical"),
        other => other.to_string(),
    }
}

fn open_target(cli: &Cli) -> Result<(String, PathBuf, OpenedDb)> {
    match &cli.target {
        Target::FixtureId(id) => {
            let fixture = backup_db_fixture(id).ok_or_else(|| {
                eyre!(
                    "unknown fixture id `{}`; use --list-targets to see registered backups",
                    id
                )
            })?;
            let db = shared_backup_fixture_db(fixture)
                .map_err(|err| eyre!("failed to open fixture `{}`: {err}", fixture.id))?;
            Ok((fixture.id.to_string(), fixture.path(), OpenedDb::Shared(db)))
        }
        Target::BackupPath(path) => {
            let db = futures::executor::block_on(Database::create_new_backup_default(path))
                .map_err(|err| eyre!("failed to restore backup `{}`: {err}", path.display()))?;
            Ok((
                format!("backup:{}", path.display()),
                path.clone(),
                OpenedDb::Owned(db),
            ))
        }
    }
}

impl OpenedDb {
    fn as_db(&self) -> &Database {
        match self {
            Self::Shared(db) => db.as_ref(),
            Self::Owned(db) => db,
        }
    }
}

fn print_targets() {
    eprintln!("Registered backup targets:");
    eprintln!("  fixture-nodes -> fixture_nodes_canonical");
    eprintln!("  primary       -> ploke_db_primary");
    eprintln!("  workspace     -> ws_fixture_01_canonical");
    eprintln!();
    eprintln!("Exact fixture ids:");
    for id in [
        "fixture_nodes_canonical",
        "fixture_nodes_local_embeddings",
        "ploke_db_primary",
        "ws_fixture_01_canonical",
        "ws_fixture_01_member_single",
        "ploke_db_orphaned",
        "fixture_nodes_multi_embedding_schema_v1_legacy",
    ] {
        if let Some(fixture) = backup_db_fixture(id) {
            eprintln!("  {id:<42} {}", fixture.path().display());
        }
    }
}

fn run_query(db: &ploke_db::Database, cli: &Cli) -> Result<QueryResult, ploke_db::DbError> {
    if cli.mutable {
        return db.raw_query_mut(&cli.query);
    }

    if let Some(timestamp_micros) = cli.at_timestamp_micros {
        return db.raw_query_at_timestamp(&cli.query, timestamp_micros);
    }

    db.raw_query(&cli.query)
}

fn print_rows(result: &QueryResult) {
    for (row_idx, row) in result.rows.iter().enumerate() {
        println!("row {row_idx}");
        for (header, value) in result.headers.iter().zip(row.iter()) {
            println!("  {header}: {value:?}");
        }
    }
}

fn print_usage() {
    eprintln!("Usage:");
    eprintln!("  cargo run --features graph-extract --bin cozo-query -- \"<cozo>\"");
    eprintln!("  cargo run --features graph-extract --bin cozo-query -- --query \"<cozo>\"");
    eprintln!(
        "  cargo run --features graph-extract --bin cozo-query -- primary --file path/to/query.cozo"
    );
    eprintln!(
        "  cargo run --features graph-extract --bin cozo-query -- --db-path /abs/path/to/backup.sqlite \"<cozo>\""
    );
    eprintln!();
    eprintln!("Targets:");
    eprintln!("  fixture-nodes (default) | primary | workspace | <registered fixture id>");
    eprintln!();
    eprintln!("Options:");
    eprintln!("  <cozo>              Shorthand inline query");
    eprintln!("  --db-path <path>    Open an arbitrary Cozo backup .sqlite");
    eprintln!("  --list-targets      Print known backup fixture ids and paths");
    eprintln!("  --query <text>      Inline Cozo query");
    eprintln!("  --file <path>       Read Cozo query from file");
    eprintln!("  --mut               Run as mutable query");
    eprintln!("  --at <micros>       Run immutable historical query by rewriting @ 'NOW'");
    eprintln!("  --format <rows|debug>");
}
