use crate::error::Result;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct CssRule {
    pub selector: String,
    pub properties: HashMap<String, String>,
    pub source_file: PathBuf,
    pub line_number: usize,
}

#[derive(Debug)]
pub struct TreeShaker {
    used_selectors: HashSet<String>,
    css_rules: Vec<CssRule>,
}

impl TreeShaker {
    pub fn new() -> Self {
        Self {
            used_selectors: HashSet::new(),
            css_rules: Vec::new(),
        }
    }

    pub fn add_css_rules(&mut self, rules: Vec<CssRule>) {
        self.css_rules.extend(rules);
    }

    pub fn mark_selector_as_used(&mut self, selector: &str) {
        self.used_selectors.insert(selector.to_string());
        
        // Also mark parent selectors as used
        let parts: Vec<&str> = selector.split(' ').collect();
        for i in 1..parts.len() {
            let parent_selector = parts[..i].join(" ");
            self.used_selectors.insert(parent_selector);
        }
        
        // Also mark the base selector without the dot as used (for class selectors)
        if selector.starts_with('.') {
            let base_selector = &selector[1..]; // Remove the leading dot
            self.used_selectors.insert(base_selector.to_string());
        }
    }

    pub fn shake_tree(&mut self) -> Result<Vec<CssRule>> {
        let mut used_rules = Vec::new();
        
        for rule in &self.css_rules {
            if self.is_selector_used(&rule.selector) {
                used_rules.push(rule.clone());
            }
        }
        
        Ok(used_rules)
    }

    fn is_selector_used(&self, selector: &str) -> bool {
        // Check if the exact selector is used
        if self.used_selectors.contains(selector) {
            return true;
        }
        
        // Check if any parent selector is used
        let parts: Vec<&str> = selector.split(' ').collect();
        for i in 1..parts.len() {
            let parent_selector = parts[..i].join(" ");
            if self.used_selectors.contains(&parent_selector) {
                return true;
            }
        }
        
        // Check for pseudo-selectors and modifiers
        if let Some(base_selector) = self.extract_base_selector(selector) {
            if self.used_selectors.contains(&base_selector) {
                return true;
            }
        }
        
        // Check for pseudo-selectors (like :hover, :focus, etc.)
        if selector.contains(':') {
            let base_selector = selector.split(':').next().unwrap_or(selector);
            if self.used_selectors.contains(base_selector) {
                return true;
            }
        }
        
        // Check for class modifiers (like .button.primary)
        if selector.contains('.') {
            let parts: Vec<&str> = selector.split('.').filter(|s| !s.is_empty()).collect();
            if parts.len() > 1 {
                // Check if any part of the selector is used
                for part in &parts {
                    if self.used_selectors.contains(*part) {
                        return true;
                    }
                }
            }
        }
        
        false
    }

    fn extract_base_selector(&self, selector: &str) -> Option<String> {
        // Remove pseudo-selectors, pseudo-elements, and modifiers
        let base = selector
            .split(':')
            .next()
            .unwrap_or(selector)
            .split('.')
            .next()
            .unwrap_or(selector)
            .split('#')
            .next()
            .unwrap_or(selector)
            .split('[')
            .next()
            .unwrap_or(selector);
        
        if base != selector {
            Some(base.trim().to_string())
        } else {
            None
        }
    }

    pub fn optimize_css(&self, css: &str) -> Result<String> {
        let mut optimized = String::new();
        let lines: Vec<&str> = css.lines().collect();
        let mut i = 0;
        
        while i < lines.len() {
            let line = lines[i].trim();
            
            if line.is_empty() || line.starts_with("/*") {
                i += 1;
                continue;
            }
            
            if line.contains('{') {
                // Start of a rule block
                let selector = line;
                let mut properties = Vec::new();
                i += 1;
                
                while i < lines.len() && !lines[i].contains('}') {
                    let prop_line = lines[i].trim();
                    if !prop_line.is_empty() && !prop_line.starts_with("/*") {
                        properties.push(prop_line);
                    }
                    i += 1;
                }
                
                if self.is_selector_used(selector) {
                    optimized.push_str(selector);
                    optimized.push('\n');
                    for prop in properties {
                        optimized.push_str(&format!("  {}\n", prop));
                    }
                    optimized.push_str("}\n\n");
                }
            }
            
            i += 1;
        }
        
        Ok(optimized)
    }

    pub fn get_usage_stats(&self) -> (usize, usize) {
        let total_rules = self.css_rules.len();
        let used_rules = self.css_rules.iter()
            .filter(|rule| self.is_selector_used(&rule.selector))
            .count();
        
        (used_rules, total_rules)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_selector_usage() {
        let mut shaker = TreeShaker::new();
        shaker.mark_selector_as_used(".button");
        
        assert!(shaker.is_selector_used(".button"));
        assert!(shaker.is_selector_used(".button:hover"));
        assert!(shaker.is_selector_used(".button.primary"));
        assert!(!shaker.is_selector_used(".card"));
    }

    #[test]
    fn test_tree_shaking() {
        let mut shaker = TreeShaker::new();
        
        let rules = vec![
            CssRule {
                selector: ".button".to_string(),
                properties: HashMap::new(),
                source_file: PathBuf::from("test.scss"),
                line_number: 1,
            },
            CssRule {
                selector: ".card".to_string(),
                properties: HashMap::new(),
                source_file: PathBuf::from("test.scss"),
                line_number: 2,
            },
        ];
        
        shaker.add_css_rules(rules);
        shaker.mark_selector_as_used(".button");
        
        let used_rules = shaker.shake_tree().unwrap();
        assert_eq!(used_rules.len(), 1);
        assert_eq!(used_rules[0].selector, ".button");
    }
}
