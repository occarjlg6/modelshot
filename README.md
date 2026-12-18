# Modelshot

**Reproducible AI performance snapshots. Every score explained. Every regression inspectable.**

Modelshot records the prompts, answers and grading evidence behind a model evaluation. Run the same challenges again, inspect what changed, and check performance on fresh examples separately. Use the Rust CLI or the native desktop app. Your files stay on your machine unless you deliberately send prompts to a provider or share an export.

[Install](docs/INSTALL.md) · [User guide](docs/USAGE.md) · [Providers and spending](docs/PROVIDERS.md) · [Methodology](docs/METHODOLOGY.md) · [Project status](docs/PROJECT_STATUS.md)

## See a regression in under a minute

With a recent stable Rust toolchain, run from the repository root. The first build fetches Cargo dependencies. All evaluation in this example is offline.

```sh
cargo run --locked -- demo
```

The demo creates two new files under `modelshot-runs/` and prints their paths. It regenerates all three challenges with seed 42, then compares a perfect mock with a deliberately worse mock. **These results are simulated.**

| Challenge | Expected and baseline | Second answer | Points |
| --- | --- | --- | --- |
| `reasoning/order-3` | `CAB` | `CAB` | 1 → 1 |
| `reasoning/order-4` | `BACD` | `DCAB` | 1 → 0 |
| `rust/checked-add` | `[2, 1]` | `[2, 0, 1]` | 1 → 0 |

For example, `255u8.checked_add(1)` returns `None`. Rust's `filter_map` drops that element. The extra zero explains the third score. Inspect either saved file independently with `modelshot inspect PATH`.

## Capture a full benchmark

```sh
cargo install --path crates/modelshot-cli --locked
modelshot init
modelshot snapshot --model mock:perfect --seed 42 --out before.modelshot
modelshot recheck before.modelshot --model mock:regressed --fresh-seed 43 --out after.modelshot
modelshot compare before.modelshot after.modelshot --failures
modelshot inspect after.modelshot --task replay-001
modelshot verify after.modelshot
modelshot export after.modelshot --baseline before.modelshot --out comparison.html
```

To check the two files independently using only Python 3.11 or newer, run `python3 examples/check_pair.py before.modelshot after.modelshot`. The [example checker](examples/check_pair.py) recomputes the original points, track scores and paired full-credit test from the stored answers and references.

Open `comparison.html` in a browser. It works offline. Filter the evidence by outcome, category, track or grading method. This screenshot shows a simulated standard comparison with optional tasks.

![A simulated regression with the exact Rust prompt, answers and deducted point](docs/images/comparison.png)

- **Replay** pairs the exact same prompts. **Fresh** uses new examples from matching task groups. A drop invites investigation. It cannot establish a provider's intent or a change to model weights.
- **Rust programming** includes code reading, optional multi-file repair with `--repository`, and isolated program submissions with `--code`. Use [calibration profiles](docs/USAGE.md#check-the-difficulty-levels) to inspect difficulty across saved runs.
- **Storage** uses portable JSON `.modelshot` files, ordinary JSON preferences and a rebuildable SQLite index. Omit `--out` to save in personal history. Run `modelshot init` to see your paths.
- **Providers** include Ollama, compatible loopback servers, manual import and hosted APIs using your own environment keys. Hosted calls require explicit permission. Modelshot never guesses a price from tokens. [See which endpoints report spending](docs/PROVIDERS.md).
- **Scheduling** is opt-in. Run `modelshot watch before.modelshot --every 6h --runs 4` for four simulated rechecks while the command remains open.
- **Safety** keeps submitted code inert by default. Rust execution requires explicit permission and a constrained Docker setup. Historical verification and regrading never run submitted code.

## Prefer a desktop app?

```sh
cargo run --locked -p modelshot-desktop
```

Choose **Run offline example** on a new workspace. The desktop uses the same snapshot files and history as the CLI. [See the desktop workflow](docs/USAGE.md#desktop).

## Explore the project

| Goal | Start here |
| --- | --- |
| Write private benchmarks | [Author a pack](docs/BENCHMARK_PACKS.md) · [Example pack](examples/dispatch.json) |
| Audit a score | [Snapshot format](docs/SNAPSHOT_FORMAT.md) · [Methodology](docs/METHODOLOGY.md) |
| Understand the Rust design | [Architecture](docs/ARCHITECTURE.md) · [Decision records](docs/DECISIONS.md) |
| Develop and test | [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [Threat model](docs/THREAT_MODEL.md) |
| Plan a release | [Product](docs/PRODUCT.md) · [Roadmap](ROADMAP.md) · [Release guide](docs/RELEASE.md) |

**Development build.** Licensing is pending. No license grant or public binary release has been issued.
