pub mod compiler;
pub mod dependency_graph;
pub mod tree_shaker;
pub mod error;
pub mod config;

pub use compiler::SassCompiler;
pub use error::{BsCompilerError, Result};
pub use config::{CompilerConfig, OutputStyle};

/// Main entry point for the BS Compiler
pub struct BsCompiler {
    config: CompilerConfig,
}

impl BsCompiler {
    pub fn new(config: CompilerConfig) -> Self {
        Self { config }
    }

    pub async fn compile(&self, entrypoint: &str) -> Result<String> {
        let mut compiler = SassCompiler::new(self.config.clone());
        compiler.compile(entrypoint).await
    }
}
