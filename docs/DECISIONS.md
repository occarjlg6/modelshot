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

The CLI or desktop process owns a monotonic timer. That clock stands still while Linux and macOS sleep, so the calendar supplies the time asleep, and a daily run stays daily. Missed slots are skipped and runs do not overlap. No service is installed. Paid schedules require an explicit finite limit. OpenRouter stop thresholds carry over across a session and fail closed on missing spending data.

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

Use a provider-bound key outside the model, settings and capture types. Clear the desktop input on dispatch. A worker and an optional schedule can share the same in-memory buffer. The last owner zeroizes the buffer on drop. Clear the password field undo stack and retain environment fallback. An OS vault would need a separate explicit opt-in, service identity, account deletion, locked-session handling and tested Keychain, Windows Credential Manager and Secret Service backends. Version 0.3.0 provides transient entry without persistence. Never fall back to plaintext preferences. ADR 044 and ADR 045 replace what this says about clearing the input and about an OS vault.

## ADR 035 — Separate choosing a benchmark from sending requests

The desktop starts with the local snapshot list or two first-run actions. A new run asks for provider, model and benchmark. Optional controls expand in place. Hosted and loopback requests go through a separate review showing request limits, coverage, destination and billing availability. A paid schedule has its own review. Navigating away clears the temporary key and permissions. ADR 044 lets the key stay.

The editor lends the reviewed plan for display and moves that same plan to the worker on capture. Rechecks use a separate editor while the independent draft stays in memory without credentials. A comparison pin alone never imports settings into the form. Results initially emphasize changed Replay grades and availability. Full evidence, method differences and analysis remain inspectable. The arrangement leaves both snapshot schemas and the shared scoring engine unchanged.

## ADR 036 — Check every screen as painted shapes

A desktop page can compile, pass its logic tests and still cut a date or cover a button. The egui toolkit returns every painted shape without opening a window. The desktop tests use this to paint each page and dialog at every supported size and to check what a reader would see: whole dates and scores, no overlapping text, a visible main action, one of seven type sizes for every text, readable contrast in both themes with and without the pointer on a control, signs that differ without color, and a keyboard focus that reaches every control and stays in view. The rules fail with the name of the screen, its size and the text. They cannot judge whether a page is clear or pleasant, so screenshots and a hand-run exercise remain part of a review.

Paint the rare states as well as the usual ones. The first set held 35 screens that ordinary use reaches. Adding 42 that it seldom reaches found overlapping columns, a note wider than its card and a form that reported a wrong setting only on the next page. Build their records with the constructors that verify a snapshot, so the tests show states that can exist and send nothing.

The default fonts of the toolkit have a single weight, which left size and color as the only ways to show importance. Bundle the variable Inter font, 843 KiB, under the SIL Open Font License 1.1 after the owner's approval. One file supplies every weight and the build adds no crate. Its license travels with the source and opens inside the application. Leave the AccessKit bridge off for now. It would add 54 packages to the lockfile, or 43 since ADR 045, for a feature nobody has tested on the three platforms. The custom controls already report the role, name and state that the bridge reads. The chosen theme stays in memory because the shared preferences are a contract with the CLI.

## ADR 037 — Keep interface settings apart and help before asking

The first people to try the desktop on Linux had to enlarge the text at every start, met an editor full of format terms and found no explanation of the screens.

**A separate file.** `interface.json` holds the size of text, theme, sidebar, first page, motion, window size and what the person has seen of the introduction. The shared `preferences.json` describes captures, refuses unknown fields and is a contract with the CLI. Adding interface values there would break older clients and mix two reasons to change. A missing or damaged interface file gives the defaults and never stops the app, and unknown fields are ignored, because nothing in it is evidence. A window writes only the values that it changed, so two open windows do not undo each other. It never holds a permission, a key or a model.

**Scale everything, not the font.** One zoom factor enlarges text, controls and spacing together, so the layout that the tests check at one size stays valid at the others. The smallest window a page supports is counted in those enlarged points. The first size is 110% on every display, as the owner asked on 2026-12-23. Before, it came from the height of the display, since a display with more points shows smaller letters. **Automatic** still does that for those who choose it, and a file from before without a chosen size opens at 110%. Someone who picks a size keeps it on every display.

**A draft is not the file.** The editor used to show the fields of the file format. A `Draft` now holds what a person writes, and turns it into a benchmark with the identifiers, version and explanations that the format needs. It reports every gap by its place instead of the first refusal of the validator. The core validates the result as before, so the file format and its digest did not change. The price is a second representation that has to be kept equal in meaning, which the tests check by opening, saving and comparing existing benchmarks.

**A tour over the real screens.** The eight steps point at a real simulated comparison and at the real form. Pictures or a separate help screen would age apart from the interface. A page calls `guide::mark` where it draws something the tour explains. Without that call the step has nothing to point at, and a test fails. The tour runs the offline example and gives back whatever was open. It grants no permission and never starts a run.

**One question before something ends.** A draft, a judgment, a run and a schedule live in memory. Asking the window to close names everything that would end with it in one question. It floats above the page in the window itself, because a line inside a page can be scrolled out of sight. A minimized window comes back to show it. A second request counts as the answer only after the question stood for two and a half seconds without another request, which is longer than the usual delay before a held key repeats. So neither a double click on the close button nor a key held down loses anything. Rows that were pasted and not added count as part of a draft, also behind its form, and keep it from being saved without them. A run in progress is named too, because a click on the cross by mistake must not cut a long or paid run. After a yes, the window waits for the request in progress, saves its answer and closes. A request can take as long as its timeout, so **Close now** leaves without that answer, and the checkpoint keeps the others.

**A control is known by its name, not by its number.** The toolkit tells controls apart by counting what was drawn before them. A larger text gives the providers one more row, and a scheduled run puts a notice above the page. Either one gave the cursor to a neighbour, so the next letters were lost and Enter chose another provider. Labelled controls, choices and the panel beside a form now carry a name of their own. A test compares every control on every screen before and after such a change, and types into every text box. When a dialog closes, the cursor goes back to where it was.

## ADR 038 — Keep saved models and profiles in a file of the desktop

Saved models and settings profiles need a place that survives a restart. `preferences.json` is a contract with the CLI, which rejects a field it does not know, so an older or newer client would lose its defaults over an entry it never reads. Write them to `saved.json` in the same personal folder, with its own version number. The schema has no field for a key, a permission, a benchmark or a result, and unknown fields are an error. Texts are checked for the credentials known to the session before they are stored.

Read the file again before each change and replace it in one step, so two open windows do not undo each other. Never write over a file that cannot be read, including one from a newer version. The owner can move it aside and start over, as with the preferences. Snapshots do not refer to an entry. Each one records the settings it used, so an edit or a deletion cannot change history. The CLI did not read the file at first. It does since [ADR 051](#adr-051--every-function-of-the-application-works-in-a-terminal), with the same types and the same checks.

## ADR 039 — Let a profile decide every setting it covers

A profile could change only the settings it names and leave the others as they were. The same profile would then give different requests depending on what the form held before. Applying a profile instead returns every setting it leaves out to its default, so its name always means the same request for a given model. Two things stay outside the rule. A system prompt in the form stays unless the profile brings its own, because dropping instructions without a word would change the experiment. The reported spending at which an OpenRouter run stops also stays, because a profile must not lift a limit on money that it cannot hold.

Saving a profile leaves the system prompt out unless its author ticks a box, since the text would travel with every later run. When a profile brings a prompt, the reader's own text comes back once that profile is left. Applying one shows what it does before any request: the limits it raises or removes, the settings the provider does not take, and a cap that reaches only part of the plan. A setting that is not taken is left out. It is never replaced by something similar. A raised limit is a notice and never an authorization. The review of a paid run still starts without permission.

The system prompt may hold private text, and the form used to carry it along when another provider was chosen. The identifier, the address and the prompt now belong to the provider they were typed for and return with it. Sending the same prompt to a second provider takes one explicit click. The seed, the benchmark and the limits stay, because a comparison between models needs them equal.

A snapshot holds what was requested and what the provider reported. The details of a result now list them under separate headings, because a provider can accept a setting and ignore it.

## ADR 040 — Name providers by initials until a logo is permitted

The owner asked for permitted provider marks. The published terms were read in December 2026, some of them only through stored copies of the pages. Anthropic, OpenAI and Ollama ask for permission or grant none for this use. The Google API terms license brand features to promote the use of an API, while the page on co-branding asks for plain text and the page on product icons asks for approval. OpenRouter offers its mark for download and forbids recoloring, without stating a license. None of this clearly allows a logo as a label in a list of providers.

Draw a neutral sign instead: the initials of the provider in the bundled typeface, or an icon for a simulation, manual answers and a compatible server. The name always stands beside the sign, and each sign differs in its letters or its shape and never only in color. The sign belongs to the endpoint that receives the prompts, so a routed model shows the router. No file from a provider ships with the application. `brands.rs` is the only place that maps a provider to its sign, so a mark can replace the initials once its owner permits it in writing.

This is a reading of public pages by the project and not legal advice.

## ADR 041 — Search one list and point at the result

Ctrl+F and Ctrl+K open the same search. Two searches with different reach would make the reader choose before knowing where something is. Pages, actions, settings, saved entries and snapshots are matched by name. The answers of the open snapshot are matched by their text, which is searched once for each query. Whole phrases come before looser matches.

The settings are a table in the source with a name, other words for the same thing and the place where each one lives. A test goes to every entry and checks that a control with that name is reached and highlighted, so the table cannot drift from the forms. A setting that the current form does not show is still listed. The search explains why it is missing and leads to the choice that would show it, and it never makes that choice.

The highlight waits until the match is in view, stays for one second and fades. It uses its own pair of colors in each theme, and the text on it keeps a contrast of at least 4.5:1. The search moves and points. It does not change a setting, contact a server or grant a permission.

## ADR 042 — Save the answer in flight when the interface fails

winit 0.30 ends the process when an X11 window disappears without a request to close it. The library asks the X server about the window and unwraps the `BadWindow` or `BadDrawable` error that comes back. This happens when another program destroys the window, for example `xdotool windowclose`. Killing the connection of the application, as `xkill` does, ends the process inside Xlib. The usual ways to close a window send `WM_DELETE_WINDOW` and are not affected.

No stored file was damaged in any of the forced losses, and every answer already synced could be recovered. One answer could be lost: the request in flight, which may already have been charged. When the interface fails during a capture, the job now asks the worker to stop, waits up to 120 seconds for the current request and lets it save the partial snapshot. The process then ends with the original error and exit code. The wait runs while the panic unwinds and not after it, because closing a broken X11 connection can end the process at once. The same rule covers any other panic of the interface during a capture.

Two things were left out. A killed connection usually ends the process before any Rust code runs. Changing that needs a call into Xlib through `unsafe` code, which this workspace forbids, and the checkpoint already covers the case. Opening a new window after the loss was also rejected, because eframe owns the event loop and the state of the graphics connection is unknown at that point. The error itself belongs to winit.

## ADR 043 — Read shared benchmarks from a plain public list

People need benchmarks before they can write good ones, and ADR 033 left open where to host shared ones. Publish a static folder: one list and one file per benchmark. The clients read it without an account, a key or an identifier. A web server of any kind can hold it, and a team can point the clients at its own folder. The pack format stays the same. A listing wraps a pack with the lines a stranger needs to decide, so neither snapshots nor existing packs change.

The list holds the SHA-256 of every file and enough facts to describe it. The client checks the file against both and then applies the checks of an imported pack. A published version never changes, and the tool that writes the list refuses a changed file. This finds a damaged or swapped file. It does not prove who wrote a benchmark, because whoever controls the address controls the list and its digests.

Read the list only when someone opens the page. A background check would contact a server on behalf of people who never asked for it. Keep the last list for use without a connection. The rules for a listing live in `modelshot-core`, which reads no files or network, so that a future server can apply exactly the same ones.

The desktop opens the report form in the browser. This turns on the `links` feature of eframe, which adds one crate, `webbrowser`. Only a click on a visible button opens a page.

Accounts, publishing from the application and ratings need a server. They are planned as a separate service that offers the same list and files.

## ADR 044 — Ask for the key beside the provider and list models on request

First-time users did not find where the key goes. New snapshot asked for a model identifier and said nothing about a key, which only appeared on the review page. Put the field right below the provider tiles, where the question arises, and keep the key for the session. ADR 034 cleared it on every dispatch and change of page. With a model list that would mean pasting it two or three times per run, and each time leaves another copy on the clipboard. The key stays bound to its provider, outside the model, settings and capture types. Consent is what must not outlive a page, and it still does not.

List models only when **Load models** or Enter in the key field is pressed. That press is the permission, so the listing needs no consent box of its own. Asking on paste would send a key that may still be incomplete or in the wrong field, and would contact a provider for someone who only looks around. The list never fills the identifier by itself and free typing always works, because a list can be incomplete and an account can have access to unlisted models. A key that begins like the key of another provider is refused before any request.

Read each documented listing API separately in `model_list.rs` instead of a common client library. Bound the pages, bytes, models and time, and follow neither redirects nor addresses in an answer. OpenAI does not say what a model is for. Sort by its name and keep the doubtful ones visible at the end, since hiding a model on a guess would leave a person without a way to find it. Do not store the list or make it evidence: it changes, and the returned model identity of each answer already belongs to the snapshot.

## ADR 045 — Keep a key in the password store only on request and only if it encrypts

ADR 034 named what an OS vault would need. The owner asked for one on two conditions: it must be off until a person chooses it, and it must be left out where it is unsafe or a nuisance. Use GNOME Keyring through the Secret Service on Linux, and Credential Manager on Windows. One marker file lists the providers with a kept key, so that the store is never opened for a person who did not ask for it. Write the marker before the key and delete it after the key, so no key can stay behind unnoticed.

GNOME Keyring stores plain text when its password is empty and reports success. This was reproduced with version 46. No interface of the Secret Service tells whether a store encrypts, so look at the files. Send a made-up value first and go on only if a file in the encrypted format of GNOME Keyring has changed and no file shows the value. A first version only searched for the value. It missed a readable keyring in another folder than the one Modelshot was started with, and it trusted every store it knew nothing about. Asking for proof turns both cases into a refusal. KWallet and KeePassXC are refused as well until somebody finds such a proof for them and tests it.

Windows gives no sign of an account without a password, where Credential Manager protects little. The guide names that condition.

Leave macOS out for now. The keychain ties an item to the designated requirement of the program that made it. Ad hoc signed builds have a new one each time, and Apple's engineers advise against relying on the keychain without a Developer ID. Offer it once the builds are signed. Until then a person there pastes the key once per session.

Say in the guide what this does not protect from. The form first said it beside the box as well, and the owner found that too long. The label of the box now names the place where the key goes, because that is what a person wants to know before ticking it. A program with the same account can read the store on both systems, by design. The comparison that matters is with what people do otherwise: a key in a shell profile is readable by the same programs and also by anyone who gets the disk.

The Linux side adds `secret-service` with 39 packages, most of them for the D-Bus client, and Windows adds three. Neither CLI nor engine depended on them until [ADR 052](#adr-052--let-the-terminal-use-the-keys-that-the-application-keeps). The alternatives were `keyring`, which brings 69 packages for the same two stores, and the C library of D-Bus, which would add a build dependency for everyone. Ordinary tests use a stand-in and never open a real store. One ignored test keeps, replaces and deletes a made-up key in the real one. The checks on Linux and Windows run it on their disposable machines, on Linux also with a keyring that has no password.

## ADR 046 — Keep one manual, and give every option an address in it

The owner asked for a complete manual, perhaps as a PDF, and for a click beside each option that opens the exact place that explains it. A PDF alone cannot do the second part. No way to open one at a given page works with the default readers of the three platforms, and a reader in front of the application hides the option the user is asking about. Text in the application alone could not be printed, sent or read on another device.

Write the manual once, as `docs/MANUAL.md`, and build it into both programs. The desktop shows it beside the page, the command line prints a section or a chapter of it, GitHub renders it, and either program writes the PDF, with links, bookmarks and a named destination for every section. The PDF is made on demand and always describes the version that is running. It takes about 1,000 lines, no new dependency and only fonts that every reader already has. Those fonts limit the text to the letters and signs of western Europe, which covers the languages planned for the interface, and a test holds the text to that.

A heading is an address, by the same rule GitHub uses. A `Topic` in `help.rs` ties a part of a page to one heading. Tests paint every screen and fail when a control has no topic, when a topic has no heading or is on no screen, when a link leads nowhere, and when the command-line chapter differs from `--help`. This is stricter than a review, because an option without an explanation looks the same as any other.

Ctrl with a click is answered before the control below sees it. It works as a plugin of the toolkit that removes the click from the input, so asking about a permission cannot give it and asking about **Capture snapshot** cannot start a run. The "?" signs are left out of the Tab order, where they would double the stops of a long form, and F1 does their work for the keyboard. Holding Ctrl outlines everything that can be asked about, since nothing else would reveal the gesture.

People do not search with the words of a heading. The search therefore takes a whole question or a message that somebody copied, leaves out the words that say nothing, and puts a section first when the title or the same words in the same order match. A test asks it twenty questions. The search of the application, **Search…**, lists up to five sections of the manual after its own results.

Opening the manual never changes the page. It stands beside it where the window has room, from about 1160 points, and covers a part of it below that or over a dialog. A draft, a typed key and a given permission stay as they were. A run in progress keeps its stop button in view at every size, so during a run and over a dialog the manual does not offer the view that takes the whole page, nor the dialog that saves the PDF.

The manual is written in English and translated like the interface (ADR 055). It is long, about 54,000 words, because the owner asked for every option in detail. Each section opens with a sentence that answers the question on its own, and the sign shows that sentence before any click.

## ADR 047 — Make one static website from the texts of the repository

The owner bought modelshot.dev and asked for one site with downloads, documentation, installation help and the marketplace, in English and five more languages. It lives in `website/` in this repository, because its documentation is the manual of the application. A change to a section and its page then belong to the same review. `docs.config.ts` says which sections of `docs/MANUAL.md` make which page. The build stops when a section has no page or a link leads nowhere, so the two cannot drift apart. Installing, updating and removing are the only guides written for the site, since a person needs them before the application is there.

Use Astro and Cloudflare Workers. Astro writes plain files and sends scripts only for the search, the copy buttons and the theme. Every page is a file except the list of benchmarks, which a small function reads from the marketplace server, with the copy of the repository behind it. The site and the marketplace server are two separate programs with two addresses, so a mistake in one cannot take the accounts of the other. There are no cookies, analytics, fonts or scripts of others, and the content policy of each page forbids them.

One command installs Modelshot on each system. Package managers would check signatures and need an account and a review for each store, and they stay possible later. The installer finds the newest release on GitHub, compares the package with its checksum before opening it, installs for the current user and changes nothing until every check has passed. The checksum comes from the same place as the package. It finds a damaged download, not a false publisher, and the pages say so. Tests run both installers against a stand-in for GitHub on Linux, macOS and Windows.

Addresses and anchors are the English ones in every language, so that a link from the application works in all of them. A page without a translation shows the English text and says so. The site never sends a visitor to another language by itself. It offers the language of the browser in one line that can be closed.

Deploying is a step of the owner. The workflow uses a token that can only change this one program in Cloudflare, because the same account holds other sites.

## ADR 050 — Give the marketplace accounts, and never ask for one to read

People want to publish and rate from the application, and that needs a server. Run it as a separate program in its own repository. It answers with the list and files of ADR 043 plus one line that says it has accounts. A client that does not know accounts still works, and a folder of files remains a complete marketplace. The desktop shows the buttons only where the list declares accounts. Choosing, reading and downloading never need one.

The server is online at `https://api.modelshot.dev/v1/` since 22 December 2026, and the programs read it unless someone names another place. Two public lists would split benchmarks, ratings and reports, so the folder in the source code no longer is one. It keeps the original benchmarks of the project and serves as an example and a fixture. The report form on GitHub goes with it, because the marketplace takes reports without an account and in private. Every installed copy remembers the address, so it belongs to a domain of the project and names the version of the interface.

Sign in with the device flow of GitHub. The desktop needs no browser of its own, no listening port and no client secret, and it never sees a password. The server asks GitHub for no permission, reads the public profile once and gives the program a session of its own. The address where people enter the code is a constant in the program. Taking it from the server would let a false one lead them elsewhere.

Keep the session in a private file beside the saved list, named after the address that gave it. ADR 034 keeps provider keys out of files because they can spend money and open other services. This session can only publish, rate and report in one marketplace. It ends after 90 days and can be ended from any computer. The desktop and the terminal share it.

Check a publication here with the rules that the server applies, so that people see every problem before they send anything. The form sends nothing until someone confirms the right to share the text and accepts the terms. A scan refuses the provider keys in use and text that looks like one.

A moderator's approval names the digest of the file that they read. Accounts are named by number in a decision, because names on GitHub change hands. Hiding something needs a written reason, and its author can read it.

Whatever the desktop does with an account works in the terminal too. A test reads the source of both and fails when one of them does not use an action of the shared service, so nobody has to remember the rule. The terminal asks for the same consent in its own way. It takes the date of the terms in place of a checkbox, because a bare flag could accept terms that have changed since a script was written. It takes the digest that `moderate read` prints in place of a page that was opened, and `--yes` in place of a second click.

Payments are left out. A snapshot embeds the whole pack, so a result that someone shares would give away a benchmark that others have paid for. Selling also changes the legal duties of whoever runs the server.

## ADR 051 — Every function of the application works in a terminal

The owner decided to keep the command line, on the condition that every function of the application works in it, now and after each change, and asked how to make sure of that. A review of every screen found 613 functions and pieces of information that make sense in a terminal. It had 165 of them, another 176 in part and 272 not at all, among them the benchmark editor, keys, saved models, the search in the answers and stopping a run in order.

Four things keep both sides together.

1. **One place for the logic.** What was written for the window and is not drawing moved to `modelshot-engine`: the benchmark being written, questions from a spreadsheet, the password store, the search in the answers, what changed between two answers, and how a stored grade is arranged for reading. Both clients show the same result of the same function, so they cannot disagree about it. The sentences about a result are the exception. The window has its own, because they are translated and lead to its buttons, and a test compares them with those of the terminal.
2. **A list that a test reads.** [`PARITY.md`](PARITY.md) names every control of the window beside the command that does the same, or the reason why only a window needs it. A test of the application paints every screen, collects every control through the accessibility tree and fails when one is not in the list, or when the list names one that is gone. A second one reads the names of all buttons in the code, because a closed menu and a button for a rare moment are on none of those screens. It found five such names that nobody had missed. A test of the command line fails when the list names a command or an option that does not exist. A new button therefore cannot be merged without a decision about the terminal.
3. **A manual with both.** Each section of the manual whose control has a command in the list ends with a line that starts with "In the terminal". The same test checks the commands in it, and fails when such a section has no such line. Sections about settings that only a window needs have none. The manual names every command. The options are in the reference, which is written by the program itself, and a test compares the file with the program.
4. **The same run from the same choices.** `same-run.json` holds defaults, a profile, a saved model and the runs that follow from them. The window and the terminal each make these runs in a test, and every setting and every question has to be the same.

The tests prove that a decision was made for every control, not that the command does it well. That stays the work of a review and of the tests of each command. A list of functions written by hand and compared with the commands was the first idea. It fails in the case that matters, because whoever forgets the command also forgets the list. Starting the application inside the CLI for each function was rejected, because a server without a screen would then need one.

Both programs now write the same defaults, saved models, benchmarks and names of kept keys, often at the same time. Every change reads the file again, changes it and replaces it in one step while it holds a lock in the data folder. Without the lock, two commands of one script lost each other's change in a test. The system releases it when a program ends, so nothing stays locked after a crash.

Purely visual things need no command: the theme, the text size, the tour, folding, zoom and the place of a panel. Their reasons are in the same list.

This settles [#04](PREVIEW_BACKLOG.md#p4--product-decision).

## ADR 052 — Let the terminal use the keys that the application keeps

A person who saved a key in the application expects `modelshot snapshot` to find it. Before, only an environment variable worked, and it is the weaker place: other programs of the same account can read it, and it often ends in a file of the shell. The conditions of [ADR 045](#adr-045--keep-a-key-in-the-password-store-only-on-request-and-only-if-it-encrypts) stay as they are. The same function saves the key, with the same proof that the store encrypts, and refuses in the same cases.

The environment variable comes first, then the saved key. A script that sets a variable means it, and a surprise in the other direction could charge the wrong account. Every run says where the key came from and never shows a part of it. A key is typed without an echo or read from standard input. It is never an argument, because arguments are visible to other users and stay in the history of the shell. A saved key does not give permission to send anything: `--allow-remote` is still needed for every run.

The tests of the commands block the way to the password store, so that no test can touch the keys of whoever runs it.

The CLI gains four dependencies. `rpassword` turns off the echo on the three systems. `zeroize`, which was in the tree already, wipes a key from the memory of the program as soon as nothing needs it. `ctrlc` catches Ctrl+C, so that a run stops after the request in progress and saves the answers that are already paid for. A second Ctrl+C ends the program at once. `rustix`, which was in the tree already, tells on Linux and macOS that the program that read the output, such as a pager, is gone. That stops a run as the first Ctrl+C does, because nobody sees what the next request would cost. On Linux the CLI also calls `nix`, which `ctrlc` brings with it. `nohup` switches off the signal of a closed terminal, and `ctrlc` then listens to no signal at all. Modelshot blocks that one signal first, so Ctrl+C and `kill` still save the answers. The parts that listen to the system need unsafe code, which this workspace forbids in its own crates.

## ADR 053 — Name a snapshot as a person would

The application shows a list and a person clicks. In a terminal the same choice took a path of eighty characters. A command that takes a snapshot now also takes the first characters of its ID, `latest` or `baseline`. A name that fits two snapshots is an error that lists both, and a file of that name in the current folder wins over a snapshot in the history, so that a script never means another file than the one it names. A benchmark of the personal list is named in the same way. Its name as it was saved goes first, and other capitals count only when no benchmark is spelled like that, so a file from somebody else does not answer to a name in other capitals that was there before. One with the very same name can, when its version is higher, because `NAME` alone is the highest version. `benchmark add` and `marketplace get` then say what the name means from now on and how to call the earlier one.

After `--keep-both`, two different benchmarks can share a name and a version. That name means neither of them. It is an error that lists both files, and only the path of a file leads to one of them. The program says so when the second one is added, and it uses the path in every command that it prints. Nothing depends on the time of a file. That was the first rule, and it chose an old version after the data folder was copied to another computer. Later it still decided between two of the same version, so a copy of the folder could ask other questions than the folder itself.

## ADR 054 — Say first what changed, and keep the tables for whoever asks

Newcomers repeated a run in the terminal and got 60 to 130 lines. The two that answered their question stood in the middle of tests, intervals and unchanged answers. `modelshot compare`, and the comparison after `modelshot recheck`, now say which two snapshots they compare, what changed, how sure that is and which command shows it. All notes and warnings, one line for Replay and one for Fresh with their graded coverage, and the answers that changed follow. A warning or a gap is never left out, because the short form would then say more than is known.

Everything else is behind `--details`, and the last line says so: the score and the tests of every category, how each run went, the settings that differ, the Fresh operations and the answers that stayed the same. `inspect` still shows all evidence, since that is what it is for. Making the long form the default and adding an option for a short one was rejected, because the people who need the short one do not know the options. A script that reads the scores by category from the text has to add `--details`. A report as JSON serves it better.

For the same reason a snapshot takes one line in `modelshot history`, with the start of its ID first. The path is in `inspect` and in `--json`. The first run of a model is called **First run** there. Files and JSON still record it as `Baseline`, but for people that word now means the snapshot they pinned.

## ADR 055 — Keep English in the code and translate at the screen

The owner asked for the application in English, Spanish, French, German, Portuguese and Italian, with English as the default. A benchmark must not change with the language of the person who looks at it. A prompt in Spanish would measure something else, and two snapshots could not be compared.

Only the desktop depends on `modelshot-lang`. The crates that ask models, grade answers and write files cannot ask for the language, and a test keeps it that way. Prompts, grades, snapshots, exports and the command line are therefore the same everywhere. Their messages are English and are recognized by their words when the desktop shows them.

The English text in the code is the key of its translations. Keys with invented names were the alternative. They make the code harder to read, and a changed sentence would keep its old translation. Here a changed sentence has none until somebody translates it again, so an outdated permission can never be read in another language. A test names every text without a translation, every text that nobody marked and every translation that lost a value, a name or its period. Another one paints every screen in every language, at every size of the window, and fails when a text is cut, covered or still in English.

The files are plain JSON and the crate is about 900 lines. An established format such as Fluent was considered. It solves plurals and genders that these six languages do not need here, and it would bring a syntax of its own and several dependencies.

The application starts in English and never takes the language of the system, because the owner decided so. The welcome page names all six languages by the word that their speakers use, and the settings hold the choice. A number that is read follows the language. One that is typed or sent keeps its period.

The words for snapshot, baseline and other terms of the product stand in `docs/glossary/`. They were chosen before the texts were translated, so one thing has one name on every screen and in the manual.

## ADR 056 — Share a result as an image that stands on its own

The owner expects many readers of Reddit among the users and asked for a button that makes an image for a post, with a copy to the clipboard if that is possible. An image travels without the page around it. It is cropped, saved and posted again, so whatever a reader needs to judge the number has to be inside.

**What it says.** `share.rs` in the engine lists everything that may be in the image, and both clients use it: the model, the scores with the number of graded answers, one sign for every answer, in a comparison for every repeated one, the change with its 95% interval, the benchmark, the attempts, who graded, the provider with its settings, what else changed between two runs, the version, the day and the address of the project. Nothing in this list can be switched off. The title follows the exact test, so a change that chance explains well reads **No clear difference** even when the number moved a lot. The score of one snapshot with ungraded answers is shown as the range in which it lies. A comparison uses only the answers graded alike in both runs and gives their number. If another AI judge or another person graded the second run, the image says so without a name, because a score can move with the grader alone. A snapshot and its regraded copy make no comparison, since the model answered only once. The day of a regraded or reviewed snapshot is the day of its grades, and the image calls it that. Simulated answers carry a tag beside the name of the model, where a crop cannot lose it.

**What it never says.** Questions, answers, the system prompt, addresses, folders, seeds and costs have no way into the image. Some servers name a model by the path of its file, so only the name of the file is shown. The name of a benchmark goes in by itself only when everybody can know it, which means the example and what the marketplace of this project offers, compared by fingerprint with the last list that this computer read. The terms and the notes in the file decide nothing, because anybody can type them. Any other one is **A custom benchmark, name not shown** until the owner ticks a box, and its categories, which could give its subject away, are left out in either case. A name or a setting that looks like a key stops the image.

**Copy, save or text.** The dialog shows the image as it will be, in light or dark, with three actions. Copying comes first, because that is what people do with a result. Saving stands beside it, because not every website takes a pasted image and not every system has a clipboard for one. The text says the same in words for readers who cannot see the image. Buttons for single networks were rejected. They would open a page with the address of a result, and Modelshot has no server that could hold one. Nothing is uploaded, and the dialog says so.

**Drawing it.** The image is drawn by a small crate of its own, `modelshot-card`, and not taken from the window. A screenshot would depend on the size of the window and on a graphics driver, and a terminal has neither. The crate uses `vello_cpu`, `skrifa`, `harfrust` and `png`. The toolkit of the desktop already brought all four, so the lock file gained no package. The command line had none of them and grows by them. The fonts moved there from the desktop, so both programs carry one copy each. `arboard`, which the toolkit uses too, is called directly, because the toolkit only writes a failure to the log and people have to know about it.

**Shape.** The image is 1,920 pixels wide and about as high as it is wide. No text is smaller than 30 units of 1,200, which are about 10 points where a phone shows the image across its whole screen. A name that is too long for a line takes up to three, because names of models often differ at their end. It is in English in every language of the application, like the reports, since the readers of a post are not the person who made it.

On Linux the program that copied an image hands it over each time it is pasted. The window therefore keeps the clipboard open and asks people to paste before they close it, and `modelshot share --copy` leaves a small process behind that ends when something else is copied.

**Added after the first use with a real model.** The owner shared a run of `gpt-oss:20b` with 11 of 12 answers right and asked whether the image was useful. It had a date and no time, one name for weights that Ollama can replace under that name, a cross for an answer that was right apart from its spaces, and "up to 5,530 tokens", which nobody could place. Four things changed.

1. The time stands beside the date, in UTC. Two runs on one day say the day once.
2. **Reported model version** has the first twelve digits of the digest, as `ollama list` shows them, and the quantization. Snapshots keep the quantization from now on. Other servers report a name, and it is shown when it is not the requested one. Nothing is derived from the name that was asked for. A file name loses its folders, as in the title, and a name that holds an address or a path is left out, because nobody typed it. With two different versions the line shows both, and the sentence about what changed does not repeat it.
3. Below the title stands how many more answers were right in the wrong format, and a comparison gives the count of both runs, for the answers that it compares and apart from them for the new questions. The count is the one of [ADR 062](#adr-062--count-right-answers-in-the-wrong-format-beside-the-strict-score). The score and the signs stay strict.
4. The setting is called **output limit**.

Tokens per second stay out, because they depend on the computer and not on the model.

## ADR 057 — Read shortcuts by character, with the digits by place

The owner asked for a button and a shortcut that collapse the sidebar, and for shortcuts that work on every keyboard. Ctrl+B and Command+B were chosen because VS Code uses them for the same thing and B is a letter key in every Latin layout. The button writes the setting that was already there, so there is one choice and it is kept. When fewer than 940 points are left, not counting the manual beside the page, there is no room for the names. The button is absent then. The shortcut can only ask for the names there, so it chooses **Automatic** and says what is needed. Both work during a run, because the sidebar is on the screen then as well.

**Why not one rule.** A shortcut by place alone, as games use it, would put Ctrl+K on another letter in Dvorak and Ctrl+Z on Y in Germany, against every other program. By character alone, Ctrl+4 did not exist in France, where that key types an apostrophe, and Ctrl+1 enlarged the text in Czechia, where it types a plus. So the character decides. The toolkit already takes the place on a US keyboard for a character that it does not know, such as a Cyrillic letter. `keyboard.rs` adds two rules before anything reads the input: the keys 0 to 4 without Shift are digits whatever they type, and with Ctrl a period at the place of the US slash is a slash, because Cyrillic keyboards have both printed there. Ctrl with Alt and a character triggers nothing, since that is how Windows reports AltGr.

**How it was checked.** A test presses every shortcut on 54 layouts from xkeyboard-config, by the character and by the printed digit, and the signs of the numeric keypad. The same rules were compared with the 589 layouts and variants of that collection. Before, a shortcut did not answer to its printed key in 86 of them. In 37 one still does not, nearly always because of a conflict: where one key has a digit and `+`, `-`, `/` or `,`, the digit wins, and the sign needs another key or the numeric keypad. That concerns Czech, Slovak, Thai and Amharic keyboards and some rare variants. A new shortcut goes into the list `SHORTCUTS` of that test.

## ADR 058 — Tell a change of the model from a change of the grading

Two reviews by other AI models, which the owner asked for in December 2026, found comparisons that blamed the model for what a grader did. Answers were paired when their method was the same, and a method is only `deterministic`, `ai` or `human`. Another judge model or another person moved the score without a word about it. A snapshot and its reviewed copy looked like two runs, with an exact test for answers that the model gave once.

1. **The same answers are one observation.** A review, a judgment or a regrade makes a snapshot with the model, the plan and the answers of its source. Compared with that source it shows both scores and every grade that moved, under the title **The same answers, graded again**. It has no exact test, no interval and no material change, and `--fail-on-regression` is inconclusive. Refusing the comparison was considered. It is the natural way to see what a second grader changed, so it stays. Two runs that happen to give equal answers are still two runs, because neither of them is a copy.
2. **Who graded belongs to the comparison.** Another judge, other settings of the judge or another name under a review becomes a warning, and the list of what changed names it. The pairs stay in the score. Leaving them out would empty the comparison of written answers for whoever moves to a newer judge.
3. **Another method is no lower score.** An answer that a rule graded before and a person now has its own sign in the answer map, **Grading method changed**. It never counts as lower or higher.

Every score that does not rest on all planned answers says on how many it rests. With several attempts per question it counts attempts, because a question that lost some of its attempts still looks complete when questions are counted. A redacted report now names what changed between the runs, such as the model or the system prompt, and gives no value. Without the name, a score that fell after a change of the settings read like a worse model.

## ADR 059 — Keep an answer that was paid for

An answer can have cost money, and nobody can ask for the same one again. The same reviews found ways to lose one that had already arrived.

- **What stands beside an answer never costs the answer.** An identity field that a server fills with more than the 512 bytes of the format is dropped, and the answer stays. An empty refusal is no refusal.
- **A run ends before its file is full.** Before each request the checkpoint must have room for the longest answer with its grade and for a line about every question that is left. If it has none, nothing more is sent, and the answers that had arrived are saved. A higher limit would only move the end, and every reader has to hold a whole snapshot in memory.
- **Long output is cut and not refused.** The sandbox keeps the first 16 KiB of what a program prints and of what the compiler says. A program that prints more fails its test, because no right answer is that long. A long message of the compiler changes no grade. Before, both left the program without a grade, and the reason named a sandbox that was fine.

A row of the history index is bound to its own summary as well as to its file, which completes [ADR 029](#adr-029--hash-each-source-file-when-listing-history). A damaged score is made again from the snapshot instead of drawing a drop that never happened.

## ADR 060 — Show how a shared benchmark is received without calling it good

The owner found the marketplace condensed and asked for the author, the date and charts of the latest downloads, to see at a glance which benchmarks are worth a look. A page of npm came with the request, for the kind of information and not for its style.

**Rows and not cards.** Three designs were drawn with the real list and with an imagined one three months later: rows, cards and a list beside a reading pane. Rows won in the app, because numbers in one column can be compared by eye and a card puts them in different places. The website keeps its cards, where a visitor reads one after another. Both show the same numbers with the same rules.

**One scale for the list.** Every small chart with a scale of its own would make 3 downloads look like 3,000. All rows share one scale, which stands above the column. It follows the usual day of the most popular benchmarks, because the first day of a single one would flatten all others. A bar beyond the scale has a gap, and the highest one has its number. The scale never ends below 20, so the first downloads of a benchmark stay small. There is no trend line, no percentage and no arrow, because a few days do not make a trend. The page of a benchmark has a scale of its own with its numbers.

**Three kinds of nothing.** A day before a benchmark was published is a dot, a day without a download is only the line, and a marketplace that does not count days has no chart. The difference is in the shape and not in the color.

**Grey and not green.** Green means a good result in the scores of Modelshot. Downloads only say that somebody took a benchmark, so the bars and the average are grey, and no order is called the best. The tiles of the questions use the green of the brand, because their fill shows the difficulty and not a result, and the stars of a single rating keep the accent color. An average needs at least 5 ratings. Below that a single five would stand above everything else, so those benchmarks come last in the order by rating.

**Only sums.** The server counts downloads by benchmark and day. It keeps no address, account or time for them, and the first count was written from the totals that it already had.

## ADR 061 — Read the final answer of a reply and do not guess

Short answers were checked with the rules of BBEH v1, which look for `The answer is:` written exactly like that. Both reviews by other AI models found right answers that got no credit. Of 15 usual ways to write the answer 42, the rule refused 11, among them `**Answer:** 42` and the number on the line below the colon. The same model would lose points after an update that only changed its style, and Modelshot would report a loss.

1. **A second rule stands beside the first.** A snapshot is graded again whenever it is opened, so the first rule cannot be corrected in place. `short_v1` grades new benchmarks and new versions of old ones. `bbeh_v1` stays for the packs and snapshots that have it, and for the BBEH selection, whose rules belong to that collection. The program names it **Short answer (BBEH v1)** and says when a new version changes the rule.
2. **Form costs nothing.** The reader takes what a reply announces as its answer, in the six languages of the application, in bold, in LaTeX, in a tag, in a small JSON object or on the next line. Without an announcement the answer has to stand alone on the first or the last line, or in a sentence that has nothing else, such as `So it is 42.` Numbers are compared by their exact value, so `85` equals `85.0`, `1/4` and `25%` equal `0.25`, and two long numbers that differ in the last digit are different. A rounded value is another one, so `0.33` is not `1/3`, but `1/3 ≈ 0.33` holds the answer. Numbers in words count up to twenty. Models write what their language writes, so a reply of `1.234` or `1,234` is right for 1234 and for 1.234. `8:30` equals `08:30`, and a list may have `and` before its last item or one item on each line. Dates and times are compared by their value: `March 15, 2024` equals `15 March 2024`, and `8:30 PM` equals `20:30`. A weekday beside a date counts if the calendar confirms it. `5/4/2024` can be in April or in May, so it is compared as text. The name of a month or a day alone is a word and not a date. LaTeX keeps its groups, so `\frac{x+1}{2}` is `(x+1)/2` and not `x+1/2`. A reason after the answer is left out.
3. **What a reply leaves open earns nothing.** Two answers, an answer that is taken back and a list of options get no credit, because to choose the right one would be a guess in favor of the model. All that a reply says after its answer is read. A sentence that only calls the answer wrong, or has nothing but another value, as in `So it is 43.`, counts against it. Another value in a longer sentence does not, because explanations are full of them. Words such as `Actually`, `Wait` and `Sorry` change that. After them another value or name takes the credit away, as in `Wait, Ana was not in the room. It was Ben.`, unless the reply comes back to its answer. A list is one value, so `It is Ana, Ben and Eva.` corrects `Ana, Ben`. An answer that the reply denies is none. One under a condition, as in `If you count both days, the answer is 43`, or named as a wrong one counts only if the reply has no other. An accent and another word are parts of the answer. What a reasoning model thinks between its tags is not read.
4. **The question says which units and options count.** Without the question, 87 right answers of the free models named below earned nothing, because they had the unit that the question asked for or the text of an option in place of its letter. So the rule reads the question too. After `How many minutes does it take?` a number counts with that unit and without it. If the question asks for a unit, no other one counts. `20` is `20%` only if it asks for a percentage. If it names none, the reference decides. Its unit is part of the answer, and the same amount in another unit counts, such as `1 hour 25 minutes` for `85 minutes` and `1.5 kW` for `1500 W`. A reference without a unit leaves it to the reply, so `8849 m` counts for 8849 after `How tall is Mount Everest?`. It must not contradict a unit that the question uses: after kilometres `75 mph` is another speed, and after euros `$6` is another price. Whether it fits otherwise is not checked, so `12 m` counts for an area of 12. An author who wants this checked writes the unit in the reference. A unit that the question only mentions decides nothing: after `Gold is sold in bars. How much does it cost?` both `85 bars` and `$85` count for 85, and so does `$85` after `What is the total amount of money?` The output of a program has one form only, and `5 meters` earns nothing for `5m`. The rule knows about 150 units by their symbols and by their names in the six languages, with prefixes such as kilo and micro. Capital letters count in symbols, because `5 mW` is not `5 MW`. A megabyte has 1000 or 1024 kilobytes, so amounts of data are not converted. In a question with a list of options, the label or the text of the right one is enough, and a label beside the text of another option is wrong. What the reply says of the options after its answer depends on the question as well. `C. Actually, it is the shark.` earns nothing if the shark is A. `A is false` explains the choice of another option, unless the question asks for what is false. `No, it has gills` repeats the answer if that option says `No`. Notes on the other options below an answer, such as `B) Tuna: a fish`, explain it, and the same options without notes only repeat the question. The editor says when an answer fails only because the question does not name its unit.
5. **The question also says what a sentence and a form are worth.** A sentence that repeats the question holds one answer, so `The capital of France is Paris.` counts for `Paris` and `The trip took 85 minutes.` for `85 minutes`. Every other word has to come from the question or be a form of one of its words, so `The capital of Italy is Paris.` earns nothing. The words need the order of the question too, because `Tom beat Kim.` is not `Kim beat Tom.` What the question names already is not taken for the answer: after `Who beat Ben?` the answer of `Ben was beaten by Ana.` is Ana. If the question asks for a form, as in `Use the form HH:MM.`, only that form counts. After `in millions` `68 million` is 68. An article and a small word such as `in` or `on` before an answer can be missing, but two different ones differ: `kitchen` counts for `in the kitchen`, and `on the table` not for `under the table`. The output of a program, a version and a code such as 007 are compared as text, so `42.0` is not `42` there, `3.1` is not `3.10` and `yes` is not `Yes`. The solutions of one equation can be in any order, and each one of a system belongs to its unknown.
6. **The reader does not know the reference.** It first finds the answer and then compares it. A search for the expected text would also find it in `The answer is not 42`.
7. **A new benchmark needs answers that can be matched.** Several lines, more than 500 characters, nothing but marks, or `1,234`, which can mean two numbers, are refused before a benchmark is saved. In a reference, a point always stands before the decimals. A saved plan does not repeat this check, so it can become stricter without closing older snapshots.

**What was left out.** A JSON Schema sent to the provider would fix the form of the reply and not its value. Each provider applies schemas in its own way and changes that without notice, so a comparison over time could blame the model for it. Some right answers still earn nothing: a number above twenty in words, a translation, `1:25` for `85 minutes`, `Python 3.10` for the version `3.10`, an answer such as `not Lyon but Paris`, and a number without its unit if the question does not name it. A sentence with a word that the question does not have earns nothing either, such as `The thief is Carla.` after `Who took the ring?`, because the reader cannot tell which of its words are the answer. The line that the editor adds to a question avoids most of these. The other way round, a reference without a unit takes the number with any unit that the question does not contradict, so `2 tonnes` counts for `2` where the author meant grams. A contradiction with words that the rule does not know keeps the credit, as in `B. The largest is Venus.` where B is Jupiter. Explanations have the same form.

**How it was checked.** `tests/short/` holds 3,240 replies with a reference, 2,023 that count and 1,217 that do not, and 10,309 more to 3,393 questions. The first version of the rule passed its own 978. Then three testers who had not written it tried about 560 others and found faults of both kinds: only the first line of a list was read, corrections without a word such as `Actually` were overlooked, and usual sentences around an answer cost the credit. The rule was corrected before any release had it. It was then tried with 370 more replies in six languages, which were written before the rule read any of them. They led to 32 more corrections. A last group showed that a model can also take its answer back in whole sentences, such as `Sorry, I forgot the driver. That makes 43.` Fourteen of those replies still got credit then.

Then five free models answered questions that were written for this, 662 times. Their explanations showed what no tester had thought of. `The total must be 180°` took the credit from 90, and `Why other answers are wrong:` was read as the final answer. 589 of the replies counted after these corrections. Of 95 to questions that asked for a last line `The answer is: …`, 91 count, and the other four say `green` where the question was in Portuguese. Most of the rest were whole sentences, such as `Ana came second.`, to questions that asked for no form. About 4,900 replies to other questions about units and options, most of them made by a program, led to nine more corrections. Another program wrote 163,000 replies in six languages that say something of the options after the answer or below it. Of 29,792 right answers above notes on the other options, 3,176 had earned nothing, and all of them count now.

One of the testers then asked `How many gigabytes…?` and got no credit for `12 GB`, because the rule knew few units and hardly any symbols. Of 2,401 right replies with 80 units, by name and by symbol in six languages, 1,460 earned nothing. All but one count now, the one to `What is the value (s)?`. Another 188 replies to questions with words that are only sometimes units, such as a person called Kelvin or the way `from A to B`, led to 12 more corrections. The next tester wrote 794 replies that only look right, such as `3000 Go` to `Combien de Mo font 3 Go ?` and `90 °C` for a right angle, and found four more faults. The study of them showed a larger gap. Of 66 usual questions that name no unit and have a reference without one, 46 gave no credit to the right number with its unit.

Before the release could fix the rule, the replies that still earned nothing were studied once more. They were sentences that repeat the question, dates and times in another form, and small words before the answer. Now 646 of the 662 replies of real models count. Two of the other 16 are wrong, eight are in another language than the reference, and six have a form that the rule does not read, such as `enost` for `e, n, o, s, t`. A false answer was then put into the same replies 1,570 times, and none of them gets credit. One more tester found two replies that got credit although they ended in another value, such as `10 days.` before `So the snail needs 8 days.`, and `3 A` for the program output `3 a`. None of the three counts now.

The last test was the largest. The same tester wrote 11,768 replies about sentences, small words, amounts, dates and times without seeing the rule, and compared it with the one before it. The first version that read whole sentences gave credit to 1,159 wrong replies which the earlier rule refused, because it accepted the words of the question in any order and overlooked notes behind the answer. It was held back and written again. Now 217 wrong replies get credit, where the earlier rule had 625, and 1,003 right ones get none, where it had 2,158. Another 2,039 replies about numbers, which the author of the rule had not seen, gave 6 wrong credits instead of 23 and one fault to correct: `x = 1, y = 3` counted for `x = 3, y = 1`. Real questions and replies with random changes, more than a million of them, then showed two texts that stopped the program: a space of three bytes in a question and an enormous number as the answer to a question about a time. Both are read now, and a test covers them.

Before the release, 1,209 public questions of GSM8K showed one more fault. `$85` earned nothing for 85 in 21 of about 310 questions about money, because of `amount of` or of a unit in another sentence. 18,135 replies to these questions were graded with both versions of the rule. 44 differ, and all of them are right answers that count now. None of the 11,768 replies above changed its grade.

A second test found three more of these questions. In them a condition (`If the number of juniors is 40, how much does the company pay?`) or an earlier sentence (`They need to know how many gallons fit.`) counts something else than the price that the question asks for. The rule now leaves out such conditions and sentences if the question asks for a price. It does so only if the verb or the noun of the question is about money: `How much does the tank that costs $5 hold?` asks for no price. A second tester wrote 5,594 questions that ask for something else and name money. The first version misread more than 1,000 of them. Now 12 unusual ones are left, such as `How much was he paid for?` and `What is the cost in time?`. An earlier sentence that tells how to answer, such as `Give the answer in cents.`, still decides. `85 gallons` no longer counts for such a price. A price without its zero, such as `$.50`, now has its unit, so `€12` earns nothing after it for 12 dollars. Of 432,913 replies 19 changed their grade: 11 right answers count now, and 8 with a wrong unit no longer do.

Every reference of the shared benchmarks and of the BBEH selection was written in 46 ways. The new rule gives credit to all 6,532 replies and the first one to 2,840. Nothing that the first rule accepted there is refused now. A program then made 228,456 wrong replies from the same references, with other digits, missing items, typing errors and corrections. 3,177 of them get credit, and it was 5,885 before the corrections that the replies in six languages led to. 1,224 give the same value in another form, such as `8:30` for `08:30`, `0%` for `0` and `60 2` for `60, 2`. Most of the rest have the right answer and beside it a line that means nothing, such as `none`. What `short_v1` reads and accepts is fixed by those tables. A correction needs a third rule.

## ADR 062 — Count right answers in the wrong format beside the strict score

In a run with a real model, all five final answers that lost points were right. They stood in bold type or at the end of an explanation. The score said that they were wrong, and only somebody who opened each answer could see why.

The owner chose to keep the score strict and to show the format beside it. A tolerant score was considered. It would hide that a model ignores part of the question, and it would make older snapshots score higher than before. Asking providers for structured output was considered as well. It guarantees the wrapper and not the value, and each provider applies it differently.

1. **One reader finds the final answer.** The diagnostic uses the reader of short answers (`modelshot_bench::short`), so an answer is found in the same way everywhere. The reader does not see the reference. What it finds is then compared by the form that the built-in question asks for: an exact number, a vector, an ordering of letters or an object with the requested keys. Other signs between the letters of an ordering, as in `NM O EJ` for `NMOEJ`, and a vector without its brackets change nothing, because such a text can be read in one way only. If a reply does not announce its answer, the values at its start and at its end have to agree. A step on the way, such as `9 × 14 = 126`, is no answer.
2. **What is not certain never counts as right.** "42 or 43", "not 42", "42 milliseconds", an answer that is taken back, a reply that begins and ends with different values and one without an answer are **unclear**. They have a count of their own, so nobody has to guess how far the first number can be wrong. A benchmark from a file does not say which form an exact text has. A mismatch there stays unverified and is not counted.
3. **Nothing is stored.** Both counts are derived when a snapshot is read. Grades, checksums and older files stay as they were, and a better reader improves older snapshots too. The rows of the history index hold the counts, so their stamp has a new version.

The count stands below the score of each track, in the comparison for both runs, and in the terminal, the report and the table by skill for each category.

## ADR 063 — Look at the data folder instead of asking the system

The owner downloaded a benchmark in a terminal beside the open window, and the Benchmarks page still said that there were none. The window read its lists at the start and after its own changes only. The manual asked people to press **Refresh** or **Rebuild index**.

1. **A thread looks twice a second.** It reads the names, sizes and times in `benchmarks` and `snapshots` and those of `saved.json`, and wakes the window only when something differs. It opens no file except the ID of the baseline and the checkpoints of runs, to ask whether somebody still writes them. On Linux, a look at a thousand snapshots took one millisecond. The crate `notify` would report changes without looking, but it brings one mechanism for each system, some of which stay silent on shared folders, and it still needs a full look after an overflow.
2. **A change counts when two looks agree.** A file that is still being written is no news, so no list shows half a benchmark as damaged. A list is therefore about one second behind.
3. **The same thread reads the snapshots.** Every file is read whole, to compare it with its checksum in the index. A thousand snapshots took 70 milliseconds, and the window must not stand still for that. What it read on its own is newer than an earlier look, which is then left aside.
4. **Lists follow, and forms do not.** Benchmarks, snapshots, the baseline, saved models and profiles are replaced. A form that repeats the baseline keeps the one it shows until somebody leaves it, and so does the result of a run from it. The defaults of a form, keys and the account of a marketplace stay as they were, because a form that changes under the hands of a person can send something else than that person read. News waits while the search or another list is open, where Enter takes the row that is lit.
5. **The index is written in one short step.** Two open windows now read the same folder at the same moment. A window that kept the index while it read all the files shut the other one out, which then said that the index was unavailable.

The file dialog had a problem of its own on Windows. It listed "Application Data", a link for programs of Windows XP that nobody may open. Windows marks the link as hidden, but the dialog looked at the folder behind it. The dialog now leaves out what Windows marks as hidden and as part of the system, as File Explorer does.

The dialog also resolved every path before it used it. On Windows, that waits for each drive, also for a server that is gone, and turns a network drive into a name that nobody can paste. Modelshot switches this off there and completes a path on its own: `C:` alone means the folder where the program was started, and people who press it want the drive. On Linux, the list of devices names this computer and what is mounted under `/media`, `/run/media` and `/mnt`, instead of one entry for each mount point. Folders that WSL and container tools mount for themselves are left out.

## ADR 064 — License the repository under Apache 2.0

The repository was public without a license, so nobody had permission to use, change or pass on the code. The owner chose the Apache License 2.0 on 2026-12-23. MIT, AGPL and the Functional Source License were considered. MIT is shorter and does not mention patents. AGPL would make a hosted copy publish its changes, and many companies do not accept it. The Functional Source License is not open source until two years after each version.

1. **One license for the code.** It covers the application, the command line, the website and the documentation. Every crate declares it. A contribution is under the same terms, as section 5 of the license says, and there is no contributor agreement.
2. **Third-party material and the shared benchmarks keep their terms.** The license section of the [README](../README.md#license) lists them, because it makes the grant. `NOTICE` only carries the attributions that a copy has to keep. The owner's benchmarks stay under CC BY 4.0. The examples `dispatch.json` and `human-review.json` and the built-in generators are under Apache 2.0 like the code.
3. **A package carries its licenses.** `scripts/package.py` stops without `LICENSE` or `NOTICE`. The notices of the dependencies include the material that no crate names, and the terms that a crate keeps inside a source file.
4. **The marketplace server stays private.** It is another repository, and this license does not reach it.

[ADR 068](#adr-068--license-the-repository-under-agpl-30) changed the license later on the same day. Points 2 to 4 still apply, with the new license in place of the old one. `NOTICE` now also holds additional permissions and the term about trademarks. Published versions stay under Apache 2.0. Later ones can have other terms. The files of the logo are under the license too. The name and the logo as trademarks are not, as section 6 of Apache 2.0 says and `NOTICE` says now. This decision replaces the sentence of ADR 019 that a package implies no license grant.

## ADR 065 — Keep an unsaved benchmark when macOS ends the application

Closing the window asks before an unsaved benchmark is lost. That question cannot always be asked. On a Mac, Cmd+Q and **Quit** in the menu end the application at once, and so does signing out. The library that opens the window gives no chance to refuse. A person who had written questions for an hour lost them with one shortcut.

So the application writes the benchmark to `unsaved-benchmark.json` in the data folder when it ends without an answer to the question. The file holds what was written, with the IDs, the questions that are not ticked and text that was pasted but not added. Questions that were taken out are not in it. The next start without a file opens it in the editor, says what happened and removes the file. A start with a file says that a benchmark waits. The benchmark still counts as unsaved. A file that cannot be read is renamed to `unreadable-benchmark.json` and never deleted, because a newer version may have written it. An entry that this version does not know counts as unreadable.

Windows and Linux give a window no such moment when someone signs out or a program ends it, so there the benchmark is lost.

An autosave while writing was considered. It would write to the data folder all the time, and it would need rules for two windows that edit at the same time. Written reviews and reports for the marketplace are not kept, because they are short and belong to an account or a snapshot that may be gone.

## ADR 066 — Ask Ollama for the context that a question needs

The built-in benchmarks have questions about long texts. Ollama gives a model a context of 4,096 tokens on most computers. With a real Ollama, both long questions of **Quick** failed with one model, and another model got only a part of a long text, without any sign of it. The score then said something about the setting of the server and nothing about the model.

1. **A question is never shortened.** Each request says `truncate: false` and `shift: false`. A question that does not fit is refused and stays without a grade. Ollama 0.40.25 does so. A version that does not know these settings still shortens it.
2. **Modelshot asks for enough context.** Ollama has no way to count tokens beforehand, so Modelshot estimates them on the safe side, adds the output cap, and sends `num_ctx` when the sum is above 2,048. The estimate is too low for some texts that are not made of words. Ollama refuses such a question before the model reads it, and Modelshot asks again with twice the context. An answer that Ollama cut off because the context was full is asked for again as well. The limit was the estimate of Modelshot, not the model, and with the same settings the same question would otherwise fail in every run.
3. **The context changes as seldom as possible.** Every change loads the model again, which can take many seconds. So every question names the context that the model already has, also the short ones, and the value only grows during a run.
4. **A long question costs no other.** More context takes more memory. A computer that has too little answers with a server error. A context that the server could not load is not kept, and such an error does not count toward the three failures that stop a run, once the model has answered another question.
5. **The reason has a name.** A reply that says that the question is too long is recorded as `context_length_exceeded`, for every provider. Such a failure does not count toward the three either.

The context of a compatible server is fixed when that server starts, so there Modelshot can only say what is wrong. The value is not recorded as a setting. It changes neither the questions nor the sampling settings, and a snapshot never said which context a server had chosen. A few models read a text differently once their context is longer than the one they were first made for, and there a longer context can change an answer. Snapshots of Ollama from earlier development builds may hold answers to shortened questions.

## ADR 067 — Go back and forward by watching the screen

The owner asked for a local history like the one of a web page: back to the previous screen, also with the button at the side of the mouse, and forward again, without filling the window.

**What counts as a step.** A different page, snapshot, comparison, tab, benchmark draft, shared benchmark or section of the manual. A filter, an answer, a search or the scroll position is not, or going back would take a press for every answer that was read. They are kept with their step and come back with it.

**Why the history watches.** `visits.rs` compares the screen with the last step at the end of each frame. No page says that it was left. A new page is covered without a line of its own, and there is no second way to change pages that somebody could forget. The price is that a step has to be recognized from the state, so a new kind of content inside a page needs a case in `App::stop`.

**What it must not do.** Going back only shows. It starts nothing, pins no baseline and writes no file. The review before a run is not a step: back leads from it to its form, and forward never leads to it. A form comes back without its permissions, so every run is authorized and reviewed as if the form were new. The form of a recheck or a schedule waits also when its reader goes back and then somewhere else: **Recheck** and **Schedule** go on with it instead of starting anew. A draft of a benchmark with changes is not left behind: the steps that would drop it are passed over. A step to a draft that was saved or discarded, or to a benchmark that has left the marketplace, is passed over.

**Other ways back.** **Back** inside a page and closing the manual use the same history when they lead to the step before. Otherwise the arrow would lead forward again to the page that was just closed, and the two would send the reader to and fro.

**Input.** Alt with an arrow on Linux and Windows and Command with an arrow on a Mac, as in browsers. Arrow keys are the same on every layout. In a text field these keys belong to the cursor, so they do nothing else there. The keys that some keyboards have for this move no cursor and work there too. Over the manual beside a page, the mouse turns the manual first. The file dialog has a history of its own for the same buttons and keeps it.

**What is on the screen.** Two arrows beside the name, dimmed when there is nowhere to go. The strip of icons has no room for them, and the keys and the mouse work there too.

## ADR 068 — License the repository under AGPL 3.0

Apache 2.0 lets anyone take the code, close it and sell it. The owner asked about that on the day of [ADR 064](#adr-064--license-the-repository-under-apache-20) and chose the GNU AGPL 3.0 instead. It is an open source license too. Selling a copy stays allowed, but whoever receives it, or uses a changed version over a network, can get its source under the same license. The price is that some companies do not accept it.

1. **Version 3 only.** The files say `AGPL-3.0-only`. A later version can be allowed at any time, and a permission cannot be taken back.
2. **Files made with Modelshot are free of it.** Most of a small HTML report is the page, style and script of Modelshot, and a snapshot holds its built-in questions. Section 2 of the license covers such output when its content is part of the program, and a report could then only be shared under the AGPL. An additional permission under section 7 lets people use their files on any terms. `NOTICE` has its exact words, and the README and each package point there.
3. **Contributions come in under Apache 2.0.** The terms of GitHub license a contribution like its repository unless there is a separate agreement. Under the AGPL, code of other authors could only be compiled into the marketplace server, which contains `modelshot-core`, if that server were opened too, and a later change of license would need each of them. Apache 2.0 allows both, and its code can go into an AGPL 3.0 program. The contributing guide states the terms, and each author accepts them with a box in the pull request form. The owner's own pull requests leave the box out, because it would put that code under Apache 2.0 too. ZITADEL, also under AGPL 3.0, asks for the same in its [licensing policy](https://github.com/zitadel/zitadel/blob/main/LICENSING.md). A contributor agreement was considered and left out for now: it needs a text to maintain and a service that keeps signatures, and fewer people contribute.
4. **The programs say it.** **About Modelshot** and `modelshot --version` show the copyright, the license, the missing warranty and the way to the source.
5. **Dependencies.** No license of a crate, a typeface or the data stops the change. Typefaces must stay entirely under their own licenses, and the Microsoft C runtime has terms of its own. A second permission in `NOTICE` lets others pass on the programs with both. The script of the `webbrowser` crate under CC BY-SA 4.0 is no longer built in. The packager stops when a crate brings a typeface that no notice names.

The commits from `f6da244` until this change were published under Apache 2.0 and stay available under it. The benchmarks of the owner stay under CC BY 4.0. No lawyer has reviewed these terms.

## ADR 069 — Check a batch once on every system

Every push to a pull request started all checks on three systems, also for a text, and compiled every dependency again. A run took 12 to 25 minutes. The owner now sends changes in batches and asked for checks that fit.

1. **Quick checks on a draft, complete checks when it is ready.** A merge queue would run the complete checks at the moment of merging. GitHub offers it only for repositories of an organization, and this one belongs to a person. The price is that a fault that only Windows or macOS has shows at the end of a batch. It still shows before `main`.
2. **One required check.** A required workflow that a path filter skips stays pending and blocks the merge, and a skipped job counts as passed. So a small job decides what runs, and the last job, **Ready to merge**, always runs and reads the results. A draft uses another name for that job. Otherwise its quick result would allow a merge of the same commit while the complete checks still run.
3. **Unknown files are code.** `scripts/ci_plan.py` lists the texts that need less. A test compares the list with the documents that the Rust code reads.
4. **Only `main` stores compiled dependencies.** Pull requests read them. A pull request from a fork can therefore not change what other checks use. A run on `main` starts from nothing, so nothing old is carried along and a fault that the store hides is found the same night. Only the crates of other projects are stored. The crates of Modelshot are compiled every time.
5. **Packages of a release use no store.** They come from the source and the lockfile alone.
6. **A pull request does not have to be up to date with `main`.** Otherwise each merge would start the complete checks of every other open pull request again. Two changes that only fail together are found at night.

## ADR 070 — Show a typical comparison in the offline example

The example answered 12 generated puzzles with the scripts `perfect` and `regressed`. Every changed answer fell from 100% to 0% and read `incorrect (simulated)`. The owner found the same on the home page neither typical nor informative. The home page got a benchmark about the messages of an online shop, and the example of the programs now shows the same one.

1. **A fixed benchmark.** 25 questions with short answers and JSON fields score 91.7% and then 73.4%: 8 answers lower, 2 higher, 15 the same, some with partial credit. A person who writes a first benchmark gets such a one. The price is that the example has no Fresh questions. The tour says what they are, and the built-in benchmarks have them.
2. **Scripted answers, graded like any other.** `examples/shop-inbox-replies.json` holds the answers of the first run and those of every recheck. The rest are the references. The programs grade them when the example is made, so no score is written down.
3. **A simulated model of its own.** Both snapshots record the model `example`, because a typical comparison asks one model twice. A recheck of the example goes on with it and stays offline. On other benchmarks it would answer everything correctly, so neither the form nor the terminal offers it there. Previews before this change cannot open the two files of a new example. Files of earlier examples still open.
4. **`perfect`, `regressed` and `flaky` stay as they are.** Guides, tests and files of others rely on their results.
5. **`--seed` belongs to `demo --legacy`.** A fixed benchmark has no seed, so `demo --seed` without `--legacy` is refused instead of ignored.

## ADR 071 — Let only the exact test raise an alarm

A pilot with five hosted models and 3,850 responses compared what Modelshot said with what had happened. Two models, one about nine times as expensive as the other, both had 99% and could be exchanged without a sign. Two others lost most of their points for the format. In 202 comparisons of a model with itself, `--fail-on-regression` would have failed 164 times and the exact test once. The label "abrupt change" appeared in three of four series.

1. **The headline tells content and format apart.** It says how many questions scored lower only for the format, and the next line how many answers have the right content in any format. The strict score stays the measure, because a program that reads the answers needs the format.
2. **An answer without reasoning can be requested.** `none` is a reasoning effort for OpenAI, OpenRouter, compatible servers, Ollama and Anthropic. Without reasoning the same questions left room for a change, and the exchange of the two models was found in 90 of 90 trials. It measures the model without reasoning, so a fault of the reasoning alone stays hidden. The setting is therefore offered and not a default. Gemini has no switch that works for all its models.
3. **Questions that are too easy are named.** Above 85% right answers, whatever their format, the results and the forms that repeat the snapshot say that a change can go unnoticed.
4. **One alarm.** `--fail-on-regression` follows the exact test, and fails too when there is no test. Trends lost their labels, and `history` and `trend` their option `--threshold`. A script that relied on any lower question passes now more often. The price is that a small drop does not stop it, which the output says.
5. **An output cap of 4,096 tokens.** The cap includes the reasoning. With 512, up to 15% of the answers to the built-in questions and up to 71% of the answers to long ones would have been cut off. The highest possible cost of a request rises, and the review before a run shows it. Ollama loads a model with at least 8,192 tokens of context, which takes more memory. Saved defaults, profiles and rechecks keep the cap that they hold.
6. **A schedule compares with its baseline.** Every run repeated the one before it, so a slow decline was spread over steps too small to see. In a simulation with one point lost at each of 15 checks, the test found it in about a quarter of the series against the run before and in about three quarters against a fixed one. A baseline that was good or bad by chance stays so for the whole schedule, and more checks mean more chances of a false alarm.

A rule for schedules that takes a reference over several days and needs two tests was only simulated so far. It waits for more measurements.

## ADR 072 — Say what a comparison compares and what its test found

A test user did not understand the result card. **Unlikely if nothing changed** has two negations and does not say what is unlikely. The owner then asked why a fixed snapshot has arrows under **Every answer**: the page did not say clearly that it compares two snapshots.

1. **The verdict names the observation.** **Change detected** stands for p at or below 0.05 and **No clear change** for a larger p. The first speaks of the score and not of the model. The second is not "no change", which the manual says. The sentence below gives the p-value as a count, such as "about 4 of 100 comparisons", with the assumption that the model performed the same as before. The exact definition stays in the manual, because the test counts only answers that crossed full credit.
2. **Both snapshots have a name and a time.** The page starts with **Baseline** and **This snapshot**. "Latest" is gone, because a reader can choose an older snapshot. The headline says "than in the baseline". It says "repeated questions" only if the snapshots also have Fresh questions, which are not counted there.
3. **The map has two titles.** **Every answer** stays for one snapshot. In a comparison it is **Changes by question**, with a sentence about the squares and the arrows.
4. **The example is a week apart.** Both snapshots of the offline example had the same time. The baseline is now dated seven days earlier. Only a simulated record accepts such a date, and it keeps its mark as simulated.
5. **`inventory-flow` asks for only the number.** It was the one exact built-in question without that instruction, and 835 of 1,098 replies in a trial had the right number after a calculation, which earns nothing. The score stays strict. Generator `modelshot/3` has the new wording. Plans of the earlier generators keep theirs and still verify.

## ADR 073 — Leave no letter in the line that asks for the final answer

The editor, the spreadsheet import and the terminal end a question with a short answer with one line that asks for the final answer. It used to be `The answer is: X`. Some questions use X themselves, such as `Compute X and Y and report them separated by a comma`. A model then wrote `90, 2`, ended with `The answer is: 90` and got no credit. An audit read 98 rejected replies to public questions. 18 had the right answer, and 7 of those had this cause.

1. **The line ends with an ellipsis.** It is now `End your reply with one line in this form: The answer is: …`, as the editor already showed it. A sentence without a placeholder (`starts with "The answer is:" and then gives your whole final answer`) worked as well for two values, but one model more often shortened it to `The answer: 85`, which BBEH v1 does not accept.
2. **Finished benchmarks keep their line.** A question with the former line is still recognized, is tried with it and keeps its fingerprint. A new version of the benchmark gets the present line, as it gets the present rule for short answers.
3. **The grading rule stays the same.** 19,243 saved replies got the same grade with either line in their question.

**How it was checked.** Free models answered nine invented questions with two values, without cost. One of them was asked 24 times with each line: with the former line it gave both values in 11 replies, with each new one in all 24. Three other models made this mistake once with the former line and never with the new ones. This is a small sample, and no paid model was asked. The built-in questions and the benchmarks of the marketplace have their own text and did not change.

## ADR 074 — Show the answer first and keep the method one click away

The owner found snapshots hard to understand and the interface difficult, and asked to hide the complexity without removing anything. The first screens asked a reader to know what a snapshot, a baseline, a recheck, Replay and full credit are before they said whether a model had got worse.

1. **The app uses plain words.** A snapshot is a check, a recheck is **Check again**, the baseline is **Before** or the earlier check, and a benchmark is a question set. The terminal, the files, the exports and the shared image keep their words, because scripts and other people read them. The engine and the file format did not change. The price is two vocabularies: the user guide has a table with both, and a search for an old word still finds the page.
2. **The start page lists models.** It answers "is it worse than before?" for each one. The list of all files is under **All checks**. The sidebar gave the same weight to six pages, so **Menu** holds them now, and **Settings → Navigation** brings the sidebar back.
3. **A result begins with one sentence.** **It got worse**, **It got better** or **No clear change** follows the exact test, as ADR 071 decided, and never a difference in points. Right means full credit. The questions that moved come next. A note counts the answers that are wrong only for the format, so a model that writes its answers in another way is not read as one that forgot them. The scores, the map, the evidence and the configuration are the other tabs, reached under **More**. The sentence is about the answers. The help beside it says that settings, routing and chance can also move them.
4. **A check has three steps.** Model, questions, check. A person can type questions with their answers in a table, and they are saved as a question set when the check starts. Everything with a good default waits under **More options**.
5. **The permission did not become simpler.** The last step names the provider, the number of questions and what is known about the cost in full. The box is empty at every visit, **Check now** needs it, and a double click cannot pass from one step to the payment. Running code keeps its own permission.
6. **One interface and not two.** A switch between a simple and an expert mode was rejected. Every page, manual section and test would exist twice, and a person in the simple mode would not learn that the rest exists. Each function has one place, and [PARITY.md](PARITY.md) still lists the command of each control.

Files and saved settings keep working. The shortcuts of the pages moved by one, because the start page took the first place: Ctrl+2 opens **All checks** and Ctrl+5 the marketplace. `interface.json` has one new optional field, `navigation`.

## ADR 075 — Delete a model from the app, after a question

A person who tried the alpha wanted to take a model off **Your models** and found no way. The manual said to delete the files by hand, one for each check. The owner asked for a button that asks for confirmation first.

1. **What goes is what the card shows.** A card holds the checks of one model with one question set, and **Delete model** deletes those files with their copies. A copy that stayed would bring the card back. Checks of the same model with other questions have a card of their own and stay, which the dialog says.
2. **Nothing is deleted without a yes.** The bin and **More → Delete model…** only open the dialog. It names the model, the question set and the number of checks. **Keep it** is the highlighted button, and Escape does the same. A check that was saved while the dialog was open stays, because the dialog did not count it.
3. **The files are gone for good.** The trash of the system would need a new dependency, and it does not exist on every Linux desktop or network folder. The dialog says that this cannot be undone.
4. **Work in progress comes first.** A model with an active schedule or a check in progress cannot be deleted, because the next saved check would bring it back.
5. **The terminal lists before it deletes.** `modelshot delete MODEL` shows the snapshots and ends with an error. Only `--yes` deletes them. The command does not ask a question, so a script never waits for an answer.

Saved models, API keys, question sets and exported reports stay. If the pinned baseline was one of the files, none is pinned afterwards. A single check is still deleted by its file.

## ADR 076 — Tell what changed in the model beside the score

Somebody published an analysis of a coding app in which a model reasoned much less after an update. The owner asked what Modelshot could learn from it. In saved responses of three frontier models, a lower reasoning effort was visible in the tokens in six of nine comparisons and in the score in one. The app also knew when the server had named another model, and only said that one setting differed.

1. **Two notes, and no alarm.** A comparison says when the model reasoned less or more and when the server named another model. The score, the verdict and `--fail-on-regression` stay as ADR 071 decided. Fewer tokens are no worse answers, and smaller models often reason more. The note about the tokens says that it does not count in the result.
2. **The reasoning note needs three things.** The exact sign test over the questions, a change of at least 10% in the total, and the same direction in both. The minimum of 10% about halved the false notes in the saved responses. It applies only if both runs sent the same request, because otherwise somebody chose the difference. The rule was found in the data that it was tried on, so [METHODOLOGY.md](METHODOLOGY.md#comparing-two-records) calls its figures descriptive.
3. **The other model is counted and named.** The note gives the number of answers and the names in quotes, at most three for each side. It replaces the general line about a different setting when it says the same.
4. **An unknown count is not zero.** Anthropic, OpenAI, OpenRouter and Gemini count the reasoning, and Ollama does not. Gemini can leave the field out, so its total decides whether that means zero.
5. **Apps stay out of reach.** Modelshot asks an API or a local server. A change in Claude Code, Codex or Antigravity alone does not reach it, and the README and the manual say so.

The file format did not change. The exported JSON has two new fields in the comparison, `reasoning` and `other_model`. A redacted report has neither.

## ADR 077 — Wait when the provider limits requests

Against a server that takes 20 requests a minute, the limit of the free models of OpenRouter, a check of 50 questions ended with 20 answers. `--retries 3` did not help, because its waits add up to 3.5 seconds. Free models are what a person without an account at a provider tries first.

1. **A refused request is not an attempt.** HTTP 429 says that the question was not taken, so Modelshot waits and asks it again. This does not depend on `retries`, and it does not count toward the highest number of requests or the three equal failures that end a run. Timeouts and server errors stay as they were, because the provider may have done and billed that work.
2. **The provider names the wait where it can.** `Retry-After`, `X-RateLimit-Reset` of OpenRouter and `retryDelay` of Gemini are read. OpenRouter sends no `Retry-After` with its own limit of 20 a minute. The time of the reply is taken from its `Date` header, because the clock of the computer can be wrong. Without a named time, or when it was too short, the waits grow from 5 to 60 seconds.
3. **Five minutes for one question.** A limit per minute or a busy model passes in that time. A quota per day does not, and somebody who waits for a window deserves an answer. The run then ends as before, with the answers that arrived.
4. **No wait for a used-up quota.** OpenAI, Anthropic and Gemini use HTTP 429 for it too, and Gemini even names a wait of a second. The reason in the body decides, and the run ends at once.
5. **The wait is visible and can be stopped.** The app shows the time left where it showed the elapsed time, and the terminal prints a line. **Stop** and Ctrl+C end it at once. The refused question stays **Rate limited** in the snapshot and the rest is **Cancelled**.
6. **The snapshot does not mention the wait.** The list of earlier failures of an answer cannot be longer than `retries`, and published versions refuse a file that breaks this rule. The latency begins with the request that was answered, so a limit does not make a model look slow.

A slower pace from the start, for example three seconds between requests, was rejected. Modelshot does not know the limit of an account, and everybody else would wait for nothing.
