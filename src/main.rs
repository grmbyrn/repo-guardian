use chrono::Local;
use clap::{Parser, Subcommand};
use std::fs;
use std::path::Path;

#[derive(Parser)]
#[command(name = "repo-guardian")]
#[command(about = "A CLI tool for tracking engineering process documentation and decision records")]
#[command(version = "0.1.0")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize project documentation structure
    Init {
        /// Target directory (defaults to current directory)
        #[arg(short, long, default_value = ".")]
        path: String,
    },
    /// Create a daily progress log
    Log {
        /// Optional message for the log entry
        #[arg(short, long)]
        message: Option<String>,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Init { path } => {
            init_project(&path)?;
        }
        Commands::Log { message } => {
            create_log_entry(message.as_deref())?;
        }
    }

    Ok(())
}

fn init_project(target_path: &str) -> anyhow::Result<()> {
    let base_path = Path::new(target_path);

    // Create docs directory structure
    let docs_path = base_path.join("docs");
    let decisions_path = docs_path.join("decisions");
    let progress_path = docs_path.join("progress");

    // Create directories
    fs::create_dir_all(&decisions_path)?;
    fs::create_dir_all(&progress_path)?;

    // Create initial README in docs
    let readme_content = "# Project Documentation\n\n## Structure\n\n- `decisions/` - Architectural Decision Records (ADRs)\n- `progress/` - Daily progress logs\n\nThis structure was created by Repo Guardian to help track engineering processes and decisions.\n";
    fs::write(docs_path.join("README.md"), readme_content)?;

    println!("✅ Project documentation structure initialized!");
    println!("📁 Created:");
    println!("   - docs/");
    println!("   - docs/decisions/");
    println!("   - docs/progress/");
    println!("   - docs/README.md");
    println!("\n🚀 Ready to track your engineering process!");

    Ok(())
}

fn create_log_entry(message: Option<&str>) -> anyhow::Result<()> {
    let now = Local::now();
    let date_str = now.format("%Y-%m-%d").to_string();
    let timestamp = now.format("%H:%M:%S").to_string();

    // Ensure the logs directory exists
    let logs_dir = Path::new("logs");
    if !logs_dir.exists() {
        fs::create_dir_all(logs_dir)?;
    }

    let log_file_path = logs_dir.join(format!("{}.md", date_str));

    let entry = match message {
        Some(msg) => format!("## [{}] Entry\n\n{}\n\n", timestamp, msg),
        None => format!("## [{}] Entry\n\n_No message provided_\n\n", timestamp),
    };

    // Handle file creation or appending
    let new_content = if !log_file_path.exists() {
        let header = format!("# Daily Log - {}\n\n", date_str);
        format!("{}{}", header, entry)
    } else {
        let existing_content = fs::read_to_string(&log_file_path)?;
        format!("{}{}", existing_content, entry)
    };

    fs::write(&log_file_path, new_content)?;

    println!("📝 Log entry added to: {}", log_file_path.display());
    if let Some(msg) = message {
        println!("💬 Message: {}", msg);
    }
    println!("⏰ Timestamp: {}", timestamp);

    Ok(())
}
