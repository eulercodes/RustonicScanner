use clap::{Parser, Subcommand};
use rustonic_scanner::{database, paths, probe, scan, Format, Status};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

#[derive(Parser)]
#[command(
    name = "rustonic-scanner",
    version,
    about = "Finds VST3 and CLAP plugins and checks that they load, each in its own process."
)]
struct Cli {
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Scan for plugins and write the plugin database
    Scan {
        /// Extra folder to scan (repeat for more than one)
        #[arg(short, long = "path")]
        paths: Vec<PathBuf>,
        /// Do not scan the default plugin folders
        #[arg(long)]
        no_default_paths: bool,
        /// Where to write the database
        #[arg(short, long)]
        out: Option<PathBuf>,
        /// Seconds to wait for each plugin
        #[arg(long, default_value_t = 10)]
        timeout: u64,
        /// Probe every plugin again instead of reusing earlier results
        #[arg(long)]
        no_cache: bool,
        /// Print the database as JSON on standard output
        #[arg(long)]
        json: bool,
    },
    /// Show the plugins in an existing database
    List {
        /// Database to read (default: the standard location)
        #[arg(short, long)]
        db: Option<PathBuf>,
        /// Print JSON instead of a table
        #[arg(long)]
        json: bool,
    },
    /// Show the folders that are scanned by default
    Paths,
    /// Internal: load one plugin library and report the result
    #[command(hide = true)]
    Probe {
        #[arg(long)]
        format: String,
        #[arg(long)]
        binary: PathBuf,
    },
}

fn main() -> ExitCode {
    match Cli::parse().command {
        Cmd::Probe { format, binary } => run_probe(&format, &binary),
        Cmd::Paths => {
            for dir in paths::default_search_paths() {
                let note = if dir.is_dir() { "" } else { "  (not found)" };
                println!("{}{note}", dir.display());
            }
            ExitCode::SUCCESS
        }
        Cmd::Scan {
            paths: extra,
            no_default_paths,
            out,
            timeout,
            no_cache,
            json,
        } => run_scan(extra, no_default_paths, out, timeout, no_cache, json),
        Cmd::List { db, json } => run_list(db, json),
    }
}

fn run_probe(format: &str, binary: &Path) -> ExitCode {
    let Some(parsed) = Format::parse(format) else {
        eprintln!("unknown plugin format `{format}`; use vst3 or clap");
        return ExitCode::from(2);
    };
    let result = probe::probe_binary(binary, parsed);
    match serde_json::to_string(&result) {
        Ok(json) => {
            println!("{}{json}", probe::RESULT_PREFIX);
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("could not write the probe result: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run_scan(
    extra: Vec<PathBuf>,
    no_default_paths: bool,
    out: Option<PathBuf>,
    timeout: u64,
    no_cache: bool,
    json: bool,
) -> ExitCode {
    let mut dirs = if no_default_paths {
        Vec::new()
    } else {
        paths::default_search_paths()
    };
    dirs.extend(extra);

    let db_path = out.unwrap_or_else(paths::default_database_path);
    let previous = if no_cache {
        None
    } else {
        database::load(&db_path).ok()
    };

    let scanner_exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(error) => {
            eprintln!("could not find the scanner executable: {error}");
            return ExitCode::FAILURE;
        }
    };

    let options = scan::ScanOptions {
        dirs,
        timeout: Duration::from_secs(timeout),
        previous,
        scanner_exe,
    };
    let db = scan::scan(&options, |entry, cached| {
        let note = if cached { " (cached)" } else { "" };
        eprintln!(
            "{:<20} {:<5} {}{note}",
            entry.status.label(),
            entry.format.as_str(),
            entry.name
        );
    });

    if let Err(error) = database::save(&db_path, &db) {
        eprintln!("could not write {}: {error}", db_path.display());
        return ExitCode::FAILURE;
    }

    let usable = db.plugins.iter().filter(|p| p.status == Status::Ok).count();
    eprintln!(
        "\nFound {} plugins: {usable} ready to use, {} that could not be loaded.\nDatabase written to {}",
        db.plugins.len(),
        db.plugins.len() - usable,
        db_path.display()
    );

    if json {
        match serde_json::to_string_pretty(&db) {
            Ok(text) => println!("{text}"),
            Err(error) => {
                eprintln!("could not print the database: {error}");
                return ExitCode::FAILURE;
            }
        }
    }
    ExitCode::SUCCESS
}

fn run_list(db: Option<PathBuf>, json: bool) -> ExitCode {
    let path = db.unwrap_or_else(paths::default_database_path);
    let database = match database::load(&path) {
        Ok(database) => database,
        Err(error) => {
            eprintln!(
                "could not read {}: {error}\nRun `rustonic-scanner scan` first.",
                path.display()
            );
            return ExitCode::FAILURE;
        }
    };

    if json {
        match serde_json::to_string_pretty(&database) {
            Ok(text) => println!("{text}"),
            Err(error) => {
                eprintln!("could not print the database: {error}");
                return ExitCode::FAILURE;
            }
        }
        return ExitCode::SUCCESS;
    }

    let (name, kind, status, vendor) = ("Name", "Type", "Status", "Vendor");
    println!("{name:<30} {kind:<5} {status:<20} {vendor}");
    for plugin in &database.plugins {
        println!(
            "{:<30} {:<5} {:<20} {}",
            plugin.name,
            plugin.format.as_str(),
            plugin.status.label(),
            plugin.vendor.as_deref().unwrap_or("")
        );
    }
    ExitCode::SUCCESS
}
