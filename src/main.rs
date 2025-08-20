use bs_compiler::{BsCompiler, CompilerConfig, OutputStyle};
use clap::Parser;
use colored::*;
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "bs-compiler",
    about = "A fast Sass compiler with tree shaking capabilities",
    version,
    author
)]
struct Args {
    /// Sass entrypoint file
    #[arg(value_name = "FILE")]
    entrypoint: PathBuf,

    /// Output file (defaults to stdout)
    #[arg(short, long, value_name = "FILE")]
    output: Option<PathBuf>,

    /// Output style
    #[arg(short, long, value_enum, default_value = "expanded")]
    style: OutputStyle,

    /// Enable source maps
    #[arg(long)]
    source_map: bool,

    /// Include paths for Sass imports
    #[arg(short, long, value_name = "PATH")]
    include_path: Vec<PathBuf>,

    /// Disable tree shaking
    #[arg(long)]
    no_tree_shaking: bool,

    /// Watch for changes
    #[arg(short, long)]
    watch: bool,

    /// Minify output
    #[arg(short, long)]
    minify: bool,

    /// Verbose output
    #[arg(short, long)]
    verbose: bool,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    if args.verbose {
        println!("{}", "BS Compiler - Fast Sass Compiler with Tree Shaking".green().bold());
        println!("Entrypoint: {}", args.entrypoint.display());
    }

    // Validate entrypoint
    if !args.entrypoint.exists() {
        eprintln!("{}: Entrypoint file '{}' does not exist", 
            "Error".red().bold(), 
            args.entrypoint.display()
        );
        std::process::exit(1);
    }

    // Build configuration
    let config = CompilerConfig::new()
        .with_style(args.style)
        .with_source_map(args.source_map)
        .with_include_paths(args.include_path)
        .with_tree_shaking(!args.no_tree_shaking)
        .with_watch(args.watch)
        .with_minify(args.minify);

    // Create compiler
    let compiler = BsCompiler::new(config);

    // Compile
    match compiler.compile(args.entrypoint.to_str().unwrap()).await {
        Ok(css) => {
            if args.verbose {
                println!("{}: Compilation successful!", "Success".green().bold());
            }

            // Output CSS
            match args.output {
                Some(output_path) => {
                    if args.verbose {
                        println!("Writing output to: {}", output_path.display());
                    }
                    std::fs::write(output_path, css)?;
                }
                None => {
                    println!("{}", css);
                }
            }
        }
        Err(e) => {
            eprintln!("{}: {}", "Error".red().bold(), e);
            std::process::exit(1);
        }
    }

    Ok(())
}
