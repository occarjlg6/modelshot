# Project status

**Current milestone · M9 distribution review for development version 0.2.0.** The owner requested implementation through the desktop and distribution tooling, with the project license left pending. The workspace includes working implementations for M0–M8 and local build tooling for M9. There is no public binary release. Read the [roadmap](../ROADMAP.md) for scope and remaining evidence.

## What works

- The CLI and native desktop share two domain libraries and one I/O engine. [Architecture](ARCHITECTURE.md) maps the five crates. [Decisions](DECISIONS.md) traces the design from the small offline demonstration.
- `modelshot demo` reproduces three tasks, saves a pair of simulated schema 1 snapshots, explains two deliberate losses and retains a correct control. Both files can be checked independently.
- Schema 2 supports seeded replay and fresh tracks, repetitions, private data packs, Rust reading and repair, math, ordering, constrained JSON, synthetic policy rules, long context, written rubrics and optional sandboxed Rust programs.
- Provider adapters support mock and manual inputs, Ollama, compatible loopback servers and four hosted APIs using the user's own credentials. Explicit permissions, request caps and optional foreground schedules bound dispatch. Money is recorded only from supported OpenRouter responses. Model revisions remain unknown when a provider omits them.
- JSON snapshots are authoritative. Preferences and a rebuildable SQLite history index use an OS-specific personal directory. Duplicate copies count once. Synced checkpoints support recovery of interrupted model captures without another API request. Offline inspection survives damaged preferences, and an explicit reset preserves the previous file.
- Offline verification, regrading, immutable review history, AI judge evidence, paired and fresh comparisons, calibration profiles, exact power, trends and self-contained HTML and JSON exports are available. See [methodology](METHODOLOGY.md) and [the user guide](USAGE.md).
- Local packaging produces unsigned review ZIPs with checksums. The GitHub workflow can build on Linux, Windows and macOS by manual dispatch. The workflow never publishes releases.

## Build and verify

Use current stable Rust with rustfmt and Clippy, a native compiler and [the platform prerequisites](INSTALL.md). The first command prepares an empty cache and needs registry access.

```sh
cargo fetch --locked
cargo build --workspace --frozen
cargo fmt --all --check
cargo clippy --workspace --all-targets --frozen -- -D warnings
cargo test --workspace --frozen
cargo doc --workspace --no-deps --frozen
cargo run --frozen -- demo
cargo run --frozen -p modelshot-desktop
```

The last command needs a graphical session. Use the [CLI workflow](USAGE.md#first-captures) for two full schema 2 studies. Use `MODELSHOT_HOME` to isolate a test directory. API credentials, a display and Docker are unnecessary for ordinary workspace tests.

## Verification notes

These checks used synthetic data. No paid model request, hosted workflow dispatch, public release or independent review took place.

- **Linux x86-64, Rust 1.100.1.** All 74 workspace tests passed with no failures or ignored tests. Formatting, a frozen workspace build, strict Clippy and Rust API documentation with warnings denied passed. A clean export of the source also passed 74 tests. An optimized build with the same Rust sources passed all 74 tests in a network-disabled Debian 12 container. The CLI ran under both Debian 12 and 13. Headless desktop tests cover example capture, review, export, permission boundaries and recovery from invalid settings. The packaged desktop also opened on a disposable X display.
- **Evidence and statistics.** Two seed-42 demos produced identical tasks. A separate Python check reproduced the legacy content ID and point totals. The [standalone checker](../examples/check_pair.py) recomputed all 180 marks for a standard mock pair. A simulated standard study matched 25 replay tasks and replaced 25 fresh prompts. Nine scripted replay losses and no gains gave a two-sided exact p value of 0.00390625. Independent rational summation reproduced 40.6734% power for 50 pairs, discordance 0.30 and effect 0.15. These numbers illustrate the implementation only.
- **Local providers.** Ollama 0.40.24 served a synthetic one-layer GGUF protocol fixture with cloud access disabled. Native and compatible loopback adapters each completed three requests and skipped nine under a request cap. Snapshots verified, no charges were invented and completed checkpoints were removed. Hosted protocol tests use synthetic responses.
- **Isolated Rust.** A separate network-isolated Linux VM with Docker 29.9.2 and cgroup v2 ran the opt-in [sandbox check](THREAT_MODEL.md#optional-rust-execution). The reference, isolation and wrong-answer checks, compile failure, process failure, timeout and excessive-output checks passed. Both code slots in a simulated capture earned 31/31. A deliberately broken replay earned 0/31. A daemon without resource controls correctly left both slots unscored. Additional trusted reference checks covered 820 input cases and 48 before-and-after traces of the small multi-file template. No hostile code was used.
- **Reports.** Offline Chromium checks covered comparison, legacy, redacted, history and manual-answer reports at desktop and narrow widths. A script-shaped response remained text. Two execution seeds larger than JavaScript’s safe integer limit matched the original values in the browser. History rebuilt after deletion and corruption of the cache.
- **Storage and scale.** Eight concurrent CLI clients saved 256 synthetic snapshots in a new local data directory. The index occupied 120 KiB for 6,919,650 bytes of evidence. After deliberate corruption and reconstruction of the cache, all 256 original file hashes matched. A separate two-run comparison with 2,120 responses rendered 530 paired replay rows and 1,060 unpaired fresh rows. Search and filters worked at both tested widths. These are sample sizes from one test environment.
- **Distribution checks.** The packager verifies ZIP contents and writes SHA-256 files. Extracted Linux and Windows archives matched their binary, guide and example inputs. The Linux package passed the offline smoke test including SQLite reconstruction and preference recovery. Both workflow definitions passed actionlint. A local cargo-audit run against RustSec revision `d1dd20eee7` reported no advisories for the 427 locked dependencies. This is a point-in-time dependency check.
- **Platform scope.** Linux is the native test platform. Strict Clippy passed for the Windows x86-64 GNU target. Both Windows executables ran under Wine 10. The Linux and Windows builds exchanged a study with a non-ASCII file name and independently exported byte-identical JSON comparisons. The desktop launched, the default Windows data path resolved under local app data, and the CLI recovered a damaged preference file and a deleted index. These are compatibility checks. Apple Silicon checks cover the benchmark and core libraries only. Native Windows and macOS execution, installers and signing remain unverified.

## Known limitations

- API aliases cannot prove model versions. Hosted model support and per-request charge reporting require independent live validation before commercial reliance. A request limit bounds the number of attempts. No adapter guarantees a hard currency budget. [Provider details](PROVIDERS.md) explain unknowns and post-call thresholds.
- Users must protect plaintext files, backups and exports. A valid content ID cannot prove authorship or provenance. There is no general cross-schema migration. A v1 demo has no fresh tasks to migrate faithfully.
- Scheduling lasts only while a client remains active. An interrupted or timed-out request may have been billed. Recovery cannot recover an incomplete answer or stand-alone judge call.
- Difficulty is structural. Calibration is descriptive for the chosen observations. Small, related samples and repeated monitoring limit statistical conclusions. No universal capability ranking or contamination detector is claimed.
- The Rust container shares a kernel with its Docker host. It requires separate security review. Elapsed sandbox times include compilation and startup. The multi-file task measures constrained repairs, without running arbitrary repository checkouts.
- Desktop and CLI capabilities differ. AI judging, calibration, power and detailed method filters are CLI workflows. [The threat model](THREAT_MODEL.md) covers the trust boundaries.

## Remaining work and decisions

1. **Recommended next step.** Run the same offline package acceptance workflow on native Windows and macOS. Verify first launch, personal data paths, file permissions, graphics, evidence navigation and portability of files between all three platforms. Record OS versions and outcomes.
2. Review hosted adapters against sanitized, provider-supplied examples and compare billing evidence to the corresponding provider records. Do not spend money or upload private prompts as a routine test.
3. Review the sandbox, scoring and statistical methodology independently. Use a predeclared collection of prompts and model revisions for real difficulty calibration.
4. Decide licensing and contribution terms, support policy, a private vulnerability channel, code signing and distribution permissions. A noncommercial restriction is incompatible with OSI open-source licensing. Follow [release preparation](RELEASE.md) only after these decisions.
