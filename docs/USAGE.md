# User guide

[Install the CLI or desktop](INSTALL.md) first. Commands below use a fresh working directory. Every `--out` path must be new.

## Desktop

Start `modelshot-desktop`. On an empty workspace, choose **Run offline example**. It saves two simulated version 2 records and opens their comparison. You can also launch `modelshot-desktop before.modelshot` or drop a snapshot onto the window.

![Modelshot desktop offering a local example on its first run](images/desktop.png)

1. **New snapshot** chooses the provider, model, preset, repetitions, seed, optional private pack and request settings. The default mock profile runs offline. Choose **Save defaults** to keep the provider, model, preset, repetitions and output cap.
2. **History** lists local records. Pin one as the baseline. Open a second for comparison, or use **Recheck** from the evidence page.
3. **Evidence** displays the prompt, reference, raw answer, criteria, response metadata and any reviews. Expand a completed answer and select **Review answer** to record an override. Explain every mark. Saving produces a child snapshot.
4. **Compare** shows matched category changes and expandable replay answers. **Export HTML** creates a browser report. Choose **Aggregate only** to omit source text.
5. **Schedule** accepts an interval, an end count and a pinned baseline. The process must remain open. Explicit remote permission is required for a paid session.

A running capture handles cancellation at request boundaries. An in-flight request may finish and incur a charge. Closing during a run first requests cancellation. Wait for the partial result before exiting.

## Local storage

`modelshot init` creates the personal workspace and prints its exact paths. `MODELSHOT_HOME` overrides the root. Use an absolute path on a private local filesystem with locking support. Avoid cloud-sync folders when handling sensitive data.

| Platform | Default root for a new installation |
| --- | --- |
| Linux | `$XDG_DATA_HOME/modelshot`, usually `~/.local/share/modelshot` |
| Windows | `%LOCALAPPDATA%\Modelshot\data` |
| macOS | `~/Library/Application Support/io.github.occarjlg6.Modelshot` |

Earlier development builds used an extra organization component on some platforms. Modelshot keeps using an existing old directory when the new one is absent.

| File | Role | Backup advice |
| --- | --- | --- |
| `snapshots/*.modelshot` | Self-contained JSON records with answers, evidence and seeds | Keep these |
| `preferences.json` | Editable non-secret defaults shared by both clients | Keep if desired |
| `history.sqlite3` | Rebuildable local index with filenames, timestamps, model labels and summary scores | Safe to rebuild |
| `*.pending` | Private, in-progress capture with checksummed rows | Recover interrupted work before removing |
| `preferences-before-reset-*/` | Original file retained by an explicit reset | Protect as private data |

`modelshot history` scans the snapshots directory. Cached summaries are keyed by file name, size and modification time. `modelshot history --rebuild` reopens every record and can move a damaged index aside. Opening, verifying or comparing a run always reads the actual file. Multiple files with the same content ID appear once in history. Modelshot lists the duplicate paths and leaves the files intact. A custom output outside the snapshots folder stays outside history. To include it later, copy the file under a unique name into `snapshots/` and rebuild. The demo writes a separate pair under `modelshot-runs/`.

The files are plaintext. Use OS access controls and encrypted storage as needed. Back up the snapshots and any manually chosen files. There is no Modelshot account, sync service or server-side backup. Rebuilding an index cannot replace a lost snapshot. See [security](../SECURITY.md).

### Recovering damaged preferences

An unreadable `preferences.json` never needs to be removed to inspect a snapshot. The desktop warns you and starts with offline mock defaults. Use **Keep old file and reset defaults** to repair it. The CLI keeps `inspect`, `verify`, `compare` and `history` available. Commands that rely on the saved settings report an error until the problem is fixed.

Run `modelshot config --reset` to move the previous regular file into a fresh private directory and restore the mock profile. The command prints the backup path. It refuses to follow a symbolic link. Check that the file is in your own data directory and protect it as sensitive material. A reset never modifies snapshots, checkpoints or history.

## First captures

```sh
modelshot init
modelshot config
modelshot snapshot --model mock:perfect --seed 42 --preset standard --out baseline.modelshot
modelshot recheck baseline.modelshot --model mock:regressed --fresh-seed 43 --out latest.modelshot
modelshot compare baseline.modelshot latest.modelshot --failures
modelshot inspect latest.modelshot --task replay-001
modelshot verify latest.modelshot
modelshot regrade latest.modelshot --offline --out checked.modelshot
```

`mock:perfect` returns reference text. `mock:regressed` deliberately answers selected slots incorrectly. `mock:flaky` simulates timeouts and rate limits. Written and code tasks can remain ungraded even with the perfect profile. All mock runs are simulated. The separate `demo` command uses the compact legacy three-challenge format. Use `snapshot` to create baselines for `recheck` and `watch`.

| Preset | Replay | Fresh | Responses at one attempt |
| --- | ---: | ---: | ---: |
| `quick` | 6 | 6 | 12 |
| `standard` | 25 | 25 | 50 |
| `thorough` | 50 | 50 | 100 |

`--writing`, `--code` and `--repository` each add one task per track. `--repeats 1` through `10` controls independent requests per prompt. `--difficulty 1` through `3` fixes the design level. With no override, the built-in families cycle through levels as the preset grows. `--pack` selects a [private pack](BENCHMARK_PACKS.md). Rechecks retain the original suite and repetition count.

Use `modelshot config --provider mock --model perfect --preset quick --repeats 1 --max-output-tokens 512` to set safe local defaults. Network access and code execution permissions are never stored. See the [provider guide](PROVIDERS.md) before choosing a hosted model.

## Rust tasks

The default suite includes reading Rust iterator code. Add `--repository` for a small synthetic Rust project with two broken functions. Read the rules and three files, choose exact replacement expressions in two modules and predict the admission order before and after the fixes. A sixth point checks the shape of the five-field answer. This is a constrained repair exercise. It never opens a real checkout or runs model code.

```sh
modelshot snapshot --model mock:perfect --preset quick --repository --seed 42 --out repair.modelshot
modelshot inspect repair.modelshot --task replay-007
```

`--code` instead adds a standalone Rust program submission. Modelshot saves the answer and test cases by default. To run it, first read [the sandbox requirements](THREAT_MODEL.md#optional-rust-execution). A missing or unsuitable backend produces an explicit gap. The desktop exposes all three optional tasks under **New snapshot**.

## Interrupted captures

Network-backed CLI and desktop captures sync one private checkpoint row per completed observation. Successful saves remove the checkpoint. When using `--out trial.modelshot` the checkpoint is `trial.modelshot.pending`. Without a custom path, `history` lists unfinished captures in the personal directory.

```sh
modelshot recover trial.modelshot.pending --out recovered.modelshot
modelshot verify recovered.modelshot
```

Recovery uses only completed rows. It refuses a locked capture and damaged complete rows. A torn last row is disregarded. The first unfinished slot may have reached the provider and has unknown billing. Later slots are cancelled. Recovery never sends or retries a request, launches a program or erases its input. Once satisfied with the recovered file, remove the private checkpoint yourself. Recovered records stay outside trend series. This protection applies to candidate captures, not a single standalone judge operation.

## Automatic snapshots

```sh
modelshot watch baseline.modelshot --every 6h --runs 4
```

The example uses the simulated baseline created above. Time units are `s`, `m`, `h`, `d` and `w`. Use an integer interval from one second to 365 days. The first new run is due after one interval. `--start-now` includes the immediate run in the limit. Each run chains to the previous snapshot, preserves replay prompts and generates new fresh tasks. Results go into personal history. Close the process or press Ctrl+C to stop. If interrupted during a request, check for a checkpoint.

Only one run at a time executes within a schedule. Missed intervals are skipped. There is no background daemon or startup registration. Remote schedules require `--allow-remote` and a finite `--runs`. Request limits apply per run. OpenRouter's optional `--stop-at` applies across the active session using reported charges. A restarted session resets that limit. Never use a post-call stop threshold as a guaranteed dollar budget.

## Manual answers and review

```sh
modelshot prepare --seed 42 --writing --out answers.json
modelshot import answers.json --model external-session --subject consumer --out manual.modelshot
```

Between these commands, present each prompt individually and enter its unmodified answer as a JSON string in `answer`. Use `null` for missing answers. Preserve order, IDs, prompts and the adjacent `answers.json.private.json`. Keep the companion file private. The subject can be `consumer`, `api`, `local`, `agent` or `unknown`. To repeat a manual study, use `prepare --baseline manual.modelshot --seed 43 --out next.json`. Never include a key in an answer.

For a reproducible review example, create a quick mock study. Inspect the written answer and edit a copy of the example verdict to reflect the evidence before applying a real human judgment.

```sh
modelshot snapshot --model mock:perfect --preset quick --writing --seed 42 --out prose.modelshot
modelshot inspect prose.modelshot --task replay-007
modelshot review prose.modelshot --task replay-007 --reviewer fixture --verdict examples/human-review.json --out reviewed.modelshot
modelshot inspect reviewed.modelshot --method human
```

Use one boolean `pass` and nonempty `evidence` per rubric criterion. A deterministic answer can receive a human override using a single holistic mark. AI-assisted grading is a separate CLI operation limited to completed written answers. For a local judge already available in Ollama, use `modelshot judge prose.modelshot --task replay-007 --provider ollama --model LOCAL_ID --out judged.modelshot`. This sends the prompt, reference, rubric and answer to the judge. Failed verdicts preserve the prior grade and write diagnostic evidence. The command then exits unsuccessfully to signal the missing verdict.

## Check the difficulty levels

Use `calibrate` on version 2 snapshots of the same model. It reads distinct fresh prompts and reports mean points, full-credit rates, sample sizes, response coverage and exploratory intervals by skill and design level. Compare several independent seeds. Mock results below demonstrate the calculation only.

```sh
modelshot snapshot --model mock:perfect --preset thorough --seed 70 --out pilot-a.modelshot
modelshot snapshot --model mock:perfect --preset thorough --seed 71 --out pilot-b.modelshot
modelshot calibrate pilot-a.modelshot pilot-b.modelshot
modelshot calibrate pilot-a.modelshot pilot-b.modelshot --json
```

The JSON output includes each contributing snapshot ID, task ID, graded count and score. Use `inspect --task` on the corresponding file to examine the answer. A repeated prompt uses its first occurrence, so place a reviewed file before any earlier copies when filtering with `--method human` or `--method ai`. The default method is deterministic. See [calibration assumptions](METHODOLOGY.md#checking-difficulty).

## Reports and trends

```sh
modelshot export latest.modelshot --baseline baseline.modelshot --out comparison.html
modelshot export latest.modelshot --redact --format json --out summary.json
modelshot history --rebuild
modelshot power --pairs 50 --discordance 0.30 --effect 0.15
```

Full reports contain private data. `--redact` creates an aggregate-only view. `--with-history` includes matching local history through that capture. `--method deterministic`, `human` or `ai` selects a grading method on version 2 inspection, comparison or export. Read [the methodology](METHODOLOGY.md) before interpreting effects, confidence intervals, missing data or trends.
