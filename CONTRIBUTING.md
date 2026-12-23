# Contributing to Modelshot

Begin with [project status](docs/PROJECT_STATUS.md), [architecture](docs/ARCHITECTURE.md) and [the roadmap](ROADMAP.md). Keep sensitive data and real model outputs private.

## License of contributions

Modelshot is licensed under the [Apache License 2.0](LICENSE). Contributions are accepted under the same license, as its section 5 states. Questions and answers for [`catalog/`](catalog) are accepted under CC BY 4.0. You keep your copyright, and there is no contributor agreement. Submit only work that you wrote or may license this way, and name the source and license of third-party material.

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

The layout tests paint every page in six languages. Set `CARGO_PROFILE_DEV_OPT_LEVEL=1` and `CARGO_PROFILE_TEST_OPT_LEVEL=1` to run them several times faster, as the workflow does.

Use `cargo test -p modelshot --tests --frozen` for the tests of the command line. They never reach a provider or the password store of the person who runs them. For an opt-in Docker smoke test on a suitable disposable host see [the sandbox guide](docs/THREAT_MODEL.md#optional-rust-execution). For generator work see [authoring guidance](docs/BENCHMARK_PACKS.md). Use a new private `MODELSHOT_HOME` while testing history or preferences manually. The [checks workflow](.github/workflows/check.yml) targets Linux, macOS and Windows. It runs on public pull requests or manual dispatch. The [packaging workflow](.github/workflows/package.yml) requires manual dispatch.

## Reporting preview problems

Try the [offline acceptance exercise](docs/QA_REVIEW.md#what-to-try-first) with a fresh data folder. Include the Modelshot version, operating system, installation method, exact reproduction steps, expected behavior and observed result. For a scoring issue include the preset, seed, task ID, attempt and graded counts. Use a mock example whenever possible.

Remove credentials, personal paths and private answers. A full snapshot or report may contain unpublished benchmark material. Follow the [security policy](SECURITY.md) for sensitive issues.

## Review checklist

- Keep parsing and presentation in the clients, I/O in `modelshot-engine`, grades and inference in `modelshot-core` and task definitions in `modelshot-bench`. Prefer borrowed views for reads and owned records for persistence.
- Express invalid states through explicit types and errors. Avoid panics in production. Workspace lints forbid unsafe Rust in project crates. Explain new dependencies, check lockfile changes and confirm that their licenses allow distribution with Apache 2.0 code.
- Test success, missing data and corrupted inputs. Add an end-to-end test for each new user workflow. Use reviewed fixtures and account for Windows paths and file locks.
- Preserve historical v1 and v2 evidence. Treat generator order, wording, references, grading, serialization and omission of optional fields as compatibility decisions. Check golden assertions independently before updating them.
- Review [security boundaries](docs/THREAT_MODEL.md), [statistical assumptions](docs/METHODOLOGY.md) and [provider accounting](docs/PROVIDERS.md). Never guess billing or model revision data. Report unscored and incomplete observations.
- Whatever the window can do, the terminal can do. Give each new control its command and its line in [the list](docs/PARITY.md), or the reason why only a window needs it. Tests of both clients check the list. See [the extension rules](docs/ARCHITECTURE.md#extension-rules).
- Mark every new text of the desktop and translate it into the five other languages, as described in [languages of the interface](docs/TRANSLATION.md).
- Explain every new option in [the manual](docs/MANUAL.md) and connect it as described in the [extension rules](docs/ARCHITECTURE.md#extension-rules).
- Update the user guide, [decision log](docs/DECISIONS.md), status and verification evidence when behavior changes. For a distribution review follow [the release guide](docs/RELEASE.md).
- Write every text, in English and in translations, in the style of [the writing guide](docs/WRITING.md).
