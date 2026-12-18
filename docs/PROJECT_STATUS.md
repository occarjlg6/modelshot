# Project status

**Current milestone · M9 preview candidate 0.2.2.** The CLI, native desktop and local packaging tools are ready for owner review. The [QA review](QA_REVIEW.md) tracks all 26 findings from 0.2.0 and gives a short acceptance exercise. The project license is undecided. No public binary release has been issued. See the [roadmap](../ROADMAP.md) for scope.

## What works

- The CLI and native desktop share two domain libraries and one I/O engine. [Architecture](ARCHITECTURE.md) maps the five crates. [Decisions](DECISIONS.md) traces the design from the small offline demonstration.
- `modelshot demo` reproduces a 12-task benchmark, saves two recheckable schema 2 records and explains two simulated replay losses. `demo --legacy` retains the three-task schema 1 fixture. Both formats verify offline.
- Schema 2 supports seeded replay and fresh tracks, repetitions, private data packs, Rust reading and repair, math, ordering, constrained JSON, synthetic policy rules, long context, written rubrics and optional sandboxed Rust programs.
- Provider adapters support mock and manual inputs, Ollama, compatible loopback servers and four hosted APIs using the user's own credentials. Explicit permissions, request caps and optional foreground schedules bound dispatch. Money is recorded only from supported OpenRouter responses. Model revisions remain unknown when a provider omits them.
- JSON snapshots are authoritative. Preferences and a rebuildable SQLite history index use an OS-specific personal directory. Duplicate copies count once. Synced checkpoints support recovery of interrupted model captures without another API request. Offline inspection survives damaged preferences, and an explicit reset preserves the previous file.
- Offline verification, regrading, immutable review history, AI judge evidence, paired and fresh comparisons, calibration profiles, exact power, trends and self-contained HTML and JSON exports are available. See [methodology](METHODOLOGY.md) and [the user guide](USAGE.md).
- The [package workflow](RELEASE.md#native-review-workflow) prepares review ZIPs for both Mac architectures, native Windows x64 and Linux x86-64. No build carries a verified publisher identity. Mac bundles are ad hoc signed locally. The owner can attach checked packages to an unpublished preview draft.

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

The last command needs a graphical session. Use the [CLI workflow](USAGE.md#first-captures) for two full schema 2 studies. Use an absolute `MODELSHOT_HOME` to isolate a test directory. API credentials, a display and Docker are unnecessary for ordinary workspace tests.

## Verification notes

**0.2.2 platform changes.** SQLite now resolves the parent directory on Unix while refusing a linked index. This fixes a native macOS failure reproduced on a Linux symlink. The local HTTP failure test now accepts and closes its own connections, avoiding a race with port reuse and Windows timeout behavior. Test sockets explicitly use blocking reads after acceptance to account for Winsock. The desktop has a branded icon, Windows version resources, system clipboard support and a rendered-window test. Windows uses Direct3D 12 after an OpenGL startup failure on the native runner. [First-run instructions](../START_HERE.txt) ship with each package.

**Local 0.2.2 verification.** The workspace passed 100 tests on Linux during platform validation. The extracted Linux desktop rendered on a virtual X11 display. Packaged CLI checks included the independent comparison of 180 criteria. Target-specific notices include the standard library, upstream workspace texts and source download links. Review distribution rights separately.

**Native review builds.** [The first packaging run](https://github.com/occarjlg6/modelshot/actions/runs/50363610973) at `7b5322b` passed release tests on both Mac architectures and Linux (100 each) and Windows (97, three Unix-only checks excluded). All four extracted apps rendered. Windows used the Direct3D 12 CPU adapter. Independent inspection of both Windows programs found a dependency on VCRUNTIME140.dll. The next packaging revision links this runtime statically and checks both import tables. Use [the owner checklist](RELEASE.md#owner-checklist) to test protected downloads on physical hardware.

**0.2.1 review history.** The checks below used controlled fixtures and simulated outcomes. No paid inference, real user schedule or public release took place.

- **Rust workspace.** On Linux x86-64 with Rust 1.100.1, all 98 tests passed with no failures or ignored tests. The same 98 passed in release mode from a clean Git export built in a Debian 12 container with networking disabled. Formatting, strict Clippy and Rust API docs with warnings denied passed. Workflow lint passed. The local RustSec database at `d1dd20eee` contained 1,662 advisories. The locked dependency scan reported no findings.
- **Evidence and statistics.** Scripted standard runs showed nine paired full-credit losses, no gains, 25 retained pairs and 25 new fresh prompts. The [independent checker](../examples/check_pair.py) reproduced all 180 original criteria and exact p = 0.00390625. It checked 12 pairs across all presets and extreme seeds, rejected reversed lineage and detected tampering even after the content ID was recomputed. A separate exact rational calculation reproduced 40.67% power for the worked example. This checks arithmetic only.
- **Compatibility.** Verified and inspected six 0.2.0 files with unchanged byte hashes. Covered both schemas, missing responses, a failed endpoint and a historical pack whose field names differ between variants. The new reader can recheck that pack. New definitions must pass the stricter rule.
- **Local providers.** Ollama 0.40.24 served a synthetic one-layer GGUF model with cloud access disabled. The native and compatible loopback adapters each completed three requests and skipped nine under a request cap. The native digest matched. Spending remained unknown. HTTP fixtures covered authentication failures, retry delays, finish reasons and credential echoes. Synthetic charges, missing charges and linked accounts exercised accounting and aggregate redaction.
- **Isolated Rust.** The cloud daemon lacked required resource limits and Modelshot correctly refused it. A disposable Linux VM with no network adapter, Docker 29.9.2, cgroup v2 and the pinned image passed all seven [sandbox checks](THREAT_MODEL.md#optional-rust-execution). The reference, fenced reference, deliberately wrong program, compiler diagnostic, process failure, timeout and excessive output all gave the expected results. Only fixed trusted examples ran.
- **Desktop.** Linux X11 checks with a virtual display covered the example, comparison, independent metadata panels, file-dialog search, the 880 × 600 minimum and 150% scaling. Headless egui tests covered human review, manual pack input and import, recovery, cancellation on close, persistent pins and focus during delivery of a scheduled result. A simulated clock exercised 10,000 scheduling intervals without starting an actual schedule.
- **Offline reports.** Chromium checks at 390 and 1,360 CSS pixels covered full, partial, aggregate, legacy, historical and manual-answer reports. Script-shaped text remained inert. Both example comparisons matched their input files. The partial report exposed all nine newly ungraded replay attempts and 18 ungraded responses overall. A larger report with 2,120 responses and 1,590 evidence rows supported filtering and expansion without external requests.
- **Storage.** Eight concurrent clients saved 1,200 synthetic snapshots. After deliberate index corruption and a rebuild all 1,200 source hashes were unchanged. A test replaced file contents while preserving length and modification time and confirmed cache invalidation.
- **Distribution.** The package smoke test included the current and legacy demos, a flaky recheck, paired scoring, the bundled private pack, HTML, aggregate JSON, history reconstruction and preference recovery. Each ZIP contained the CLI, desktop, guides, examples and a dependency inventory. Both extracted Linux clients launched. A minimal Debian system without the keyboard libraries ran the demo and received setup instructions on desktop launch. Strict Clippy and both builds passed for Windows x86-64 GNU. Both Windows clients launched under Wine 10. The Linux and Wine clients verified the same evidence with a non-ASCII file path and exported byte-identical JSON. Only the benchmark and core crates were checked for Apple Silicon macOS. Neither Wine nor a cross-target check establishes native platform support.

## Known limitations

- API aliases cannot prove model versions. Hosted model support and per-request charge reporting require independent live validation before commercial reliance. A request limit bounds the number of attempts. No adapter guarantees a hard currency budget. [Provider details](PROVIDERS.md) explain unknowns and post-call thresholds.
- Users must protect plaintext files, backups and exports. A valid content ID cannot prove authorship or provenance. There is no general cross-schema migration. A v1 demo has no fresh tasks to migrate faithfully.
- Scheduling lasts only while a client remains active. An interrupted or timed-out request may have been billed. Recovery cannot recover an incomplete answer or stand-alone judge call.
- Difficulty is structural. Calibration is descriptive for the chosen observations. Small, related samples and repeated monitoring limit statistical conclusions. No universal capability ranking or contamination detector is claimed.
- The Rust container shares a kernel with its Docker host. It requires separate security review. Elapsed sandbox times include compilation and startup. The multi-file task measures constrained repairs, without running arbitrary repository checkouts.
- Desktop and CLI capabilities differ. AI judging, calibration, power and detailed method filters are CLI workflows. [The threat model](THREAT_MODEL.md) covers the trust boundaries.

## Remaining work and decisions

1. **Recommended next step.** Complete the [owner checklist](RELEASE.md#owner-checklist) on a personal Mac, Windows PC and Linux desktop. Start with the [offline preview exercise](QA_REVIEW.md). Include permissions, graphics, keyboard access, file dialogs and cross-platform evidence transfer.
2. Review hosted adapters against sanitized, provider-supplied examples and compare billing evidence to the corresponding provider records. Do not spend money or upload private prompts as a routine test.
3. Review the sandbox, scoring and statistical methodology independently. Use a predeclared collection of prompts and model revisions for real difficulty calibration.
4. Decide licensing and contribution terms, support policy, a private vulnerability channel, code signing and distribution permissions. A noncommercial restriction is incompatible with OSI open-source licensing. Follow [release preparation](RELEASE.md) only after these decisions.
