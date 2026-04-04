use std::path::PathBuf;

use clap::{Parser, Subcommand};
use rusqlite::{params, Connection};
use serde::Serialize;

#[derive(Parser, Debug)]
#[command(name = "AbleFolder-cli", version, about = "Command-line interface for AbleFolder")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Scan library or refresh projects.
    Scan {
        /// Optional root path to (re)scan. If omitted, uses configured root.
        path: Option<PathBuf>,
    },
    /// Simple search across projects (FTS index when available).
    Search {
        /// Query string (supports multiple words).
        query: Vec<String>,
    },
    /// Operations on a single project by id.
    Project {
        #[command(subcommand)]
        command: ProjectCommands,
    },
    /// Maintenance and health tools.
    Health {
        #[command(subcommand)]
        command: HealthCommands,
    },
    /// Library-level statistics and reports.
    Stats,
    /// Experimental OSC controls for Ableton Live.
    Live {
        #[command(subcommand)]
        command: LiveCommands,
    },
}

#[derive(Subcommand, Debug)]
enum ProjectCommands {
    /// Archive a project folder as ZIP into target directory.
    Zip {
        project_id: i64,
        target_dir: PathBuf,
    },
    /// Export project markers as a CUE file.
    ExportCue {
        project_id: i64,
        cue_path: PathBuf,
    },
    /// (Planned) Consolidate samples into project folder.
    ConsolidateSamples { project_id: i64 },
    /// List plugins referenced by a project.
    Plugins {
        project_id: i64,
        /// Show only missing plugins (no match in local plugin registry).
        #[arg(long)]
        missing: bool,
    },
    /// Analyze plugins referenced by a project (DB-backed, safe).
    PluginAnalyze {
        project_id: i64,
        /// Group results by: type | vendor | format
        #[arg(long, default_value = "type")]
        by: String,
        /// Show only missing plugins.
        #[arg(long)]
        missing_only: bool,
        /// Output JSON.
        #[arg(long)]
        json: bool,
    },
    /// Repair a single sample path in the project's current .als (creates .als.bak).
    SampleRepair {
        project_id: i64,
        old_path: String,
        new_path: String,
    },
    /// Open project in Ableton Live using configured installation.
    Open {
        project_id: i64,
    },
    /// Show basic project info (status, BPM, key, tags, health).
    Info {
        project_id: i64,
    },
}

#[derive(Subcommand, Debug)]
enum HealthCommands {
    /// Recalculate health score/level for all projects.
    RecalcAll,
}

#[derive(Subcommand, Debug)]
enum LiveCommands {
    Play {
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
        #[arg(long, default_value_t = 9000)]
        port: u16,
    },
    Stop {
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
        #[arg(long, default_value_t = 9000)]
        port: u16,
    },
    Tempo {
        bpm: f64,
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
        #[arg(long, default_value_t = 9000)]
        port: u16,
    },
}

fn main() {
    let cli = Cli::parse();

    let conn = match AbleFolder_lib::db::init_default_db() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Failed to open AbleFolder database: {e}");
            std::process::exit(1);
        }
    };

    if let Err(e) = run(cli, &conn) {
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn run(cli: Cli, conn: &Connection) -> Result<(), String> {
    match cli.command {
        Commands::Scan { path } => cmd_scan(conn, path),
        Commands::Search { query } => cmd_search(conn, query),
        Commands::Project { command } => match command {
            ProjectCommands::Zip {
                project_id,
                target_dir,
            } => {
                let zip_path = AbleFolder_lib::archive::archive_project(conn, project_id, &target_dir)?;
                println!("{}", zip_path.to_string_lossy());
                Ok(())
            }
            ProjectCommands::ExportCue {
                project_id,
                cue_path,
            } => {
                AbleFolder_lib::exports::export_cue(conn, project_id, &cue_path)?;
                println!("{}", cue_path.to_string_lossy());
                Ok(())
            }
            ProjectCommands::ConsolidateSamples { project_id } => {
                let copied = AbleFolder_lib::samples::consolidate_project_samples(conn, project_id)?;
                println!("Consolidated {} sample file(s)", copied);
                Ok(())
            }
            ProjectCommands::Plugins { project_id, missing } => {
                let mut stmt = conn.prepare(
                    "SELECT name, plugin_type, system_plugin_id FROM project_plugins WHERE project_id = ?1 ORDER BY plugin_type, name",
                ).map_err(|e| e.to_string())?;
                let rows = stmt.query_map(params![project_id], |row| {
                    let name: String = row.get(0)?;
                    let plugin_type: String = row.get(1)?;
                    let system_plugin_id: Option<i64> = row.get(2)?;
                    Ok((name, plugin_type, system_plugin_id))
                }).map_err(|e| e.to_string())?;

                for r in rows.flatten() {
                    let is_missing = r.2.is_none();
                    if missing && !is_missing {
                        continue;
                    }
                    if is_missing {
                        println!("- [{}] {} (missing)", r.1, r.0);
                    } else {
                        println!("- [{}] {}", r.1, r.0);
                    }
                }
                Ok(())
            }
            ProjectCommands::PluginAnalyze { project_id, by, missing_only, json } => {
                cmd_plugin_analyze(conn, project_id, &by, missing_only, json)
            }
            ProjectCommands::SampleRepair { project_id, old_path, new_path } => {
                AbleFolder_lib::samples::apply_sample_repair(conn, project_id, &old_path, &new_path)?;
                println!("OK");
                Ok(())
            }
            ProjectCommands::Open { project_id } => {
                let project = AbleFolder_lib::db::queries::get_project_by_id(conn, project_id)
                    .map_err(|e| format!("Failed to load project {project_id}: {e}"))?;
                if let Some(set_path) = project.current_set_path {
                    if let Err(e) = AbleFolder_lib::ableton::open_in_ableton_path(&set_path) {
                        return Err(format!("Failed to open in Ableton: {e}"));
                    }
                    println!("Opened project {} in Ableton: {}", project.id, set_path);
                    Ok(())
                } else {
                    Err("Project has no current_set_path; open from UI or set it first.".to_string())
                }
            }
            ProjectCommands::Info { project_id } => {
                let project = AbleFolder_lib::db::queries::get_project_by_id(conn, project_id)
                    .map_err(|e| format!("Failed to load project {project_id}: {e}"))?;
                println!("# {}", project.name);
                println!("id: {}", project.id);
                println!("path: {}", project.project_path);
                println!("status: {}", project.status);
                if let Some(bpm) = project.bpm {
                    println!("bpm: {}", bpm);
                }
                if !project.musical_key.is_empty() {
                    println!("key: {}", project.musical_key);
                }
                println!("archived: {}", project.archived);
                println!("missing: {}", project.missing);
                println!("health: {} ({})", project.health_score, project.health_level);
                println!(
                    "last_worked_on: {}",
                    project.last_worked_on.unwrap_or_default()
                );
                Ok(())
            }
        },
        Commands::Health { command } => match command {
            HealthCommands::RecalcAll => {
                let mut stmt = conn
                    .prepare("SELECT id FROM projects WHERE missing = 0")
                    .map_err(|e| e.to_string())?;
                let ids: Vec<i64> = stmt
                    .query_map([], |row| row.get(0))
                    .map_err(|e| e.to_string())?
                    .filter_map(|r| r.ok())
                    .collect();

                let mut updated = 0usize;
                for id in ids {
                    if AbleFolder_lib::db::queries::calculate_project_health(conn, id).is_ok() {
                        updated += 1;
                    }
                }

                println!("Recalculated health for {} projects", updated);
                Ok(())
            }
        },
        Commands::Stats => cmd_stats(conn),
        Commands::Live { command } => match command {
            LiveCommands::Play { host, port } => AbleFolder_lib::osc_control::play(&host, port),
            LiveCommands::Stop { host, port } => AbleFolder_lib::osc_control::stop(&host, port),
            LiveCommands::Tempo { bpm, host, port } => AbleFolder_lib::osc_control::set_tempo(&host, port, bpm),
        },
    }
}

#[derive(Debug, Serialize)]
struct PluginAnalyzeRow {
    name: String,
    plugin_type: String,
    plugin_format: Option<String>,
    vendor: Option<String>,
    installed_format: Option<String>,
    installed: bool,
}

#[derive(Debug, Serialize)]
struct PluginAnalyzeSummary {
    total: usize,
    installed: usize,
    missing: usize,
    grouped: Vec<(String, usize)>,
    missing_plugins: Vec<String>,
}

fn cmd_plugin_analyze(
    conn: &Connection,
    project_id: i64,
    by: &str,
    missing_only: bool,
    json: bool,
) -> Result<(), String> {
    let by_lc = by.trim().to_lowercase();
    let group_key = match by_lc.as_str() {
        "type" | "vendor" | "format" => by_lc.as_str(),
        _ => return Err("plugin-analyze --by must be one of: type, vendor, format".to_string()),
    };

    let mut stmt = conn
        .prepare(
            "SELECT pp.name, pp.plugin_type, pp.plugin_format, p.vendor, p.format, p.is_installed, pp.system_plugin_id \
             FROM project_plugins pp \
             LEFT JOIN plugins p ON pp.system_plugin_id = p.id \
             WHERE pp.project_id = ?1 \
             ORDER BY pp.plugin_type, pp.name",
        )
        .map_err(|e| e.to_string())?;

    let rows = stmt
        .query_map(params![project_id], |row| {
            let name: String = row.get(0)?;
            let plugin_type: String = row.get(1)?;
            let plugin_format: Option<String> = row.get(2)?;
            let vendor: Option<String> = row.get(3)?;
            let installed_format: Option<String> = row.get(4)?;
            let is_installed: Option<i64> = row.get(5)?;
            let system_plugin_id: Option<i64> = row.get(6)?;

            let installed = match (system_plugin_id, is_installed) {
                (Some(_), Some(v)) => v != 0,
                (Some(_), None) => true, // registry row exists; default to installed
                _ => false,
            };

            Ok(PluginAnalyzeRow {
                name,
                plugin_type,
                plugin_format,
                vendor,
                installed_format,
                installed,
            })
        })
        .map_err(|e| e.to_string())?;

    let mut collected: Vec<PluginAnalyzeRow> = rows.filter_map(|r| r.ok()).collect();
    if missing_only {
        collected.retain(|r| !r.installed);
    }

    use std::collections::HashMap;
    let mut grouped: HashMap<String, usize> = HashMap::new();
    let mut missing_plugins: Vec<String> = Vec::new();
    let mut installed_count = 0usize;
    let mut missing_count = 0usize;

    for r in &collected {
        if r.installed {
            installed_count += 1;
        } else {
            missing_count += 1;
            missing_plugins.push(format!("[{}] {}", r.plugin_type, r.name));
        }

        let key = match group_key {
            "type" => r.plugin_type.clone(),
            "vendor" => r.vendor.clone().unwrap_or_else(|| "Unknown".to_string()),
            "format" => {
                r.installed_format
                    .clone()
                    .or_else(|| r.plugin_format.clone())
                    .unwrap_or_else(|| "Unknown".to_string())
            }
            _ => "Unknown".to_string(),
        };
        *grouped.entry(key).or_insert(0) += 1;
    }

    let mut grouped_vec: Vec<(String, usize)> = grouped.into_iter().collect();
    grouped_vec.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    if json {
        let summary = PluginAnalyzeSummary {
            total: collected.len(),
            installed: installed_count,
            missing: missing_count,
            grouped: grouped_vec,
            missing_plugins,
        };
        println!(
            "{}",
            serde_json::to_string_pretty(&summary).map_err(|e| e.to_string())?
        );
        return Ok(());
    }

    println!("Plugin analysis for project {}", project_id);
    println!("-------------------------------");
    println!("Total   : {}", collected.len());
    println!("Installed: {}", installed_count);
    println!("Missing : {}", missing_count);
    println!();
    println!("Grouped by {}", group_key);
    for (k, v) in &grouped_vec {
        println!("- {}: {}", k, v);
    }

    if !missing_plugins.is_empty() {
        println!();
        println!("Missing plugins");
        for p in &missing_plugins {
            println!("- {}", p);
        }
    }

    Ok(())
}

fn cmd_scan(conn: &Connection, path: Option<PathBuf>) -> Result<(), String> {
    if let Some(root) = path {
        let root_str = root.to_string_lossy().to_string();
        let summary = AbleFolder_lib::scanner::scan_library_path(conn, &root_str)
            .map_err(|e| format!("Scan failed: {e}"))?;
        println!(
            "Scanned {} paths: new={}, updated={}, missing={}, errors={}",
            summary.found, summary.new, summary.updated, summary.missing, summary.errors.len()
        );
    } else {
        let summary = AbleFolder_lib::scanner::refresh_library(conn)
            .map_err(|e| format!("Refresh failed: {e}"))?;
        println!(
            "Refreshed library: new={}, updated={}, missing={}, errors={}",
            summary.new, summary.updated, summary.missing, summary.errors.len()
        );
    }
    Ok(())
}

fn cmd_search(conn: &Connection, query_parts: Vec<String>) -> Result<(), String> {
    if query_parts.is_empty() {
        return Err("search requires a query string".to_string());
    }

    let query = query_parts.join(" ");
    let q = query.trim();
    if q.is_empty() {
        return Err("search query cannot be empty".to_string());
    }

    // Prefer the FTS5 index if present (created by migrations).
    let escaped = q
        .split_whitespace()
        .map(|term| format!("\"{}\"*", term.replace('"', "")))
        .collect::<Vec<_>>()
        .join(" ");

    let sql = "SELECT p.id, p.name, p.status, p.project_path \
               FROM projects p \
               WHERE p.id IN (SELECT rowid FROM projects_fts WHERE projects_fts MATCH ?1) \
               ORDER BY p.last_worked_on DESC NULLS LAST, p.name ASC";

    let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![escaped], |row| {
            let id: i64 = row.get(0)?;
            let name: String = row.get(1)?;
            let status: String = row.get(2)?;
            let path: String = row.get(3)?;
            Ok((id, name, status, path))
        })
        .map_err(|e| e.to_string())?;

    for row in rows.flatten() {
        println!("- {}  {}  [{}]  {}", row.0, row.1, row.2, row.3);
    }

    Ok(())
}

fn cmd_stats(conn: &Connection) -> Result<(), String> {
    let total_projects: i64 = conn
        .query_row("SELECT COUNT(*) FROM projects", [], |row| row.get(0))
        .map_err(|e| e.to_string())?;
    let active_projects: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM projects WHERE archived = 0 AND missing = 0",
            [],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;
    let archived_projects: i64 = conn
        .query_row("SELECT COUNT(*) FROM projects WHERE archived = 1", [], |row| row.get(0))
        .map_err(|e| e.to_string())?;
    let missing_projects: i64 = conn
        .query_row("SELECT COUNT(*) FROM projects WHERE missing = 1", [], |row| row.get(0))
        .map_err(|e| e.to_string())?;

    println!("AbleFolder library stats");
    println!("----------------------");
    println!("Total projects   : {}", total_projects);
    println!("Active projects  : {}", active_projects);
    println!("Archived projects: {}", archived_projects);
    println!("Missing projects : {}", missing_projects);

    Ok(())
}

