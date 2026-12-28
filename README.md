# Modelshot

**Reproducible AI performance snapshots. Every score explained. Every regression inspectable.**

Modelshot records the prompts, answers and grading evidence behind a model evaluation. Ask the same questions again another day, and see whether the model answers worse and on which ones. Use the Rust CLI or the native desktop app. Your files stay on your machine unless you deliberately send prompts to a provider, share an export or publish a benchmark.

[Install](docs/INSTALL.md) · [User guide](docs/USAGE.md) · [Providers and spending](docs/PROVIDERS.md) · [Methodology](docs/METHODOLOGY.md) · [Project status](docs/PROJECT_STATUS.md)

## Try the offline preview

Open **Menu → Question sets** to [write, preview and exchange your own questions](docs/BENCHMARK_PACKS.md), or try the bundled 30-question BBEH selection. Use the simulation for a completely offline check.

If you have a review ZIP, [check the checksum and extract it](docs/INSTALL.md#from-a-review-package). The [first-run guide](START_HERE.txt) walks through the desktop example. Open **Modelshot.app** on macOS, **modelshot-desktop.exe** on Windows or **modelshot-desktop** on Linux. Choose **See an example**. The terminal client is included too.

From source, use a recent stable Rust toolchain and run from the repository root. The first build fetches Cargo dependencies. All evaluation in this example is offline.

```sh
cargo run --locked -- demo
```

**All demo results are simulated.** The example has 25 questions about the messages of an online shop, answered twice by a made-up model. Modelshot saves a baseline and a recheck in a new private folder under `modelshot-runs/`. Both work with the regular CLI and desktop. The score falls from 91.7% to 73.4%: 8 answers score lower, 2 higher and 15 the same. Three of them:

| Replay task | Reference | First answer | Second answer | Points |
| --- | --- | --- | --- | --- |
| `replay-002` · Can this order be returned? | `No` | `No` | `Yes` | 1 → 0 of 1 |
| `replay-001` · Read this order email. | `"quantity": 15` and three more fields | All correct | `"quantity": 12` | 5 → 4 of 5 |
| `replay-003` · Which team handles this? | `"team": "billing"`, `"urgent": false` | Both fields wrong | All correct | 1 → 3 of 3 |

Run the printed `modelshot inspect` and `modelshot recheck` commands after installation, or use `cargo run --locked -- inspect PATH` from source. The original three-question compatibility fixture remains available with `demo --legacy`.

## Capture a full benchmark

```sh
cargo install --path crates/modelshot-cli --locked
modelshot init
modelshot snapshot --model mock:perfect --preset standard --seed 42 --out before.modelshot
modelshot recheck before.modelshot --model mock:regressed --fresh-seed 43 --out after.modelshot
modelshot compare before.modelshot after.modelshot --failures
modelshot inspect after.modelshot --task replay-001
modelshot verify after.modelshot
modelshot export after.modelshot --baseline before.modelshot --out comparison.html
modelshot share after.modelshot --baseline before.modelshot --out comparison.png
```

To check the two files independently using only Python 3.11 or newer, run `python3 examples/check_pair.py before.modelshot after.modelshot`. The [example checker](examples/check_pair.py) recomputes the original points, track scores and paired full-credit test from the stored answers and references.

Open `comparison.html` in a browser. It works offline. Filter the evidence by outcome, category, track or grading method. The standard example above has nine scripted replay losses and no gains. The desktop application starts with the answer to the main question, here for the offline example. The scores, the test and the evidence are under **More**:

![The result of the simulated example. The first line says It got worse, with 22 of 25 questions right before and 15 now. Below stand the questions that it got right before and gets wrong now](docs/images/comparison.png)

- **Replay** pairs the exact same prompts. **Fresh** uses new examples from matching task groups. A drop invites investigation. It cannot establish a provider's intent or a change to model weights.
- **Rust programming** includes code reading, optional multi-file repair with `--repository`, and isolated program submissions with `--code`. Use [calibration profiles](docs/USAGE.md#check-the-difficulty-levels) to inspect difficulty across saved runs.
- **Share** makes an image of a result for a post, or copies it to the clipboard. It holds the scores, how they were measured and one sign for every answer, and never a question or an answer.
- **Coverage** appears beside each score. `PARTIAL 16/25 graded` means nine responses are missing or ungraded. Inspect these separately from wrong answers. Incomplete runs stay out of trends. Strict formatting misses are flagged.
- **Storage** uses portable JSON `.modelshot` files, ordinary JSON preferences and a rebuildable SQLite index. Omit `--out` to save in personal history. Run `modelshot init` to see your paths.
- **Providers** include Ollama, compatible loopback servers, manual import and hosted APIs using your own key, entered in the desktop application or taken from the environment. The desktop fills the model identifier from the list of the provider. Hosted calls require explicit permission. Modelshot never guesses a price from tokens. [See which endpoints report spending](docs/PROVIDERS.md).
- **Scheduling** is opt-in. Run `modelshot watch before.modelshot --every 6h --runs 4` for four simulated rechecks while the command remains open.
- **Safety** keeps submitted code inert by default. Rust execution requires explicit permission and a constrained Docker setup. Historical verification and regrading never run submitted code.

## Prefer a desktop app?

```sh
cargo run --release --locked -p modelshot-desktop
```

Choose **See an example** for the result of two simulated checks, or **Take the tour** to have it explained. For your own, choose **Add a model**: pick the model, write your questions with their right answers, and check. The start page then shows whether each model got worse. The desktop and CLI share the same files. The app says check, question set and before where the terminal says snapshot, benchmark and baseline. Every option has a **?** beside it that opens [the manual](docs/MANUAL.md) at its own section. [See the desktop workflow](docs/USAGE.md#desktop).

The app and its manual are available in English, Spanish, French, German, Brazilian Portuguese and Italian. English is the default. Choose another language on the start page or in **Settings**.

## Find question sets that others share

Open **Menu → Marketplace** in the desktop app to search shared question sets, read their questions and download them. From a terminal use `modelshot marketplace list` and `modelshot marketplace get NAME`. Publishing and rating need an account, with your GitHub sign-in. See the [marketplace guide](docs/MARKETPLACE.md).

## Explore the project

| Goal | Start here |
| --- | --- |
| Look up an option, a word or a problem | [Manual](docs/MANUAL.md), also in the app and with `modelshot manual` |
| Write private benchmarks | [Author a pack](docs/BENCHMARK_PACKS.md) · [Example pack](examples/dispatch.json) |
| Audit a score | [Snapshot format](docs/SNAPSHOT_FORMAT.md) · [Methodology](docs/METHODOLOGY.md) |
| Understand the Rust design | [Architecture](docs/ARCHITECTURE.md) · [Decision records](docs/DECISIONS.md) |
| Work on the website | [modelshot.dev](website/README.md) |
| Develop and test | [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [Threat model](docs/THREAT_MODEL.md) |
| Plan a release | [Product](docs/PRODUCT.md) · [Roadmap](ROADMAP.md) · [Release guide](docs/RELEASE.md) |

**Development candidate 0.3.0.** [Native checks and limitations](docs/PROJECT_STATUS.md#verification-notes) · [QA review](docs/QA_REVIEW.md) · [Report a non-sensitive problem](https://github.com/occarjlg6/modelshot/issues/new?template=bug_report.yml). No public binary release has been issued.

## License

Copyright 2026 Jose Lopez Garcia. Modelshot is open source under the [GNU Affero General Public License](LICENSE), version 3 only (`AGPL-3.0-only`). You can use, change, share and sell it. If you share a copy, or let others use a changed version over a network, you have to offer them its source under the same license. Modelshot comes without warranty, to the extent permitted by law.

**The files you make with Modelshot are yours.** You may use, change and share your snapshots, benchmarks, reports and images on any terms, including the parts of Modelshot that they contain, such as the page of a report and the questions it generates. Questions from BIG-Bench Extra Hard or from a benchmark that you downloaded keep their own terms. [NOTICE](NOTICE) has the exact words of this and the other additional permissions.

The following material has its own terms:

| Material | Copyright | License |
| --- | --- | --- |
| BIG-Bench Extra Hard questions in `examples/bbeh-30.modelshot-pack`, `catalog/listings/BBEH-Modelshot-30@1.json` and `catalog/index.json`, also included in both programs | 2025 Google LLC, and 2024 Yutaro Yamada for text of the spatial questions | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) and [MIT](examples/SpatialEvalLLM-MIT.txt). See [sources and terms](examples/BBEH.md) |
| All other benchmarks in `catalog/listings`, their entries in `catalog/index.json`, the text of their questions in `catalog/authoring` and the offline example in `examples/shop-inbox.modelshot-pack` and `examples/shop-inbox-replies.json`, also included in both programs | 2026 Jose Lopez Garcia, credited as Modelshot | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) |
| Answer rules in `crates/modelshot-core/src/study/bbeh.rs`, also included in both programs | 2025 Google LLC, changed for Modelshot | [Apache License 2.0](examples/BBEH-APACHE-2.0.txt) |
| Inter typeface in `crates/modelshot-card/assets/fonts`, also included in both programs | 2016 The Inter Project Authors | SIL Open Font License 1.1, in `OFL.txt` beside the font |
| Font metrics in `crates/modelshot-guide/src/pdf/metrics.rs`, also included in both programs | 1985 to 1997 Adobe Systems Incorporated | Terms in the file |
| Texts in `scripts/notices` and `website/public/licenses.txt` | The projects that they name | The terms that they state |

Every package lists the licenses of its dependencies in `THIRD_PARTY_NOTICES.txt`. The license grants no trademark rights to the name Modelshot or its logo. Contributions come in under the [terms of the contributing guide](CONTRIBUTING.md#license-of-contributions).
