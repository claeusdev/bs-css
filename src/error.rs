use thiserror::Error;

pub type Result<T> = std::result::Result<T, BsCompilerError>;

#[derive(Error, Debug)]
pub enum BsCompilerError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Sass compilation error: {0}")]
    SassCompilation(String),
    
    #[error("File not found: {0}")]
    FileNotFound(String),
    
    #[error("Invalid Sass syntax: {0}")]
    InvalidSass(String),
    
    #[error("Circular dependency detected: {0}")]
    CircularDependency(String),
    
    #[error("Dependency resolution error: {0}")]
    DependencyResolution(String),
    
    #[error("Tree shaking error: {0}")]
    TreeShaking(String),
    
    #[error("Configuration error: {0}")]
    Configuration(String),
    
    #[error("Unknown error: {0}")]
    Unknown(String),
}

impl From<grass::Error> for BsCompilerError {
    fn from(err: grass::Error) -> Self {
        BsCompilerError::SassCompilation(err.to_string())
    }
}

impl From<regex::Error> for BsCompilerError {
    fn from(err: regex::Error) -> Self {
        BsCompilerError::Unknown(format!("Regex error: {}", err))
    }
}

// Note: sass-rs crate doesn't export Error type, so we'll handle it differently
// impl From<sass_rs::Error> for BsCompilerError {
//     fn from(err: sass_rs::Error) -> Self {
//         BsCompilerError::SassCompilation(err.to_string())
//     }
// }
