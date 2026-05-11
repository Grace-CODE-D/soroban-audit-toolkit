# soroban-audit-toolkit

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
| WARN | `panic!()` | Explicit panic |
| INFO | `require_auth()` | Verify auth placement |
| WARN | `i128::MAX` | Potential overflow |
| INFO | `instance().set` | TTL extension reminder |

## Test

```bash
cargo test
```

## Drips

Claimable on [Drips Network](https://drips.network) — every Soroban project that uses this tool can stream funding back to it.
