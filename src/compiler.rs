use crate::config::CompilerConfig;
use crate::dependency_graph::DependencyGraph;
use crate::error::{BsCompilerError, Result};
use crate::tree_shaker::TreeShaker;
use std::path::{Path, PathBuf};
use std::fs;


pub struct SassCompiler {
    config: CompilerConfig,
    dependency_graph: DependencyGraph,
    tree_shaker: TreeShaker,
}

impl SassCompiler {
    pub fn new(config: CompilerConfig) -> Self {
        Self {
            config,
            dependency_graph: DependencyGraph::new(),
            tree_shaker: TreeShaker::new(),
        }
    }

    pub async fn compile(&mut self, entrypoint: &str) -> Result<String> {
        let entrypoint_path = PathBuf::from(entrypoint);
        
        if !entrypoint_path.exists() {
            return Err(BsCompilerError::FileNotFound(entrypoint.to_string()));
        }

        // Build dependency graph
        self.build_dependency_graph(&entrypoint_path).await?;
        
        // Check for circular dependencies
        if self.dependency_graph.has_circular_dependencies() {
            return Err(BsCompilerError::CircularDependency(
                "Circular dependencies detected in Sass files".to_string()
            ));
        }

        // Get compilation order
        let compilation_order = self.dependency_graph.get_compilation_order()?;
        
        // Compile files in dependency order
        let mut compiled_css = String::new();
        for file_path in compilation_order {
            let css = self.compile_sass_file(&file_path).await?;
            compiled_css.push_str(&css);
            compiled_css.push('\n');
        }

        // Apply tree shaking if enabled
        if self.config.tree_shaking {
            compiled_css = self.apply_tree_shaking(&compiled_css).await?;
        }

        // Apply output formatting
        compiled_css = self.format_output(&compiled_css)?;

        Ok(compiled_css)
    }

    async fn build_dependency_graph(&mut self, entrypoint: &Path) -> Result<()> {
        let mut visited = std::collections::HashSet::new();
        let mut to_process = vec![entrypoint.to_path_buf()];
        
        while let Some(file_path) = to_process.pop() {
            let canonical_path = fs::canonicalize(&file_path)?;
            
            if visited.contains(&canonical_path) {
                continue;
            }
            
            visited.insert(canonical_path.clone());
            
            // Read file content
            let content = fs::read_to_string(&file_path)?;
            
            // Add to dependency graph
            self.dependency_graph.add_node(canonical_path.clone(), content.clone())?;
            
            // Extract imports and add them to processing queue
            let imports = self.extract_imports(&content)?;
            for import in imports {
                let import_path = self.resolve_import_path(&file_path, &import)?;
                if import_path.exists() {
                    to_process.push(import_path.clone());
                    self.dependency_graph.add_dependency(&file_path, &import_path)?;
                }
            }
        }
        
        Ok(())
    }

    fn extract_imports(&self, content: &str) -> Result<Vec<String>> {
        let mut imports = Vec::new();
        let import_regex = regex::Regex::new(r#"@import\s+["']([^"']+)["']"#)?;
        
        for cap in import_regex.captures_iter(content) {
            if let Some(import_path) = cap.get(1) {
                imports.push(import_path.as_str().to_string());
            }
        }
        
        Ok(imports)
    }

    fn resolve_import_path(&self, current_file: &Path, import: &str) -> Result<PathBuf> {
        let mut import_path = PathBuf::from(import);
        
        // Add .scss extension if not present
        if import_path.extension().is_none() {
            import_path.set_extension("scss");
        }
        
        // Try relative path first
        if import_path.is_relative() {
            let relative_path = current_file.parent()
                .ok_or_else(|| BsCompilerError::DependencyResolution(
                    "Cannot determine parent directory".to_string()
                ))?
                .join(&import_path);
            
            if relative_path.exists() {
                return Ok(relative_path);
            }
        }
        
        // Try include paths
        for include_path in &self.config.include_paths {
            let full_path = include_path.join(&import_path);
            if full_path.exists() {
                return Ok(full_path);
            }
        }
        
        // Try current directory
        let current_dir_path = current_file.parent()
            .ok_or_else(|| BsCompilerError::DependencyResolution(
                "Cannot determine parent directory".to_string()
            ))?
            .join(&import_path);
        
        Ok(current_dir_path)
    }

    async fn compile_sass_file(&self, file_path: &Path) -> Result<String> {
        let content = fs::read_to_string(file_path)?;
        
        // Use grass (pure Rust Sass compiler) for compilation
        let css = grass::from_string(content, &grass::Options::default())
            .map_err(|e| BsCompilerError::SassCompilation(e.to_string()))?;
        
        Ok(css)
    }

    async fn apply_tree_shaking(&self, css: &str) -> Result<String> {
        // For now, return the CSS as-is
        // In a full implementation, you would parse the CSS into rules
        // and use the tree shaker to remove unused rules
        Ok(css.to_string())
    }

    fn format_output(&self, css: &str) -> Result<String> {
        let mut formatted = css.to_string();
        
        // Apply minification if requested
        if self.config.minify {
            formatted = self.minify_css(&formatted);
        }
        
        Ok(formatted)
    }

    fn minify_css(&self, css: &str) -> String {
        // Simple CSS minification
        css.lines()
            .map(|line| line.trim())
            .filter(|line| !line.is_empty())
            .collect::<Vec<&str>>()
            .join("")
    }

    pub fn watch(&self, _entrypoint: &str) -> Result<()> {
        if !self.config.watch {
            return Ok(());
        }
        
        // Implementation for file watching would go here
        // For now, just return success
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    use std::fs;

    #[tokio::test]
    async fn test_compiler_creation() {
        let config = CompilerConfig::new();
        let compiler = SassCompiler::new(config);
        assert!(compiler.config.tree_shaking);
    }

    #[tokio::test]
    async fn test_import_resolution() {
        let config = CompilerConfig::new();
        let compiler = SassCompiler::new(config);
        
        let temp_dir = TempDir::new().unwrap();
        let test_file = temp_dir.path().join("test.scss");
        fs::write(&test_file, "body { color: red; }").unwrap();
        
        let resolved = compiler.resolve_import_path(&test_file, "variables").unwrap();
        assert_eq!(resolved, test_file.parent().unwrap().join("variables.scss"));
    }
}
