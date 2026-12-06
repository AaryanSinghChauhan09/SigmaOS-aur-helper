//! Command-line interface
//!
//! CLI for the AUR helper using clap

use anyhow::Result;
use clap::{Parser, Subcommand};
use colored::Colorize;

use crate::aur::AurClient;
use crate::package::PackageManager;

/// SigmaOS AUR Helper - AUR package management for SigmaOS
#[derive(Parser)]
#[command(name = "sigmaos-aur")]
#[command(about = "AUR helper for SigmaOS package management", long_about = None)]
struct Cli {
    /// Build directory for AUR packages
    #[arg(short, long, default_value = "/tmp/sigmaos-aur")]
    build_dir: String,

    /// Verbose output
    #[arg(short, long)]
    verbose: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Search for packages in AUR
    Search {
        /// Search query
        query: String,
    },
    /// Get package information
    Info {
        /// Package name
        name: String,
    },
    /// Install package from AUR
    Install {
        /// Package name
        name: String,
    },
    /// Remove package
    Remove {
        /// Package name
        name: String,
    },
    /// Update AUR packages
    Update,
    /// Clone package without building
    Clone {
        /// Package name
        name: String,
    },
}

/// Run the CLI
pub async fn run() -> Result<()> {
    let cli = Cli::parse();

    let aur_client = AurClient::new();
    let pkg_manager = PackageManager::new(&cli.build_dir);

    match cli.command {
        Commands::Search { query } => {
            cmd_search(&aur_client, &query).await?;
        }
        Commands::Info { name } => {
            cmd_info(&aur_client, &name).await?;
        }
        Commands::Install { name } => {
            cmd_install(&aur_client, &pkg_manager, &name).await?;
        }
        Commands::Remove { name } => {
            cmd_remove(&pkg_manager, &name)?;
        }
        Commands::Update => {
            cmd_update(&aur_client, &pkg_manager).await?;
        }
        Commands::Clone { name } => {
            cmd_clone(&pkg_manager, &name)?;
        }
    }

    Ok(())
}

/// Search command
async fn cmd_search(client: &AurClient, query: &str) -> Result<()> {
    println!("{} Searching for '{}'...", "[INFO]".blue(), query);

    let results = client.search(query).await?;

    if results.is_empty() {
        println!("{} No results found", "[WARN]".yellow());
        return Ok(());
    }

    println!("\n{} Results:", "[SUCCESS]".green());
    for pkg in results {
        println!(
            "  {} {} - {}",
            pkg.name.cyan(),
            pkg.version.yellow(),
            pkg.description
        );
    }

    Ok(())
}

/// Info command
async fn cmd_info(client: &AurClient, name: &str) -> Result<()> {
    println!("{} Getting info for '{}'...", "[INFO]".blue(), name);

    if let Some(pkg) = client.info(name).await? {
        println!("\n{} {}", "[SUCCESS]".green(), pkg.name.cyan());
        println!("  Version: {}", pkg.version.yellow());
        println!("  Description: {}", pkg.description);
        println!(
            "  Maintainer: {}",
            pkg.maintainer.as_deref().unwrap_or("Orphan")
        );
        println!("  Popularity: {:.2}", pkg.popularity);

        if let Some(url) = &pkg.url {
            println!("  URL: {}", url);
        }

        if let Some(deps) = &pkg.depends {
            println!("  Depends: {}", deps.join(", "));
        }

        if let Some(makedeps) = &pkg.makedepends {
            println!("  Make Depends: {}", makedeps.join(", "));
        }
    } else {
        println!("{} Package not found", "[ERROR]".red());
    }

    Ok(())
}

/// Install command
async fn cmd_install(client: &AurClient, pkg_manager: &PackageManager, name: &str) -> Result<()> {
    println!("{} Installing '{}' from AUR...", "[INFO]".blue(), name);

    // Check if package exists in AUR
    if client.info(name).await?.is_none() {
        println!("{} Package not found in AUR", "[ERROR]".red());
        return Ok(());
    }

    // Clone package
    pkg_manager.clone_package(name)?;

    // Build package
    pkg_manager.build_package(name)?;

    Ok(())
}

/// Remove command
fn cmd_remove(pkg_manager: &PackageManager, name: &str) -> Result<()> {
    pkg_manager.remove_package(name)?;
    Ok(())
}

/// Update command: compare installed foreign packages against AUR.
async fn cmd_update(client: &AurClient, pkg_manager: &PackageManager) -> Result<()> {
    use crate::package::vercmp;
    use std::cmp::Ordering;

    println!("{} Checking for AUR updates...", "[INFO]".blue());

    let foreign = pkg_manager.foreign_packages()?;
    if foreign.is_empty() {
        println!("{} No foreign (AUR) packages installed", "[INFO]".blue());
        return Ok(());
    }

    let infos = client.multiinfo(&foreign).await?;
    let mut outdated = Vec::new();
    for info in &infos {
        if let Some(installed) = pkg_manager.installed_version(&info.name) {
            if vercmp(&info.version, &installed) == Ordering::Greater {
                outdated.push((info.name.clone(), installed, info.version.clone()));
            }
        }
    }

    if outdated.is_empty() {
        println!(
            "{} All {} AUR packages are up to date",
            "[SUCCESS]".green(),
            foreign.len()
        );
    } else {
        println!(
            "{} {} update(s) available:",
            "[WARN]".yellow(),
            outdated.len()
        );
        for (name, old, new) in &outdated {
            println!("  {} {} -> {}", name.cyan(), old.yellow(), new.green());
        }
    }
    Ok(())
}

/// Clone command
fn cmd_clone(pkg_manager: &PackageManager, name: &str) -> Result<()> {
    pkg_manager.clone_package(name)?;
    println!("{} Package cloned to build directory", "[SUCCESS]".green());
    Ok(())
}
