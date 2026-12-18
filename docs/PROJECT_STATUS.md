# Project status

**M0 and M1 shipped to main.** The owner requested development through M9. Work is in progress.

## Completed

- Stable Rust workspace, lockfile, CLI-independent library, CLI, project and security documents, local tests and a proposed three-platform CI workflow.
- Two deterministic ordering puzzles with an independent solver and a Rust code-reading fixture with a tested reference. Two simulated runs, one unchanged control and two deliberate failures.
- Versioned JSON snapshots, SHA-256 content IDs, exclusive writes, bounded reads, offline validation and reassessment of each grade. Independent inspection, paired comparison and failure filtering.

## Build and verify

Use current stable Rust with rustfmt and Clippy. From the repository root run the following. The first command prepares an empty dependency cache and may require network access.

```sh
cargo fetch --locked
cargo build --workspace --frozen
cargo fmt --all --check
cargo clippy --workspace --all-targets --frozen -- -D warnings
cargo test --workspace --frozen
cargo run --frozen -- demo
```

For installation, inspection and comparison see the [README](../README.md). For decisions read [the architecture](ARCHITECTURE.md) and [decision log](DECISIONS.md).

## Evidence and limits

Verified locally on Linux x86-64 with Rust 1.100.1. Formatting, Clippy, build, 11 core tests and 3 CLI integration tests passed. The installed binary ran the demo, inspected a saved snapshot and compared failures. Seed 42 yielded two simulated drops and one unchanged task. macOS, Windows and hosted CI have not been run.

Only schema 1, three tasks and a binary exact-string grader are supported. The generator has a small finite space. No live providers, program submission execution, fresh track, statistical inference, migration, redaction, history index or HTML report. Imported data may be forged. Snapshot IDs establish content identity only.

## Remaining work and decisions

1. Review the seed-42 demo, evidence format, score semantics and safety boundaries with the owner. Resolve any M0/M1 review findings first.
2. Select an open-source license before distribution. Establish a disclosure contact before release. Confirm the supported toolchain range and run the cross-platform checks.
3. Before collecting real data, decide how to separate simulation history, version provider metadata and handle missing answers, cost limits and private data. Decide when the first real replay and fresh baseline will be established.

**Next recommended implementation after approval** is a small M2 manual-response adapter with synthetic fixtures. Use it to design a provider boundary against a second concrete input source, including explicit unknowns and errors, before introducing networking or paid services.

### Implementation notes

The independent modelshot-bench library now produces quick, standard and thorough plans. It supports private data packs, constrained ordering, mathematics, Rust, structured output, synthetic policies, context retrieval, free text and isolated-code task definitions. Generator tests include unique ordering solutions, stable replays, fresh non-overlap, rotation and metamorphic cases. The new library is being integrated into the evaluation workflow.

Schema 2 stores a checked run, model configuration, repetitions, completion status, runtime evidence, original grades and append-only reviews. The modelshot-engine crate has a shared capture API, manual answer sheets, BYOK HTTP adapters, up-front reservations, structured judging and an optional isolated Rust runner. Local tests use synthetic responses and a loopback fixture server. The current Docker daemon lacks cgroup quotas and cannot safely run submissions. No live paid endpoint has been contacted.

Added identity tracking, exact provider charges, local history indexing, a foreground timer policy and statistical analysis. Reported charges replace all price calculations. Tests cover lost and corrupt indexes, partial billing records, retry bounds, scheduling, paired effects, repeated attempts and fresh-task exclusions. Licensing remains undecided by owner request.

The CLI supports init, config, snapshot, recheck, manual prepare/import, foreground watch, verify, regrade, review, judge, comparison, history, power and sandbox checks. Seven CLI integration tests pass. Legacy demo handling remains separate. Custom output paths are intentionally outside personal history unless inside the snapshots folder.

Offline HTML and JSON export and an eframe desktop application are available. The desktop opens v1 and v2, shares the local history index, captures, compares, reviews, regrades, exports, and supports foreground rechecks. Linux native rendering was exercised on an isolated X display. Desktop tests exercise a click-through demo, review, recovery from missing SQLite history, invalid input handling and remote permission boundaries. Generated comparison, legacy and aggregate-only reports were exercised offline in Chromium.

Judge charges and unsuccessful judge responses are included in derived records. A malformed verdict never replaces an existing score. Provider spending is shown separately for candidate calls and for the complete judge history in each file.

Network-backed captures now checkpoint each completed observation. A CLI interruption test verifies recovery after process termination and rejection of locked or damaged checkpoints. Verified both local adapters against Ollama 0.40.24 with a synthetic one-layer GGUF protocol fixture. Three requests completed per endpoint, nine were skipped under the request limit, both snapshots verified and their checkpoints were removed. The native endpoint supplied a matching local tag digest. No hosted model APIs were called.

Added deterministic diagnostic probes, fresh-group method checks, a trusted Rust authoring example, a version-pinned benchmark digest and independent public-prompt checks across the three design levels. In isolated containers the project's three trusted Rust reference templates matched the oracle on 820 inputs. This did not test a hostile submission. Both Windows applications cross-compiled. The CLI completed offline workflows under Wine. Native Windows and macOS have yet to run.
