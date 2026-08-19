use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NormalizeError {
    EmptyPath,
    Traversal { component: usize },
}

impl fmt::Display for NormalizeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyPath => write!(f, "path is empty"),
            Self::Traversal { component } => {
                write!(f, "path escapes its starting point at component {component}")
            }
        }
    }
}

impl Error for NormalizeError {}
