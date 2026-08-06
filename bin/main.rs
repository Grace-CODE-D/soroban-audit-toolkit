use clap::{Parser, ValueEnum};
use soroban_audit_toolkit::checks;
use std::fs;
use walkdir::WalkDir;

#[derive(Parser)]
#[command(
    name = "soroban-audit",
    about = "Static audit tool for Soroban smart contracts"
)]
struct Cli {
    /// Path to contract directory or file
    path: String,
    /// Output format
    #[arg(long, default_value = "text")]
    format: Format,
}

#[derive(Clone, ValueEnum)]
enum Format {
    Text,
    Json,
}

fn main() {
    let cli = Cli::parse();
    let mut all_findings = Vec::new();

    for entry in WalkDir::new(&cli.path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().is_some_and(|x| x == "rs"))
    {
        if let Ok(src) = fs::read_to_string(entry.path()) {
            let findings = checks::run(&src, entry.path().to_str().unwrap_or("?"));
            all_findings.extend(findings);
        }
    }

    match cli.format {
        Format::Json => match serde_json::to_string_pretty(&all_findings) {
            Ok(json) => println!("{json}"),
            Err(e) => {
                eprintln!("failed to serialize findings: {e}");
                std::process::exit(1);
            }
        },
        Format::Text => {
            if all_findings.is_empty() {
                println!("✅ No issues found.");
            } else {
                for f in &all_findings {
                    println!("[{}] {}:{} — {}", f.severity, f.file, f.line, f.message);
                }
                println!("\n{} finding(s)", all_findings.len());
            }
        }
    }
}
