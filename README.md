# Modelshot

Reproducible AI performance snapshots. Every score explained. Every regression inspectable.

**Rust CLI · local-first storage · bring your own key.** The offline demo is simulated. Modelshot generates two ordering puzzles and a Rust code-reading question, records two mock runs, and shows the evidence behind each change. No account, API key, model download, Docker, or running service is required. No submitted code runs in the demo.

## Try it

Use current stable Rust with Cargo and a native linker. From the repository root, fetch the locked dependencies once, then build and run offline.

```sh
cargo fetch --locked
cargo build --workspace --frozen
cargo run --frozen -- demo
```

For the standalone command, run `cargo install --path crates/modelshot-cli --frozen` and ensure Cargo's bin directory is on PATH.

```sh
modelshot demo
modelshot demo --seed 42 --out modelshot-runs/my-first-run
modelshot inspect modelshot-runs/my-first-run/latest.modelshot
modelshot compare modelshot-runs/my-first-run/baseline.modelshot modelshot-runs/my-first-run/latest.modelshot --failures
```

By default each demo creates a directory under `modelshot-runs/` in the current directory and prints both paths. A custom `--out` must name a **new** directory. Omit `--failures` to see all paired results. Either file can be moved and inspected by itself. Use `--help` for command options.

### What should change?

With the default seed 42, the mock deliberately makes two mistakes. Each exact answer earns one point.

| Simulated challenge | Expected and baseline | Second answer | Points |
| --- | --- | --- | --- |
| reasoning/order-3 | `CAB` | `CAB` | 1 → 1 |
| reasoning/order-4 | `BACD` | `DCAB` | 1 → 0 |
| rust/checked-add | `[2, 1]` | `[2, 0, 1]` | 1 → 0 |

For example, adding one to `255u8` with `checked_add` returns `None`. Rust's `filter_map` drops that item. The extra zero explains the failed answer. Inspect the snapshot for the full prompt and grading evidence.

Repeating a seed reproduces the tasks. Timestamps and content IDs can differ. These examples demonstrate the audit workflow and provide no evidence about a real model.

## Run an evaluation

```sh
modelshot init
modelshot snapshot --model mock:perfect --seed 42 --out before.modelshot
modelshot recheck before.modelshot --model mock:regressed --out after.modelshot
modelshot compare before.modelshot after.modelshot --failures
modelshot verify after.modelshot
modelshot history
```

Omit `--out` to save to the personal history directory. Use `--provider ollama --model <local-id>` with your own running Ollama service. For manual evaluation use `prepare --out answers.json`, fill in the answer fields, then `import answers.json --model <name>`. Keep the private companion beside the editable file. Only copy prompts to the candidate.

Hosted requests require `--allow-remote` and your own environment key. Use `--dry-run` for a no-call preview and `--max-requests` for a request count limit. Only provider-reported spending can be displayed. No client-side hard dollar budget is available. See `modelshot --help` for all commands.

## Project guide

- [Current status and review gate](docs/PROJECT_STATUS.md) · [Roadmap](ROADMAP.md) · [Product requirements](docs/PRODUCT.md)
- [Architecture](docs/ARCHITECTURE.md) · [Decisions](docs/DECISIONS.md) · [Methodology](docs/METHODOLOGY.md)
- [Snapshot format and independent verification](docs/SNAPSHOT_FORMAT.md) · [Threat model](docs/THREAT_MODEL.md)
- [Build and test](CONTRIBUTING.md) · [Security](SECURITY.md)

Open-source release is planned. The owner has yet to select a license.
