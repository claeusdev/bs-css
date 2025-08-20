# BS Compiler - Fast Sass Compiler with Tree Shaking (WIP)

A high-performance Sass compiler written in Rust that compiles Sass files to CSS with advanced tree shaking capabilities to eliminate unused styles.

## Features

- 🚀 **Fast Compilation**: Built in Rust for maximum performance
- 🌳 **Tree Shaking**: Automatically removes unused CSS rules
- 📦 **Dependency Resolution**: Smart handling of Sass imports and partials
- 🔍 **Circular Dependency Detection**: Prevents infinite import loops
- 🎨 **Multiple Output Styles**: Support for expanded, compressed, compact, and nested CSS
- 📱 **Source Maps**: Generate source maps for debugging
- 👀 **Watch Mode**: Watch files for changes and recompile automatically
- 🎯 **Include Paths**: Configure custom import search paths
- 📝 **Minification**: Optional CSS minification for production builds

## Installation

### Prerequisites

- Rust 1.70+ and Cargo
- macOS, Linux, or Windows

### Build from Source

```bash
# Clone the repository
git clone https://github.com/yourusername/bs-compiler.git
cd bs-compiler

# Build the project
cargo build --release

# Install globally (optional)
cargo install --path .
```

## Usage

### Basic Compilation

```bash
# Compile a Sass file to CSS
bs-compiler main.scss

# Output to a specific file
bs-compiler main.scss -o output.css

# Compile with compressed output
bs-compiler main.scss -s compressed -o output.min.css
```

### Advanced Options

```bash
# Enable source maps
bs-compiler main.scss --source-map

# Add include paths
bs-compiler main.scss -I ./lib -I ./vendor

# Watch for changes
bs-compiler main.scss -w

# Minify output
bs-compiler main.scss -m

# Verbose output
bs-compiler main.scss -v

# Disable tree shaking
bs-compiler main.scss --no-tree-shaking
```

### Command Line Options

```
USAGE:
    bs-compiler [OPTIONS] <ENTRYPOINT>

ARGS:
    <ENTRYPOINT>    Sass entrypoint file

OPTIONS:
    -o, --output <FILE>           Output file (defaults to stdout)
    -s, --style <STYLE>           Output style [default: expanded] [possible values: expanded, compressed, compact, nested]
    --source-map                   Enable source maps
    -I, --include-path <PATH>     Include paths for Sass imports
    --no-tree-shaking             Disable tree shaking
    -w, --watch                   Watch for changes
    -m, --minify                  Minify output
    -v, --verbose                 Verbose output
    -h, --help                    Print help
    -V, --version                 Print version
```

## Project Structure

```
bs-compiler/
├── src/
│   ├── main.rs              # CLI entry point
│   ├── lib.rs               # Library entry point
│   ├── compiler.rs          # Main Sass compiler
│   ├── dependency_graph.rs  # Dependency tracking
│   ├── tree_shaker.rs       # CSS tree shaking
│   ├── error.rs             # Error handling
│   └── config.rs            # Configuration management
├── tests/
│   └── integration_tests.rs # Integration tests
├── Cargo.toml               # Rust dependencies
└── README.md                # This file
```

## How It Works

### 1. Dependency Resolution
The compiler analyzes your Sass files and builds a dependency graph by parsing `@import` statements. It resolves relative and absolute paths, supports include paths, and detects circular dependencies.

### 2. Compilation Pipeline
Files are compiled in dependency order using the Grass Sass compiler (pure Rust implementation). Each file is processed and its CSS output is collected.

### 3. Tree Shaking
The tree shaker analyzes the compiled CSS and removes unused selectors and rules. It tracks which selectors are actually used in your application and eliminates dead code.

### 4. Output Generation
The final CSS is formatted according to your chosen output style and optionally minified for production use.

## Example Project

Here's a simple example of how to structure your Sass files:

```scss
// main.scss
@import 'variables';
@import 'components/button';
@import 'components/card';

body {
    font-family: $font-family;
    color: $text-color;
    background-color: $bg-color;
}
```

```scss
// _variables.scss
$font-family: 'Arial', sans-serif;
$text-color: #333;
$bg-color: #fff;
```

```scss
// components/_button.scss
.button {
    padding: 0.5rem 1rem;
    background-color: $primary-color;
    
    &:hover {
        background-color: darken($primary-color, 10%);
    }
}
```

## Performance

BS Compiler is designed for speed:

- **Fast Startup**: Minimal initialization overhead
- **Efficient Parsing**: Optimized Sass parsing with Rust
- **Smart Caching**: Avoids recompiling unchanged files
- **Parallel Processing**: Future versions will support parallel compilation
- **Memory Efficient**: Low memory footprint even for large projects

## Contributing

We welcome contributions! Please see our [Contributing Guide](CONTRIBUTING.md) for details.

### Development Setup

```bash
# Clone and setup
git clone https://github.com/yourusername/bs-compiler.git
cd bs-compiler

# Install dependencies
cargo build

# Run tests
cargo test

# Run integration tests
cargo test --test integration_tests

# Run benchmarks
cargo bench
```

## Testing

The project follows Test-Driven Development (TDD) principles:

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_basic_compilation

# Run tests in watch mode
cargo watch -x test
```

## Benchmarks

Run performance benchmarks:

```bash
cargo bench
```

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Acknowledgments

- [Grass](https://github.com/connorskees/grass) - Pure Rust Sass compiler
- [Petgraph](https://github.com/petgraph/petgraph) - Graph data structures
- [Clap](https://github.com/clap-rs/clap) - Command line argument parsing

## Roadmap

- [ ] Parallel compilation support
- [ ] Advanced CSS optimization
- [ ] Plugin system for custom transformations
- [ ] WebAssembly support for browser usage
- [ ] Integration with build tools (Webpack, Vite, etc.)
- [ ] CSS-in-JS support
- [ ] Performance profiling tools

## Support

- 📖 [Documentation](https://github.com/yourusername/bs-compiler/wiki)
- 🐛 [Issue Tracker](https://github.com/yourusername/bs-compiler/issues)
- 💬 [Discussions](https://github.com/yourusername/bs-compiler/discussions)
- 📧 [Email Support](mailto:support@bs-compiler.com)

---

**BS Compiler** - Making Sass compilation fast and efficient! 🚀
