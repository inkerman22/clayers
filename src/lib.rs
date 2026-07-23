pub mod error;

use crate::error::ConfigError;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

pub type Entries = BTreeMap<String, String>;

pub fn parse_line(line: &str, line_no: usize) -> Result<Option<(String, String)>, ConfigError> {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return Ok(None);
    }
    let (key_raw, value_raw) = trimmed.split_once('=').ok_or(ConfigError::InvalidLine {
        line: line_no,
        reason: "expected key=value",
    })?;
    let key = key_raw.trim();
    if key.is_empty() {
        return Err(ConfigError::InvalidLine { line: line_no, reason: "empty key" });
    }
    if key.chars().any(char::is_whitespace) {
        return Err(ConfigError::InvalidLine { line: line_no, reason: "key contains whitespace" });
    }
    let value = parse_value(value_raw.trim(), line_no)?;
    Ok(Some((key.to_string(), value)))
}

fn parse_value(raw: &str, line_no: usize) -> Result<String, ConfigError> {
    let first = raw.chars().next();
    if let Some(quote @ ('"' | '\'')) = first {
        if raw.len() >= 2 && raw.ends_with(quote) {
            return Ok(raw[1..raw.len() - 1].to_string());
        }
        return Err(ConfigError::UnclosedQuote { line: line_no });
    }
    Ok(raw.to_string())
}

pub fn parse_document(text: &str) -> Result<Entries, ConfigError> {
    let mut entries = Entries::new();
    for (index, line) in text.lines().enumerate() {
        if let Some((key, value)) = parse_line(line, index + 1)? {
            entries.insert(key, value);
        }
    }
    Ok(entries)
}

pub fn merge_layers<P: AsRef<Path>>(paths: &[P]) -> Result<Entries, ConfigError> {
    if paths.is_empty() {
        return Err(ConfigError::InvalidLine { line: 0, reason: "no config files supplied" });
    }
    let mut merged = Entries::new();
    for path in paths {
        let path_ref = path.as_ref();
        let text = fs::read_to_string(path_ref).map_err(|err| ConfigError::ReadFile {
            path: path_ref.display().to_string(),
            message: err.to_string(),
        })?;
        for (key, value) in parse_document(&text)? {
            merged.insert(key, value);
        }
    }
    Ok(merged)
}

pub fn format_entries(entries: &Entries) -> String {
    entries
        .iter()
        .map(|(key, value)| format!("{}={}", key, value))
        .collect::<Vec<_>>()
        .join("\n")
}
