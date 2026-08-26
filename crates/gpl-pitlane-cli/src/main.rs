use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand};
use gpl_pitlane_core::config::InstallConfig;
use gpl_pitlane_core::iso;
use gpl_pitlane_core::patch::PatchEngine;
use indicatif::{ProgressBar, ProgressStyle};

#[derive(Parser)]
#[command(name = "gpl-pitlane")]
#[command(about = "The all-in-one installer for Grand Prix Legends")]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Install Grand Prix Legends from an ISO file
    Install {
        /// Path to the GPL ISO file
        #[arg(short, long)]
        iso: PathBuf,

        /// Installation directory
        #[arg(short, long, default_value = "C:\\Sierra\\GPL")]
        target: PathBuf,

        /// Force overwrite existing installation
        #[arg(long)]
        force: bool,

        /// Skip patching (install base game only)
        #[arg(long)]
        no_patches: bool,
    },

    /// Apply patches to an existing installation
    Patch {
        /// GPL installation directory
        #[arg(short, long, default_value = "C:\\Sierra\\GPL")]
        target: PathBuf,

        /// Apply all pending patches
        #[arg(long)]
        all: bool,

        /// Apply a specific patch by ID
        #[arg(short, long)]
        id: Option<String>,
    },

    /// Show installation status
    Status {
        /// GPL installation directory
        #[arg(short, long, default_value = "C:\\Sierra\\GPL")]
        target: PathBuf,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("gpl_pitlane=debug".parse().unwrap()),
        )
        .init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Install {
            iso,
            target,
            force,
            no_patches,
        } => cmd_install(&iso, &target, force, no_patches).await?,
        Commands::Patch { target, all, id } => cmd_patch(&target, all, id).await?,
        Commands::Status { target } => cmd_status(&target)?,
    }

    Ok(())
}

async fn cmd_install(
    iso_path: &std::path::Path,
    target: &std::path::Path,
    force: bool,
    no_patches: bool,
) -> Result<()> {
    // Check if installation already exists
    if target.join("gpl.exe").exists() && !force {
        anyhow::bail!(
            "Installation already exists at {}. Use --force to overwrite.",
            target.display()
        );
    }

    // Open and validate ISO
    println!("Opening ISO: {}", iso_path.display());
    let gpl_iso = iso::open_iso(iso_path)?;
    println!("Language detected: {}", gpl_iso.language());

    // Extract ISO
    println!("Extracting to: {}", target.display());
    std::fs::create_dir_all(target)?;

    let pb = ProgressBar::new(0);
    pb.set_style(
        ProgressStyle::with_template(
            "{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} files",
        )?
        .progress_chars("#>-"),
    );

    let pb_clone = pb.clone();
    let progress_cb: gpl_pitlane_core::iso::ProgressCallback = Box::new(move |current, total| {
        pb_clone.set_length(total);
        pb_clone.set_position(current);
    });
    gpl_iso.extract_to(iso_path, target, Some(&progress_cb))?;
    pb.finish_with_message("extraction complete");

    // Save initial config
    let mut config = InstallConfig::new(target.to_path_buf(), &gpl_iso.language().to_string());
    config.save(target)?;
    println!("Base installation complete.");

    // Apply patches
    if !no_patches {
        println!("\nApplying community patches...");
        let engine = PatchEngine::from_builtin()?;
        let results = engine.apply_all(target, &mut config, None).await?;

        let applied = results.iter().filter(|r| r.success).count();
        let failed = results.iter().filter(|r| !r.success).count();
        println!("\nPatches applied: {applied}, failed: {failed}");

        for r in &results {
            if !r.success {
                println!(
                    "  FAILED: {} — {}",
                    r.patch_id,
                    r.error.as_deref().unwrap_or("unknown error")
                );
            }
        }

        config.save(target)?;
    }

    println!("\nDone! GPL is installed at: {}", target.display());
    Ok(())
}

async fn cmd_patch(target: &std::path::Path, all: bool, id: Option<String>) -> Result<()> {
    let mut config = InstallConfig::load(target)?;

    let engine = PatchEngine::from_builtin()?;

    let pb = ProgressBar::new(0);
    pb.set_style(
        ProgressStyle::with_template("{spinner:.green} [{bar:40.cyan/blue}] {msg}")?
            .progress_chars("#>-"),
    );

    let pb_clone = pb.clone();
    let progress: gpl_pitlane_core::patch::PatchProgress =
        Box::new(move |patch_id, current, total| {
            pb_clone.set_message(format!("{patch_id}: {current}/{total}"));
            pb_clone.set_position(u64::from(current));
            pb_clone.set_length(u64::from(total));
        });

    if let Some(patch_id) = id {
        let result = engine
            .apply_patch(&patch_id, target, &mut config, Some(&progress))
            .await?;
        if result.success {
            println!("\nPatch '{}' applied successfully.", result.patch_id);
        } else {
            println!(
                "\nPatch '{}' failed: {}",
                result.patch_id,
                result.error.unwrap_or_default()
            );
        }
    } else if all {
        let results = engine
            .apply_all(target, &mut config, Some(&progress))
            .await?;
        let applied = results.iter().filter(|r| r.success).count();
        let failed = results.iter().filter(|r| !r.success).count();
        println!("\nPatches applied: {applied}, failed: {failed}");
    } else {
        let pending = engine.pending_patches(&config);
        if pending.is_empty() {
            println!("All patches are already applied.");
        } else {
            println!("{} patches pending:", pending.len());
            for p in &pending {
                println!("  - {}: {}", p.id, p.name);
            }
            println!("\nUse --all to apply all, or --id <patch_id> for a specific one.");
        }
    }

    pb.finish_with_message("done");
    config.save(target)?;
    Ok(())
}

fn cmd_status(target: &std::path::Path) -> Result<()> {
    if !iso::detect_installation(target) {
        println!("No GPL installation found at: {}", target.display());
        return Ok(());
    }

    println!("GPL installation: {}", target.display());
    println!(
        "  gpl.exe: {}",
        if target.join("gpl.exe").exists() {
            "present"
        } else {
            "MISSING"
        }
    );
    println!(
        "  core.ini: {}",
        if target.join("core.ini").exists() {
            "present"
        } else {
            "MISSING"
        }
    );

    match InstallConfig::load(target) {
        Ok(config) => {
            println!("  Language: {}", config.install.language);
            println!("  Installed: {}", config.install.installed_at);
            println!("\n  Patches applied: {}", config.patches.len());
            for (id, state) in &config.patches {
                let status = if state.applied { "OK" } else { "PENDING" };
                println!("    [{status}] {id} v{}", state.version);
            }
            println!("\n  Mods installed: {}", config.mods.len());
            for (id, state) in &config.mods {
                println!("    [OK] {id} v{}", state.version);
            }
        }
        Err(_) => {
            println!("  Config: not found (run 'gpl-pitlane install' to initialize)");
        }
    }

    Ok(())
}
