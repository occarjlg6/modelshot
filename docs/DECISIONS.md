# Decision records

These decisions apply to the offline prototype. Revisit them explicitly when their assumptions change.

## ADR 001 — A two-crate synchronous workspace

A reusable engine and one CLI provide a real dependency boundary for a future desktop client. A separate crate per module would add packaging and public API commitments before the interfaces stabilize. Clap owns parsing, Serde and serde_json own the wire representation, sha2 supplies a standard digest and thiserror supplies typed error conversions. No runtime, HTTP client, database, telemetry or UI framework is needed. Extract the generator when a second consumer needs it.

## ADR 002 — A finite constructive generator

Changing only names would provide little evidence of reasoning. Use two constraint families at each puzzle size and a public-clue solver. A fixed integer mapping makes every variant small enough to test exhaustively without a random-number dependency. The tradeoff is a small, predictable space and unavoidable repeats. This is unsuitable as a contamination defense or calibrated benchmark. Revisit sampling and versioned randomness in M3.

## ADR 003 — Pair all three tasks in M1

The long-term goal calls for replay and fresh tracks from the first measurement. The prototype precedes the design of matched fresh sampling. Its runs are marked as simulations and must stay out of real historical series. M1 tests exact pairing only. Define the first real baseline and treatment of earlier data before collecting production benchmarks. A seed alone is insufficient to identify a task across generator changes.

## ADR 004 — Inspectable JSON with content IDs

A self-contained, bounded JSON file is easy to review and independently rescore. Use SHA-256 over an ordered, compact serialization to identify the run and detect accidental changes. The timestamp is part of the evidence. Bit-identical benchmark instances can live in distinct snapshots. Equal run data have the same ID. Hashes cannot authenticate model identity. Revisit archives only for larger artifacts, with explicit migration and safe extraction rules.

## ADR 005 — Trusted code reading, exact grading

Executing model-written Rust conflicts with the absence of a sandbox. Ask for the output of a trusted function and check its reference in a repository test. Strict equality is appropriate only because the prompts prescribe exact formatting. It deliberately gives no partial credit. Future programming evaluation requires an independently reviewed isolation design. More assertions on one response will still represent one response.

## ADR 006 — Local, append-only demo output

Create a new directory per pair and use exclusive file creation. On collision, fail rather than overwrite existing evidence. Two file writes are not transactional. A disk failure can leave an incomplete directory. Keep valid files intact and retry in a fresh directory. Reconsider recovery and durable history indexing for long or paid runs.

## ADR 007 — Version the real benchmark independently of the demo

The reusable modelshot-bench crate owns task definitions and reference generation. A slot ID and seed select a reproducible SHA-256 stream. Every baseline contains replay and fresh tasks with the same category, skill and design difficulty distribution. Rechecks reject overlapping fresh prompts from the preceding run. These levels indicate structural complexity, pending empirical calibration. A private pack embeds data variants only. Consumers never run pack code.
