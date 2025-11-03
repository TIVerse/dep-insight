//! purpose: the command line tool that users run with 'cargo dep-insight'
//! params: none, this is the main entry point
//! args: command line arguments from the user
//! raise: exits with error code if something goes wrong
//! returns: exits with 0 if everything works

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use dep_insight::{analyze_project_with_config, config, report_to_json, visualize};
use is_terminal::IsTerminal;
use owo_colors::OwoColorize;
use std::path::PathBuf;

/// purpose: the main cli structure that clap uses
/// params: none
/// args: none
/// raise: none
/// returns: none
#[derive(Parser)]
#[command(name = "cargo")]
#[command(bin_name = "cargo")]
enum CargoCli {
    #[command(name = "dep-insight")]
    DepInsight(DepInsightCli),
}

fn cmd_tree_with_color(
    path: PathBuf,
    ascii: bool,
    package: Option<String>,
    color: bool,
) -> Result<()> {
    if color {
        return cmd_tree(path, ascii, package);
    }
    use std::collections::HashSet;
    let metadata = dep_insight::parser::ProjectMetadata::load(&path)?;
    let (branch, last, pipe, space) = if ascii {
        ("|-- ", "`-- ", "|   ", "    ")
    } else {
        ("├── ", "└── ", "│   ", "    ")
    };
    println!("Dependency Tree\n");
    let roots: Vec<_> = if let Some(pkg_name) = package {
        metadata
            .root_packages
            .iter()
            .filter(|id| {
                metadata
                    .get_package(id)
                    .map(|p| p.name == pkg_name)
                    .unwrap_or(false)
            })
            .cloned()
            .collect()
    } else {
        metadata.root_packages.clone()
    };
    let renderer = TreeRenderer {
        branch,
        last,
        pipe,
        space,
    };
    for root_id in &roots {
        if let Some(pkg) = metadata.get_package(root_id) {
            println!("{} {}", pkg.name, pkg.version);
            let mut visited = HashSet::new();
            visited.insert(root_id.clone());
            let deps = metadata.get_dependencies(root_id);
            print_tree_recursive(&metadata, &deps, "", &mut visited, &renderer);
            println!();
        }
    }
    Ok(())
}

fn cmd_duplicates_with_color(
    path: PathBuf,
    config_path: Option<PathBuf>,
    color: bool,
) -> Result<()> {
    if color {
        return cmd_duplicates(path, config_path);
    }
    let report = analyze_project_with_config(&path, config_path.as_ref(), false)?;
    if report.diagnostics.duplicates.is_empty() {
        println!("OK no duplicate dependencies found!");
        return Ok(());
    }
    println!("Duplicate Dependencies\n");
    for dup in &report.diagnostics.duplicates {
        println!("{}", dup.name);
        for version in &dup.versions {
            println!("  └─ {}", version);
        }
        println!();
    }
    Ok(())
}

/// purpose: all the commands and options for dep-insight
/// params: none
/// args: none
/// raise: none
/// returns: none
#[derive(Parser)]
#[command(version, about = "analyze dependencies in rust projects")]
#[command(
    long_about = "dep-insight helps you understand your project's dependencies, find duplicates, check security, and visualize the dependency graph"
)]
struct DepInsightCli {
    #[command(subcommand)]
    command: Commands,

    /// purpose: enable verbose logging
    #[arg(short, long, global = true)]
    verbose: bool,

    /// purpose: suppress output
    #[arg(short, long, global = true)]
    quiet: bool,

    /// purpose: path to custom config file
    #[arg(long, global = true)]
    config: Option<PathBuf>,

    /// purpose: show performance diagnostics
    #[arg(long, global = true)]
    profile: bool,

    /// purpose: disable colored output globally
    #[arg(long, global = true)]
    no_color: bool,
}

/// purpose: all the subcommands you can run
/// params: none
/// args: none
/// raise: none
/// returns: none
#[derive(Subcommand)]
enum Commands {
    /// analyze project dependencies
    Analyze {
        /// project path (defaults to current directory)
        #[arg(default_value = ".")]
        path: PathBuf,

        /// output json to file or stdout (-)
        #[arg(long)]
        json: Option<Option<PathBuf>>,

        /// output html report to file
        #[arg(long)]
        html: Option<PathBuf>,

        /// run security audit (requires audit feature)
        #[arg(long)]
        audit: bool,
    },

    /// show duplicate dependencies
    Duplicates {
        /// project path
        #[arg(default_value = ".")]
        path: PathBuf,
    },

    /// display dependency tree
    Tree {
        /// project path
        #[arg(default_value = ".")]
        path: PathBuf,

        /// use ascii-only tree characters
        #[arg(long)]
        ascii: bool,

        /// focus on specific package
        #[arg(long)]
        package: Option<String>,
    },

    /// generate interactive html visualization
    Visualize {
        /// project path
        #[arg(default_value = ".")]
        path: PathBuf,

        /// output html file path
        #[arg(long, short, default_value = "deps.html")]
        out: PathBuf,

        /// don't automatically open browser
        #[arg(long)]
        no_open: bool,
    },

    /// security and license audit
    #[cfg(feature = "audit")]
    Audit {
        /// project path
        #[arg(default_value = ".")]
        path: PathBuf,

        /// output json to file or stdout (-)
        #[arg(long)]
        json: Option<Option<PathBuf>>,
    },

    /// validate configuration file
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
}

/// purpose: subcommands for config management
/// params: none
/// args: none
/// raise: none
/// returns: none
#[derive(Subcommand)]
enum ConfigAction {
    /// validate .depinsight.toml
    Validate {
        /// path to config file
        #[arg(default_value = ".depinsight.toml")]
        path: PathBuf,
    },
}

/// purpose: the main function that runs when you type the command
/// params: none
/// args: reads command line args
/// raise: exits with code 1 or 2 on error
/// returns: exits with 0 on success
fn main() {
    let CargoCli::DepInsight(cli) = CargoCli::parse();

    // setup logging
    let log_level = if cli.quiet {
        "error"
    } else if cli.verbose {
        "debug"
    } else {
        "info"
    };

    tracing_subscriber::fmt()
        .with_env_filter(log_level)
        .with_target(false)
        .without_time()
        .init();

    // run the command
    if let Err(e) = run_command(cli) {
        eprintln!("{} {:#}", "error:".red().bold(), e);
        std::process::exit(1);
    }
}

/// purpose: dispatch to the right handler based on which subcommand was used
/// params: cli -> the parsed command line arguments
/// args: none
/// raise: error if the command fails
/// returns: nothing if successful
fn run_command(cli: DepInsightCli) -> Result<()> {
    let start = std::time::Instant::now();
    let global_color =
        !cli.no_color && std::env::var_os("NO_COLOR").is_none() && std::io::stdout().is_terminal();
    let config_path = cli.config.clone();

    let result = match cli.command {
        Commands::Analyze {
            path,
            json,
            html,
            audit,
        } => cmd_analyze(path, config_path, json, html, global_color, audit),
        Commands::Duplicates { path } => cmd_duplicates_with_color(path, config_path, global_color),
        Commands::Tree {
            path,
            ascii,
            package,
        } => cmd_tree_with_color(path, ascii, package, global_color),
        Commands::Visualize { path, out, no_open } => {
            cmd_visualize_with_color(path, config_path, out, !no_open, global_color)
        }
        #[cfg(feature = "audit")]
        Commands::Audit { path, json } => {
            cmd_audit_with_color(path, config_path, json, global_color)
        }
        Commands::Config { action } => match action {
            ConfigAction::Validate { path } => cmd_config_validate(path),
        },
    };

    if cli.profile {
        let elapsed = start.elapsed();
        eprintln!("\n{} {:?}", "completed in:".dimmed(), elapsed);
    }

    result
}

/// purpose: run the analyze command
/// params: path -> project location, config_path -> custom config file, json/html -> output options, color -> use colors, audit -> run security audit
/// args: none
/// raise: error if analysis fails
/// returns: nothing, prints to stdout
fn cmd_analyze(
    path: PathBuf,
    config_path: Option<PathBuf>,
    json: Option<Option<PathBuf>>,
    html: Option<PathBuf>,
    color: bool,
    audit: bool,
) -> Result<()> {
    let report = analyze_project_with_config(&path, config_path.as_ref(), audit)?;

    // output json if requested
    let has_json = json.is_some();
    if let Some(json_path) = json {
        let json_str = report_to_json(&report)?;
        match json_path {
            Some(path) if path.to_str() == Some("-") => {
                // explicit stdout marker
                println!("{}", json_str);
            }
            Some(path) => {
                if let Some(parent) = path.parent() {
                    std::fs::create_dir_all(parent).ok();
                }
                std::fs::write(&path, json_str)
                    .with_context(|| format!("failed to write json to {}", path.display()))?;
                if color {
                    println!("{} {}", "wrote json:".green(), path.display());
                } else {
                    println!("wrote json: {}", path.display());
                }
            }
            None => {
                // --json without value means stdout
                println!("{}", json_str);
            }
        }
    }

    // output html if requested
    if let Some(html_path) = html {
        let path_str = visualize::generate_html(&report, &html_path)?;
        if color {
            println!("{} {}", "wrote html:".green(), path_str);
        } else {
            println!("wrote html: {}", path_str);
        }
    }

    // print terminal report
    if !has_json {
        print_report(&report, color);
    }

    Ok(())
}

/// purpose: print a pretty report to the terminal
/// params: report -> the analysis results, color -> whether to use colors
/// args: none
/// raise: none
/// returns: nothing, prints to stdout
fn print_report(report: &dep_insight::report::Report, color: bool) {
    let header = if color {
        format!(
            "📦 {} — Dependency Overview",
            format!("dep-insight v{}", env!("CARGO_PKG_VERSION"))
                .cyan()
                .bold()
        )
    } else {
        format!(
            "dep-insight v{} - Dependency Overview",
            env!("CARGO_PKG_VERSION")
        )
    };

    println!("{}", header);
    println!("{}", "=".repeat(50));
    println!();

    println!("Total Dependencies: {}", report.summary.total_dependencies);
    println!("Unique Crates: {}", report.summary.unique_crates);
    println!("Duplicate Crates: {}", report.summary.duplicate_crates);
    println!();

    // duplicates
    if !report.diagnostics.duplicates.is_empty() {
        if color {
            println!("{}", "⚠️  Duplicates:".yellow().bold());
        } else {
            println!("Duplicates:");
        }
        for dup in &report.diagnostics.duplicates {
            println!("  - {} (versions: {})", dup.name, dup.versions.join(", "));
        }
        println!();
    }

    // security
    let security_header = if color {
        "🛡️  Security:".to_string()
    } else {
        "Security:".to_string()
    };
    println!("{}", security_header);
    if report.diagnostics.vulnerabilities.is_empty() {
        let ok = if color {
            "✅".to_string()
        } else {
            "OK".to_string()
        };
        println!("  - 0 vulnerabilities found {}", ok);
    } else {
        for vuln in &report.diagnostics.vulnerabilities {
            println!("  - {} {} ({})", vuln.package, vuln.id, vuln.severity);
        }
    }
    println!();

    // licenses
    let license_header = if color {
        "⚖️  Licenses:".to_string()
    } else {
        "Licenses:".to_string()
    };
    println!("{}", license_header);
    let mut licenses: Vec<_> = report.diagnostics.licenses.by_id.iter().collect();
    licenses.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    let license_summary: Vec<String> = licenses
        .iter()
        .take(5)
        .map(|(id, count)| format!("{} ({})", id, count))
        .collect();
    println!("  - {}", license_summary.join(", "));
    println!();

    // heavy crates
    if !report.diagnostics.heavy.is_empty() {
        let heavy_header = if color {
            "⏱️  Heavy Crates:".to_string()
        } else {
            "Heavy Crates:".to_string()
        };
        println!("{}", heavy_header);
        for heavy in report.diagnostics.heavy.iter().take(5) {
            println!("  - {} (score {:.2})", heavy.package, heavy.score);
        }
        println!();
    }

    // suggestions
    if !report.suggestions.is_empty() {
        let suggestions_header = if color {
            "✨ Suggestions:".to_string()
        } else {
            "Suggestions:".to_string()
        };
        println!("{}", suggestions_header);
        for suggestion in &report.suggestions {
            println!("  - {}", suggestion.detail);
        }
        println!();
    }
}

/// purpose: show only duplicate dependencies
/// params: path -> project location, config_path -> custom config file
/// args: none
/// raise: error if analysis fails
/// returns: nothing, prints to stdout
fn cmd_duplicates(path: PathBuf, config_path: Option<PathBuf>) -> Result<()> {
    let report = analyze_project_with_config(&path, config_path.as_ref(), false)?;

    if report.diagnostics.duplicates.is_empty() {
        println!("{} no duplicate dependencies found!", "✓".green());
        return Ok(());
    }

    println!("⚠️  Duplicate Dependencies\n");
    for dup in &report.diagnostics.duplicates {
        println!("{}", dup.name.yellow().bold());
        for version in &dup.versions {
            println!("  └─ {}", version);
        }
        println!();
    }

    Ok(())
}

/// purpose: show dependency tree
/// params: path -> project, ascii -> use ascii chars, package -> filter to package
/// args: none
/// raise: error if analysis fails
/// returns: nothing, prints tree to stdout
fn cmd_tree(path: PathBuf, ascii: bool, package: Option<String>) -> Result<()> {
    use std::collections::HashSet;

    let metadata = dep_insight::parser::ProjectMetadata::load(&path)?;

    let (branch, last, pipe, space) = if ascii {
        ("|-- ", "`-- ", "|   ", "    ")
    } else {
        ("├── ", "└── ", "│   ", "    ")
    };

    println!("Dependency Tree\n");

    // filter to specific package if requested
    let roots: Vec<_> = if let Some(pkg_name) = package {
        metadata
            .root_packages
            .iter()
            .filter(|id| {
                metadata
                    .get_package(id)
                    .map(|p| p.name == pkg_name)
                    .unwrap_or(false)
            })
            .cloned()
            .collect()
    } else {
        metadata.root_packages.clone()
    };

    let renderer = TreeRenderer {
        branch,
        last,
        pipe,
        space,
    };

    for root_id in &roots {
        if let Some(pkg) = metadata.get_package(root_id) {
            println!("{} {}", pkg.name.cyan().bold(), pkg.version);

            let mut visited = HashSet::new();
            visited.insert(root_id.clone());

            let deps = metadata.get_dependencies(root_id);
            print_tree_recursive(&metadata, &deps, "", &mut visited, &renderer);
            println!();
        }
    }

    Ok(())
}

/// purpose: tree rendering context to avoid too many params
struct TreeRenderer<'a> {
    branch: &'a str,
    last: &'a str,
    pipe: &'a str,
    space: &'a str,
}

/// purpose: recursively print dependency tree
/// params: metadata, deps, prefix, visited, renderer
fn print_tree_recursive(
    metadata: &dep_insight::parser::ProjectMetadata,
    deps: &[cargo_metadata::PackageId],
    prefix: &str,
    visited: &mut std::collections::HashSet<cargo_metadata::PackageId>,
    renderer: &TreeRenderer,
) {
    for (i, dep_id) in deps.iter().enumerate() {
        let is_last = i == deps.len() - 1;
        let connector = if is_last {
            renderer.last
        } else {
            renderer.branch
        };

        if let Some(pkg) = metadata.get_package(dep_id) {
            println!("{}{}{} {}", prefix, connector, pkg.name, pkg.version);

            // avoid infinite recursion from circular deps
            if !visited.contains(dep_id) {
                visited.insert(dep_id.clone());

                let child_deps = metadata.get_dependencies(dep_id);
                if !child_deps.is_empty() {
                    let new_prefix = format!(
                        "{}{}",
                        prefix,
                        if is_last {
                            renderer.space
                        } else {
                            renderer.pipe
                        }
                    );
                    print_tree_recursive(metadata, &child_deps, &new_prefix, visited, renderer);
                }

                visited.remove(dep_id);
            } else {
                println!(
                    "{}{}  (already shown)",
                    prefix,
                    if is_last {
                        renderer.space
                    } else {
                        renderer.pipe
                    }
                );
            }
        }
    }
}

/// purpose: generate html visualization and optionally open it
/// params: path -> project, config_path -> custom config file, out -> output file, open -> whether to open browser
/// args: none
/// raise: error if generation fails
/// returns: nothing, creates html file
fn cmd_visualize(
    path: PathBuf,
    config_path: Option<PathBuf>,
    out: PathBuf,
    open: bool,
) -> Result<()> {
    let report = analyze_project_with_config(&path, config_path.as_ref(), false)?;
    let html_path = visualize::generate_html(&report, &out)?;

    println!("{} {}", "generated:".green(), html_path);

    if open {
        visualize::open_in_browser(&html_path)?;
        println!("{} opened in browser", "✓".green());
    }

    Ok(())
}

fn cmd_visualize_with_color(
    path: PathBuf,
    config_path: Option<PathBuf>,
    out: PathBuf,
    open: bool,
    color: bool,
) -> Result<()> {
    if color {
        return cmd_visualize(path, config_path, out, open);
    }
    let report = analyze_project_with_config(&path, config_path.as_ref(), false)?;
    let html_path = visualize::generate_html(&report, &out)?;
    println!("generated: {}", html_path);
    if open {
        visualize::open_in_browser(&html_path)?;
        println!("opened in browser");
    }
    Ok(())
}

/// purpose: run security and license audit
/// params: path -> project, config_path -> custom config file, json -> optional json output
/// args: requires 'audit' feature
/// raise: error if audit fails
/// returns: nothing, prints results
#[cfg(feature = "audit")]
fn cmd_audit(
    path: PathBuf,
    config_path: Option<PathBuf>,
    json: Option<Option<PathBuf>>,
) -> Result<()> {
    let report = analyze_project_with_config(&path, config_path.as_ref(), true)?;

    if let Some(json_path) = json {
        let json_str = report_to_json(&report)?;
        match json_path {
            Some(path) if path.to_str() == Some("-") => {
                println!("{}", json_str);
            }
            Some(path) => {
                if let Some(parent) = path.parent() {
                    std::fs::create_dir_all(parent).ok();
                }
                std::fs::write(&path, json_str)?;
                println!("{} {}", "wrote json:".green(), path.display());
            }
            None => {
                println!("{}", json_str);
            }
        }
        return Ok(());
    }

    // print audit report
    println!("🛡️ Security & License Audit\n");

    println!("{}", "Vulnerabilities:".bold());
    if report.diagnostics.vulnerabilities.is_empty() {
        println!("  {} No vulnerabilities found!\n", "✓".green());
    } else {
        for vuln in &report.diagnostics.vulnerabilities {
            println!(
                "  ⚠️ {} {} - {}",
                vuln.package.red(),
                vuln.id.yellow(),
                vuln.title
            );
        }
        println!();
    }

    println!("{}", "License Violations:".bold());
    if report.diagnostics.licenses.violations.is_empty() {
        println!("  {} No license violations\n", "✓".green());
    } else {
        for violation in &report.diagnostics.licenses.violations {
            let marker = if violation.policy == "deny" {
                "❌"
            } else {
                "⚠️"
            };
            println!(
                "  {} {} uses {}",
                marker, violation.package, violation.license
            );
        }
        println!();
    }

    Ok(())
}

#[cfg(feature = "audit")]
fn cmd_audit_with_color(
    path: PathBuf,
    config_path: Option<PathBuf>,
    json: Option<Option<PathBuf>>,
    color: bool,
) -> Result<()> {
    if color {
        return cmd_audit(path, config_path, json);
    }
    let report = analyze_project_with_config(&path, config_path.as_ref(), true)?;

    if let Some(json_path) = json {
        let json_str = report_to_json(&report)?;
        match json_path {
            Some(path) if path.to_str() == Some("-") => println!("{}", json_str),
            Some(path) => {
                if let Some(parent) = path.parent() {
                    std::fs::create_dir_all(parent).ok();
                }
                std::fs::write(&path, json_str)?;
                println!("wrote json: {}", path.display());
            }
            None => println!("{}", json_str),
        }
        return Ok(());
    }

    println!("Security & License Audit\n");
    println!("Vulnerabilities:");
    if report.diagnostics.vulnerabilities.is_empty() {
        println!("  OK No vulnerabilities found!\n");
    } else {
        for vuln in &report.diagnostics.vulnerabilities {
            println!("  WARN {} {} - {}", vuln.package, vuln.id, vuln.title);
        }
        println!();
    }
    println!("License Violations:");
    if report.diagnostics.licenses.violations.is_empty() {
        println!("  OK No license violations\n");
    } else {
        for violation in &report.diagnostics.licenses.violations {
            println!("  WARN {} uses {}", violation.package, violation.license);
        }
        println!();
    }
    Ok(())
}

/// purpose: validate config file
/// params: path -> config file path
/// args: none
/// raise: error if config is invalid
/// returns: nothing, prints validation results
fn cmd_config_validate(path: PathBuf) -> Result<()> {
    println!("validating config: {}\n", path.display());

    let warnings = config::Config::validate(&path)?;

    if warnings.is_empty() {
        println!("{} config is valid!", "✓".green().bold());
    } else {
        println!("{} config has warnings:\n", "⚠️ ".yellow());
        for warning in warnings {
            println!("  - {}", warning);
        }
    }

    Ok(())
}
