// src/checks.rs — static analysis checks for Soroban contracts
use regex::Regex;
use serde::Serialize;
use std::sync::OnceLock;

#[derive(Debug, Serialize)]
pub struct Finding {
    pub file: String,
    pub line: usize,
    pub severity: &'static str,
    pub message: &'static str,
}

struct Check {
    pattern: &'static str,
    severity: &'static str,
    message: &'static str,
}

const CHECKS: &[Check] = &[
    Check { pattern: r"unwrap\(\)",          severity: "WARN",  message: "unwrap() panics on None — use expect() or match" },
    Check { pattern: r"\.expect\(",          severity: "INFO",  message: "expect() panics on error/None — ensure this path is truly unreachable" },
    Check { pattern: r"panic!\(",            severity: "WARN",  message: "explicit panic — prefer returning an error" },
    Check { pattern: r"todo!\(|unimplemented!\(", severity: "WARN", message: "unfinished code path — panics if reached at runtime" },
    Check { pattern: r"require_auth\(\)",    severity: "INFO",  message: "auth check present — verify placement is correct" },
    Check { pattern: r"i128::MAX",           severity: "WARN",  message: "i128::MAX used — check for overflow in arithmetic" },
    Check { pattern: r"\bas\s+(i|u)(8|16|32|64|128)\b", severity: "WARN", message: "raw numeric cast — can silently truncate or wrap, prefer TryFrom for validated conversion" },
    Check { pattern: r"storage\(\)\.instance\(\)\.set", severity: "INFO", message: "instance storage — consider TTL extension" },
    Check { pattern: r"\bS[A-Z2-7]{55}\b",   severity: "WARN",  message: "possible hardcoded Stellar secret key — remove from source" },
];

struct CompiledCheck {
    regex: Regex,
    severity: &'static str,
    message: &'static str,
}

fn compiled_checks() -> &'static [CompiledCheck] {
    static COMPILED: OnceLock<Vec<CompiledCheck>> = OnceLock::new();
    COMPILED.get_or_init(|| {
        CHECKS
            .iter()
            .filter_map(|check| {
                Regex::new(check.pattern)
                    .map(|regex| CompiledCheck {
                        regex,
                        severity: check.severity,
                        message: check.message,
                    })
                    .map_err(|e| {
                        eprintln!("skipping check {:?}: invalid pattern: {e}", check.pattern)
                    })
                    .ok()
            })
            .collect()
    })
}

pub fn run(source: &str, filename: &str) -> Vec<Finding> {
    let mut findings = Vec::new();
    for check in compiled_checks() {
        for (i, line) in source.lines().enumerate() {
            if check.regex.is_match(line) {
                findings.push(Finding {
                    file: filename.to_string(),
                    line: i + 1,
                    severity: check.severity,
                    message: check.message,
                });
            }
        }
    }
    findings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_unwrap() {
        let findings = run("let x = foo.unwrap();", "test.rs");
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].severity, "WARN");
        assert_eq!(findings[0].line, 1);
    }

    #[test]
    fn detects_expect() {
        let findings = run("let x = foo.expect(\"should exist\");", "test.rs");
        assert!(findings.iter().any(|f| f.message.contains("expect()")));
    }

    #[test]
    fn detects_todo_and_unimplemented() {
        let findings = run("todo!();\nunimplemented!();", "test.rs");
        assert_eq!(findings.len(), 2);
        assert!(findings.iter().all(|f| f.severity == "WARN"));
    }

    #[test]
    fn detects_narrowing_cast() {
        let findings = run("let small = big_value as u32;", "test.rs");
        assert!(findings.iter().any(|f| f.message.contains("truncate")));
    }

    #[test]
    fn ignores_unrelated_casts() {
        let findings = run("let x = value as MyStruct;", "test.rs");
        assert!(findings.is_empty());
    }

    #[test]
    fn detects_hardcoded_secret_key() {
        let seed = format!("let secret = \"{}{}\";", "S", "A".repeat(55));
        let findings = run(&seed, "test.rs");
        assert!(findings.iter().any(|f| f.message.contains("secret key")));
    }

    #[test]
    fn detects_require_auth_as_info() {
        let findings = run("account.require_auth();", "test.rs");
        assert_eq!(findings[0].severity, "INFO");
    }

    #[test]
    fn tracks_correct_line_numbers() {
        let src = "fn foo() {\n    let x = bar.unwrap();\n}";
        let findings = run(src, "test.rs");
        assert_eq!(findings[0].line, 2);
    }

    #[test]
    fn clean_source_has_no_findings() {
        let findings = run("fn add(a: i32, b: i32) -> i32 { a + b }", "test.rs");
        assert!(findings.is_empty());
    }

    #[test]
    fn filename_is_preserved_in_findings() {
        let findings = run("foo.unwrap();", "contracts/lib.rs");
        assert_eq!(findings[0].file, "contracts/lib.rs");
    }
}
