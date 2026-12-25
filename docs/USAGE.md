# User guide

[Install the CLI or desktop](INSTALL.md) first. Commands below use a fresh working directory. Every `--out` path must be new. This guide walks through the main tasks. The [manual](MANUAL.md) explains every single option, and it is part of both programs.

Everything the window does also works in a terminal. [This list](PARITY.md) names the command for each control of the window, and the [command reference](COMMANDS.md) describes every command and option. The [last sections](#terminal) of this guide are examples to copy.

## Desktop

Start `modelshot-desktop` and choose **Take the tour**.

![Modelshot welcome screen. Take the tour is the main action, New snapshot is beside it and a drawing shows two of fifteen answers changing between two runs](images/desktop.png)

In eight steps the tour points at the parts of a simulated comparison and of the form for your own snapshot. It works offline and requires no account or API key. Move with **Next** and **Previous** or the arrow keys, and leave with Escape. The tour is also under **Tools** and **Settings**.

![The second step of the tour. The page is dark except for the score of a comparison before and after, and a card beside them explains Replay and Fresh](images/tour.png)

To look around on your own, choose **Tools → Run offline example**. Two simulated snapshots open as a comparison. Choose **View 10 changed answers** to see each question, the expected answer, both responses side by side and the reason for every lost point. The example stays under `examples/`, separate from personal snapshots.

After your first snapshot, **Snapshots** lists the first steps: the tour, a snapshot, a recheck and a benchmark of your own. Each one is ticked when it is done. **Hide** puts the list away.

The sidebar holds **New snapshot**, **Search…**, the four destinations **Snapshots**, **Benchmarks**, **Schedule** and **Marketplace**, the latest files under **Recent**, **Manual**, **Settings** and **Tools**. In a narrow window it becomes an icon rail with tooltips. In a wider one, the button beside the name, or Ctrl+B, collapses it. [**Search…**](#search) finds pages, settings, snapshots, answers and sections of the manual.

| Keys | Action |
| --- | --- |
| Ctrl or Cmd with **F** or **K** | Search pages, settings, snapshots, answers and actions |
| Ctrl or Cmd with **N**, **O** | Start a new snapshot, open a snapshot file |
| Ctrl or Cmd with **1**, **2**, **3**, **4** | Snapshots, Benchmarks, Schedule, Marketplace |
| **1**, **2**, **3** | Overview, Answers and the last tab of an open result |
| **Up** and **Down**, or **K** and **J** | Previous and next answer |
| Arrow keys, then **Enter** | Move through the answer map and open one answer |
| **Page Up**, **Page Down**, **Home**, **End** | Scroll a long page |
| Ctrl with the mouse wheel | Larger or smaller text |
| Ctrl or Cmd with **+**, **-**, **0** | Larger or smaller text, or the default size |
| Alt with **←**, **→**, on a Mac Cmd | Go back or forward, like the side buttons of the mouse |
| Ctrl or Cmd with **B** | Collapse or expand the sidebar |
| Ctrl or Cmd with **,** | Settings |
| Ctrl or Cmd with **/** | Show every shortcut |
| **F1** | Explain the control in use, or the page |
| Ctrl or Cmd with a click | Explain what is under the pointer |

Tab moves a visible focus ring between controls. The shortcuts follow the character that a key types, so they work with other keyboard layouts too. See [Keyboard shortcuts](MANUAL.md#keyboard-shortcuts). No shortcut grants permission to send requests or run code.

### Ask about an option

Every option leads to the section of the [manual](MANUAL.md) that explains it. Choose the **?** beside its name, or hold Ctrl (Cmd on a Mac) and click the option itself. Holding Ctrl for a moment outlines everything that can be asked about. A click with Ctrl never activates a control, so it is safe on a permission or on the button that starts a run. **F1** does the same for the keyboard.

The manual opens beside the page and leaves the form, a typed key and a given permission as they are. In a window without room for both it covers a part of the page. **Manual** in the sidebar opens the whole text to read or search. **Search…** (Ctrl+K) lists sections of it too, and takes a question or a message you copied. **Save as PDF…** writes it to a file, with links and bookmarks to every section. In a terminal, `modelshot manual` lists the sections, `modelshot manual seed` prints one, the name of a chapter prints all of it, other words are searched for, and `modelshot manual --out manual.pdf` writes the same PDF. Nothing here uses the network.

![A new snapshot with Anthropic chosen. A click on API key with Ctrl opened the manual beside the form, at the section API key](images/manual.png)

### Make it yours

**Settings** holds the choices about the interface. They apply at once and are still there after a restart.

- **Language** changes the window and its manual to Spanish, French, German, Portuguese or Italian. Modelshot always starts in English. The welcome page has the same choice. Questions, prompts, snapshots, exports and the terminal stay as they are, so results remain comparable. See [the languages of the interface](TRANSLATION.md).
- **Text size** goes from 80% to 200% and starts at 110%. **Automatic** chooses a size from the height of your display. Text, controls and spacing grow together, and the window grows when a page would no longer fit in it. On a display that is too small for that, the page scrolls.
- **Theme** follows the system or stays light or dark. **Sidebar** can show icons only. **Reduce motion** stops fading and sliding.
- **Startup page** opens Snapshots, New snapshot or Benchmarks. **Restore window size** opens with the last size, and maximized if you left it so. The width of the answer list is kept as well.
- **Restore defaults** undoes these choices. It leaves snapshots, benchmarks and the defaults of a capture alone.

They are saved in `interface.json` in the data folder. Permissions, keys and model names are never part of it.

![The Settings page in the dark theme with language, text size, theme, sidebar, motion, startup page, window size and tour](images/settings.png)

### Take a snapshot

1. Select **New snapshot**, a model and a benchmark. Cloud providers can charge your account, so they are listed apart from the options on this computer. **Simulation** uses scripted answers. Modelshot contacts a local server only on this computer, but that server could pass prompts on. Use one you trust. For a cloud provider, paste your key into **API key** and choose **Load models** to pick the identifier from the [models of your account](PROVIDERS.md#choose-from-the-models-of-a-provider). You can also type the exact identifier. **Quick** has six Replay questions and six Fresh questions. The panel beside the form counts the questions, shows how many repeat on every recheck and names where the prompts will go. **Advanced settings** holds optional generation controls, extra tasks, **Seed** and **Attempts per task**. A value that cannot be used gets a red outline, and the reason appears beside the button that continues. For built-in benchmarks, **Save defaults** inside Advanced settings remembers the provider, model, preset, repetitions, token cap, local server address and extra tasks. It never saves a key or a permission to send requests or run code. To switch between several models or sets of limits, [save them by name](#saved-models-and-settings-profiles).
2. With a hosted or local endpoint, choose **Review snapshot**. This step works offline. It shows the most requests and output tokens the run can use and estimates the input. Check **Max requests** and the coverage notice. A cap of one allows at most one attempt. A blank cap allows the full plan including retries. Expand **Request details and questions** to check the settings and prompts. A request cap cannot guarantee a spending limit.
3. For a hosted run, the **Authorize** panel shows the key from the form, or says that it uses the [provider environment variable](PROVIDERS.md#keys-in-the-environment). Only check the payment permission when ready. It is never checked for you. **Capture snapshot** stays disabled until the authorization is complete, and the line below it names what is missing. **Back** clears the consent and keeps the key. The key is forgotten when you close Modelshot, unless you ticked the box to [save it securely](PROVIDERS.md#remember-a-key-on-this-computer). The operating system may retain clipboard contents. Keep credentials out of model IDs and prompts.
4. Choose **Capture snapshot**. With the offline simulation you can do this directly from the first form. **Stop after request** cancels remaining work, including retries and any wait that the provider asked for. An in-flight request may finish and incur a charge. Closing the window during a run asks first, then stops it and closes once the answer in progress is saved. If the result cannot be saved, for example because the disk is full, Modelshot keeps the answers that arrived and opens **Snapshots**, where **Recover offline** saves them once there is room. Closing the window with an unsaved benchmark, an unsaved review, a publication that is not sent yet or an active schedule asks first. If the interface itself fails during a run, the process waits up to two minutes for the request in flight, saves the answers so far and then ends.

### Read and compare results

- **Snapshots** lists your local history with the benchmark of each run, both scores and their graded coverage. The search finds names of models, providers and benchmarks. Click a row to open it, or open an external file with the folder button, **Tools**, drag and drop (not in a Wayland session), or `modelshot-desktop before.modelshot`. The bookmark on a row or on an open result pins it as the baseline. A personal pin survives restart after file verification. **Recheck** pins the snapshot it repeats in the same way once the run has ended. If another baseline was pinned in the terminal meanwhile, that one stays pinned. Leaving the form without a run brings the earlier baseline back. A file from another folder is the baseline until the app closes and takes the place of the saved pin. The offline example leaves the saved pin alone. If the pinned file has gone, the next start says so once and forgets the pin. Pinning leaves your new-snapshot form alone.
- **This snapshot** reads one run and **Compare** reads it against the baseline and gives the time of both. Both start on **Overview**. It states the result in one sentence, shows each score with its graded coverage and draws every answer as one sign in a map. Choose a sign to read that answer.
- **Answers** keeps the list beside the evidence of the selected answer. The evidence holds the prompt, the expected answer, the original response, the criteria, response metadata and reviews. **Changed** holds changed scores, grading methods and availability. **Below full credit**, **Ungraded** and **All** give other views. Each filter shows its count. Search finds question IDs, categories and skills by the names on screen. Choosing a sign or a button on **Overview** clears it. Drag the line beside the list to change its width, or reach it with Tab and press the left and right arrow keys. **Review answer** opens a dialog that saves an explained override in a new child snapshot, and the list goes on with the next answer. No verdict is chosen beforehand. Escape closes the dialog only while nothing is written in it. A review changes the grading method of its answer, so a comparison with the original leaves that answer out and says so. Answers that only a person can score are marked **To judge**. The overview says how many wait, and its main action leads to them.
- **Details** contains the file path, configuration, per-skill results and **Regrade offline**. In a comparison this tab becomes **Analysis** and shows intervals, exact tests, warnings and configuration differences for every task group.
- **Exact test** reports **Change detected** if p is at or below 0.05, and **No clear change** if it is not. It tells how often a difference at least this large would appear if the model performed the same as before. This is not the probability that the model changed. A lower score on one run alone cannot establish lasting degradation.
- **Recheck** prepares a repeat of the current snapshot. It uses the same Replay questions and draws new Fresh questions where supported. Opening its form does not change your baseline. Only a finished recheck is compared with the snapshot it repeats. To compare two other files, choose the names at the top of a comparison and pick either snapshot from its list, or a file from elsewhere with the folder button. Snapshots that asked different questions cannot be paired, and a table then lists what differs.
- Missing answers stay outside the scores and are never shown as wrong. An incomplete run leads with its count, such as **4/6 graded**, and gives the score of the graded answers below it. A comparison with gaps leads with the change. Both of its scores use only what the two runs have graded, so the earlier one can differ from the score on its own page, which is then shown too. Every status uses its own shape or a word as well as color. Simulated results carry a **Simulated** tag, and incomplete ones a **Partial** tag with the graded count.
- **Share** makes an image of the result for a post, from one run or from a comparison. **Copy image** puts it on the clipboard, **Save image…** makes a PNG file and **Copy text** says the same in words. It shows scores, counts and settings. It never shows a question or an answer, and nothing is uploaded. The name of a benchmark that you wrote or changed stays out until you tick a box. On Linux, paste before you close Modelshot.

  ![The dialog Share an image. The preview shows a simulated comparison with the score before and after, one sign for every repeated question, the interval and the version](images/share.png)

- **Export report** includes both runs from Compare or just the current snapshot from This snapshot. **Aggregate only** omits source text, identities, configuration and billing. Optional history adds trend values. The suggested name holds the UTC time to the millisecond, such as `modelshot-2026-12-18T20-57-21.512Z.html`. A second report from the same moment gets `-2` at the end. You can type another name. An existing file is never replaced, whoever chose the name.

### Saved models and settings profiles

Both live under **New snapshot** and **Schedule**, on this computer only. The terminal has the same lists under `modelshot saved`. They fill in the form. Choosing one contacts nobody, and neither can hold a key or a permission.

- **Save this model**, below the identifier, keeps the exact identifier with its provider. Give it an **Alias** if the identifier is hard to recognize. **Choose a saved model** then lists every saved model by provider. The choice changes the provider and the identifier and leaves the benchmark, the seed and the limits alone. As with any change of model, the temporary key and the permission are cleared. A reasoning effort is left out where the provider does not take one. **Manage…** edits and deletes. **Undo** brings back the entry deleted last.
- **Settings profile**, inside **Advanced settings**, applies a set of limits and generation settings under one name: output tokens, request cap, temperature, top p, timeout, retries and reasoning effort. **Save as profile…** starts from the form. **Manage…** creates, duplicates, edits and deletes. A field left empty in a profile keeps the default, which is the provider's own for the temperature, top p and the reasoning effort. A system prompt is only saved when you tick **Include a system prompt**. After an edit, a form that uses the profile takes the new values. After a deletion it keeps the ones it has.
- The dialog previews what a run would request with the chosen model. The form then names every limit that the profile raised or removed, every setting the provider does not take, and a request cap that covers only part of the plan. A setting that is not taken is left out and never sent in another form. A provider can still ignore a setting. The **Details** tab of a snapshot therefore lists **Requested** apart from **Returned**.
- The form remembers the identifier, the address and the system prompt that you typed for each provider until the app closes, and brings them back when you return to it. A system prompt is never carried to another provider by itself. The form says so and offers **Send it here too**.
- Editing or deleting an entry never changes a snapshot. Each one keeps the settings it was taken with.

The letters beside a provider, such as **An** for Anthropic, are a sign of this application and not a logo. They name the service that receives the prompts, so a Claude model reached through OpenRouter shows **OR**. See [ADR 040](DECISIONS.md#adr-040--name-providers-by-initials-until-a-logo-is-permitted).

### Find anything

**Ctrl+F** and **Ctrl+K** open the same search on every page. With two letters or more it finds pages, actions, settings, saved models and profiles, snapshots, benchmarks and the answers of the open snapshot. Answers match by question, expected answer, response, category, skill or ID. In a comparison the search reads both answers to each repeated question. The Fresh questions of the later run are found too and open under **This snapshot**. **Up**, **Down** and **Enter** choose.

The result opens where it is. Folded parts unfold, the page scrolls to the match and a highlight stays for one second before it fades. If a setting does not exist in the current form, such as a temporary key for a simulation, the search says why and leads to the choice that brings it up. Searching never changes a setting and never sends anything.

### Other tasks

- **Benchmarks** lets you [write, import and share your own questions](BENCHMARK_PACKS.md). You can also paste them from a spreadsheet. Leaving an unsaved draft asks before it is lost.
- **Marketplace** lists benchmarks that other people share. It is read from the internet only when you open it. Search, read the questions and download one into your library. A marketplace with accounts also lets you publish, rate and report. The [marketplace guide](MARKETPLACE.md) shows every step in the app and in the terminal.
- **Schedule** sets automatic rechecks. Choose one of your snapshots to repeat, an interval and the number of runs. **Choose another** returns to the list of snapshots. A simulation can only be repeated by a simulation, so the first snapshot with your model comes before its schedule. The panel beside the form draws the planned runs. **Review schedule** summarizes the whole session before approval. Keep the application open, because closing it ends the schedule. Scheduled results enter Snapshots without changing the open page. While a run is in progress, the sidebar counts its answers. How the last schedule ended stays on this page until you start another. Stopping a run that you started by hand leaves the schedule active.
- **Closing the window** asks first when a benchmark, a judgment, a publication, a run or a schedule would be lost with it. After a moment to read the question, closing it once more confirms. During a run it closes as soon as the request in progress ends, or at once with **Close now**. On a Mac, **Quit** and Cmd+Q end the application without this question. An unsaved benchmark opens again the next time you start Modelshot without a file.
- **Show in folder**, in the message after a report, an image, a benchmark or an answer sheet was saved, opens the folder that holds the file.
- **Tools** contains **Open snapshot…**, **Take the tour**, **Run offline example**, **Rebuild index**, the theme, the shortcut list and **About Modelshot** with the version, the license of Modelshot, a link to its source code and the license of the bundled typeface.

## Local storage

`modelshot init` creates the personal workspace and prints its exact paths. `MODELSHOT_HOME` overrides the root and must be absolute. Use a directory on a private local filesystem with locking support. Avoid cloud-sync folders when handling sensitive data.

| Platform | Default root for a new installation |
| --- | --- |
| Linux | `$XDG_DATA_HOME/modelshot`, usually `~/.local/share/modelshot` |
| Windows | `%LOCALAPPDATA%\Modelshot\data` |
| macOS | `~/Library/Application Support/io.github.occarjlg6.Modelshot` |

Earlier development builds used an extra organization component on some platforms. Modelshot keeps using an existing old directory when the new one is absent.

| File | Role | Backup advice |
| --- | --- | --- |
| `snapshots/*.modelshot` | Self-contained JSON records with answers, evidence and seeds | Keep these |
| `preferences.json` | Defaults without secrets, shared by the window and the terminal | Keep if desired |
| `saved.json` | Models and settings profiles you saved, shared by the window and the terminal. No keys or permissions | Keep if desired |
| `kept-keys.json` | Names of the providers whose key the password store of your system keeps, never a key | Keep it, or Modelshot no longer finds the keys |
| `interface.json` | Desktop interface settings, such as text size and theme. A damaged one is put aside | Optional |
| `history.sqlite3` | Rebuildable local index with filenames, timestamps, model labels and summary scores | Safe to rebuild |
| `unsaved-benchmark.json` | A benchmark that was not saved when macOS ended the window. The next start without a file opens it and deletes this one | Keep it until that start |
| `baseline.id` | The ID of the pinned baseline, shared by the window and the terminal | Optional |
| `examples/`, `exports/` | The offline example of the window, and reports or manual sheets | Treat exports as private |
| `benchmarks/` | Your library of benchmarks | Keep these |
| `marketplace/` | The last list of the marketplace and your sign-in there | Do not share it. Deleting it signs you out |
| `recovered/` | The original files of recovered runs | Private evidence |
| `*.pending` | Private, in-progress capture with checksummed rows | Recover interrupted work before removing |
| `preferences-before-reset-*/`, `saved-before-reset-*/`, `unreadable-benchmark*.json` | Original file retained by an explicit reset, or because it could not be read | Protect as private data |

`modelshot history` scans the snapshots directory. Cached summaries are keyed by filename, size and SHA-256 of the file bytes. A scan still reads the files. A cache hit skips JSON parsing and regrading. `modelshot history --rebuild` reopens every record and can move a damaged index aside. Opening, verifying or comparing a run always reads the actual file. Multiple files with the same content ID appear once in history. Modelshot lists the duplicate paths and leaves the files intact. The list has one line for each snapshot, which starts with the first characters of its ID. `modelshot inspect ID` shows the file, and `modelshot history --json` gives every path. A custom output outside the snapshots folder stays outside history. To include it later, copy the file under a unique name into `snapshots/` and rebuild. `modelshot demo` writes a separate pair under `modelshot-runs/`.

The files are plaintext. Use OS access controls and encrypted storage as needed. Back up the snapshots and any manually chosen files. Modelshot needs no account and has no sync service or server-side backup. An account in the [marketplace](MARKETPLACE.md) only publishes and rates benchmarks. Rebuilding an index cannot replace a lost snapshot. See [security](../SECURITY.md).

### Recovering damaged preferences

An unreadable `preferences.json` never needs to be removed to inspect a snapshot. The desktop warns you and starts with offline mock defaults. Use **Keep old file and reset defaults** to repair it. The CLI keeps `inspect`, `verify`, `compare` and `history` available. Commands that rely on the saved settings report an error until the problem is fixed.

Run `modelshot config --reset` to move the previous file or symbolic link into a fresh private directory and restore the offline defaults, which use a simulation. The command prints the backup path. It moves a symbolic link itself without reading or changing the target. Check that the file is in your own data directory and protect it as sensitive material. A reset never modifies snapshots, checkpoints or history.

An unreadable `saved.json` is treated the same way. The forms work without the saved entries, and nothing is written over the file. **Details** in the notice shows the reason and offers **Keep old file and start over**, which moves it into its own private folder. In a terminal, `modelshot saved reset` does the same.

## Terminal

A command names a snapshot by its file, by the first characters of its ID, or as `latest` or `baseline`. A benchmark goes by its name. Lists show the names to type. `--help` after any command explains it, and `modelshot manual WORDS` looks something up. A run shows its questions, limits and destination with `--dry-run` and sends nothing.

```sh
modelshot snapshot --model mock:perfect --seed 42
modelshot baseline latest
modelshot recheck latest --model mock:regressed
modelshot compare baseline latest
modelshot history
modelshot trend
```

Without `--out`, snapshots go to your personal history, and the window lists them too. Models and settings that you use often get a name:

```sh
modelshot saved model add ollama llama3:8b --name small
modelshot saved profile add careful --temperature 0 --max-requests 20
modelshot snapshot --saved-model small --saved-profile careful --dry-run
```

For a hosted provider, `modelshot key save PROVIDER` asks for the key without showing it and keeps it in the [password store of your system](PROVIDERS.md#remember-a-key-on-this-computer). `modelshot models --provider PROVIDER --allow-remote` lists the models of your account. To write questions, see [benchmarks in a terminal](BENCHMARK_PACKS.md#write-one-in-a-terminal).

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

`mock:perfect` returns reference text. `mock:regressed` deliberately answers selected slots incorrectly. `mock:flaky` simulates timeouts and rate limits. Written and code tasks can remain ungraded even with the perfect profile. All mock runs are simulated. The default `demo` creates a quick pair suitable for `recheck`, `watch` and independent export. Use `demo --legacy` only for the historical three-task fixture.

| Preset | Replay | Fresh | Responses at one attempt |
| --- | ---: | ---: | ---: |
| `quick` | 6 | 6 | 12 |
| `standard` | 25 | 25 | 50 |
| `thorough` | 50 | 50 | 100 |

`--writing`, `--code` and `--repository` each add one task per track. `--repeats 1` through `10` controls the number of requests per prompt. Attempts for one task are grouped for analysis. `--difficulty 1` through `3` fixes the design level. With no override, the built-in families cycle through levels as the preset grows. `--pack` takes the name or the file of a [benchmark](BENCHMARK_PACKS.md). Rechecks retain the original suite and repetition count. If a requested fresh seed repeats an earlier prompt, Modelshot reports the replacement and stores the accepted seed.

### Reading a comparison

- `compare` first says what changed and how sure that is. The notes, one line for each score and the answers that changed follow. Add `--details` for the score and the tests of every category, how each run went, the settings that differ and the answers that stayed the same.
- Scores average the graded attempts within each task, then give tasks equal weight. Read the graded and planned counts beside each score. An outage can leave a high score with poor coverage. `PARTIAL` flags any gap. A comparison with gaps gives both means on the matched slots only. When these differ from the scores of the whole runs, the line ends with those too. `compare --failures` includes previously graded replay attempts that lost their grade. `inspect --failures` includes all ungraded rows for the selected method.
- A format-only miss is a right answer in the wrong form. It still loses the strict points, and `inspect` and `compare` count it beside each score. The first lines of `compare` say how many questions scored lower only for the format, and how many answers have the right content in any format. An unclear answer has no single final answer to check, and it never counts as right. See the [grading rules](METHODOLOGY.md).
- With mixed difficulty, quick and standard have single-task fresh groups. Use thorough for a chance at an exploratory fresh interval. Each retained category, skill and difficulty group needs two graded tasks on both sides. A constant distribution or fewer than 12 graded tasks on either side still prevents an interval. There is no fresh significance test.
- `compare --fail-on-regression` exits nonzero when the exact test finds a drop. It also does when there is no test: several attempts for each question, fewer than six comparable Replay questions, the same snapshot twice, or a reviewed or regraded copy. A lower score, `--threshold` and a missing attempt alone never fail the check. By default a successful comparison exits zero. The exit code stays the same when the output goes to a program that stops reading early, such as `head`. A run that would contact a provider does not start in that case, because nobody would read what it involves. Use the report data to enforce any additional coverage policy.

Use `modelshot config --provider mock --model perfect --preset quick --repeats 1 --max-output-tokens 4096` to set safe local defaults. Network access and code execution permissions are never stored. See the [provider guide](PROVIDERS.md) before choosing a hosted model.

## Rust tasks

The default suite includes reading Rust iterator code. Add `--repository` for a small synthetic Rust project with two broken functions. Read the rules and three files, choose exact replacement expressions in two modules and predict the admission order before and after the fixes. A sixth point checks the shape of the five-field answer. This is a constrained repair exercise. It never opens a real checkout or runs model code.

```sh
modelshot snapshot --model mock:perfect --preset quick --repository --seed 42 --out repair.modelshot
modelshot inspect repair.modelshot --task replay-007
```

`--code` instead adds a standalone Rust program submission. Modelshot saves the answer and test cases by default. To run it, first read [the sandbox requirements](THREAT_MODEL.md#optional-rust-execution). A missing or unsuitable backend produces an explicit gap. The isolated backend can extract one complete Rust or unlabelled Markdown fence. Text outside the fence prevents extraction. The raw answer is preserved. The desktop exposes all three optional tasks under **New snapshot**.

## Interrupted captures

Network-backed CLI and desktop captures sync one private checkpoint row per completed observation. Successful saves remove the checkpoint. When using `--out trial.modelshot` the checkpoint is `trial.modelshot.pending`. Without a custom path, `history` lists unfinished captures in the personal directory.

```sh
modelshot recover trial.modelshot.pending --out recovered.modelshot
modelshot verify recovered.modelshot
```

Recovery uses only completed rows. It refuses a locked capture and damaged complete rows. A torn last row is disregarded. The first unfinished slot may have reached the provider and has unknown billing. Later slots are cancelled. Recovery never sends or retries a request, launches a program or erases its input. After saving, the original of the personal directory moves into the private folder `recovered/`, from the window and from the terminal. With `--keep` or `--out` it stays where it was. One beside a file of `--out` always stays, and its name is free again once you delete it. `modelshot recover` alone lists what is waiting there. With the name that you gave to `--out`, it finds the checkpoint beside it. Recovered records stay outside trend series. This protection applies to candidate captures, not a single standalone judge operation.

## Automatic snapshots

```sh
modelshot watch baseline.modelshot --every 6h --runs 4
```

The example uses the simulated baseline created above. Time units are `s`, `m`, `h`, `d` and `w`. Use an integer interval from one second to 365 days. The first new run is due after one interval. `--start-now` includes the immediate run in the limit. Each run repeats the named snapshot and is compared with it, not with the run before. It preserves replay prompts and generates new fresh tasks. Results go into personal history. Press Ctrl+C to stop. The request in progress ends first and its run is saved as a partial snapshot. The command to go on is printed. A second Ctrl+C ends at once. The last line says whether answers are kept in a checkpoint and names the command that saves them, see [interrupted captures](#interrupted-captures).

Only one run at a time executes within a schedule. Missed intervals are skipped. The time the computer sleeps counts toward the interval, and a run that was due meanwhile starts about half a minute after it wakes up. There is no background daemon or startup registration. Remote schedules require `--allow-remote` and a finite `--runs`. Request limits apply per run. OpenRouter's optional `--stop-at` applies across the active session using reported charges. The printed command to go on names what is left of it. A new schedule starts with the amount you give. The decreasing balance stays in the evidence and does not split a trend. A session stops after a run with no completions or an early endpoint abort. Never use a post-call stop threshold as a guaranteed dollar budget.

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

`modelshot review prose.modelshot` lists the answers that wait for a person. With `--task` it shows one and its criteria. Instead of a file you can type the verdict: one `--mark "pass:REASON"` or `--mark "fail:REASON"` for each criterion, in their order. In a file, use one boolean `pass` and nonempty `evidence` per criterion. An answer with an automatic grade takes a single mark.

An AI judge works only in a terminal and only for complete written answers. For a local judge already available in Ollama, use `modelshot judge prose.modelshot --task replay-007 --provider ollama --model LOCAL_ID --out judged.modelshot`. This sends the prompt, reference, rubric and answer to the judge. `--dry-run` shows what would be sent. A model that reasons before it answers often needs a higher `--max-output-tokens` than the default, for example 2048. Without a usable verdict the grade stays as it was, the reply is saved as evidence and the command says why and ends with exit code 1.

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
modelshot share latest.modelshot --baseline baseline.modelshot --out result.png
modelshot share latest.modelshot --copy
modelshot history --rebuild
modelshot power --pairs 50 --discordance 0.30 --effect 0.15
```

`share` makes an image for a post, or puts it on the clipboard. It holds scores, counts and settings, without questions and answers. `--text` prints the same in words. See [Share an image](MANUAL.md#share-an-image).

Without `--format` the ending of `--out` decides between HTML and JSON. Full reports contain private data. `--redact` keeps aggregate scores, coverage, counts, statistical warnings and the names of what changed between two runs, without the values. It omits prompts, answers, configuration, identities, per-task records, judge records, costs, token and latency details, history and private pack labels. A distinctive aggregate or small sample may still identify a run. `--with-history` includes matching, fully graded baseline and recheck records through that capture. A partial, recovered, reviewed or regraded record has no trend series. `--method deterministic`, `human` or `ai` selects a grading method on version 2 inspection, comparison or export. Read [the methodology](METHODOLOGY.md) before interpreting effects, confidence intervals, missing data or trends.
