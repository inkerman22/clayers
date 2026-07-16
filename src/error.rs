use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum ConfigError {
    InvalidLine { line: usize, reason: &'static str },
    UnclosedQuote { line: usize },
    ReadFile { path: String, message: String },
}

impl ConfigError {
    pub fn exit_code(&self) -> i32 {
        1
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidLine { line, reason } => write!(f, "line {}: {}", line, reason),
            Self::UnclosedQuote { line } => write!(f, "line {}: unclosed quoted value", line),
            Self::ReadFile { path, message } => write!(f, "{}: {}", path, message),
        }
    }
}

impl std::error::Error for ConfigError {}
