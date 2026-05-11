// src/checks.rs — static analysis checks for Soroban contracts
use regex::Regex;
use serde::Serialize;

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
    Check { pattern: r"panic!\(",            severity: "WARN",  message: "explicit panic — prefer returning an error" },
    Check { pattern: r"require_auth\(\)",    severity: "INFO",  message: "auth check present — verify placement is correct" },
    Check { pattern: r"i128::MAX",           severity: "WARN",  message: "i128::MAX used — check for overflow in arithmetic" },
    Check { pattern: r"storage\(\)\.instance\(\)\.set", severity: "INFO", message: "instance storage — consider TTL extension" },
];

pub fn run(source: &str, filename: &str) -> Vec<Finding> {
    let mut findings = Vec::new();
    for check in CHECKS {
        let re = Regex::new(check.pattern).unwrap();
        for (i, line) in source.lines().enumerate() {
            if re.is_match(line) {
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
