# soroban-audit-toolkit

[![CI](https://github.com/Grace-CODE-D/soroban-audit-toolkit/actions/workflows/ci.yml/badge.svg)](https://github.com/Grace-CODE-D/soroban-audit-toolkit/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

A command-line static analysis tool for [Soroban](https://soroban.stellar.org/) smart contracts — Stellar's Rust-based smart contract platform. It scans `.rs` contract source files line-by-line for patterns that commonly indicate security or correctness bugs, and reports each finding with a file, line number, and severity.

It's meant to be a fast, zero-config first pass a developer runs locally or in CI before a real audit — not a replacement for one. See [How it works](#how-it-works) for what that means in practice.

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

Example output:

```
[WARN] contracts/lib.rs:42 — unwrap() panics on None — use expect() or match
[INFO] contracts/lib.rs:58 — auth check present — verify placement is correct
[WARN] contracts/lib.rs:71 — i128::MAX used — check for overflow in arithmetic

3 finding(s)
```

Exit code is `0` regardless of findings — this is a reporting tool, not a CI gate by itself. Pipe the JSON output into your own pass/fail logic if you want to block on findings.

## How it works

Each check is a single regex pattern matched against each line of each `.rs` file under the given path (see `src/checks.rs`). This is a deliberate simplicity tradeoff:

- **Pros:** no dependency on a Rust/Soroban compiler toolchain, fast, easy to read and extend, works on partial/non-compiling code.
- **Cons:** it's not an AST parser. It can't see patterns that span multiple lines, can't tell whether code is inside a comment or string, and can produce both false positives (flagging safe code that happens to match) and false negatives (missing unsafe code that doesn't match the pattern literally).

In short: treat findings as things worth a human look, not proven bugs — and don't treat a clean scan as proof the contract is safe.

## Checks

| Severity | Pattern | Why it matters |
|----------|---------|-----------------|
| WARN | `unwrap()` | Panics the contract if the value is `None`/`Err` — an uncaught panic in a Soroban contract aborts the transaction. |
| INFO | `.expect()` | Same panic risk as `unwrap()`, just with a custom message — still worth confirming the "impossible" case really is impossible. |
| WARN | `panic!()` | Explicit panic — usually better expressed as a returned error so callers can handle it. |
| WARN | `todo!()` / `unimplemented!()` | Marks code that will panic immediately if that path is ever hit — easy to forget and ship. |
| INFO | `require_auth()` | Not inherently a problem — flagged so a reviewer double-checks the auth check is on the correct address/account and placed before the sensitive action, not after. |
| WARN | `i128::MAX` | Often shows up in overflow-prone arithmetic (e.g. as a sentinel or bound) — worth checking the surrounding math is checked/saturating. |
| WARN | `as u32` / `as i128` / etc. | Rust's `as` casts truncate or wrap silently instead of erroring — a value that doesn't fit the target type won't panic, it'll just become a different, wrong number. `TryFrom` is the safe alternative. |
| INFO | `instance().set` | Soroban instance storage has a TTL and can expire (archived) if not extended — a reminder to check `extend_ttl` logic exists. |
| WARN | Stellar secret seed pattern (`S` + 55 chars) | Catches a secret key accidentally committed to source — a real key here is a direct loss of funds. |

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
