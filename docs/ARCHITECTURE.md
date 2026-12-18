# M1 architecture

The unit of evidence is one answer to one fully specified challenge. Every command uses the same Rust library. The dependency direction is `modelshot` (CLI) → `modelshot-core` → serialization, hashing and error libraries.

| Location | Responsibility |
| --- | --- |
| [CLI](../crates/modelshot-cli/src/main.rs) | Clap arguments, new output directory, reading files, rendering and process exit codes |
| [Core](../crates/modelshot-core/src/lib.rs) | Domain types, exact scoring, demo orchestration, paired changes and error types |
| [Benchmark](../crates/modelshot-core/src/benchmark.rs) | Ordered suite, mock responses and [trusted Rust fixture](../crates/modelshot-core/src/rust_fixture.rs) |
| [Reasoning](../crates/modelshot-core/src/reasoning.rs) | Constructing puzzles and independently solving public clues |
| [Snapshot](../crates/modelshot-core/src/snapshot.rs) | Run metadata, digest, bounded loading, consistency checks and exclusive writes |

## From seed to evidence

1. The library builds the baseline from the seed. The generator constructs a reference order, then describes it with constraints. Only an ID and prompt reach the mock. Its solver checks that exactly one order satisfies the clues. The Rust response is scripted.
2. Grade the raw response against the reference. Move the challenge, response and score into an owned `Evaluation`. Each run owns three evaluations. The array length prevents missing or extra entries in v1.
3. Build the second run independently with the same seed. It records the baseline's content ID and uses the regressed mock. Compare the generated tasks to check reproducibility.
4. Save both files, reopen them using the same checks as `inspect`, and compare the **persisted** evidence. No database or live process is needed.
5. Present changes with both answers, exact grading evidence and reference rationale. Errors propagate as `Result`; a failed load or incompatible comparison returns a nonzero exit code. Observed regressions are valid output and do not make a command fail.

## Rust boundaries worth studying

**Ownership.** The private envelope can be deserialized, while the public `Snapshot` wrapper only exposes a shared reference to its run. A consumer cannot mutate the run through that borrow or deserialize unchecked input directly into a checked snapshot. `compare` accepts two borrowed snapshots. Its `Pair<'a>` holds references tied to their common usable lifetime. Returning owned copies would duplicate potentially long prompt and response strings.

**Error handling.** A typed core error keeps I/O, invalid data and incompatible experiments distinguishable. The CLI adds path context where it knows the user's command. It accepts a writer for reports, so output failures can propagate.

**Scope.** The concrete mock enum has two behaviors and no I/O. A network client will have different failure modes, streaming, cost and credential requirements. Design that boundary after review using a real second use case. Keep serialization of evidence separate from runtime secrets. See [decisions](DECISIONS.md).
