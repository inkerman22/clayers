use clayers::parse_line;

#[test]
fn rejects_whitespace_in_keys() {
    let err = parse_line("bad key=value", 1).expect_err("must fail");
    assert_eq!(err.to_string(), "line 1: key contains whitespace");
}

#[test]
fn requires_assignment() {
    let err = parse_line("lonely", 2).expect_err("must fail");
    assert_eq!(err.to_string(), "line 2: expected key=value");
}
