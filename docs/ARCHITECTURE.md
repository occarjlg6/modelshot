# Architecture

Modelshot is a local Rust workspace. Both clients use the same domain types and the same I/O boundary. No background service or HTTP server is required.

```text
modelshot CLI         modelshot-desktop
     │                      │
     └──────┬───────────────┘
            ▼
   modelshot-engine   network, local history, scheduling, exports, sandbox
            │     │
            │     └──► modelshot-card   the image of a result that people share
            ▼
    modelshot-core    immutable records, grades, verification, analysis
            │
            ▼
    modelshot-bench   versioned plans, generators, packs, oracles
```

Whatever a person can do in the window, they can do in a terminal. [`PARITY.md`](PARITY.md) lists each control of the window with its command, and tests of both clients compare the list with the programs. See [ADR 051](DECISIONS.md#adr-051--every-function-of-the-application-works-in-a-terminal).

Beside this stack, `modelshot-card` draws the [image of a result](DECISIONS.md#adr-056--share-a-result-as-an-image-that-stands-on-its-own). It gets words, numbers and signs, and knows nothing about snapshots, files or the screen. `modelshot-guide` holds the manual that both clients show. It knows nothing about the others either. Its only dependency is `miniz_oxide`, which compresses the pages of the PDF. `modelshot-lang` holds the languages of the interface. Only the desktop depends on it, so no prompt, grade or file can change with the language.

The clients also use core types directly. Dependencies always point down. The standalone benchmark crate does not import provider, filesystem or UI code. The core retains bounded file helpers and legacy readers. No CLI parser, network client, secret store or UI dependency enters either domain library.

## Where to start in the code

| File under `crates/` | Responsibility |
| --- | --- |
| `modelshot-bench/src/lib.rs` | Settings, plan construction, validation and replay |
| `modelshot-bench/src/builtin.rs`, `code.rs`, `repository.rs`, `pack.rs` | Prompt families, trusted references, metamorphic cases, reductions and bounded community packs |
| `modelshot-bench/src/short/`, `number.rs` | The final answer of a reply, its comparison with the reference, and exact decimals |
| `modelshot-core/src/study/record.rs` | Checked creation, version 2 envelope, lineage, recovery and immutable derivation |
| `modelshot-core/src/study/grade.rs`, `model.rs`, `money.rs` | Criteria, human and AI judgments, response metadata, exact decimal USD |
| `modelshot-core/src/analysis/` | Task aggregation, difficulty profiles, paired and independent comparisons, inference, power and descriptive trends |
| `modelshot-core/src/listing.rs` | The description of a shared benchmark and the rules for publishing one |
| `modelshot-core/src/snapshot.rs`, `benchmark.rs`, `reasoning.rs` | Version 1 demo and compatibility contracts |
| `modelshot-engine/src/lib.rs` | Capture lifecycle, ephemeral permissions, cancellation, AI judging |
| `modelshot-engine/src/model_list.rs` | The models a provider offers: one bounded listing request per page, on demand |
| `modelshot-engine/src/provider.rs`, `budget.rs`, `privacy.rs` | HTTP protocol translation, timeouts, retry limits, charge evidence and credential checks |
| `modelshot-engine/src/storage.rs`, `checkpoint.rs`, `manual.rs` | Per-user data, SQLite cache, interrupted captures and answer sheets |
| `modelshot-engine/src/watch.rs` | What another program changes in the data folder, found by names, sizes and times. See [ADR 063](DECISIONS.md#adr-063--look-at-the-data-folder-instead-of-asking-the-system) |
| `modelshot-engine/src/interface.rs` | Settings of the desktop interface, kept apart from the shared preferences |
| `modelshot-engine/src/saved.rs` | Named models and settings profiles, their validation and the file they live in |
| `modelshot-engine/src/keys.rs`, `vault.rs` | Keys for one session, what a key looks like, and the password store of the system |
| `modelshot-engine/src/draft.rs`, `rows.rs`, `sheet.rs` | A benchmark being written, what is missing in it, and questions from a spreadsheet or a text file |
| `modelshot-engine/src/example.rs` | The offline example: its questions and scripted answers from `examples/`, and the two snapshots |
| `modelshot-engine/src/lookup.rs`, `library.rs`, `names.rs` | A snapshot or a benchmark by the start of its ID, by its name, `latest` or `baseline`, the library of benchmarks, and names as people read them |
| `modelshot-engine/src/asking.rs`, `told.rs` | What a run will send, to whom and with which limits, and what a result says in sentences for the terminal |
| `modelshot-engine/src/view.rs`, `diff.rs`, `search.rs` | A stored grade arranged for reading, the lines that changed between two answers, and the search in the answers |
| `modelshot-engine/src/catalog.rs` | Marketplace list, verified downloads and the folder behind them |
| `modelshot-engine/src/account.rs` | Accounts of a marketplace: sign-in, session file, publishing, ratings, reports and moderation |
| `modelshot-engine/src/schedule.rs`, `sandbox.rs`, `runner.sh` | Foreground timer, disposable container execution and in-container checks |
| `modelshot-engine/src/display.rs` | Shared labels for settings, known and unknown metadata, statuses, token and billing evidence |
| `modelshot-engine/src/report/` | Shared HTML and JSON export, redaction and browser-side evidence navigation |
| `modelshot-engine/src/share.rs`, `clipboard.rs` | What an image of a result may say, the same in words, and the clipboard of the system |
| `modelshot-card/src/lib.rs`, `draw.rs`, `font.rs`, `canvas.rs` | The image: where everything goes, how text is measured and broken, and the drawing. Its fonts serve the window as well |
| `modelshot-guide/src/lib.rs`, `text.rs`, `language.rs`, `search.rs`, `pdf.rs` | The manual: `docs/MANUAL.md` read into sections with addresses, search, and a PDF writer. A translation keeps the addresses |
| `modelshot-lang/src/`, `modelshot-lang/texts/` | The six languages of the desktop, their translations, numbers, and the messages of the other crates. See [languages of the interface](TRANSLATION.md) |
| `modelshot-cli/src/main.rs` | The commands, and an output whose reader may leave early |
| `modelshot-cli/src/capture.rs`, `options.rs`, `stop.rs` | Asking a model once or on a schedule, the options these commands share, and Ctrl+C |
| `modelshot-cli/src/benchmark.rs`, `key.rs`, `models.rs`, `saved.rs` | Writing a benchmark, keys, the models of a provider, and saved models and settings |
| `modelshot-cli/src/reading.rs`, `history.rs`, `grading.rs`, `share.rs`, `planning.rs` | One result or two, the history and trends, reviews, reports, and the statistics to plan a comparison |
| `modelshot-cli/src/marketplace.rs`, `account.rs` | Shared benchmarks, first without and then with an account. A test in `account.rs` compares it with the desktop |
| `modelshot-cli/src/setup.rs`, `reference.rs` | Preparing this computer, and the reference of all commands |
| `modelshot-desktop/src/main.rs`, `shell.rs`, `overlay.rs`, `pages.rs` | Native eframe application, actions, worker and schedule lifecycle, menu, sidebar, shortcuts, search dialog, other dialogs and the list of all checks |
| `modelshot-desktop/src/home.rs`, `outcome.rs` | The start page with one row for each model, and the first page of a result: the finding in one sentence and the questions behind it |
| `modelshot-desktop/src/steps.rs` | The three steps of a check, and the table of questions that a person types |
| `modelshot-desktop/src/keyboard.rs` | Which key a shortcut means on keyboards that type other characters. See [ADR 057](DECISIONS.md#adr-057--read-shortcuts-by-character-with-the-digits-by-place) |
| `modelshot-desktop/src/visits.rs` | Back and forward: what counts as a step, what it keeps, and the keys and mouse buttons |
| `modelshot-desktop/src/editor.rs`, `capture.rs` | Provider, model and question settings, planned prompts and the explicit review of requests and cost |
| `modelshot-desktop/src/saved.rs` | Choosing and managing saved models and profiles, and the notices about raised, unsupported or partial settings |
| `modelshot-desktop/src/find.rs` | Quick find: the text match, the table of settings and where they are, and the highlight on arrival |
| `modelshot-desktop/src/connect.rs` | Provider keys of the session, the model list in the form, and the notices about the password store |
| `modelshot-desktop/src/results.rs`, `overview.rs`, `answers.rs`, `stats.rs` | The open result: header, report controls, statistics, evidence and analysis |
| `modelshot-desktop/src/share.rs` | The dialog with the image of a result, and copying or saving it |
| `modelshot-desktop/src/library.rs`, `writer.rs` | The list of question sets, preview, import and export, and the pages that write one |
| `modelshot-desktop/src/follow.rs`, `files.rs` | Lists that follow the data folder, and the disk as the file dialog shows it |
| `modelshot-desktop/src/guide.rs` | The tour and the first steps |
| `modelshot-desktop/src/window.rs`, `settings.rs` | Text size, theme and window size, when they are saved, and the page that changes them |
| `modelshot-desktop/src/marketplace.rs` | Search, description and download of shared benchmarks |
| `modelshot-desktop/src/community.rs`, `moderation.rs` | What needs an account: sign-in, the account page, the publishing form, ratings, reports and the pages of a moderator |
| `modelshot-desktop/src/map.rs`, `reader.rs` | Presentation only: the answer map and verbatim text |
| `modelshot-desktop/src/help.rs`, `book.rs` | Which section explains each option, the "?" signs, Ctrl with a click and F1, and the manual beside the page |
| `modelshot-desktop/src/style.rs`, `widgets.rs`, `icons.rs`, `brands.rs`, `charts.rs` | Presentation only: design tokens, shared controls, vector icons, provider signs and charts |
| `modelshot-desktop/src/tests/` | Checks on painted screens: layout, contrast, reading, forms, benchmarks, settings, the tour, the help beside each option and every screen in every language |

## What happens during capture

1. The client resolves explicit options and non-secret defaults into a typed `Model` and `Plan`. The plan holds the exact prompts and private evaluation material. A recheck validates the prior plan, fixes the replay seed and resamples the fresh track.
2. The engine validates all settings before dispatch. A hosted adapter requires runtime consent and a key bound to its provider: one that was entered for this session, one from the provider environment variable or one that the person saved in the password store. The client can preview request and token limits without creating a network session.
3. A saved network capture opens an exclusive local checkpoint. The provider interface receives just the public prompt with the current model settings. The mock provider can see the reference to simulate controlled successes. The manual path binds answer slots to an independently verified private plan.
4. A single worker handles tasks in order, replay first. It ends the run before a request whose answer might no longer fit in the 64 MiB of a snapshot. It records status, available usage and identity, applies the request limit and reconciles exact charge evidence. The requested and returned identities remain separate. Only explicitly authorized Rust jobs can enter the sandbox.
5. Each completed observation owns the response, optional execution evidence and original grade. The checkpoint syncs the row. At completion the engine checks the entire record, computes the content ID, creates the snapshot exclusively and removes the checkpoint. A separate history scan updates the local cache.
6. Inspection and comparison reconstruct the plan and grade from the stored evidence. Regrading and reviews create new snapshots referencing the source ID. HTML and JSON exports are derived views. See [the format](SNAPSHOT_FORMAT.md).

## Rust design choices

**Ownership marks a transition.** `Capture::save(self, …)` consumes a single-use job. `Record` wraps a private envelope, and `run(&self)` lends a read-only reference. A new review copies the previous evidence into a child record on purpose. Either file must work after the other disappears. `Run::rows` yields borrowed task and observation pairs without copying long prompts. The effective grade is a `Cow<Grade>`. Rust borrows the stored original in the common case and owns a newly calculated grade when a review applies. Both branches present the same read-only interface.

**Enums express closed cases.** `Rubric` carries the rules needed by each grader. `Status` separates missing, interrupted, refused, truncated and failed provider responses from completed answers. `Option` preserves unknown metadata and unscored points. A zero charge, an absent charge and an unattempted call carry different meanings.

**I/O lives at the edges.** Blocking Reqwest sessions run sequentially. This makes request accounting and cancellation boundaries visible and avoids parallel billing surprises. The desktop moves the job into an owned worker thread. Progress returns through a channel and a shared atomic flag requests cancellation. Immutable loaded snapshots are shared with `Arc`. A monotonic clock handles intervals. Wall-clock timestamps identify stored observations.

**Derived analysis leaves evidence intact.** Graded and planned counts travel with score summaries across both clients and the export renderer. A before/after comparison records matched attempts separately from each run's own coverage. Format diagnostics are computed on demand. A remaining provider spending limit is retained on the snapshot and excluded from the comparable settings.

**Stable artifacts outlive their indexes.** Serde describes the versioned JSON. SHA-256 checks typed content. Bundled SQLite avoids a system database dependency and stores only regenerable summaries. The history scanner reads each file once per pass within the document size limit. It hashes the bytes and can reuse a matching summary, avoiding deserialization and regrading. A file hash detects byte-level changes even when size and timestamps are preserved. The stored hash covers the summary too, so a damaged row is made again from its file. The typed snapshot ID serves a separate role. The scanner counts a content ID once even if two files contain equivalent evidence. Exports that include history revalidate the records. Initialization and preference validation are separate so a damaged settings file cannot lock a user out of offline inspection. Resetting preferences requires an explicit action and preserves the old file. The data folder contains no mandatory server or account state. JSON and SQLite serve different recovery needs. See [storage and backup](USAGE.md#local-storage).

**The sandbox is optional.** Checked-in Rust reference templates and deterministic oracles live in the generator. The isolated backend receives source and numeric inputs, while expected results stay outside. The application never invokes a host compiler for model content. See the [threat model](THREAT_MODEL.md).

## Extension rules

A new control in the desktop needs its command, or a reason to have none, in [`PARITY.md`](PARITY.md). Put the logic in the engine and let both clients show its result. A new command or option needs a help line. Write the reference again with `cargo run --frozen -- reference > docs/COMMANDS.md`.

A new option in the desktop needs a heading in `docs/MANUAL.md` and a line in the `topics!` list of `help.rs`. Controls with a label take it as `("Label", Topic::Name)`, and any other response takes `.about(ui, Topic::Name)`. The tests name every control that leads nowhere, every topic without a section and every broken link. A new command-line option needs its place in the **Command line** chapter, which a test compares with `--help`.

Preserve old readers when adding versions. Add a new generator or grader under an explicit version if historical evidence would change. Test codecs, metadata extraction, missing values, errors and redaction before enabling a provider. Prefer another typed adapter over arbitrary endpoints or headers in a snapshot. Add dependencies only after documenting which concrete requirement they meet. [Decision records](DECISIONS.md) explain the evolution from the first two-crate demo.
