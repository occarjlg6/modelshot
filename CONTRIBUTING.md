# Contributing to Modelshot

Begin with [project status](docs/PROJECT_STATUS.md), [architecture](docs/ARCHITECTURE.md) and [the roadmap](ROADMAP.md). Keep sensitive data and real model outputs private.

## License of contributions

Modelshot is published under the [GNU AGPL 3.0](LICENSE). Contributions come in under the [Apache License 2.0](https://www.apache.org/licenses/LICENSE-2.0) instead. To accept, tick the box in the pull request form. It covers every commit of that pull request. There is nothing else to sign.

- **You keep your copyright.** The Apache License lets the project publish your contribution as part of Modelshot under the AGPL, use it in the marketplace server, whose source is private, and publish it under other terms later. Anyone else can use it under the Apache License as well.
- **The files that people make stay free.** Modelshot may copy part of your contribution into them, such as the page of a report. People may use that part on any terms, as [NOTICE](NOTICE) says.
- **Submit only what you may license.** That is your own work, or work whose owner allows it. If you wrote it for an employer, check that you may contribute it. If several people wrote it, all of them have to agree.
- **Name third-party material.** Give its source and license in the pull request, and keep its notices. It keeps its own license.
- **Benchmark questions are different.** Questions and answers for `catalog/` come in under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

A contribution without the ticked box is not merged. The owner's own pull requests leave the box out, and their code is only under the AGPL.

## Report a problem

Use the [bug report form](https://github.com/occarjlg6/modelshot/issues/new?template=bug_report.yml) for public, non-sensitive problems. Include the operating system, CPU, Modelshot version, steps, and the difference between expected and observed behavior. Prefer a simulated reproduction. Keep security details private and follow [SECURITY.md](SECURITY.md).

## Run the checks

Use current stable Rust with Cargo, rustfmt, Clippy and the [native prerequisites](docs/INSTALL.md). With rustup, run `rustup component add rustfmt clippy`. From the repository root run the following.

```sh
cargo fetch --locked
cargo build --workspace --frozen
cargo fmt --all --check
cargo clippy --workspace --all-targets --frozen -- -D warnings
cargo test --workspace --frozen
cargo doc --workspace --no-deps --frozen
cargo run --frozen -- demo
```

An empty cache requires a registry connection for the first command. All subsequent commands work with cached dependencies and the committed lockfile. Tests use synthetic data, loopback HTTP fixtures, fake elapsed times and headless GUI input. They need no provider credentials, Docker daemon or display. Do not put keys in a test process or use a live paid service for a routine check. A local `cargo run` tests this checkout. Reinstall binaries after edits.

The layout tests paint every page in six languages. Add `--profile ci` to `cargo clippy` and `cargo test` to run them several times faster, as GitHub does.

Use `cargo test -p modelshot --tests --frozen` for the tests of the command line. They never reach a provider or the password store of the person who runs them. For an opt-in Docker smoke test on a suitable disposable host see [the sandbox guide](docs/THREAT_MODEL.md#optional-rust-execution). For generator work see [authoring guidance](docs/BENCHMARK_PACKS.md). Use a new private `MODELSHOT_HOME` while testing history or preferences manually.

## Checks on GitHub

| When | What runs |
| --- | --- |
| Push to a draft pull request | Formatting, Clippy and all tests on Linux. |
| Pull request marked as ready, and each later push to it | The same on Linux, macOS and Windows, with the password store and the clipboard of each system. |
| Every night | Everything on `main`, compiled from nothing, when it has a new commit. A failure opens an issue. |

Open a pull request as a draft and mark it as ready when the whole batch of changes is done. Convert it back to a draft before more work. A new push stops the checks of the previous one.

`main` accepts a pull request only when **Ready to merge** has passed on its last commit. A draft reports **Quick checks** instead, so it cannot be merged with them.

A change that only touches text needs less:

| Files | Checks |
| --- | --- |
| Manual, command reference and parity list | Rust tests on Linux, website |
| `website/` | Website |
| Other guides | None |

[`scripts/ci_plan.py`](scripts/ci_plan.py) holds these rules. A path that no rule names counts as code. Name a document there when a Rust test starts to read it.

Checks on pull requests reuse the dependencies that a run on `main` compiled, and store nothing. The packages of a release never use them. See [ADR 069](docs/DECISIONS.md#adr-069--check-a-batch-once-on-every-system).

The workflows are [checks](.github/workflows/check.yml), [nightly](.github/workflows/nightly.yml), [website](.github/workflows/website.yml) and [packages](.github/workflows/package.yml).

## Reporting preview problems

Try the [offline acceptance exercise](docs/QA_REVIEW.md#what-to-try-first) with a fresh data folder. Include the Modelshot version, operating system, installation method, exact reproduction steps, expected behavior and observed result. For a scoring issue include the preset, seed, task ID, attempt and graded counts. Use a mock example whenever possible.

Remove credentials, personal paths and private answers. A full snapshot or report may contain unpublished benchmark material. Follow the [security policy](SECURITY.md) for sensitive issues.

## Review checklist

- Keep parsing and presentation in the clients, I/O in `modelshot-engine`, grades and inference in `modelshot-core` and task definitions in `modelshot-bench`. Prefer borrowed views for reads and owned records for persistence.
- Express invalid states through explicit types and errors. Avoid panics in production. Workspace lints forbid unsafe Rust in project crates. Explain new dependencies, check lockfile changes and confirm that their licenses allow distribution as part of an AGPL 3.0 program.
- Test success, missing data and corrupted inputs. Add an end-to-end test for each new user workflow. Use reviewed fixtures and account for Windows paths and file locks.
- Preserve historical v1 and v2 evidence. Treat generator order, wording, references, grading, serialization and omission of optional fields as compatibility decisions. Check golden assertions independently before updating them.
- Review [security boundaries](docs/THREAT_MODEL.md), [statistical assumptions](docs/METHODOLOGY.md) and [provider accounting](docs/PROVIDERS.md). Never guess billing or model revision data. Report unscored and incomplete observations.
- Whatever the window can do, the terminal can do. Give each new control its command and its line in [the list](docs/PARITY.md), or the reason why only a window needs it. Tests of both clients check the list. See [the extension rules](docs/ARCHITECTURE.md#extension-rules).
- Mark every new text of the desktop and translate it into the five other languages, as described in [languages of the interface](docs/TRANSLATION.md).
- Explain every new option in [the manual](docs/MANUAL.md) and connect it as described in the [extension rules](docs/ARCHITECTURE.md#extension-rules).
- Update the user guide, [decision log](docs/DECISIONS.md), status and verification evidence when behavior changes. For a distribution review follow [the release guide](docs/RELEASE.md).
- Write every text, in English and in translations, in the style of [the writing guide](docs/WRITING.md).
