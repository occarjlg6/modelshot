# Contributing to Modelshot

Read [project status](docs/PROJECT_STATUS.md) and the [roadmap](ROADMAP.md) first. Keep changes within the reviewed milestone. Until licensing is settled, keep development local.

## Local checks

Install stable Rust, Cargo, rustfmt, Clippy and the platform's native build tools. With rustup, run `rustup component add rustfmt clippy`. From the workspace root run the following.

```sh
cargo fetch --locked
cargo fmt --all --check
cargo clippy --workspace --all-targets --frozen -- -D warnings
cargo build --workspace --frozen
cargo test --workspace --frozen
cargo run --frozen -- demo
```

Only the initial dependency fetch needs registry access on a fresh machine. `--frozen` requires the existing lockfile and cached dependencies. Use `cargo run` during development so you test the current checkout. An installed binary must be reinstalled after edits. The optional GitHub workflow runs on public pull requests or manual dispatch using Linux, macOS and Windows. It needs no model credentials.

## Review checklist

- Keep argument parsing and terminal output in the CLI. Keep scoring, generation and comparison in the library. Prefer borrowed views for reads and owned records for saved evidence.
- Use explicit types and errors for invariants and failures. Avoid panics in production. Workspace lints forbid unsafe Rust. Explain new dependencies and commit intentional lockfile updates.
- Test behavior at the smallest useful boundary. Include negative cases and a CLI test for changed user workflows. Use trusted synthetic data only. Keep real credentials, private prompts and user snapshots out of Git.
- Preserve v1 loading. Treat changes to generator ordering, wording, references, grading or serialized fields as compatibility decisions. Do not refresh golden assertions just to make a failure go away.
- Document changed guarantees in the corresponding design document and [decision log](docs/DECISIONS.md). Update the status and record actual checks, limitations and a next step.
