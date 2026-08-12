use clayers::{format_entries, merge_layers, parse_document, parse_line};
use std::fs;
use std::path::PathBuf;

fn fixture(name: &str, content: &str) -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!("clayers-{}-{}", std::process::id(), name));
    fs::write(&path, content).expect("write fixture");
    path
}

#[test]
fn parses_comments_and_blank_lines() {
    let doc = "# defaults\n\nworker_processes=2\nlog_level=info\n";
    let entries = parse_document(doc).expect("parse document");
    assert_eq!(entries.get("worker_processes").map(String::as_str), Some("2"));
    assert_eq!(entries.len(), 2);
}

#[test]
fn later_layer_overrides_earlier() {
    let base = fixture("base.conf", "log_level=info\naccess_log=/var/log/nginx/access.log\n");
    let local = fixture("local.conf", "log_level=debug\n");
    let entries = merge_layers(&[base.as_path(), local.as_path()]).expect("merge");
    assert_eq!(entries.get("log_level").map(String::as_str), Some("debug"));
    assert_eq!(entries.get("access_log").map(String::as_str), Some("/var/log/nginx/access.log"));
    fs::remove_file(base).ok();
    fs::remove_file(local).ok();
}

#[test]
fn quoted_values_preserve_spaces() {
    let parsed = parse_line("access_log=\"/var/log/nginx/local access.log\"", 7).expect("parse");
    let (key, value) = parsed.expect("entry");
    assert_eq!(key, "access_log");
    assert_eq!(value, "/var/log/nginx/local access.log");
}

#[test]
fn unclosed_quote_is_reported() {
    let err = parse_line("access_log=\"unfinished", 3).expect_err("must fail");
    assert_eq!(err.to_string(), "line 3: unclosed quoted value");
}

#[test]
fn duplicate_keys_keep_last_value() {
    let entries = parse_document("log_level=info\nlog_level=warn\n").expect("parse");
    assert_eq!(entries.get("log_level").map(String::as_str), Some("warn"));
}

#[test]
fn formats_entries_in_key_order() {
    let entries = parse_document("zeta=1\nalpha=2\n").expect("parse");
    assert_eq!(format_entries(&entries), "alpha=2\nzeta=1");
}
