//! Phoenix CLI - Command-line interface for Phoenix Engine

use anyhow::Result;
use clap::{Parser, Subcommand};
use phoenix_compiler::Compiler;
use phoenix_core::VirtualMachine;
use phoenix_parser::{Lexer, Parser as PhoenixParser};
use std::path::{Path, PathBuf};
use tracing::{info, Level};
use tracing_subscriber::FmtSubscriber;

/// Phoenix Engine - A next-generation PHP-like runtime
#[derive(Parser)]
#[command(name = "phoenix")]
#[command(author = "Phoenix Engine Team")]
#[command(version = "0.1.0")]
#[command(about = "A next-generation PHP-like runtime built in Rust", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
    
    /// Enable verbose output
    #[arg(short, long, global = true)]
    verbose: bool,
}

#[derive(Subcommand)]
enum Commands {
    /// Run a Phoenix script
    Run {
        /// Path to the script file
        path: PathBuf,
        
        /// Arguments to pass to the script
        #[arg(last = true)]
        args: Vec<String>,
    },
    
    /// Compile a Phoenix script to bytecode
    Compile {
        /// Path to the script file
        path: PathBuf,
        
        /// Output file path
        #[arg(short, long)]
        output: Option<PathBuf>,
    },
    
    /// Start the Phoenix development server
    Serve {
        /// Host to bind to
        #[arg(short, long, default_value = "127.0.0.1")]
        host: String,
        
        /// Port to bind to
        #[arg(short, long, default_value = "8080")]
        port: u16,
        
        /// Root directory
        root: Option<PathBuf>,
    },
    
    /// Initialize a new Phoenix project
    Init {
        /// Project name
        name: Option<String>,
    },
    
    /// Check syntax of a Phoenix script
    Check {
        /// Path to the script file
        path: PathBuf,
    },
    
    /// Format Phoenix code
    Format {
        /// Path to the file or directory
        path: Option<PathBuf>,
        
        /// Check if files are formatted without modifying
        #[arg(short, long)]
        check: bool,
    },
    
    /// Package management
    #[command(subcommand)]
    Package(PackageCommands),
    
    /// Run tests
    Test {
        /// Test file pattern
        pattern: Option<String>,
    },
    
    /// Show version information
    Version,
    
    /// Start REPL
    Repl,
}

#[derive(Subcommand)]
enum PackageCommands {
    /// Install a package
    Install {
        /// Package name
        name: String,
        
        /// Version (optional, defaults to latest)
        version: Option<String>,
    },
    
    /// Remove a package
    Remove {
        /// Package name
        name: String,
    },
    
    /// Update packages
    Update {
        /// Specific package to update
        name: Option<String>,
    },
    
    /// List installed packages
    List,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    
    // Setup logging
    let log_level = if cli.verbose { Level::DEBUG } else { Level::INFO };
    let subscriber = FmtSubscriber::builder()
        .with_max_level(log_level)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;
    
    match cli.command {
        Some(Commands::Run { path, args }) => cmd_run(&path, &args),
        Some(Commands::Compile { path, output }) => cmd_compile(&path, output.as_deref()),
        Some(Commands::Serve { host, port, root }) => cmd_serve(&host, port, root.as_deref()),
        Some(Commands::Init { name }) => cmd_init(name.as_deref()),
        Some(Commands::Check { path }) => cmd_check(&path),
        Some(Commands::Format { path, check }) => cmd_format(path.as_deref(), check),
        Some(Commands::Package(pkg_cmd)) => cmd_package(pkg_cmd),
        Some(Commands::Test { pattern }) => cmd_test(pattern.as_deref()),
        Some(Commands::Version) => cmd_version(),
        Some(Commands::Repl) => cmd_repl(),
        None => {
            // Default: show help
            Cli::parse_from(["phoenix", "--help"]);
            Ok(())
        }
    }
}

/// Run a Phoenix script
fn cmd_run(path: &PathBuf, _args: &[String]) -> Result<()> {
    info!("Running script: {:?}", path);
    
    // Read the source file
    let source = std::fs::read_to_string(path)?;
    
    // Lex
    let mut lexer = Lexer::new(&source);
    let tokens = lexer.tokenize().map_err(|e| anyhow::anyhow!("Lexing error: {}", e))?;
    
    // Parse
    let parser = PhoenixParser::new(tokens);
    let program = parser.parse().map_err(|e| anyhow::anyhow!("Parsing error: {}", e))?;
    
    // Compile
    let compiler = Compiler::new();
    let bytecode = compiler
        .compile(&program)
        .map_err(|e| anyhow::anyhow!("Compilation error: {}", e))?;
    
    // Print disassembly for debugging
    println!("{}", bytecode.disassemble("<script>"));
    
    // Run
    let mut vm = VirtualMachine::new();
    match vm.run(bytecode) {
        Ok(result) => {
            if let Some(value) = result {
                println!("{}", value);
            }
        }
        Err(e) => {
            eprintln!("Runtime error: {}", e);
            std::process::exit(1);
        }
    }
    
    Ok(())
}

/// Compile a Phoenix script to bytecode
fn cmd_compile(path: &PathBuf, output: Option<&Path>) -> Result<()> {
    info!("Compiling script: {:?}", path);
    
    // Read the source file
    let source = std::fs::read_to_string(path)?;
    
    // Lex
    let mut lexer = Lexer::new(&source);
    let tokens = lexer.tokenize().map_err(|e| anyhow::anyhow!("Lexing error: {}", e))?;
    
    // Parse
    let parser = PhoenixParser::new(tokens);
    let program = parser.parse().map_err(|e| anyhow::anyhow!("Parsing error: {}", e))?;
    
    // Compile
    let compiler = Compiler::new();
    let bytecode = compiler
        .compile(&program)
        .map_err(|e| anyhow::anyhow!("Compilation error: {}", e))?;

    // Output
    let default_output = path.with_extension("phxbc");
    let output_path = output.unwrap_or(&default_output);
    let bytecode_json = serde_json::to_string_pretty(&bytecode)?;
    std::fs::write(output_path, bytecode_json)?;

    println!("Compiled to: {:?}", output_path);

    Ok(())
}

/// Start the Phoenix development server
fn cmd_serve(_host: &str, _port: u16, _root: Option<&Path>) -> Result<()> {
    println!("Starting Phoenix development server...");
    println!("Note: HTTP server implementation is pending.");
    
    // TODO: Implement HTTP server using tokio and hyper
    
    Ok(())
}

/// Initialize a new Phoenix project
fn cmd_init(name: Option<&str>) -> Result<()> {
    let project_name = name.unwrap_or("my-phoenix-project");
    
    println!("Initializing Phoenix project: {}", project_name);
    
    // Create project directory
    std::fs::create_dir_all(project_name)?;
    
    // Create phoenix.toml
    let manifest = format!(
        r#"{{
    "package": {{
        "name": "{}",
        "version": "0.1.0",
        "description": "A Phoenix project",
        "authors": []
    }},
    "dependencies": {{}}
}}"#,
        project_name
    );
    std::fs::write(PathBuf::from(project_name).join("phoenix.toml"), manifest)?;
    
    // Create src directory
    std::fs::create_dir_all(PathBuf::from(project_name).join("src"))?;
    
    // Create main.phnx
    let main_content = r#"<?php

fn main(): void {
    echo("Hello, Phoenix!");
}

await main();
"#;
    std::fs::write(
        PathBuf::from(project_name).join("src/main.phnx"),
        main_content,
    )?;
    
    // Create .gitignore
    let gitignore = r#"/target
/vendor
*.phxbc
"#;
    std::fs::write(PathBuf::from(project_name).join(".gitignore"), gitignore)?;
    
    println!("Project '{}' created successfully!", project_name);
    println!("");
    println!("To get started:");
    println!("  cd {}", project_name);
    println!("  phoenix run src/main.phnx");
    
    Ok(())
}

/// Check syntax of a Phoenix script
fn cmd_check(path: &PathBuf) -> Result<()> {
    info!("Checking syntax: {:?}", path);
    
    // Read the source file
    let source = std::fs::read_to_string(path)?;
    
    // Lex
    let mut lexer = Lexer::new(&source);
    let tokens = lexer.tokenize().map_err(|e| anyhow::anyhow!("Lexing error: {}", e))?;
    
    // Parse
    let parser = PhoenixParser::new(tokens);
    let _program = parser.parse().map_err(|e| anyhow::anyhow!("Parsing error: {}", e))?;
    
    println!("✓ Syntax OK: {:?}", path);
    
    Ok(())
}

/// Format Phoenix code
fn cmd_format(_path: Option<&Path>, _check: bool) -> Result<()> {
    println!("Code formatter is pending implementation.");
    Ok(())
}

/// Package management commands
fn cmd_package(cmd: PackageCommands) -> Result<()> {
    use phoenix_package_manager::PackageManager;
    
    let mut pm = PackageManager::default();
    
    match cmd {
        PackageCommands::Install { name, version } => {
            let version = version.as_deref().unwrap_or("latest");
            pm.install(&name, version)?;
            println!("Installed {} ({})", name, version);
        }
        PackageCommands::Remove { name } => {
            pm.uninstall(&name)?;
            println!("Removed {}", name);
        }
        PackageCommands::Update { name: _ } => {
            let updated = pm.update()?;
            if updated.is_empty() {
                println!("No packages to update");
            } else {
                for (pkg, old, new) in updated {
                    println!("Updated {}: {} -> {}", pkg, old, new);
                }
            }
        }
        PackageCommands::List => {
            let installed = pm.list_installed();
            if installed.is_empty() {
                println!("No packages installed");
            } else {
                for pkg in installed {
                    println!("{} v{}", pkg.name, pkg.version);
                }
            }
        }
    }
    
    Ok(())
}

/// Run tests
fn cmd_test(_pattern: Option<&str>) -> Result<()> {
    println!("Test runner is pending implementation.");
    Ok(())
}

/// Show version information
fn cmd_version() -> Result<()> {
    println!("Phoenix Engine v{}", env!("CARGO_PKG_VERSION"));
    // Use the vergen-generated version or fallback
    let rustc_version = option_env!("VERGEN_RUSTC_SEMVER").unwrap_or("unknown");
    println!("Rustc: {}", rustc_version);
    Ok(())
}

/// Start REPL
fn cmd_repl() -> Result<()> {
    println!("Phoenix REPL v{}", env!("CARGO_PKG_VERSION"));
    println!("Type 'exit' or Ctrl+D to quit");
    println!("");
    
    let mut vm = VirtualMachine::new();
    let mut input = String::new();
    
    loop {
        print!("phoenix> ");
        use std::io::Write;
        std::io::stdout().flush()?;
        
        input.clear();
        std::io::stdin().read_line(&mut input)?;
        
        let input = input.trim();
        
        if input.is_empty() {
            continue;
        }
        
        if input == "exit" || input == "quit" {
            break;
        }
        
        // Wrap in a script context
        let source = format!("<?php\n{}", input);
        
        // Lex
        let mut lexer = Lexer::new(&source);
        let tokens = match lexer.tokenize() {
            Ok(t) => t,
            Err(e) => {
                eprintln!("Error: {}", e);
                continue;
            }
        };
        
        // Parse
        let parser = PhoenixParser::new(tokens);
        let program = match parser.parse() {
            Ok(p) => p,
            Err(e) => {
                eprintln!("Error: {}", e);
                continue;
            }
        };
        
        // Compile
        let compiler = Compiler::new();
        let bytecode = match compiler.compile(&program) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("Error: {}", e);
                continue;
            }
        };
        
        // Run
        match vm.run(bytecode) {
            Ok(Some(result)) => {
                println!("{}", result);
            }
            Ok(None) => {}
            Err(e) => {
                eprintln!("Runtime error: {}", e);
            }
        }
    }
    
    println!("Goodbye!");
    
    Ok(())
}
