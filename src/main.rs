use clap::{Parser, Subcommand};
use envguard::{config::Schema, parser, validator};
use std::{fs, io::Write, path::{Path, PathBuf}, process::ExitCode};

#[derive(Parser)]
#[command(version, about = "Validate environment configuration locally", after_help = "Optional support: https://github.com/sponsors/mtcxdev")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Validate a dotenv file against a schema or example.
    Check {
        #[arg(long, default_value = ".env")]
        file: PathBuf,
        #[arg(long, conflicts_with = "example")]
        schema: Option<PathBuf>,
        #[arg(long)]
        example: Option<PathBuf>,
        #[arg(long)]
        json: bool,
        #[arg(long)]
        strict: bool,
    },
    /// Generate a schema containing variable names, not values.
    Init {
        #[arg(long, default_value = ".env.example")]
        from: PathBuf,
        #[arg(long, default_value = "envguard.toml")]
        output: PathBuf,
    },
    /// Compare variable names, never values.
    Diff {
        left: PathBuf,
        right: PathBuf,
    },
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|_| "Could not read input file".to_owned())
}

fn environment(path: &Path) -> Result<parser::Environment, String> {
    parser::parse(&read(path)?)
}

fn run(cli: Cli) -> Result<u8, String> {
    match cli.command {
        Command::Check { file, schema, example, json, strict } => {
            let env = environment(&file)?;
            let schema = match example {
                Some(path) => Schema::from_example(&environment(&path)?)?,
                None => Schema::parse(&read(&schema.unwrap_or_else(|| "envguard.toml".into()))?)?,
            };
            let report = validator::validate(&env, &schema);
            if json {
                println!("{}", serde_json::to_string_pretty(&report)
                    .map_err(|_| "Could not serialize report")?);
            } else {
                println!("envguard — configuration validation");
                for finding in &report.findings {
                    println!("{:?}: {} — {}", finding.severity, finding.variable, finding.message);
                }
                println!("{} passed, {} findings", report.passed, report.findings.len());
            }
            Ok(if report.failed(strict) { 1 } else { 0 })
        }
        Command::Init { from, output } => {
            let schema = Schema::from_example(&environment(&from)?)?;
            let content = toml::to_string_pretty(&schema)
                .map_err(|_| "Could not serialize schema")?;
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(output)
                .map_err(|_| "Could not create schema (file may already exist)")?;
            file.write_all(content.as_bytes())
                .map_err(|_| "Could not write schema")?;
            println!("Schema created. Review and adjust validation rules.");
            Ok(0)
        }
        Command::Diff { left, right } => {
            let left = environment(&left)?;
            let right = environment(&right)?;
            if !left.duplicates.is_empty() || !right.duplicates.is_empty() {
                return Err("Cannot compare files with duplicate variable names".to_owned());
            }
            let mut differences = false;
            for key in left.values.keys().filter(|key| !right.values.contains_key(*key)) {
                println!("Only in left: {key}");
                differences = true;
            }
            for key in right.values.keys().filter(|key| !left.values.contains_key(*key)) {
                println!("Only in right: {key}");
                differences = true;
            }
            if !differences {
                println!("Variable names match");
            }
            Ok(if differences { 1 } else { 0 })
        }
    }
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => ExitCode::from(code),
        Err(message) => {
            eprintln!("envguard: {message}");
            ExitCode::from(2)
        }
    }
}
