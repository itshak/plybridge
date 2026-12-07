use clap::{Parser, Subcommand, ValueEnum};
use plybridge_conversion::{self as core, Cancel, Format, Outcome, Policy, Progress};
use std::path::PathBuf;

#[derive(Clone, Copy, ValueEnum)]
enum FileFormat {
    Pgn,
    Plybyte,
    Cbh,
    #[value(name = "2cbh")]
    TwoCbh,
    Cbv,
    Cbz,
}
impl From<FileFormat> for Format {
    fn from(f: FileFormat) -> Self {
        match f {
            FileFormat::Pgn => Self::Pgn,
            FileFormat::Plybyte => Self::PlyByte,
            FileFormat::Cbh => Self::Cbh,
            FileFormat::TwoCbh => Self::TwoCbh,
            FileFormat::Cbv => Self::Cbv,
            FileFormat::Cbz => Self::Cbz,
        }
    }
}
#[derive(Clone, Copy, ValueEnum)]
enum OutputFormat {
    Pgn,
    Plybyte,
}
impl From<OutputFormat> for Format {
    fn from(f: OutputFormat) -> Self {
        match f {
            OutputFormat::Pgn => Self::Pgn,
            OutputFormat::Plybyte => Self::PlyByte,
        }
    }
}
#[derive(Parser)]
#[command(
    version,
    about = "Local chess database conversion and logical verification"
)]
struct Args {
    /// Emit machine-readable JSON on stdout.
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    /// Inspect a source with a bounded preview.
    Inspect {
        source: PathBuf,
        #[arg(long, value_enum)]
        source_format: Option<FileFormat>,
        #[arg(long, default_value_t=20, value_parser=clap::value_parser!(u32).range(1..=200))]
        limit: u32,
    },
    /// Convert to a new destination; strict by default.
    Convert {
        source: PathBuf,
        destination: PathBuf,
        #[arg(long, value_enum)]
        source_format: Option<FileFormat>,
        #[arg(long, value_enum)]
        destination_format: Option<OutputFormat>,
        /// Explicitly authorize removal of native entity IDs for PGN output.
        #[arg(long)]
        allow_entity_id_loss: bool,
        /// Authorize the documented ChessBase playable-record projection and native omissions.
        #[arg(long, conflicts_with = "allow_entity_id_loss")]
        allow_native_projection: bool,
        /// Save a versioned receipt to a new file.
        #[arg(long)]
        receipt: Option<PathBuf>,
    },
    /// Compare two sources by canonical logical content and record order.
    Verify {
        source: PathBuf,
        destination: PathBuf,
        #[arg(long, value_enum)]
        source_format: Option<FileFormat>,
        #[arg(long, value_enum)]
        destination_format: Option<OutputFormat>,
        #[arg(long)]
        allow_entity_id_loss: bool,
        /// Authorize the documented ChessBase playable-record projection and native omissions.
        #[arg(long, conflicts_with = "allow_entity_id_loss")]
        allow_native_projection: bool,
    },
}
fn format(path: &std::path::Path, hint: Option<FileFormat>) -> core::Result<Format> {
    hint.map(Into::into).map_or_else(|| core::detect(path), Ok)
}
fn output_format(path: &std::path::Path, hint: Option<OutputFormat>) -> core::Result<Format> {
    hint.map(Into::into)
        .map_or_else(|| core::destination_format(path), Ok)
}
fn policy(allow: bool, native: bool) -> Policy {
    if native {
        Policy::AllowNativeProjection
    } else if allow {
        Policy::DropEntityIds
    } else {
        Policy::Strict
    }
}
fn run(args: Args, cancel: &Cancel) -> core::Result<i32> {
    match args.command {
        Command::Inspect {
            source,
            source_format,
            limit,
        } => {
            let result = core::inspect(
                &source,
                format(&source, source_format)?,
                limit as usize,
                cancel,
            )?;
            if args.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&result).expect("serialize inspection")
                );
            } else {
                println!(
                    "Driver: {} {}\nRecords: {}\nPreview:",
                    result.driver.id,
                    result.driver.version,
                    result
                        .record_count
                        .map_or("not counted".into(), |n| n.to_string())
                );
                println!("Capabilities: {:?}", result.driver.capabilities);
                if let Some(coverage) = &result.chessbase {
                    println!(
                        "ChessBase coverage: {}",
                        serde_json::to_string_pretty(coverage).expect("serialize coverage")
                    );
                }
                for row in result.preview {
                    println!(
                        "{}  {} – {}  {}  {} plies",
                        row.ordinal,
                        row.white.as_deref().unwrap_or("?"),
                        row.black.as_deref().unwrap_or("?"),
                        row.result,
                        row.plies
                    );
                }
                for warning in result.warnings {
                    println!("Warning: {warning}");
                }
                for limit in result.driver.limitations {
                    println!("Limitation: {limit}");
                }
            }
            Ok(0)
        }
        Command::Convert {
            source,
            destination,
            source_format,
            destination_format,
            allow_entity_id_loss,
            allow_native_projection,
            receipt,
        } => {
            let plan = core::plan(
                &source,
                format(&source, source_format)?,
                &destination,
                output_format(&destination, destination_format)?,
                policy(allow_entity_id_loss, allow_native_projection),
            )?;
            let mut last = None;
            let result = core::execute(plan, cancel, |p: Progress| {
                if p.records.is_multiple_of(256) || last != Some(std::mem::discriminant(&p.phase)) {
                    eprintln!("{:?}: {} records", p.phase, p.records);
                }
                last = Some(std::mem::discriminant(&p.phase));
            });
            if args.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&result).expect("serialize receipt")
                );
            } else {
                println!(
                    "{:?}: {} records; {} lost fields; verified: {}",
                    result.outcome,
                    result.written_records,
                    result.losses.fields,
                    result.verification.as_ref().is_some_and(|v| v.equal)
                );
                if let Some(coverage) = &result.losses.native_source {
                    println!(
                        "Native coverage: {}",
                        serde_json::to_string_pretty(coverage).expect("serialize coverage")
                    );
                }
                for message in result.errors.iter().chain(&result.warnings) {
                    eprintln!("{message}");
                }
            }
            if let Some(path) = receipt {
                core::export_receipt(&path, &result)?;
            }
            Ok(match result.outcome {
                Outcome::Completed => 0,
                Outcome::Failed => 1,
                Outcome::Cancelled => 130,
            })
        }
        Command::Verify {
            source,
            destination,
            source_format,
            destination_format,
            allow_entity_id_loss,
            allow_native_projection,
        } => {
            let result = core::verify(
                &source,
                format(&source, source_format)?,
                &destination,
                destination_format
                    .map(Into::into)
                    .map_or_else(|| core::detect(&destination), Ok)?,
                policy(allow_entity_id_loss, allow_native_projection),
                cancel,
            )?;
            if args.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&result).expect("serialize verification")
                );
            } else {
                println!(
                    "Logical equality: {}; source records: {}; destination records: {}",
                    result.equal, result.source_records, result.destination_records
                );
            }
            if !args.json
                && let Some(coverage) = &result.permitted_losses.native_source
            {
                println!(
                    "Native coverage: {}",
                    serde_json::to_string(coverage).unwrap()
                );
            }
            Ok(if result.equal { 0 } else { 2 })
        }
    }
}
fn main() {
    let args = Args::parse();
    let machine = args.json;
    let cancel = Cancel::default();
    let signal = cancel.clone();
    if let Err(e) = ctrlc::set_handler(move || signal.cancel()) {
        eprintln!("Cannot install cancellation handler: {e}");
        std::process::exit(1);
    }
    let result = std::thread::Builder::new()
        .name("plybridge-native".into())
        .stack_size(core::WORKER_STACK_BYTES)
        .spawn(move || run(args, &cancel))
        .map_err(|e| core::Failure {
            message: format!("Cannot start native worker: {e}"),
            cancelled: false,
        })
        .and_then(|worker| {
            worker.join().map_err(|_| core::Failure {
                message: "Native worker panicked".into(),
                cancelled: false,
            })
        })
        .and_then(|result| result);
    let code = match result {
        Ok(code) => code,
        Err(e) => {
            if machine {
                println!("{}", serde_json::to_string(&e).expect("serialize error"));
            } else {
                eprintln!("{e}");
            }
            if e.cancelled { 130 } else { 1 }
        }
    };
    std::process::exit(code);
}
