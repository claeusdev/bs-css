use bs_compiler::{BsCompiler, CompilerConfig, OutputStyle};
use tempfile::TempDir;
use std::fs;
use std::path::{Path, PathBuf};

async fn create_test_project() -> TempDir {
    let temp_dir = TempDir::new().unwrap();
    let project_dir = temp_dir.path();
    
    // Create main.scss
    let main_scss = r#"
@import 'variables';
@import 'components/button';
@import 'components/card';

body {
    font-family: $font-family;
    color: $text-color;
    background-color: $bg-color;
}

.container {
    max-width: $container-width;
    margin: 0 auto;
    padding: $spacing;
}
"#;
    
    fs::write(project_dir.join("main.scss"), main_scss).unwrap();
    
    // Create _variables.scss
    let variables_scss = r#"
// Colors
$primary-color: #007bff;
$secondary-color: #6c757d;
$success-color: #28a745;
$danger-color: #dc3545;
$warning-color: #ffc107;
$info-color: #17a2b8;

// Typography
$font-family: 'Arial', sans-serif;
$font-size-base: 16px;
$line-height-base: 1.5;

// Spacing
$spacing: 1rem;
$container-width: 1200px;

// Breakpoints
$breakpoint-sm: 576px;
$breakpoint-md: 768px;
$breakpoint-lg: 992px;
$breakpoint-xl: 1200px;
"#;
    
    fs::write(project_dir.join("_variables.scss"), variables_scss).unwrap();
    
    // Create components directory
    fs::create_dir(project_dir.join("components")).unwrap();
    
    // Create _button.scss
    let button_scss = r#"
.button {
    display: inline-block;
    padding: 0.5rem 1rem;
    font-size: $font-size-base;
    font-weight: 500;
    text-align: center;
    text-decoration: none;
    border: 1px solid transparent;
    border-radius: 0.25rem;
    cursor: pointer;
    transition: all 0.15s ease-in-out;
    
    &:hover {
        text-decoration: none;
    }
    
    &.primary {
        color: white;
        background-color: $primary-color;
        border-color: $primary-color;
        
        &:hover {
            background-color: darken($primary-color, 10%);
            border-color: darken($primary-color, 10%);
        }
    }
    
    &.secondary {
        color: white;
        background-color: $secondary-color;
        border-color: $secondary-color;
        
        &:hover {
            background-color: darken($secondary-color, 10%);
            border-color: darken($secondary-color, 10%);
        }
    }
}
"#;
    
    fs::write(project_dir.join("components/_button.scss"), button_scss).unwrap();
    
    // Create _card.scss
    let card_scss = r#"
.card {
    position: relative;
    display: flex;
    flex-direction: column;
    min-width: 0;
    word-wrap: break-word;
    background-color: white;
    background-clip: border-box;
    border: 1px solid rgba(0, 0, 0, 0.125);
    border-radius: 0.25rem;
    
    .card-header {
        padding: $spacing;
        margin-bottom: 0;
        background-color: rgba(0, 0, 0, 0.03);
        border-bottom: 1px solid rgba(0, 0, 0, 0.125);
    }
    
    .card-body {
        flex: 1 1 auto;
        padding: $spacing;
        padding: $spacing;
    }
    
    .card-footer {
        padding: $spacing;
        background-color: rgba(0, 0, 0, 0.03);
        border-top: 1px solid rgba(0, 0, 0, 0.125);
    }
}
"#;
    
    fs::write(project_dir.join("components/_card.scss"), card_scss).unwrap();
    
    temp_dir
}

#[tokio::test]
async fn test_basic_compilation() {
    let temp_dir = create_test_project().await;
    let entrypoint = temp_dir.path().join("main.scss");
    
    let config = CompilerConfig::new()
        .with_style(OutputStyle::Expanded)
        .with_tree_shaking(true);
    
    let compiler = BsCompiler::new(config);
    
    let result = compiler.compile(entrypoint.to_str().unwrap()).await;
    assert!(result.is_ok(), "Compilation failed: {:?}", result.err());
    
    let css = result.unwrap();
    
    // Verify that the compiled CSS contains expected content
    assert!(css.contains("font-family: 'Arial', sans-serif"));
    assert!(css.contains("color: #007bff"));
    assert!(css.contains(".button"));
    assert!(css.contains(".card"));
    
    temp_dir.close().unwrap();
}

#[tokio::test]
async fn test_compressed_output() {
    let temp_dir = create_test_project().await;
    let entrypoint = temp_dir.path().join("main.scss");
    
    let config = CompilerConfig::new()
        .with_style(OutputStyle::Compressed)
        .with_tree_shaking(true);
    
    let compiler = BsCompiler::new(config);
    
    let result = compiler.compile(entrypoint.to_str().unwrap()).await;
    assert!(result.is_ok());
    
    let css = result.unwrap();
    
    // Compressed output should have minimal whitespace
    assert!(!css.contains("\n\n"));
    assert!(css.len() < 2000); // Should be significantly smaller
    
    temp_dir.close().unwrap();
}

#[tokio::test]
async fn test_tree_shaking_disabled() {
    let temp_dir = create_test_project().await;
    let entrypoint = temp_dir.path().join("main.scss");
    
    let config = CompilerConfig::new()
        .with_style(OutputStyle::Expanded)
        .with_tree_shaking(false);
    
    let compiler = BsCompiler::new(config);
    
    let result = compiler.compile(entrypoint.to_str().unwrap()).await;
    assert!(result.is_ok());
    
    temp_dir.close().unwrap();
}

#[tokio::test]
async fn test_include_paths() {
    let temp_dir = create_test_project().await;
    let entrypoint = temp_dir.path().join("main.scss");
    
    // Create a separate library directory
    let lib_dir = temp_dir.path().join("lib");
    fs::create_dir(&lib_dir).unwrap();
    
    let lib_variables = r#"
$lib-color: #ff6b6b;
$lib-spacing: 2rem;
"#;
    
    fs::write(lib_dir.join("_lib.scss"), lib_variables).unwrap();
    
    let config = CompilerConfig::new()
        .with_include_paths(vec![lib_dir])
        .with_tree_shaking(true);
    
    let compiler = BsCompiler::new(config);
    
    // Modify main.scss to import from lib
    let modified_main = r#"
@import 'variables';
@import 'lib';
@import 'components/button';
@import 'components/card';

body {
    font-family: $font-family;
    color: $text-color;
    background-color: $bg-color;
    border: 2px solid $lib-color;
}
"#;
    
    fs::write(&entrypoint, modified_main).unwrap();
    
    let result = compiler.compile(entrypoint.to_str().unwrap()).await;
    assert!(result.is_ok());
    
    temp_dir.close().unwrap();
}

#[tokio::test]
async fn test_circular_dependency_detection() {
    let temp_dir = TempDir::new().unwrap();
    let project_dir = temp_dir.path();
    
    // Create file1.scss that imports file2.scss
    let file1_content = r#"
@import 'file2';
.test1 { color: red; }
"#;
    fs::write(project_dir.join("file1.scss"), file1_content).unwrap();
    
    // Create file2.scss that imports file1.scss (circular dependency)
    let file2_content = r#"
@import 'file1';
.test2 { color: blue; }
"#;
    fs::write(project_dir.join("file2.scss"), file2_content).unwrap();
    
    let config = CompilerConfig::new().with_tree_shaking(true);
    let compiler = BsCompiler::new(config);
    
    let result = compiler.compile(project_dir.join("file1.scss").to_str().unwrap()).await;
    
    // Should detect circular dependency
    assert!(result.is_err());
    let error = result.unwrap_err();
    assert!(matches!(error, bs_compiler::BsCompilerError::CircularDependency(_)));
    
    temp_dir.close().unwrap();
}

#[tokio::test]
async fn test_file_not_found() {
    let config = CompilerConfig::new();
    let compiler = BsCompiler::new(config);
    
    let result = compiler.compile("nonexistent.scss").await;
    assert!(result.is_err());
    let error = result.unwrap_err();
    assert!(matches!(error, bs_compiler::BsCompilerError::FileNotFound(_)));
}
