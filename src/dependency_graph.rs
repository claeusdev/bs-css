use crate::error::{BsCompilerError, Result};
use petgraph::graph::{DiGraph, NodeIndex};
use petgraph::algo::is_cyclic_directed;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct DependencyNode {
    pub path: PathBuf,
    pub content: String,
    pub imports: Vec<PathBuf>,
}

#[derive(Debug)]
pub struct DependencyGraph {
    graph: DiGraph<DependencyNode, ()>,
    node_indices: HashMap<PathBuf, NodeIndex>,
}

impl DependencyGraph {
    pub fn new() -> Self {
        Self {
            graph: DiGraph::new(),
            node_indices: HashMap::new(),
        }
    }

    pub fn add_node(&mut self, path: PathBuf, content: String) -> Result<NodeIndex> {
        let imports = self.extract_imports(&content)?;
        let node = DependencyNode {
            path: path.clone(),
            content,
            imports,
        };
        
        let node_index = self.graph.add_node(node);
        self.node_indices.insert(path, node_index);
        Ok(node_index)
    }

    pub fn add_dependency(&mut self, from: &Path, to: &Path) -> Result<()> {
        let from_index = self.node_indices.get(from)
            .ok_or_else(|| BsCompilerError::DependencyResolution(
                format!("Source file not found: {:?}", from)
            ))?;
        
        let to_index = self.node_indices.get(to)
            .ok_or_else(|| BsCompilerError::DependencyResolution(
                format!("Target file not found: {:?}", to)
            ))?;
        
        self.graph.add_edge(*from_index, *to_index, ());
        Ok(())
    }

    pub fn has_circular_dependencies(&self) -> bool {
        is_cyclic_directed(&self.graph)
    }

    pub fn get_compilation_order(&self) -> Result<Vec<PathBuf>> {
        if self.has_circular_dependencies() {
            return Err(BsCompilerError::CircularDependency(
                "Circular dependencies detected in Sass files".to_string()
            ));
        }

        // Use topological sort to determine compilation order
        let mut order = Vec::new();
        let mut visited = std::collections::HashSet::new();
        
        for node_index in self.graph.node_indices() {
            if !visited.contains(&node_index) {
                self.dfs(node_index, &mut visited, &mut order);
            }
        }
        
        order.reverse();
        Ok(order)
    }

    fn dfs(
        &self,
        node_index: NodeIndex,
        visited: &mut std::collections::HashSet<NodeIndex>,
        order: &mut Vec<PathBuf>,
    ) {
        visited.insert(node_index);
        
        for neighbor in self.graph.neighbors_directed(node_index, petgraph::Direction::Outgoing) {
            if !visited.contains(&neighbor) {
                self.dfs(neighbor, visited, order);
            }
        }
        
        if let Some(node) = self.graph.node_weight(node_index) {
            order.push(node.path.clone());
        }
    }

    fn extract_imports(&self, content: &str) -> Result<Vec<PathBuf>> {
        let mut imports = Vec::new();
        let import_regex = regex::Regex::new(r#"@import\s+["']([^"']+)["']"#)?;
        
        for cap in import_regex.captures_iter(content) {
            if let Some(import_path) = cap.get(1) {
                let path = PathBuf::from(import_path.as_str());
                imports.push(path);
            }
        }
        
        Ok(imports)
    }

    pub fn get_node(&self, path: &Path) -> Option<&DependencyNode> {
        self.node_indices.get(path)
            .and_then(|&index| self.graph.node_weight(index))
    }

    pub fn get_dependencies(&self, path: &Path) -> Vec<PathBuf> {
        self.node_indices.get(path)
            .map(|&index| {
                self.graph.neighbors_directed(index, petgraph::Direction::Outgoing)
                    .filter_map(|neighbor| self.graph.node_weight(neighbor))
                    .map(|node| node.path.clone())
                    .collect()
            })
            .unwrap_or_default()
    }
}
