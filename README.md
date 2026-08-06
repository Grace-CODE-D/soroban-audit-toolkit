# soroban-audit-toolkit

[![CI](https://github.com/Grace-CODE-D/soroban-audit-toolkit/actions/workflows/ci.yml/badge.svg)](https://github.com/Grace-CODE-D/soroban-audit-toolkit/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

CLI for static analysis and auditing of Soroban smart contracts. Scans `.rs` contract files for common security and correctness issues.

## Install

```bash
cargo install --path .
```

## Usage

```bash
# Scan a contract directory
soroban-audit ./contracts

# JSON output for CI
soroban-audit ./contracts --format json
```

## Checks

| Severity | Pattern | Description |
|----------|---------|-------------|
| WARN | `unwrap()` | Panics on None |
| INFO | `.expect()` | Panics on error/None with a message |
| WARN | `panic!()` | Explicit panic |
| WARN | `todo!()` / `unimplemented!()` | Unfinished code path — panics if reached |
| INFO | `require_auth()` | Verify auth placement |
| WARN | `i128::MAX` | Potential overflow |
| WARN | `as u32` / `as i128` / etc. | Raw numeric cast — can silently truncate or wrap |
| INFO | `instance().set` | TTL extension reminder |
| WARN | Stellar secret seed pattern | Possible hardcoded secret key in source |

## Test

```bash
cargo test
cargo clippy --all-targets -- -D warnings
```

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for how to add checks, run the test suite locally, and file useful issues.

## License

[MIT](LICENSE)

## Drips

Claimable on [Drips Network](https://drips.network) — every Soroban project that uses this tool can stream funding back to it.
