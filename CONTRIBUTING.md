# Contributing

Thanks for considering a contribution to `soroban-audit-toolkit`.

## Setup

```bash
git clone https://github.com/<org>/soroban-audit-toolkit
cd soroban-audit-toolkit
cargo build
```

## Running checks locally

```bash
cargo test              # unit + integration tests
cargo clippy --all-targets -- -D warnings
cargo fmt
```

CI runs all three on every PR; a PR won't merge if any fail.

## Adding a new audit check

Checks live in `src/checks.rs` as entries in the `CHECKS` array — each is a
regex pattern, a severity (`WARN` or `INFO`), and a message. To add one:

1. Add an entry to `CHECKS` in `src/checks.rs`.
2. Add a unit test in the `tests` module at the bottom of the same file that
   confirms the pattern matches (and, ideally, that it doesn't false-positive
   on adjacent syntax).
3. Update the checks table in `README.md`.

Good candidate checks are ones with a **low false-positive rate** — prefer a
narrow pattern that's reliably correct over a broad one that's often wrong.

## Reporting bugs / requesting checks

Open a GitHub issue. Useful issues include:

- A snippet of Soroban contract code that should trigger a finding but
  doesn't (or vice versa)
- A specific, real security/correctness pattern in Soroban contracts this
  tool doesn't check for yet

## Code of conduct

Be respectful and constructive in issues, PRs, and reviews.
