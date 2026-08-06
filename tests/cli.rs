use std::process::Command;

fn run_cli(args: &[&str]) -> (String, bool) {
    let output = Command::new(env!("CARGO_BIN_EXE_soroban-audit"))
        .args(args)
        .output()
        .expect("failed to run binary");
    (
        String::from_utf8_lossy(&output.stdout).to_string(),
        output.status.success(),
    )
}

#[test]
fn finds_issues_in_fixture_contract() {
    let (stdout, ok) = run_cli(&["tests/fixtures/sample_contract.rs"]);
    assert!(ok);
    assert!(stdout.contains("unwrap()"));
    assert!(stdout.contains("finding(s)"));
}

#[test]
fn json_format_is_valid_json() {
    let (stdout, ok) = run_cli(&["tests/fixtures/sample_contract.rs", "--format", "json"]);
    assert!(ok);
    let parsed: serde_json::Value =
        serde_json::from_str(&stdout).expect("output should be valid JSON");
    assert!(!parsed.as_array().unwrap().is_empty());
}

#[test]
fn clean_directory_reports_no_issues() {
    std::fs::create_dir_all("tests/fixtures/empty").ok();
    std::fs::write(
        "tests/fixtures/empty/clean.rs",
        "fn add(a: i32, b: i32) -> i32 { a + b }",
    )
    .unwrap();
    let (stdout, ok) = run_cli(&["tests/fixtures/empty"]);
    assert!(ok);
    assert!(stdout.contains("No issues found"));
}
