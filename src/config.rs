use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompilerConfig {
    /// Output style: "expanded", "compressed", "compact", "nested"
    pub style: OutputStyle,
    /// Whether to enable source maps
    pub source_map: bool,
    /// Include paths for Sass imports
    pub include_paths: Vec<PathBuf>,
    /// Whether to enable tree shaking
    pub tree_shaking: bool,
    /// Output directory for compiled CSS
    pub output_dir: Option<PathBuf>,
    /// Whether to watch for changes
    pub watch: bool,
    /// Minify output CSS
    pub minify: bool,
}

impl Default for CompilerConfig {
    fn default() -> Self {
        Self {
            style: OutputStyle::Expanded,
            source_map: false,
            include_paths: vec![],
            tree_shaking: true,
            output_dir: None,
            watch: false,
            minify: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, clap::ValueEnum)]
pub enum OutputStyle {
    Expanded,
    Compressed,
    Compact,
    Nested,
}

impl std::fmt::Display for OutputStyle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OutputStyle::Expanded => write!(f, "expanded"),
            OutputStyle::Compressed => write!(f, "compressed"),
            OutputStyle::Compact => write!(f, "compact"),
            OutputStyle::Nested => write!(f, "nested"),
        }
    }
}

impl CompilerConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_style(mut self, style: OutputStyle) -> Self {
        self.style = style;
        self
    }

    pub fn with_source_map(mut self, source_map: bool) -> Self {
        self.source_map = source_map;
        self
    }

    pub fn with_include_paths(mut self, paths: Vec<PathBuf>) -> Self {
        self.include_paths = paths;
        self
    }

    pub fn with_tree_shaking(mut self, enabled: bool) -> Self {
        self.tree_shaking = enabled;
        self
    }

    pub fn with_output_dir(mut self, dir: PathBuf) -> Self {
        self.output_dir = Some(dir);
        self
    }

    pub fn with_watch(mut self, watch: bool) -> Self {
        self.watch = watch;
        self
    }

    pub fn with_minify(mut self, minify: bool) -> Self {
        self.minify = minify;
        self
    }
}
