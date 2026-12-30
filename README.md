# Modelshot

Has your AI model gotten worse?

Modelshot runs the same questions against a model at different times, grades the answers and shows which ones got worse or better. Each run is saved as a local `.modelshot` file containing the questions, answers, grading rules and scores.

The desktop app and CLI are written in Rust and run on Linux, macOS and Windows. Both use the same files.

There is no telemetry, and checking a model requires no Modelshot account. A check sends your questions only to the provider you select.

[Download](https://modelshot.dev/download/) · [Quickstart](https://modelshot.dev/docs/start/quickstart/) · [Manual](docs/MANUAL.md) · [Providers and costs](docs/PROVIDERS.md) · [Methodology](docs/METHODOLOGY.md)

![Modelshot comparing two runs of the same 25 questions. The model answered 22 correctly before and 15 now. The comparison lists the questions it got right before and wrong on the second run.](docs/images/comparison.png)

*Simulated data.*

Modelshot is in **alpha**. Commands and file formats may change. See the [known limits](https://github.com/occarjlg6/modelshot/blob/main/docs/releases/v0.3.0-alpha.1.md#known-limits) or [report a problem](https://github.com/occarjlg6/modelshot/issues/new?template=bug_report.yml).

## Install

[Download Modelshot](https://modelshot.dev/download/) for Linux, macOS or Windows. Each package includes the desktop app and CLI.

The [installation guide](docs/INSTALL.md) covers checksums, operating system security warnings and building from source.

## Quickstart

To try Modelshot offline, open the desktop app and select **See an example**. Select a question to compare both answers with the expected answer. No account or API key is required.

To check your own model:

1. Select **Add a model** and choose a provider and model.
2. Enter your questions and expected answers.
3. Review the requests and select **Check now**.
4. Later, open the result and select **Check again** to repeat the questions and compare the answers.

You can use a local model through Ollama or a compatible server, or a hosted model with your own API key. Hosted requests require your approval and may incur charges. See [providers and costs](docs/PROVIDERS.md).

## CLI example

Run the offline example:

```sh
modelshot demo
```

**All demo results are simulated.** The command saves two snapshots under `modelshot-runs/`.

To create and compare snapshots explicitly, use the built-in mock models:

```sh
modelshot snapshot --model mock:perfect --preset standard --seed 42 --out before.modelshot
modelshot recheck before.modelshot --model mock:regressed --fresh-seed 43 --out after.modelshot
modelshot compare before.modelshot after.modelshot --failures
```

Inspect an individual answer or export an offline HTML report:

```sh
modelshot inspect after.modelshot --task replay-001
modelshot export after.modelshot --baseline before.modelshot --out comparison.html
```

See the [CLI guide](docs/USAGE.md#terminal) for more examples.

## Limits

- A lower score can result from random variation, different settings, provider routing or missing answers. It does not establish that the model itself changed.
- Modelshot measures a model through the API of a provider or a local server. It does not detect a change that affects only an app, such as Claude Code, Codex or Antigravity.
- Small question sets can miss real regressions. Repeated comparisons increase the chance of a false alarm.
- The exact statistical test counts answers that gained or lost full credit. Changes in partial credit affect the score but may not affect the test.
- Snapshots are stored locally without encryption. They can contain sensitive prompts and responses.

See [how Modelshot grades and compares answers](docs/METHODOLOGY.md) and [what has been tested](docs/PROJECT_STATUS.md).

## Documentation

| Topic | Documentation |
| --- | --- |
| Getting started | [First run](START_HERE.txt) · [Manual](docs/MANUAL.md) · [User guide](docs/USAGE.md) |
| Models | [Providers and costs](docs/PROVIDERS.md) |
| Benchmarks | [Write a benchmark](docs/BENCHMARK_PACKS.md) · [Example pack](examples/dispatch.json) · [Marketplace](docs/MARKETPLACE.md) |
| Evaluation | [Methodology](docs/METHODOLOGY.md) · [Difficulty calibration](docs/USAGE.md#check-the-difficulty-levels) |
| Files and verification | [Snapshot format](docs/SNAPSHOT_FORMAT.md) · [Independent Python checker for the CLI example](examples/check_pair.py) |
| Security | [Security policy](SECURITY.md) · [Threat model](docs/THREAT_MODEL.md) |
| Development | [Contributing](CONTRIBUTING.md) · [Architecture](docs/ARCHITECTURE.md) · [Decision records](docs/DECISIONS.md) |
| Project | [Product](docs/PRODUCT.md) · [Roadmap](ROADMAP.md) · [Release guide](docs/RELEASE.md) · [Website](website/README.md) |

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
