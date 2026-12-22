# Decision records

ADRs 001–006 record the original offline demo and still govern its historical files. The full product adds two domain libraries, a shared I/O engine and two clients. Later decisions extend the demo boundaries. See [current architecture](ARCHITECTURE.md) for the active dependency graph.

## ADR 001 — A two-crate synchronous workspace

A reusable engine and one CLI provide a real dependency boundary for a future desktop client. A separate crate per module would add packaging and public API commitments before the interfaces stabilize. Clap owns parsing, Serde and serde_json own the wire representation, sha2 supplies a standard digest and thiserror supplies typed error conversions. No runtime, HTTP client, database, telemetry or UI framework is needed. Extract the generator when a second consumer needs it.

## ADR 002 — A finite constructive generator

Changing only names would provide little evidence of reasoning. Use two constraint families at each puzzle size and a public-clue solver. A fixed integer mapping makes every variant small enough to test exhaustively without a random-number dependency. The tradeoff is a small, predictable space and unavoidable repeats. This is unsuitable as a contamination defense or calibrated benchmark. Revisit sampling and versioned randomness in M3.

## ADR 003 — Pair all three tasks in M1

The long-term goal calls for replay and fresh tracks from the first measurement. The prototype precedes the design of matched fresh sampling. Its runs are marked as simulations and must stay out of real historical series. M1 tests exact pairing only. Define the first real baseline and treatment of earlier data before collecting production benchmarks. A seed alone is insufficient to identify a task across generator changes.

## ADR 004 — Inspectable JSON with content IDs

A self-contained, bounded JSON file is easy to review and independently rescore. Use SHA-256 over an ordered, compact serialization to identify the run and detect accidental changes. The timestamp is part of the evidence. Bit-identical benchmark instances can live in distinct snapshots. Equal run data have the same ID. Hashes cannot authenticate model identity. Revisit archives only for larger artifacts, with explicit migration and safe extraction rules.

## ADR 005 — Trusted code reading, exact grading

Executing model-written Rust conflicts with the absence of a sandbox. Ask for the output of a trusted function and check its reference in a repository test. Strict equality is appropriate only because the prompts prescribe exact formatting. It deliberately gives no partial credit. Future programming evaluation requires an independently reviewed isolation design. More assertions on one response will still represent one response.

## ADR 006 — Local, append-only demo output

Create a new directory per pair and use exclusive file creation. On collision, fail rather than overwrite existing evidence. Two file writes are not transactional. A disk failure can leave an incomplete directory. Keep valid files intact and retry in a fresh directory. Reconsider recovery and durable history indexing for long or paid runs.

## ADR 007 — Version the real benchmark independently of the demo

The reusable modelshot-bench crate owns task definitions and reference generation. A slot ID and seed select a reproducible SHA-256 stream. Every baseline contains replay and fresh tasks with the same category, skill and design difficulty distribution. Rechecks reject overlapping fresh prompts from the preceding run. These levels indicate structural complexity, pending empirical calibration. A private pack embeds data variants only. Consumers never run pack code.

## ADR 008 — Preserve failure and grading provenance

A response has a status and optional raw text, usage and identifiers. Missing answers, truncations and infrastructure failures never become zero scores. Each observation owns the original deterministic criteria and a chronological list of reviews. A new review or regrade creates another snapshot. A review can contain an explicit model request, structured verdict and supporting evidence. Only a separate, deliberate judge call can send a reference to a model.

## ADR 009 — Use a synchronous provider boundary and BYOK

The shared engine accepts an opt-in permission per operation. The HTTP client sees the configured model and one public prompt. Secrets live in sensitive HTTP header values, outside the serialized domain types. Use one blocking request at a time for rate control. The UI runs this work on a worker thread. Only provider-reported monetary amounts count. Unknown consumption remains unknown. Each retry consumes another request slot.

## ADR 010 — Isolate untrusted Rust and keep the oracle outside

Compilation and execution both require an opt-in, local, constrained Linux Docker daemon and a pinned image. Check actual cgroup v2 limits inside the container before accepting source. No host filesystem bind mounts, host credentials or network. A program receives numeric inputs only. The host compares captured stdout with its own independently generated answers. Ordinary benchmarking needs no container. Unsupported systems retain an explicit unscored result.

## ADR 011 — Exact spending evidence replaces price-based estimates

An early engine draft used token rates to reserve an estimated charge. The owner requires provider amounts only. Modelshot now reads decimal USD from OpenRouter usage.cost, falling back to data.total_cost only when the generation ID matches. Never infer charges from usage, a public price list, a balance change or an organization total. Zero is distinct from missing. Report incomplete coverage and separate upstream billing. A post-call stop threshold can overshoot by the final call. Unsupported hard budgets must fail before dispatch.

## ADR 012 — Portable records and a local SQLite index

JSON records are authoritative. Preferences and snapshots live under the current user's data directory by default. MODELSHOT_HOME overrides that directory. SQLite caches only compact history metadata using filename, size and modification time. Rebuild the index from files on demand. A cached row is never evidence for verification or analysis of an individual run. No server, account or telemetry.

## ADR 013 — Foreground interval scheduling

The CLI or desktop process owns a monotonic timer. Missed slots are skipped and runs do not overlap. No service is installed. Paid schedules require an explicit finite limit. OpenRouter stop thresholds carry over across a session and fail closed on missing spending data.

## ADR 014 — One native desktop client, one engine

The CLI and desktop use the same Rust engine for provider access, local storage, scheduling, reports and evidence checks. The desktop uses eframe with egui and a Rust file dialog. It avoids requiring platform webviews and allows headless interaction tests. The tradeoffs include a larger desktop build and a custom widget set. Keep this dependency tree outside the default CLI build. A worker thread owns each run, sends progress messages to the UI and observes cancellation between requests. A single capture permission expires on navigation.

## ADR 015 — Offline HTML is a derived view

An explicit export creates a new file. The report embeds escaped JSON, a script authorized by a content hash and local styles. The script constructs text nodes for every untrusted value. Aggregate export omits prompts, model IDs, reviews, provider configuration, timestamps, history and private category names. Descriptive statistics can still be sensitive. The source snapshot remains necessary for independent verification.

## ADR 016 — Recover interrupted network captures offline

Network-backed CLI and desktop captures hold an exclusive lock on a private .pending file next to their destination. A SHA-256 chain covers the header, row order and bytes of each completed observation. Sync each completed answer before proceeding. Success removes the checkpoint after the portable snapshot is saved. Offline recovery preserves the original, treats the first unfinished slot as unknown and subsequent slots as cancelled. Never retry a potentially billed call on recovery. Reading a truncated final line loses that incomplete observation. A checksum cannot prove origin or prevent truncation to an earlier complete prefix.

## ADR 017 — Keep reduction probes separate from scored Rust tests

Every successfully run Rust response gets a second, independent batch of deterministic reductions in a fresh constrained container. The replay seed fixes both sets. Prefixes, suffixes, magnitude reductions and deletions supply smaller examples. Show the shortest observed failure, breaking ties by total absolute magnitude. It can illustrate a different defect and has no guarantee of global minimality. Only the original execution and 30 scored cases affect the grade. Historical inspection never runs code.

## ADR 018 — Keep private generators outside the process

A trusted author can generate a JSON pack privately with any tool. The dispatch example demonstrates a Rust generator. Modelshot accepts only the resulting data and retains it in the snapshot. Reject executable rubrics. Pack validation and grading share the JSON object parser. Authors remain responsible for verifying claims in their own references and how well variant difficulties match.

## ADR 019 — Distribute review artifacts separately from a public release

Build the CLI and desktop together for a named target. A standard-library Python packager accepts only listed inputs and writes a new ZIP plus a SHA-256 file. A manually dispatched workflow can build on three native platforms. No public release, signing identity, license grant or package upload to a registry is implied. A noncommercial restriction would preclude OSI open-source status. Keep the distribution decision separate from technical readiness.

## ADR 020 — Preserve a verifiable offline sandbox path

Docker image export can discard the registry name and index digest during transfer. Preflight accepts the pinned multi-platform Rust reference or its exact verified Linux amd64 configuration ID, which also commits to the filesystem layers. No mutable tag fallback. The execution record identifies the selected reference. Check for the default seccomp profile and cgroup controls on the daemon and actual limits in each disposable container. Exercise the real path with a trusted, opt-in example.

## ADR 021 — Extend the generator without changing prior studies

The optional repository exercise appends a small synthetic Rust project to each track. It tests a constrained two-module patch and tracing the caller before and after the edit. Treat the response as a five-field JSON object and reuse the criterion grader. Register `modelshot/1+repository/1` as the extension identity and omit the flag on ordinary studies. Slot separation keeps the existing tasks byte-for-byte stable. This measures a narrow skill and carries no claim about agentic repository work.

## ADR 022 — Calibrate against explicitly selected observations

Structural difficulty settings are hypotheses. Use only distinct fresh prompts for an exploratory performance profile. Group by skill, category and level with a single method, consistent candidate settings and observed identity. Keep a source location per task, report missing data and omit weak intervals. Regrade copies cannot increase sample size. An explicit file list avoids silently pooling personal history, and streaming one record at a time limits memory. Never relabel stored tasks from the resulting scores.

## ADR 023 — Count captured evidence once

The same immutable record may arrive under multiple names after restore or manual copying. Index each path for cache invalidation, list duplicates and use one entry per verified content ID for history and trends. Preserve all files. Reopen source files before exporting history. Cached summaries speed up local listings and carry no authority to establish a score.

## ADR 024 — Keep bundled SQLite and the font stack current

The portable desktop and CLI need to work without a system database. Use the bundled SQLite in `rusqlite` 0.44, including the fix for [RUSTSEC-2026-0459](https://rustsec.org/advisories/RUSTSEC-2026-0459.html). The local cache must remain disposable. Desktop dependencies use egui 0.38 with Skrifa to move off the unmaintained font parser. The framework's separate logic pass allows an active schedule or capture to progress without painting the window. Recheck the locked dependencies and run native smoke tests before distributing a new build.

## ADR 025 — Keep preferences separate from access to evidence

The desktop and CLI share non-secret JSON defaults. Initialize missing files exclusively, validate existing preferences before using or replacing them, and keep offline inspection independent of a valid profile. A malformed file cannot authorize any action. The desktop offers a mock fallback and the CLI refuses commands that would need the saved settings. An explicit reset moves the old file or symbolic link itself into a newly created private directory before creating fresh defaults. It never follows the link. Avoid copying potentially sensitive invalid content. The history index remains disposable.

## ADR 026 — Pair scores with coverage

The denominator for a mean is the set of observed task scores. Missing attempts are evidence about evaluation coverage. Display the graded and planned counts alongside that mean and count the matched replay attempts separately. Preserve losses of coverage in failure views. Only complete baseline and recheck runs enter trends. Larger task weights cannot satisfy the 12-observation minimum for bootstrap intervals.

## ADR 027 — Preserve grading contracts across parser changes

Strict response formatting is a benchmark property. Add a derived explanation for answers that match after stripping whitespace or one complete fence. Keep every original point. Record fenced Rust extraction in the execution backend identity. A failed AI verdict must remain reproducible under its historical parser, so the new failed-judgment extension defaults to the prior strict parser and is omitted when false.

## ADR 028 — Separate the session from the candidate

Store the actual remaining spending threshold with a scheduled capture so users can reconstruct dispatch decisions. Exclude only that changing value from comparable model settings. Retain all other request limits. Explicitly identify work never sent after a failure, discard credential echoes, and stop schedules that lose the endpoint. Persisting a data default or pinned ID never saves permissions or arms a timer.

## ADR 029 — Hash each source file when listing history

A filename, length and modification time can all survive an in-place edit. Hash the bounded bytes before trusting a cached summary. A version prefix invalidates old timestamp keys. On cache misses parse the same buffer used to compute the file hash. This costs a sequential read per file while retaining the benefit of avoiding most parsing and grading. Rebuilds and exports that include history revalidate the evidence.

## ADR 030 — Redact by allowing aggregate fields explicitly

A partial list of sensitive fields missed provider notes, linked billing and judge evidence. Construct a separate aggregate payload for both JSON and HTML. Include score groups, anonymous operational counts and generic comparison warnings. Suppress private pack labels. Keep the original in private storage for verification. No aggregate guarantees anonymity.
## ADR 031 — Verify extracted native packages before staging them

Use one Rust UI and the platform toolchains. Ship separate ZIPs for Apple Silicon and Intel, native Windows x64 MSVC, and Linux x86-64. Enable eframe's clipboard integration so users can paste a model ID or file path from another app. The Windows runner exposed only OpenGL 1.1. Use eframe's wgpu backend with just Direct3D 12 on Windows to support native drivers and the Windows software adapter. Keep the existing smaller OpenGL renderer on Mac and Linux. A Windows SDK resource identifies the app in Explorer. Link the Visual C++ runtime statically in the portable review builds to support clean PCs without a separate redistributable installation. This makes runtime security updates dependent on a new build. A macOS bundle wraps the same desktop binary with an icon, metadata and an ad hoc seal. Neither supplies a publisher identity. Keep installation optional.

Verify the CLI offline and read back a rendered desktop frame from the extracted archive on each native runner. This can detect packaging and startup failures that headless UI tests miss. A real user's first launch, display scaling and OS trust prompts still need manual review. Manual staging requires an existing unpublished preview for the exact commit. No public binary artifacts, tags or releases are generated by ordinary checks.

## ADR 032 — Freeze design independently of prompt generation

Generator 2 fixes the operation and level for a slot from the baseline design, with separate input streams. Rechecks use the recorded generator. Mixed Quick covers all three levels. The v1 plan fixture pins the old digest. Differences in older Fresh mixes remain visible. Exact grades stay immutable while clients derive a separate content and format explanation.

## ADR 033 — Share data by explicit selection

Use a typed manifest on the existing data pack. A fixed collection has literal Replay tasks, independent of clock seeds. This avoids presenting a copy as a new Fresh sample. Preserve rotating families, original attribution, selected IDs, digest, order and criteria in the study. A changed pack invalidates direct pairing. The local library uses exclusive file creation. An online catalog would introduce separate moderation, trust and hosting questions.

## ADR 034 — Scope credentials to operations

Use a provider-bound key outside the model, settings and capture types. Clear the desktop input on dispatch. A worker and an optional schedule can share the same in-memory buffer. The last owner zeroizes the buffer on drop. Clear the password field undo stack and retain environment fallback. An OS vault would need a separate explicit opt-in, service identity, account deletion, locked-session handling and tested Keychain, Windows Credential Manager and Secret Service backends. Version 0.3.0 provides transient entry without persistence. Never fall back to plaintext preferences.

## ADR 035 — Separate choosing a benchmark from sending requests

The desktop starts with the local snapshot list or two first-run actions. A new run asks for provider, model and benchmark. Optional controls expand in place. Hosted and loopback requests go through a separate review showing request limits, coverage, destination and billing availability. A paid schedule has its own review. Navigating away clears the temporary key and permissions.

The editor lends the reviewed plan for display and moves that same plan to the worker on capture. Rechecks use a separate editor while the independent draft stays in memory without credentials. A comparison pin alone never imports settings into the form. Results initially emphasize changed Replay grades and availability. Full evidence, method differences and analysis remain inspectable. The arrangement leaves both snapshot schemas and the shared scoring engine unchanged.

## ADR 036 — Check every screen as painted shapes

A desktop page can compile, pass its logic tests and still cut a date or cover a button. The egui toolkit returns every painted shape without opening a window. The desktop tests use this to paint each page and dialog at every supported size and to check what a reader would see: whole dates and scores, no overlapping text, a visible main action, one of seven type sizes for every text, readable contrast in both themes with and without the pointer on a control, signs that differ without color, and a keyboard focus that reaches every control and stays in view. The rules fail with the name of the screen, its size and the text. They cannot judge whether a page is clear or pleasant, so screenshots and a hand-run exercise remain part of a review.

Paint the rare states as well as the usual ones. The first set held 35 screens that ordinary use reaches. Adding 42 that it seldom reaches found overlapping columns, a note wider than its card and a form that reported a wrong setting only on the next page. Build their records with the constructors that verify a snapshot, so the tests show states that can exist and send nothing.

The default fonts of the toolkit have a single weight, which left size and color as the only ways to show importance. Bundle the variable Inter font, 843 KiB, under the SIL Open Font License 1.1 after the owner's approval. One file supplies every weight and the build adds no crate. Its license travels with the source and opens inside the application. Leave the AccessKit bridge off for now. It would add 54 packages to the lockfile for a feature nobody has tested on the three platforms. The custom controls already report the role, name and state that the bridge reads. The chosen theme stayed in memory because the shared preferences are a contract with the CLI. ADR 037 gives it a file of its own.

## ADR 037 — Keep interface settings apart and help before asking

The first people to try the desktop on Linux had to enlarge the text at every start, met an editor full of format terms and found no explanation of the screens.

**A separate file.** `interface.json` holds the size of text, theme, sidebar, first page, motion, window size and what the person has seen of the introduction. The shared `preferences.json` describes captures, refuses unknown fields and is a contract with the CLI. Adding interface values there would break older clients and mix two reasons to change. A missing or damaged interface file gives the defaults and never stops the app, and unknown fields are ignored, because nothing in it is evidence. A window writes only the values that it changed, so two open windows do not undo each other. It never holds a permission, a key or a model.

**Scale everything, not the font.** One zoom factor enlarges text, controls and spacing together, so the layout that the tests check at one size stays valid at the others. The smallest window a page supports is counted in those enlarged points. The first size comes from the height of the display, since a display with more points shows smaller letters. Someone who picks a size keeps it on every display.

**A draft is not the file.** The editor used to show the fields of the file format. A `Draft` now holds what a person writes, and turns it into a benchmark with the identifiers, version and explanations that the format needs. It reports every gap by its place instead of the first refusal of the validator. The core validates the result as before, so the file format and its digest did not change. The price is a second representation that has to be kept equal in meaning, which the tests check by opening, saving and comparing existing benchmarks.

**A tour over the real screens.** The eight steps point at a real simulated comparison and at the real form. Pictures or a separate help screen would age apart from the interface. A page calls `guide::mark` where it draws something the tour explains. Without that call the step has nothing to point at, and a test fails. The tour runs the offline example and gives back whatever was open. It grants no permission and never starts a run.

**One question before something ends.** A draft, a judgment and a schedule live in memory. Asking the window to close names everything that would end with it in one question. It floats above the page in the window itself, because a line inside a page can be scrolled out of sight. A minimized window comes back to show it. A second request counts as the answer only after the question stood for two and a half seconds without another request, which is longer than the usual delay before a held key repeats. So neither a double click on the close button nor a key held down loses anything. Rows that were pasted and not added count as part of a draft, also behind its form, and keep it from being saved without them. After a yes during a scheduled run, the window waits for the request in progress and saves its answer first. A run started by hand keeps its own rule: closing asks it to stop, and the window and an active schedule stay.

**A control is known by its name, not by its number.** The toolkit tells controls apart by counting what was drawn before them. A larger text gives the providers one more row, and a scheduled run puts a notice above the page. Either one gave the cursor to a neighbour, so the next letters were lost and Enter chose another provider. Labelled controls, choices and the panel beside a form now carry a name of their own. A test compares every control on every screen before and after such a change, and types into every text box. When a dialog closes, the cursor goes back to where it was.
