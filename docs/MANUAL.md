# Modelshot manual

For help with a control, select the question mark beside it or press F1 while it has focus. You can also Ctrl-click the control (Command-click on macOS).

## Get started

### Overview

Modelshot saves benchmark questions, model responses and scores in a snapshot. Recheck a snapshot to compare runs.

**Replay** measures performance on the same questions across runs. **Fresh** uses a new sample. Fixed benchmarks have only a Replay score.

Scores can vary with sampling, settings, missing answers and provider changes. See [Interpreting score changes](#interpreting-score-changes).

Use a built-in benchmark, [create one](#new-benchmark) or download one from the [Marketplace](#marketplace-page).

Snapshots stay on this computer. A run can send questions to an authorized cloud provider or to a local server that may forward them. See [Data sent to providers](#data-sent-to-providers) and [Private information](#private-information).

For CLI equivalents, look for "In the terminal" or see [Command line basics](#command-line-basics).

### Quickstart

Compare two simulated snapshots offline. No account, API key or payment is required.

1. Select **New snapshot**. Use **Simulation**, **All correct** and **Quick**.
2. Select **Capture snapshot**. The result should read **All 12 answers earned full credit**.
3. Select **Recheck**, then **Change model**. Choose **Some incorrect** and select **Capture snapshot**.
4. Select **View 2 changed answers**. Compare **Before** and **After**, then read **Why this score**. Press the Down arrow to inspect the next answer.

Both scores fall from 100.0% to 66.7%. The simulated comparison shows **2 of 6 Replay questions scored lower** and **6/6 graded in each run**. The **Exact test** is **Inconclusive** with two losses and no gains.

Select **Analysis** for scores by group.

For a ready-made comparison, select **Tools**, then **Run offline example**. Each run saves two simulated snapshots in `examples` under the [data folder](#data-folder). They do not appear in **Snapshots**.

To run a real model, choose a [provider](#provider) and [review the requests](#review-requests). Cloud runs require authorization and may incur charges.

In the terminal, `modelshot demo` creates the example and prints the comparison.

### Guided tour

Explore a simulated comparison in eight steps. The tour sends no requests and incurs no charges.

Select **Take the tour** on the welcome page, under **Tools**, in [Settings](#settings-page), in [First steps](#first-steps) or via [Search](#search). After completion, the welcome page shows **Take the tour again**. Wait for any foreground run to finish before starting the tour.

The tour covers scores, the exact test, the answer map, individual answers, **Recheck** and the new snapshot form. Clicks outside the tour card have no effect. Press F1 or select the question mark for help.

| Control | Shortcut |
| --- | --- |
| **Next** or, on the last step, **Finish** | Right arrow or Enter |
| **Previous** | Left arrow |
| **End the tour** | Escape |

**Finish** leaves the new snapshot form open with your previous entries and restores your snapshot and [baseline](#baseline). Exiting early returns you to the previous page, or to the original snapshot if you started from a recheck form. If you had no open or saved snapshot, the example stays open. Dropping a file ends the tour and opens the file.

Each tour saves two files under `examples` in the [data folder](#data-folder), separate from your snapshots.

In the terminal, `modelshot demo` creates the same simulated example and suggests commands to try.

### First steps

The Snapshots page tracks four tasks after you save your first snapshot. The checklist disappears when you finish all four or save a sixth snapshot.

| Task | Completion |
| --- | --- |
| **Take the tour** | Select **Finish** in the [guided tour](#guided-tour). |
| **Take a snapshot** | Already complete when the checklist appears. |
| **Recheck it** | Save a [recheck](#recheck) in the app, on a schedule or from the terminal. The checklist opens the latest snapshot's recheck form without sending requests. |
| **Write your own questions** | Save a [benchmark](#new-benchmark) you created or edited in the app. Imports and downloads alone don't count. |

Completed items are disabled. Select **Hide** to dismiss the checklist. To restore it, enable **First steps** under **Getting started** in [Settings](#settings-page) or [restore defaults](#restore-defaults).

In the terminal, use `modelshot snapshot`, `modelshot recheck latest` and `modelshot benchmark new --out quiz.json`.

### Interface overview

Use the sidebar to switch pages. Each page lists its actions at the top.

| Sidebar item | Function |
| --- | --- |
| **New snapshot** | [Configure a run](#new-snapshot). |
| **Search…** | [Find pages, settings, snapshots and answers](#search). |
| **Snapshots** | [Open saved results](#snapshots-page). |
| **Benchmarks** | [Browse question sets](#benchmarks-page). |
| **Schedule** | Schedule repeated runs. **Active** indicates an [active schedule](#active-schedule). A count such as **3/12** tracks responses. |
| **Marketplace** | [Browse shared benchmarks](#marketplace-page). |
| **Recent** | Open up to seven recent snapshots, depending on window height. |
| **Manual** | Open or close [help](#contextual-help). |
| **Settings** | [Adjust the interface](#settings-page). |
| **Tools** | [Open files, start the tour or rebuild the index](#tools-menu). |

The arrows beside Modelshot navigate [back and forward](#back-and-forward). Under **Recent**, an older or external snapshot appears first when open. A bookmark marks the [baseline](#baseline). Hover over a row for the benchmark, provider and exact UTC timestamp.

Below 940 points of available width, excluding the manual, the [sidebar](#sidebar) collapses to icons. Hover for names and shortcuts. A dot marks an active schedule. Only the open snapshot remains under **Recent**. To collapse the sidebar manually, use Ctrl+B or the button beside Modelshot.

Ctrl with `+` or `-` changes the [text size](#text-size) and scales the interface. On macOS, use Command for Ctrl throughout this manual. See [Keyboard shortcuts](#keyboard-shortcuts).

Warnings appear above the page and confirmations at bottom right. Select **Dismiss** or take another action to clear them. After saving, **Show in folder** locates the file. If startup offers **Keep old file and reset defaults**, see [Damaged preferences](#damaged-preferences).

During a [run you start](#run-progress), only **Manual** and the collapse button remain available in the sidebar. Most shortcuts are disabled. Scheduled runs continue in the background.

In the terminal, `modelshot --help` lists commands. Both interfaces use the same files.

### Back and forward

Navigate the last 50 steps in this session. Modelshot restores the selected results tab, filter, answer and form entries.

| Control | Back | Forward |
| --- | --- | --- |
| Arrows beside Modelshot | Left | Right |
| Keyboard | Alt+Left | Alt+Right |
| Mouse | Rear side button | Front side button |

On macOS, use Command for Alt. In text fields these shortcuts move the cursor. The onscreen arrows, mouse buttons and dedicated Back and Forward keys still work.

- Pages, snapshots, benchmarks, tabs and manual sections count as steps. Filters, answers, searches and pre-run reviews do not.
- Navigation never starts a run or restores permissions. Authorize the run again after returning to a form. Benchmark drafts persist until saved or discarded.
- Over the manual, mouse buttons navigate sections even during a run. At either end of a docked manual they navigate pages unless a run is in progress.
- Otherwise, navigation is disabled during a foreground run, dialog, search, tour or **Review answer**. Navigation closes menus and panels such as **Export report**.

In the terminal, there is no navigation history for app pages.

### Search

Search locally across pages, settings, snapshots, models, benchmarks and answers. Use the arrow keys to select a result and Enter to open it.

Select **Search…** or press Ctrl+K or Ctrl+F (Command on macOS). Escape or a click outside closes search. Search is unavailable during a foreground run or dialog.

Type part of a name. All words must match the name or description. Settings and **Schedule** also match related terms. For example, "money" finds **Stop after reported USD**.

| Group | Results |
| --- | --- |
| **Go to** | Pages, comparisons and this manual |
| **Settings** | Snapshot, schedule and app options. With a snapshot open, also **Recheck**, **Share**, **Export report** and results sections |
| **Saved snapshots** | All listed snapshots, newest first |
| **Saved models** | [Models](#saved-models) saved locally |
| **Settings profiles** | [Saved request settings](#settings-profiles) |
| **Benchmarks** | Built-in and library benchmarks |
| **Actions** | **New benchmark**, **Open snapshot…**, **Rebuild index** and other actions |
| **Appearance** | Theme and sidebar controls, applied immediately |
| **In the manual** | Up to five sections. Enter at least three letters or a question. |
| **Answers in the open snapshot** | Up to 50 matches. Enter at least two letters. |

Selecting an action runs it. Selecting a setting highlights it without changing its value. Unavailable settings explain why and link to the prerequisite.

Answer search highlights matches in questions, expected answers and model responses in the open snapshot. Comparisons include earlier answers to repeated questions. Other snapshots are excluded. For help only, use **Search the manual**.

Search never sends questions to a model or authorizes a run.

In the terminal, use `modelshot find SNAPSHOT WORDS` for answers, `modelshot history --search WORDS` for snapshots, `modelshot benchmark list --search WORDS` for benchmarks and `modelshot manual WORDS` for help.

### Contextual help

Open the manual for a control without activating it. For example, you can check what capturing a snapshot does without starting a run.

- Hover over a question mark for a summary or click it for the full section.
- Hold Ctrl (Command on macOS) to outline documented controls. A label such as **Manual: Provider** identifies the section. Click while holding the key to open it.
- Press F1 for the focused control or current page. Tab moves focus.

At about 1,160 points wide, help opens beside the page so you can keep working. In narrower windows it overlays the page. Click outside to close it. Form entries are preserved.

Select **Manual** in the sidebar to resume at the last section or start at the beginning. During a foreground run, it opens beside the run.

| Control | Action |
| --- | --- |
| **Search the manual** | Match all words. Enter a question or paste an error message. Press Enter for the best match. |
| **Contents** | List all sections. |
| **Back** | Return after following a link. |
| **Read the whole manual** | Switch to full page. |
| **Read beside the page** | Return to the side panel. |
| **Save as PDF…** | Export the entire manual. |
| **Close the manual** | Return to the page. Escape also works, as does F1 in overlay mode. |

**Read the whole manual** and **Save as PDF…** are unavailable during a run or over a panel such as **Review answer**.

Help works offline. External links copy the URL for you to paste into a browser. See [Glossary](#glossary) and [Troubleshooting](#troubleshooting).

In the terminal, append `--help` to a command for options or run `modelshot manual WORDS` to print a section.

### Closing Modelshot

Modelshot asks for confirmation before ending a run or schedule, discarding a draft or review, or losing an unsent publication, rating or report. Otherwise it closes immediately.

In **Close Modelshot?**, select **Keep it open** or press Escape to return. **Close** discards the listed changes. A second close request confirms after 2.5 seconds. Double-clicking or holding a key cannot confirm.

On macOS, **Quit**, Command+Q and signing out bypass confirmation. Start Modelshot without a file to reopen an unsaved benchmark. You can [recover](#interrupted-damaged-and-duplicate-files) received answers. Other unsaved changes are lost.

> If you close the window during a run with a cloud provider, a request that was already sent can still finish and cost money.

During a run, **Closing Modelshot** waits for the current request and saves its response. If saving fails, the app stays open and explains why.

- **Keep it open** at this stage leaves the app open but stops the run and schedule.
- **Close now** exits immediately. You can recover earlier answers at the next start.

Closing ends the [schedule](#schedule). Completed snapshots remain saved. Set up a new schedule to resume.

To keep unsaved work, select **Keep it open** in the initial dialog.

- Finish the [review](#review-an-answer) or save the draft under **Benchmarks**, including any pending [spreadsheet rows](#import-from-a-spreadsheet).
- Return to [Publish a benchmark](#publish-a-benchmark) to submit the form. Closing discards the form but keeps the benchmark in your library.
- Submit pending ratings, reports and [moderation](#moderation-page) reasons before closing.

Snapshots, saved benchmarks, settings, text size and the pinned [baseline](#baseline) persist. Snapshot form entries reset unless saved with [Save defaults](#save-defaults). Run permissions expire and unsaved [API keys](#remember-a-key) leave app memory.

After a crash, [recover saved responses](#interrupted-damaged-and-duplicate-files) from cloud or local server runs.

In the terminal, press Ctrl+C once to finish the current request and save responses. Press it twice to exit immediately. The last line lists what was saved.

### Glossary

These terms describe how Modelshot runs benchmarks and compares results.

| Term | Definition |
| --- | --- |
| [Attempt](#attempts-per-task) | One planned response to a question. |
| [Baseline](#baseline) | The snapshot used as the reference for a comparison. |
| [Benchmark](#benchmarks-page) | A set of questions with expected answers. |
| Category, skill | Labels that group questions in the results. |
| Checkpoint | The saved answers of an unfinished run. |
| [Coverage](#graded-coverage) | How many planned answers are graded. |
| Criterion | One grading rule worth one point. |
| [Data folder](#data-folder) | Default location for local Modelshot files. |
| [Endpoint](#server-address) | The server address for model requests. |
| [Exact test, p](#interpreting-score-changes) | Given all changes in full credit, the probability of a split at least as uneven in either direction if gains and losses are equally likely. |
| [Expected answer](#evidence-for-one-answer) | Reference answer for grading. |
| [Family](#question-versions) | One problem in one or more versions. |
| [Format-only](#right-answers-in-the-wrong-format) | Correct content in the wrong format. |
| [Fresh](#fresh-score) | Questions generated or selected separately for each run. |
| Full credit | Every point earned. |
| Graded, ungraded | With a score, or without one. |
| [Grading](#grading) | Giving points to an answer. |
| [Index](#rebuild-index) | A rebuildable list of your snapshots. |
| [Interval](#interval) | Time between scheduled start times. |
| [Interval, 95%](#interpreting-score-changes) | Exploratory range for the estimated score change. |
| [Judge](#ai-judge) | A model that grades written answers. |
| [Judgment](#review-an-answer) | A grade that you give to an answer. |
| Latest | The snapshot compared with the baseline. |
| [Level](#difficulty) | The planned difficulty, from 1 to 3. |
| [Library](#your-library) | The benchmarks saved on this computer. |
| Local server | A model server running on this computer. |
| [Marketplace](#marketplace-page) | Catalog of shared benchmarks. |
| Pin | To make a snapshot the baseline. |
| Point | A unit of length that grows with the text size. |
| [Preset](#benchmark-size) | A built-in size, such as **Quick**. |
| [Provider](#provider) | The service or program running the model. |
| [Reasoning effort](#reasoning-effort) | Requested level of reasoning for supported models. |
| [Recheck](#recheck) | A new run using a saved snapshot's Replay questions. |
| [Recovered](#simulated-and-partial-tags) | Saved from a run that was interrupted. |
| [Regrade](#regrade-offline) | To grade saved answers again. |
| [Replay](#replay-score) | Questions repeated word for word. |
| [Review](#review-an-answer) | A grade from a person. |
| [Rubric](#grading-method) | The rules for grading an answer. |
| Run | One pass through the questions. |
| [Saved model](#saved-models) | A model kept in your own list. |
| [Schedule](#schedule) | Rechecks at a set interval. |
| Score | The average share of points earned. |
| [Seed](#seed) | A number that determines which questions Modelshot generates. |
| [Settings profile](#settings-profiles) | A saved group of options. |
| [Simulated](#simulated-and-partial-tags) | Scripted answers, without a real model. |
| Snapshot | One saved run with its grades. |
| [Status](#response-statuses) | What happened to a request. |
| Task | A question with its grading rules. |
| Track | Either Replay or Fresh. |
| [Variant](#question-versions) | One version of a problem in a family. |

## Saved snapshots

### Snapshots page

Open saved snapshots and compare their Replay and Fresh scores. The pinned baseline appears first, followed by snapshots grouped by age, newest first.

Before your first snapshot, see [Quickstart](#quickstart).

| Control | Action |
| --- | --- |
| **3 saved on this computer** | Hover over the count to see the folder. |
| **Search snapshots** | Filter by model, provider or benchmark. **Clear search** restores all rows. |
| Folder icon | [Open a file](#open-a-snapshot-file) from any folder. |
| **Compare** | [Compare two snapshots](#compare-two-snapshots). |
| **New snapshot** | Available here when the sidebar is collapsed. |

Above the list, check for [file warnings](#interrupted-damaged-and-duplicate-files), [first steps](#first-steps) and [score history](#score-history). **Baseline, from another folder** identifies an external file. **Baseline, its file is no longer here** indicates a missing file.

- Provider initials include **An** for Anthropic and **Ol** for Ollama. The computer, flask and sheet icons indicate a local server, a simulation and imported answers, respectively.
- Each row lists the model, [status tags](#simulated-and-partial-tags), benchmark, provider and age. After 30 days the date replaces the age. Hover for the UTC timestamp.
- **Replay** and **Fresh** scores include graded counts such as **6/6 graded**. If grades are missing, the count appears first, for example **4/6 graded**. Only graded answers contribute to the score. A dash means no questions in that track.

Use the bookmark to pin or unpin a [baseline](#baseline). Other rows then offer **Compare with the baseline**.

To delete a snapshot, open **Details**, find the path under **File** and delete the file outside the app.

> Keep a backup. Modelshot cannot restore deleted files.

In the terminal, `modelshot history` lists snapshots and `modelshot inspect SNAPSHOT` displays one.

### Open a snapshot file

Open a snapshot from any folder without modifying the original file. The file size limit is 64 MiB.

- Select **Tools** then **Open snapshot…**, or press Ctrl+O (Command+O on macOS).
- Use the folder icon on the [Snapshots page](#snapshots-page) or **Open a snapshot file…** on the welcome page.
- Drop a file on the window. Only the first file opens. Linux Wayland sessions do not support dropping files. Wait for any foreground run or [review](#review-an-answer) to finish. Scheduled runs allow drops.
- Launch the app with a file path.

```sh
modelshot-desktop before.modelshot
```

The file dialog starts in `snapshots` and lists all files. Snapshots usually end in `.modelshot`. A `.modelshot-pack` file opens in **Benchmarks** for [import](#import-a-benchmark).

Modelshot verifies file integrity and recalculates automatic scores locally without running embedded code. These checks cannot establish authorship or confirm that a model produced the answers. If [verification fails](#a-file-does-not-open), the current page stays open.

The file opens under **This snapshot**. In a comparison, a file selected through the dialog replaces the later snapshot. To include an external file in **Snapshots**, copy it to `snapshots` in your [data folder](#data-folder) with a unique `.modelshot` filename.

You can view, pin and export version 1 snapshots.

In the terminal, `modelshot inspect FILE` also accepts an ID prefix, `latest` or `baseline`.

### Score history

The Snapshots page charts the latest eligible snapshot and its comparable predecessors. At least two complete snapshots in that series are required.

A series uses the same provider, model, settings, benchmark, Replay questions, attempt count and grading rules. Changing the timeout or request limit starts a new series. Changing **Stop after reported USD** does not.

The chart excludes partial, recovered and version 1 snapshots, plus copies created by a [review](#review-an-answer), [judge](#ai-judge) or [regrade](#regrade-offline). Older series stay hidden even if the latest has only one snapshot. [Recheck](#recheck) with unchanged settings to extend it.

- **Replay** uses a solid line and filled points. **Fresh** uses a dashed line and open points, omitted for fixed benchmarks. A ring marks nearly equal scores.
- The scale runs from 0% to 100%. First and last dates use UTC. Equal spacing shows run order, regardless of elapsed time.
- Hover for scores, graded counts and time. Select a point to open its snapshot. A halo marks the open one. Keyboard users can select a row below the chart.

A decline in scores alone cannot establish that the model changed.

In the terminal, `modelshot trend` shows scores and changes for the latest series. Use `modelshot trend SNAPSHOT` for another snapshot.

### Baseline

Pin one snapshot as the reference for comparisons and new schedules. Pinning leaves the file unchanged.

Prefer a complete snapshot. Missing grades in a **Partial** baseline may bias results.

- Select the bookmark in [Snapshots](#snapshots-page) or above an open snapshot. To unpin, select the filled bookmark in the list. The filled bookmark above an open snapshot is read-only.
- In a [comparison](#compare-two-snapshots), use **Baseline**.
- Under [Schedule](#schedule), use **Snapshot to repeat** for the 12 newest snapshots or **Choose a file…** for another. With a baseline pinned, select **Choose another** or **Keep the current one**.
- Saving a [recheck](#recheck) pins the snapshot under **Questions to repeat**, even if you stopped early. Leaving without starting restores the previous baseline.

**Compare** uses the pinned baseline for compatible snapshots. Active schedules keep their original snapshot. Changing the baseline preserves new snapshot form entries but clears run authorization.

**Run offline example** temporarily replaces the baseline until you switch snapshots or sidebar pages.

| Message | Effect |
| --- | --- |
| **Baseline pinned. Open another run to compare or start a recheck.** | The pin persists across restarts. |
| **Pinned for this session. Only personal snapshot pins are restored on restart.** | This file is outside the saved list. Restarting clears the pin. |
| **PARTIAL baseline pinned. Missing answers may bias comparisons.** | Check graded coverage. |
| **The pinned snapshot is missing or changed, so nothing is pinned now. Choose a baseline in Snapshots.** | The file moved, changed or was deleted. |
| **The baseline was changed in the terminal or in another window.** | The pin updates immediately. Open snapshot and schedule forms keep the previous baseline until you leave. |

Version 1 snapshots support pinning but cannot be rechecked or scheduled.

In the terminal, `modelshot baseline SNAPSHOT` pins a snapshot, `modelshot baseline` displays it and `modelshot baseline --clear` unpins it. Changing the pin during a recheck leaves that run's comparison unchanged.

### Simulated and partial tags

Tags beside the model name describe the source and completeness of the results. A comparison shows a tag if it applies to either snapshot.

**Simulated**

**Simulation** and the offline example use scripted answers. Simulated snapshots cannot be compared with real ones.

**Partial**

At least one planned answer lacks a grade. Common causes include failed, refused, truncated or timed-out [requests](#response-statuses), stopped runs, request or spending limits, blank imports, pending [reviews](#review-an-answer), and [code](#code-execution) that timed out or never ran.

Missing answers are excluded from the score. This can bias it in either direction. Check [graded coverage](#graded-coverage), for example **4/6 graded**.

Open **Answers** and select **Ungraded** to identify gaps. Modelshot cannot retry only the missing questions. Resolve any request failures, then recheck the baseline or capture a new snapshot.

**Recovered**

An interrupted run was recovered with all answers graded. Missing grades produce the **Partial** tag instead. Both kinds are excluded from [score history](#score-history).

In the terminal, lists and results use `SIMULATED` and `PARTIAL`.

### Interrupted, damaged and duplicate files

The Snapshots page flags interrupted runs, invalid files and duplicates. Notices update when you move, replace or delete files.

**A run was interrupted**

After an interrupted cloud or local server run, the `.pending` file contains saved answers. Select **Recover offline** to open them as a snapshot, usually **Partial**. Recovery sends no requests and moves the original file to `recovered` in the [data folder](#data-folder).

The first unanswered request is **Interrupted** and may have been billed. Remaining requests are **Cancelled** because they were never sent.

| Message | Action |
| --- | --- |
| **This run is no longer waiting. It ended or was recovered in another window, and the list is up to date now.** | None. |
| **This run is still going on. Wait until it ends, or stop it.** | Check other windows or the terminal. |
| **The answers in this file cannot be read.** | The file may be damaged or require a newer version. Update Modelshot or move the file. |

**Invalid snapshot**

Unverified files stay on disk but are excluded from the list. Possible causes include truncation, manual edits, size over 64 MiB, a newer file format or a provider key matching an environment variable.

Hover over the filename for the path. [Open the file](#open-a-snapshot-file) for the exact error. Restore a backup if available.

**Duplicate files counted once**

The count in parentheses shows extra copies. Open the row to review paths before deleting any duplicates.

**Index unavailable. Reading local files directly.**

The list may load more slowly. Snapshots remain intact. See [Rebuild index](#rebuild-index).

In the terminal, `modelshot history` lists affected files. `modelshot recover FILE` saves answers from an interrupted run.

## Take a snapshot

### New snapshot

Choose a model, benchmark and request settings. Modelshot saves the questions, answers and scores together in a snapshot.

Select **New snapshot** or press Ctrl+N (Command+N on macOS). With the defaults (**Simulation**, **All correct** and **Quick**), the run is offline, free and requires no account.

- **Model** selects the [provider](#provider) and [model identifier](#model-identifier).
- **Benchmark** selects a [built-in size or custom benchmark](#benchmark-size).
- **Advanced settings** controls [attempts, limits and generation settings](#advanced-settings).
- **Review questions** previews [prompts](#questions-in-a-run). For built-in benchmarks with cloud or local servers, this option appears on the review page.

The summary shows the question count, [destination](#data-sent-to-providers) and any [code execution](#code-execution) option. Filled cells mark Replay questions and empty cells mark Fresh questions.

| Provider | Next step |
| --- | --- |
| Simulation | **Capture snapshot** starts immediately. |
| Cloud, Ollama or Local server | **Review snapshot** opens a preview without sending questions. |
| Manual import | **Prepare answer sheet…** or **Import answers…**. See [Manual import](#manual-import). |

If the button is disabled, check the highlighted fields. Supply a model ID or import label and remove any API key from the model name field.

To test a cloud connection, limit the initial run.

1. Choose a provider under **Cloud** and fill in the [API key](#api-key) field.
2. Select **Load models** and choose a [model](#model-list).
3. Keep **Quick** and select **Review snapshot**.
4. Set [Max requests](#max-requests) to 2, authorize the run and start it. The run can send at most two benchmark requests, including retries. Both may be billed. The snapshot will be **Partial**.
5. For a baseline, capture a complete snapshot after reviewing your limits.

For **Ollama** or **Local server**, start the server first. No key is required.

Simulated and real snapshots cannot be compared. When scheduling a real model from a simulated snapshot, **Take that snapshot** opens this form with only the selected provider, model and server address.

Entries persist during this session. A [recheck](#recheck) uses a separate form. **Start new instead** restores this one. Use [Save defaults](#save-defaults) for future sessions.

Results open automatically. Files are saved under `snapshots` in your [data folder](#data-folder). Select **Recheck** to reuse the Replay questions for a paired comparison. A new snapshot can use different questions.

In the terminal, `modelshot snapshot` uses your defaults.

### Provider

The provider determines where Modelshot sends questions and whether requests may be billed. Modelshot sends text only and enables no tools.

**Cloud** providers require an account and [API key](#api-key) and **may charge your account**.

- **Anthropic** hosts Claude. **OpenAI** and **Google Gemini** host their own models.
- **OpenRouter** routes requests to other hosts. Modelshot records the host if reported. Only OpenRouter supports [Stop after reported USD](#stop-after-reported-usd).

**On this computer** offers four keyless options.

- **Simulation** uses [scripted responses](#simulated-responses). It appears as **Simulation (offline)** during rechecks, schedules and runs.
- **Ollama** requires a running server and an installed model. Modelshot records the digest and quantization when Ollama reports the same model file before and after a response. Long prompts may require a larger context window and more memory.
- **Local server**, also called **Local OpenAI-compatible**, requires an OpenAI-compatible endpoint on this computer that accepts requests without a key.
- **Manual import** grades [answers collected elsewhere](#manual-import).

A key icon indicates an available [API key](#api-key). A padlock indicates an inaccessible saved key, for example in a locked password store. Neither confirms provider acceptance.

| Setting | When switching providers |
| --- | --- |
| Model identifier, server address, system prompt | Restored when you return to that provider during the session |
| API key | Kept separately for each provider |
| Authorization to send requests, incur charges or run code | Cleared |
| Benchmark, attempts, seed, limits and generation settings | Retained |

Check for incompatible values. **Anthropic**, for example, rejects a temperature of 1.5. An active [settings profile](#settings-profiles) also applies to the new provider, including any system prompt in the profile.

Cloud connections were tested with simulated responses only. Use a low [Max requests](#max-requests) value for your first cloud run.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Simulation | One of the eight | Yes | Yes |

In the terminal, add `--provider NAME` to `modelshot snapshot` or `modelshot recheck`. Supported names are `ollama`, `compatible`, `openai`, `openrouter`, `anthropic`, `gemini` and `mock`.

### API key

Set an API key for each cloud provider. Modelshot sends the key only to that provider and keeps it out of its own files.

Choose a cloud provider and select **Get a key**. A chat subscription may not include API access. Create a separate key so you can revoke it independently, and set a spending limit with the provider.

Paste the key into **API key** on the setup, recheck, schedule or review page. Each provider has a separate, masked field. Typing or pasting sends nothing. Changing or removing a key resets your approval for the run.

- Modelshot sends the key over an encrypted connection when you choose **Load models**, press Enter in the form's key field or run authorized requests. **OpenRouter** also receives it for cost lookups.
- The key stays in memory after a run until you choose **Remove key** or close Modelshot. A running schedule keeps its own copy until it ends, even if you clear the field.
- Saving a key in the system password store is optional. See [Remember a key](#remember-a-key). Modelshot has no control over clipboard copies.

> Use only the API key field. Snapshots include model identifiers and system prompts. Modelshot blocks keys it recognizes but cannot detect every key.

You can also set an environment variable before starting Modelshot. Restart after changing it. Modelshot ignores `.env` files.

| Provider | Environment variable |
| --- | --- |
| Anthropic | `ANTHROPIC_API_KEY` |
| OpenAI | `OPENAI_API_KEY` |
| Google Gemini | `GEMINI_API_KEY` |
| OpenRouter | `OPENROUTER_API_KEY` |

A key in the field takes precedence. **Using OPENAI_API_KEY from the environment** identifies the source. Select **Change** to override it for this session. Modelshot rejects keys with spaces or another provider's prefix.

- **No key yet.** Enter a key before running.
- **Key ready** means the key is available but untested.
- **Key accepted** means the provider returned a model list. Check your account separately for available credit.
- **The key is incomplete or contains spaces. Copy it again.** Keys must be at least 8 characters long.
- **This looks like a key for Anthropic, not for OpenAI.** Check the selected provider.
- **OpenAI did not accept this key. Copy it again or create a new one.** The provider refused it.

`HTTP 401` usually indicates an invalid or revoked key. `HTTP 403` usually indicates insufficient permissions. Either response or Google's `HTTP 400 API_KEY_INVALID` stops the run immediately. Remaining questions appear as **Not sent**. Other rejection codes stop the run after three failures.

If a reply contains your key, Modelshot discards the reply and stops the run. See [Requests fail](#requests-fail).

In the terminal, Modelshot checks the provider's environment variable first, then the saved key. `modelshot snapshot --key-from ask` prompts for a key and discards it after the run.

### Remember a key

You can save a separate API key for each provider in your operating system's password store.

Paste the key into the setup form. Select **Save this key securely in GNOME Keyring** on Linux or **Save this key securely in Windows Credential Manager** on Windows. The review page omits this option. Modelshot leaves the store closed unless you opt in. On startup, a saved key takes precedence over an environment variable.

| System | Storage |
| --- | --- |
| Linux | GNOME Keyring must be running and password-protected. Modelshot cannot verify encryption in KWallet or KeePassXC. |
| Windows | Windows Credential Manager keeps keys on this computer only, even for work accounts. |
| macOS | Saving is unavailable. Modelshot's signature changes with each release, which could trigger repeated password prompts. |

Alternatively, paste the key each session or set an environment variable. See [API key](#api-key).

> Avoid saving keys on shared accounts. Administrators and programs running under your account may have access. Encryption depends on your password. Modelshot cannot detect an unprotected Windows account.

Before saving on Linux, Modelshot writes a test value, checks that the keyring file is encrypted and contains no readable copy, then deletes the test value. Entries have names like `Modelshot: Anthropic API key`.

Clear the checkbox to delete the saved copy and keep using the key until you close Modelshot. **Remove and delete** also clears the field.

- To replace an earlier key, enter the new one and select the checkbox. **Use it** restores the saved key and **Delete it** removes it.
- **Your key is saved. The password store is locked.** Choose **Unlock** and enter your system password if prompted. Modelshot never unlocks the store automatically.
- If the store is unavailable or Modelshot cannot verify encryption, the key works for this session only. If the keyring lacks a password, set one and try again.
- **Your password store no longer has a password, so this key is readable in its file. Clear the box to delete it.** Consider revoking the key with your provider.
- **The saved copy could not be deleted.** Follow the instructions to remove it manually.
- **Another program saved a newer key, so nothing was deleted.** Choose **Delete it** to remove the newer key.

`kept-keys.json` in your [data folder](#data-folder) lists providers with saved keys. It contains no keys.

In the terminal, use `modelshot key save PROVIDER` to save a key, `modelshot key list` to list providers and `modelshot key forget PROVIDER` to delete a key.

### Model identifier

The model identifier is the name the provider expects in API requests. Modelshot records it in the snapshot.

Enter the identifier or choose it from the [model list](#model-list). The chat interface may use a different name.

- **OpenRouter** uses names of the form `VENDOR/MODEL`.
- **Google Gemini** needs the bare name, without `models/` in front.
- **Ollama** and **Local server** use the names of the models that you installed there.
- **Manual import** calls the field **Model name**. Any label will do.

Rechecks and schedules reuse the previous identifier. Select **Change model** to edit it or **Save this model** to [save it locally](#saved-models).

Modelshot sends unlisted identifiers exactly as typed. Without a list, it cannot check the name before a run. A typo usually causes a **Provider error**. Three identical failures stop the run.

Providers may point an alias to a newer model. Modelshot also records any model name and version reported in the response. See [Model and configuration](#model-and-configuration).

> Never enter an API key here. Modelshot rejects known key prefixes with **This looks like an API key.** Other keys could be sent and saved.

Check for hidden characters, excessive length or an invalid Gemini identifier if Modelshot rejects a name.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Empty | 1 to 256 bytes | Yes | Yes |

In the terminal, write it after `--model`, as in `modelshot snapshot --provider ollama --model llama3.2`.

### Model list

Load the provider's model list without sending any benchmark questions.

Choose **Load models** or press Enter in the [API key](#api-key) field. Cloud providers require and receive the key. Modelshot never requests the list automatically. **Cancel** stops waiting and **Refresh** repeats the request.

Type part of a name to filter the list. Click a row or use the arrow keys and press Enter. The arrow beside the field reopens the list.

| Provider | Additional details, when available |
| --- | --- |
| Anthropic and OpenRouter | Name, release date, context window in tokens, retirement date |
| OpenAI | Release and retirement dates |
| Google Gemini | Name and context window in tokens |
| Ollama and Local server | None |

Dated models appear newest first. **Deprecated** or **Retires** warns that future rechecks may fail. Hover over **Retires** for the date. Models unlikely to support individual text questions appear under **Other uses, like images, sound or batches**. The list shows up to 5,000 models. You can type other identifiers directly.

This request falls outside [Max requests](#max-requests). Providers do not specify whether it is free. The list stays in memory only. Changing the key or server address clears it.

- If the provider rejects the key, check it or create another. If only listing is blocked, try entering the identifier directly.
- For rate limits, wait and retry. For connection failures, check your network. Requests time out after 20 seconds for cloud providers and 5 seconds for local servers.
- **No server responded at** followed by an address means you should check the server is running and verify the [server address](#server-address).
- **Your local server asks for a key, and Modelshot sends none to local servers.** Disable the key requirement on the local server.

Model listing was tested with simulated servers only.

In the terminal, run `modelshot models --provider PROVIDER`. For a cloud provider, supply an API key and add `--allow-remote`.

### Saved models

Save up to 200 models on this computer to reuse their provider, identifier and server address. Entries contain no API keys.

Select **Save this model** below the identifier. **Edit…** opens the saved entry. **Simulation** and **Manual import** cannot be saved.

Select **Choose a saved model** above the providers. Selecting an entry sends nothing and resets run approval. The benchmark, seed and settings stay the same. A system prompt from another provider does not carry over.

Open **Saved models** with **Manage…** or [search](#search).

- **Use** loads an entry. **In the form** marks the current model.
- Select **Edit**, enter up to 80 characters in **Alias (optional)** and choose **Save changes**. Aliases must be unique within a provider.
- The cross deletes an entry immediately. **Undo** works until your next action or until you close the window. Existing snapshots are unaffected.

Duplicate entries have the same provider, identifier and address. Keep keys in the [API key field](#api-key). If another process changed an entry, reopen the list. If saving fails, check disk space and permissions. The old entries remain intact.

The app and CLI share `saved.json` in your [data folder](#data-folder). It stores models and [settings profiles](#settings-profiles) in plain text.

If Modelshot cannot read the file, it leaves it untouched. Open **Details** to investigate. **Keep old file and start over** moves it to a folder beginning with `saved-before-reset-` and creates an empty list.

In the terminal, `modelshot saved model list` lists entries and `modelshot snapshot --saved-model NAME` selects one.

### Simulated responses

Simulations use scripted answers to demonstrate scoring without querying a model.

- **All correct** returns every expected answer.
- **Some incorrect** gets the first and third questions in each group of six wrong. With **Quick**, 4 of 12 are wrong and both scores are 66.7%.
- **Some unavailable** marks the first two in each group of six **Timeout** and **Rate limited**. Graded answers still score 100%, but the snapshot is **Partial**. Check the graded count alongside the score.

To compare results, capture **All correct** and choose **Recheck**. Under **Change model**, select **Some incorrect** and run again.

Two types of [extra tasks](#extra-tasks) still need human or container grading. You cannot compare a **Simulated** snapshot with a real one. Details, reports and the CLI use `perfect`, `regressed` and `flaky` respectively.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| All correct | One of the three | Yes | Yes |

In the terminal, use `modelshot snapshot --model mock:perfect`, `mock:regressed` or `mock:flaky`.

### Benchmark size

Larger benchmarks can detect smaller changes but take longer and may cost more. Rechecks use the original size.

| Choice | Questions | Input, about |
| --- | --- | --- |
| **Quick** | 6 Replay and 6 Fresh | 14,000 tokens |
| **Standard** | 25 Replay and 25 Fresh | 95,000 tokens |
| **Thorough** | 50 Replay and 50 Fresh | 240,000 tokens |

Estimates assume mixed difficulty, one attempt and input only. [Extra tasks](#extra-tasks) increase the question count. Rechecks repeat Replay questions and resample Fresh questions, so a Fresh question can recur.

Use **Quick** to test a connection. It gives no uncertainty range. At **Mixed** difficulty, **Standard** can show a range for Replay and **Thorough** for both Replay and Fresh. See [Interpreting score changes](#interpreting-score-changes).

Select **Your own** to use a custom benchmark.

- Pick a version from [your library](#your-library). Check the author or terms to distinguish similar entries.
- **Write a new benchmark** opens the Benchmarks page. See [New benchmark](#new-benchmark).
- **Choose a file…** opens a `.modelshot-pack` without adding it to your library. Reselect the file after any edits.

The tile shows the name and question count. Check the note below it for [question versions](#question-versions). **Review questions** shows all questions for any provider. Choose a built-in size to restore [Extra tasks](#extra-tasks), [Difficulty](#difficulty) and [Save defaults](#save-defaults).

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Quick | A built-in size or your own benchmark | Only a built-in size | Yes |

In the terminal, use `modelshot snapshot --preset quick`, `standard` or `thorough`. `--pack NAME` uses a benchmark of your own.

### Advanced settings

Available settings depend on the provider, benchmark and type of run.

| Option | Shown for |
| --- | --- |
| [Extra tasks](#extra-tasks), [Difficulty](#difficulty) | A new snapshot with a built-in benchmark |
| [Attempts per task](#attempts-per-task) | A new snapshot |
| [Seed](#seed) | A new snapshot, or a recheck as **Fresh seed**, unless the questions of the benchmark are fixed |
| [Server address](#server-address) | Ollama and Local server |
| [Settings profile](#settings-profiles), [Output token cap](#output-token-cap), [Retries](#retries), [Timeout](#timeout), [Temperature](#temperature), [Top p](#top-p), [System prompt](#system-prompt) | Cloud providers, Ollama and Local server |
| [Reasoning effort](#reasoning-effort) | OpenAI, OpenRouter and Local server |
| [Save defaults](#save-defaults) | A new snapshot with a built-in benchmark |

Schedules repeat the baseline questions, so only request settings apply. The section is hidden if no options apply.

Use the minus and plus buttons, drag a value or click to type. Invalid entries such as `4k` leave integer fields unchanged. A red outline flags invalid text. If the run button is disabled, check the message beside it and expand the section to correct the value.

In the terminal, run `modelshot snapshot --help` to list all settings.

### Extra tasks

Each extra task adds one Replay question and one Fresh question to a built-in benchmark. Each question has the same weight regardless of its point value.

| Task | Name in question list | Grading |
| --- | --- | --- |
| **Written rubric** | **Grounded explanation** | Explain a fictional company policy for 3 points. A [human or AI reviewer](#review-an-answer) must grade it. |
| **Rust submission** | **Rust stdin** | Submit a complete Rust program for 31 points. Grading requires permission to [run it in a container](#code-execution). |
| **Multi-file repair** | **Rust repository repair** | Fix two errors across three Rust files and report the results for 6 points. Modelshot grades immediately without running code. |

An ungraded answer makes the snapshot **Partial** and excludes it from [score history](#score-history), even after review. A graded extra task prevents a Fresh uncertainty range because it has only one Fresh question of its kind.

At **Mixed** [difficulty](#difficulty), extra tasks use level 1 for **Quick**, 2 for **Standard** and 3 for **Thorough**. A fixed level applies to all tasks.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| All off | On or off, each | Yes | Yes |

In the terminal, add `--code`, `--writing` or `--repository` to `modelshot snapshot`.

### Difficulty

Higher levels use longer lists, more rules and longer documents. The levels describe question construction and have no measured difficulty scale.

**Mixed** cycles through all three levels. In **Quick**, each level contributes two Replay and two Fresh questions. If scores stay near 0% or 100%, try a fixed level to make changes easier to detect.

| Level | Approximate input for Quick |
| --- | --- |
| **1** | 2,500 tokens |
| **2** | 14,000 tokens |
| **3** | 64,000 tokens |

Level 3 can increase runtime and cost. Check that the model's context window can accommodate a single question of up to 32,000 tokens.

A [recheck](#recheck) keeps the original difficulty. Comparisons require matching levels.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Mixed | Mixed, 1, 2 or 3 | No | Yes |

In the terminal, use `modelshot snapshot --difficulty 2`.

### Attempts per task

Multiple attempts show how much answers vary under identical settings. Each attempt sends a separate request without previous answers.

Modelshot averages the graded attempts for each question. [Scores by skill](#scores-by-skill) shows variation within tasks.

With 3 attempts, **Quick** plans 36 requests instead of 12. Extra requests increase runtime and potential cost.

Only one attempt per question qualifies for the exact test. Rechecks keep the original attempt count because comparisons require matching counts.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| 1 | 1 to 10 | Yes | Yes |

In the terminal, use `modelshot snapshot --repeats 3`.

### Seed

The seed controls question generation. Modelshot never sends it to the model, so it cannot make answers repeatable.

Leave the field empty for **Automatic** to use the current date and time. Enter a number such as `42` to reproduce questions with the same generator version, size, difficulty and extra tasks. Clear the field or enter a valid integer if the outline turns red.

On recheck, **Fresh seed** affects only Fresh questions. Modelshot may substitute a seed to avoid repeats and reports both values when it does.

Custom benchmarks with a single version of each question have no seed. Find the recorded seeds under [Model and configuration](#model-and-configuration).

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Automatic | Empty, or a whole number from 0 to 18446744073709551615 | No | Yes |

In the terminal, use `modelshot snapshot --seed 42`.

### Settings profiles

Profiles let you reuse request limits and generation settings across models.

- [Output token cap](#output-token-cap), [Max requests](#max-requests), [Retries](#retries) and [Timeout](#timeout)
- [Temperature](#temperature), [Top p](#top-p) and [Reasoning effort](#reasoning-effort)
- a [system prompt](#system-prompt), if you include one

Profiles exclude the model, server address, benchmark, attempts, seed, spending threshold, keys and permissions.

In **Advanced settings**, choose **Save as profile…** to copy the current settings. Enter a **Profile name** of up to 80 characters, check the values and choose **Save profile**. Empty fields use the displayed defaults.

> **Include a system prompt** is off by default. If enabled, the prompt accompanies every request using this profile and appears in each snapshot. Never include API keys.

Select a **Settings profile** to apply it. Omitted values return to their defaults, except that an existing system prompt stays unless replaced. [Stop after reported USD](#stop-after-reported-usd) stays unchanged. Selecting a profile sends nothing and resets run approval.

Check the summary below the list. A profile can raise or remove a limit, restrict a run to a partial result or include settings the provider ignores.

- **Default settings** restores the defaults.
- **Your own settings** indicates custom values without a profile.
- **changed** after a profile name indicates further edits.

Choose **Manage…** or use [search](#search) to open **Settings profiles**. **New profile** starts with blank fields. Select a profile to inspect, apply, edit, duplicate or delete it. Editing the active profile updates the form. **Undo** restores a deletion until the next action or until the window closes.

The app and CLI share up to 200 profiles, stored in plain text in `saved.json` in your [data folder](#data-folder). [Save defaults](#save-defaults) omits the profile name. Profiles have no effect on **Simulation** or **Manual import**.

In the terminal, `modelshot saved profile list` lists profiles and `modelshot snapshot --saved-profile NAME` applies one.

### Server address

Set a custom address if your local server uses a different port.

Leave **Server address on this computer** empty to use the provider's default.

- `http://127.0.0.1:11434` for Ollama
- `http://127.0.0.1:8080` for Local server

Check the port in the server's startup log. For port 1234, enter `http://127.0.0.1:1234`. Supported formats accept any `PORT` from 1 to 65535.

- `http://127.0.0.1:PORT`
- `http://localhost:PORT`
- `http://[::1]:PORT`

Omit the trailing slash and paths such as `/v1`. Modelshot adds the path and rejects `https` and nonlocal addresses.

Select **Load models** to [test the connection](#model-list). Switching providers restores the address entered for that provider.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| The usual address | An address on this computer | Yes | Only if you type one |

In the terminal, use `modelshot snapshot --endpoint URL`.

### Output token cap

The cap limits output tokens per answer. Modelshot keeps truncated text but leaves the answer ungraded.

Some providers count hidden reasoning as output. If answers show **Truncated** or contain no visible text, try 4,096 tokens. The buttons adjust the cap by 128.

A higher cap increases potential cost. The review page shows the cap multiplied by the number of requests as **output tokens at most**.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| 512 | 1 to 32,768 | Yes | Yes |

In the terminal, use `modelshot snapshot --max-output-tokens 2048`.

### Retries

Modelshot can retry requests after connection failures, timeouts, rate limits and server errors. Incorrect answers never trigger retries.

Retries wait 0.5, 1 and 2 seconds respectively. Modelshot honors longer delays requested by the provider but stops the run if the delay exceeds 30 seconds or your [timeout](#timeout).

> Failed requests and retries may each be billed. Retries count toward [Max requests](#max-requests). Setting [Stop after reported USD](#stop-after-reported-usd) disables retries.

Three consecutive identical failures stop the run, even across questions. With 2 or 3 retries, one question can trigger this rule. Remaining questions appear as **Not sent**.

Invalid, refused or truncated responses do not count toward the three failures. After the first answer arrives, questions that exceed the model's context window or available memory are also exempt. Results show the number of retries used.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| 0 | 0 to 3 | No | Yes |

In the terminal, use `modelshot snapshot --retries 2`.

### Timeout

A timeout leaves the answer missing and ungraded. Three consecutive timeouts stop the run.

**Timeout (s)** limits the wait for the response to start and any pause after it starts. Modelshot requests complete answers, so the first data usually arrives after generation finishes. Providers can also report their own timeouts.

Try 300 seconds for slow reasoning or a local model that needs time to load. The buttons adjust the value by 10 seconds. Higher values delay detection of a lost connection.

A provider may still finish and bill a request after a timeout.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| 90 | 1 to 900 seconds | No | Yes |

In the terminal, use `modelshot snapshot --timeout-seconds 180`.

### Temperature

Lower temperatures generally produce more consistent answers. Even a temperature of zero allows some variation.

Leave the field empty for **Default** to let the provider decide. Enter `0` to minimize variation, or use a decimal such as `0.7` or `0,7`.

If a model rejects the setting with **Provider error**, clear it and retry. Modelshot never adjusts it automatically. Keep temperature constant across comparisons because changing it alone can affect scores.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Default, not sent | 0 to 2, with Anthropic 0 to 1 | No | Yes |

In the terminal, use `modelshot snapshot --temperature 0`.

### Top p

Top p limits sampling to the most probable tokens whose combined probability reaches the specified threshold.

At `0.9`, the model samples from the most likely tokens covering at least 90% of the probability. A value of 1 imposes no restriction. Use a decimal point or comma, or leave the field empty for the provider's **Default**.

Change one setting at a time to isolate the effect of top p or [Temperature](#temperature). Some models reject either setting or the combination. Keep both constant when comparing snapshots.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Default, not sent | 0 to 1 | No | Yes |

In the terminal, use `modelshot snapshot --top-p 0.9`.

### Reasoning effort

Higher reasoning effort can increase response time and billable token usage. Keep the setting constant when tracking a model over time.

Only **OpenAI**, **OpenRouter** and **Local server** receive this setting, even when a [settings profile](#settings-profiles) specifies it.

**Default** leaves the choice to the provider. Available levels in ascending order are **minimal**, **low**, **medium**, **high** and **xhigh**. Models may reject unsupported levels or silently ignore them. Modelshot cannot detect ignored settings.

Hidden reasoning may count toward the [output token cap](#output-token-cap). Raise the cap for **Truncated** responses or increase the [timeout](#timeout) for **Timeout**.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Default, not sent | Default or one of five levels | No | Yes |

In the terminal, use `modelshot snapshot --reasoning-effort low`.

### System prompt

Use a system prompt to test the model with the same instructions your application sends. Leave it empty to run without extra instructions.

Instructions can affect scores. For example, "always explain your answer" conflicts with questions that require only a number. The prompt adds input tokens to every request, roughly 100 tokens for 400 English characters.

> Anyone with the snapshot can read the entire prompt. Never include credentials or private data. Modelshot rejects recognizable API keys.

Check **System prompt included** on the review page. Switching providers hides the original prompt until you switch back. Choose **Send it here too** to authorize sending it to the new provider. You can also save a prompt in a [settings profile](#settings-profiles).

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Empty | Up to 16 KiB | No | Yes |

In the terminal, use `modelshot snapshot --system TEXT`, or `--system-file FILE` for a longer one.

### Save defaults

Save the current settings as defaults for new snapshots with built-in benchmarks. Defaults exclude API keys and permissions.

| Remembered | Not remembered |
| --- | --- |
| Provider and model identifier | Difficulty and seed |
| Benchmark size and extra tasks | Retries and timeout |
| Attempts per task | Temperature, top p and reasoning effort |
| Output token cap | System prompt and the chosen settings profile |
| Server address, for a local server | Max requests and the spending stop |

Enter a model identifier and choose **Save defaults** at the end of **Advanced settings**. The button is unavailable for custom benchmarks, rechecks, schedules or [damaged preferences](#damaged-preferences).

The app and CLI share `preferences.json` in your [data folder](#data-folder). If saving fails, check disk space and permissions.

To reuse multiple configurations, see [Saved models](#saved-models) and [Settings profiles](#settings-profiles). Key storage requires [separate approval](#remember-a-key).

In the terminal, `modelshot config --provider PROVIDER --model MODEL` saves them, and `modelshot config` shows them.

### Questions in a run

Built-in benchmarks split questions evenly between Replay and Fresh. Rechecks repeat Replay questions verbatim and resample Fresh questions.

Modelshot sends Replay questions first, then Fresh. Each request contains one question. Modelshot waits for the response before sending the next question and excludes earlier answers from subsequent requests.

The six built-in skills use generated data and rules.

- **Rust iterators** asks for a program's output.
- **Integer reasoning** requires a calculation. Level 3, **Inventory flow**, tracks warehouse stock over eight days.
- **Precedence** asks for a sequence of letters based on clues.
- **JSON constraints** requires a filtered, sorted list in a specified format.
- **Two hop retrieval** requires finding a value in a document using a second table.
- **Fictional policy** applies invented rules to a case.

Choose **Review questions** to inspect question IDs such as `replay-001`, skills and exact prompts. For built-in benchmarks with cloud or local servers, open **Request details and questions** on the review page. Parenthesized counts show the distribution across levels 1, 2 and 3.

Expand long prompts with **Show the whole text** or the line count. **Show less** collapses them. Expected answers stay hidden. Changing settings can change the questions.

For schedules, **Benchmark details** shows only Replay questions for built-in benchmarks because Fresh questions are selected at runtime. For custom benchmarks, it lists every possible [question version](#question-versions).

In the terminal, `modelshot snapshot --dry-run --show-questions` prints them and sends nothing.

### Data sent to providers

Check the destination beside the form before sending questions. Cloud providers may charge your account. Local options require no API key.

| Destination | Provider | Data handling |
| --- | --- | --- |
| **Stays on this computer** | Simulation | Scripted answers. No requests or charges. |
| **You collect the answers** | Manual import | Modelshot sends nothing. A chat service receives anything you paste into it. |
| **Goes to a server on this computer** | Ollama, Local server | A local server may forward prompts to a cloud model without Modelshot's knowledge. Use a trusted server. |
| **Goes to Anthropic** or another provider | Cloud | An encrypted connection to a fixed provider address. OpenRouter forwards questions to another host. |

Each request includes the model identifier, one question, the output token cap and any configured [system prompt](#system-prompt), temperature, top p or reasoning effort. Only the selected cloud provider receives its [API key](#api-key).

Modelshot withholds expected answers, grading rules, hidden tests and seeds from the model under test. An optional [AI judge](#ai-judge) receives a written answer, the question, expected answer and grading rules. No Modelshot server receives questions, answers or keys from a run.

Other network requests depend on enabled features.

- **Load models** requests a [model list](#model-list) and sends the key to cloud providers.
- **OpenRouter** may receive a separate cost query for a request.
- **Ollama** reports installed models before and after each question. Modelshot checks the loaded context size at startup and after a question or answer fails to fit.
- The [Marketplace](#marketplace-page) retrieves public listings and benchmarks you open or download without a provider key. [Account actions](#marketplace-account) submit publications, ratings, comments and reports when you confirm them. Published benchmarks expose every question and answer.

In the terminal, add `--dry-run` to `modelshot snapshot` and read the line that starts with `Goes to`. Nothing is sent.

### Code execution

Modelshot grades Rust submissions in a local Docker container only with your permission. Without it, the program is saved ungraded.

> Containers share a kernel with other programs. The isolation has no independent certification. Leave execution disabled if you cannot accept this risk.

Install Docker locally with Linux containers. Modelshot rejects remote Docker hosts and never downloads the required image automatically. On Linux or macOS, pull the pinned image and verify the setup.

```sh
digest=996ea1f6b13cbc7c6af06cca5e109a178aadc9717bfcd58ca64240f9bbc15e7c
docker pull rust@sha256:$digest
modelshot sandbox
```

On Windows, paste the digest directly after `sha256:`. Check for `Docker is ready` or read the reason after `no Rust program can run here`.

Select **Run Rust submissions only with verified Docker limits** before the run. The checkbox appears beside **Simulation** for benchmarks with the **Rust submission** [extra task](#extra-tasks) and always beside **Manual import**. For other providers and schedules, check the review page if the task is present.

Permission resets when you leave the page, change a limit or key, or start a run. Modelshot never saves it. If you skip execution, you cannot run the saved program in Modelshot later. Only a [human reviewer](#review-an-answer) can then grade it.

Each program runs in a separate container without network or host file access. Limits are one processor, 768 MiB of memory, 15 seconds to compile and 3 seconds to run.

- Compilation errors, runtime errors and output over 16 KiB score zero.
- **Sandbox deadline exceeded. No correctness score.** The program remains ungraded.
- Missing permission or a Docker failure also leaves the answer ungraded.

Open **Tests and diagnostics** for setup errors and individual test results. An extra run with small inputs looks for a simpler failing case without affecting the score. Modelshot saves only the first 16 KiB of longer output or diagnostics and marks the truncation.

In the terminal, `modelshot sandbox` checks readiness and `modelshot snapshot --execute-code` permits execution for one snapshot.

### Manual import

Use an answer sheet to grade responses collected outside Modelshot, such as in a chat interface.

1. Choose **Manual import** and a benchmark. **Quick** requires 12 answers with the default settings.
2. Select **Prepare answer sheet…**. Save the file in `exports` or another folder. The dialog suggests `answers.json` or the next available name, such as `answers-2.json`. Modelshot creates a companion file alongside it, such as `answers.json.private.json`.
3. Open `answers.json` in a text editor. Send each `prompt` in a separate chat to avoid sharing previous answers.
4. Replace each `null` with a quoted answer and save. Preserve all other fields and the entry order.
5. Return to **Manual import**, enter a **Model name** and enable [code execution](#code-execution) if needed. Choose **Import answers…** and select `answers.json`.

> Keep the `.private.json` companion beside the sheet. It contains expected answers. Share only individual prompts with the model or anyone collecting answers.

```json
{
  "task": "replay-001",
  "attempt": 1,
  "prompt": "The question, already filled in",
  "answer": "First line\nSecond \"quoted\" line"
}
```

Write a line break as `\n`, a double quote as `\"` and a backslash as `\\`. Leave `null` where you have no answer. It gets the status **Missing** and no grade. Empty quotes count as an answer and are graded as wrong.

Each answer can contain up to 32 KiB. Modelshot uses the questions in the files regardless of current form settings and cannot verify who supplied the answers.

- If a file already exists, choose another name to preserve it.
- For a mismatched task, prompt, attempt or entry count, restore the original structure. Check the indicated answer's size.
- **invalid JSON or unexpected field type** identifies the line to check for missing quotes or unescaped line breaks.
- If the companion is missing or mismatched, restore the pair saved together.

Choose **Recheck** to prepare a new sheet. Manual imports cannot be scheduled.

In the terminal, `modelshot prepare --out FILE` writes the sheet and `modelshot import FILE --model NAME` imports it.

## Review and run

### Review requests

Review the request and output token limits and the estimated input token count before sending any questions.

Select **Review snapshot** for a cloud provider or local server. **Review schedule** applies to all schedules. Single simulations and [manual imports](#manual-import) skip this page.

For **Quick** with the default settings, the review shows three figures.

- **12 requests at most**. Multiply questions by attempts and by one plus the number of retries. One retry raises the maximum to 24. [Max requests](#max-requests) can reduce it.
- **6,144 output tokens at most**. Multiply the request limit by the [output token cap](#output-token-cap).
- **input tokens**. This estimate includes the system prompt and all possible retries. It ignores the request limit and excludes any text the provider adds. Actual usage varies by tokenizer and content.

For schedules, the request count covers all runs. Token counts are per run. Simulated schedules show **0 requests**.

To estimate cost, apply the provider's input and output rates separately. For a schedule, multiply the per-run estimate by the number of runs. Actual charges may be higher.

Check **Destination** for local servers, **System prompt included** for custom instructions and [Request details](#request-details) for the questions. Under **Limits**, set [Max requests](#max-requests) or, for OpenRouter, [Stop after reported USD](#stop-after-reported-usd).

- Cloud providers require [authorization](#authorize-a-run).
- Local servers may forward requests to a paid service even when you see **The local server reports no charge.**
- If the benchmark runs generated programs, review [Code execution](#code-execution).

Select **Capture snapshot** or **Start schedule**. If the button is disabled, correct the limits or select **Back** to edit the form. Your entries are preserved.

In the terminal, add `--dry-run` to `modelshot snapshot`, `modelshot recheck` or `modelshot watch`. It prints the review and sends nothing.

### Max requests

Limit requests per run, including retries. Costs vary by request, so this setting cannot cap spending.

Under **Limits**, leave the field empty to allow the **Full plan**.

With a limit of `2`, a retry can use the second request. Questions skipped because of the cap appear as **Over the limit** and the snapshot is marked **Partial**.

Modelshot sends Replay questions first. A capped run may show **PARTIAL · At most 2/12 tasks (2 Replay + 0 Fresh), 2/12 attempts. Retries consume requests. A request cap does not cap cost.**

A [retry](#retries) can exhaust the limit even if the full plan initially fits. The limit resets for each scheduled run.

Rechecks and schedules inherit the limit. Clear it after a test and check any [settings profile](#settings-profiles) you use. Changing the limit clears your authorization.

A wrong entry shows **Maximum requests must be a positive whole number.** or **The request limit must be at least 1.**

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Empty, the full plan | A whole number from 1 | No | Yes |

In the terminal, use `modelshot snapshot --max-requests 20`.

### Stop after reported USD

Stop after OpenRouter reports charges at or above the specified USD amount. The final charge can take the total over the threshold.

Set the threshold under **Limits**. For example, enter `0.50` to stop before the next request once reported charges reach 50 cents. Remaining questions are marked **Over the limit**.

With this threshold set, Modelshot also stops if a charge is missing or OpenRouter reports separate upstream billing. A failed request can still incur charges.

Setting a threshold disables [retries](#retries).

**The USD threshold applies to the whole schedule.** Each run starts with the remaining balance.

A recheck inherits the starting balance of the run it repeats. For a scheduled run, this can be much less than the original threshold. Check the amount before starting.

> Set a spending limit in your provider account before starting a paid run.

Enter a positive USD amount such as `0.05`. The app accepts a decimal point or comma but rejects ambiguous values such as `1,500`. Changing the amount clears your authorization.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Empty, no stop | More than 0, with up to 18 decimals | No | Yes, as **Budget** |

In the terminal, use `modelshot snapshot --stop-at 0.50`.

### Request details

Inspect the effective request settings and preview questions before starting a run.

Expand **Request details and questions** on the review page.

- **Input** estimates input tokens for the full plan. See [Review requests](#review-requests).
- **Limits** shows the [timeout](#timeout), the [retries](#retries) and the request limit.
- **Budget** shows the optional USD threshold. Modelshot checks it after each request.
- **Temperature**, **Top p** and **Reasoning effort** appear if you set them.
- **Output limit** is the [output token cap](#output-token-cap).
- **Tools** is **Disabled**. The model cannot browse or run tools through Modelshot.
- **Not set** lists settings left to the provider. Its defaults may change.

Edit **Limits** here. Select **Back** to change other settings.

**Review questions** lists the full prompts. For schedules, **Benchmark details** previews Replay questions for built-in benchmarks and all versions for your own benchmarks. See [Questions in a run](#questions-in-a-run).

Snapshots include the [model and configuration](#model-and-configuration).

In the terminal, `modelshot snapshot --dry-run --show-questions` previews the requests.

### Authorize a run

Authorize one cloud run or all runs in a schedule. Modelshot does not save this authorization.

In **Authorize**, check the key source under **API key**. Enter a key if none is available. See [API key](#api-key).

Select the checkbox for the action you want to authorize.

- **I authorize sending these prompts and paying for this run.**
- **I authorize sending prompts and paying for all runs in this schedule.**

Changing a limit or key, or leaving the page, clears the checkbox. Both a key and authorization are required to start.

For Anthropic, OpenAI and Google Gemini, Modelshot displays **Exact spending unavailable.** Check your provider account for charges. OpenRouter reports may omit charges or exclude amounts billed to linked accounts.

> Modelshot cannot promise what a run will cost. Set a spending limit in your account at the provider before you start.

An active schedule keeps the key it started with until it stops. Changing the key here affects future runs outside that schedule.

Local servers and simulations require neither a key nor authorization.

In the terminal, `modelshot snapshot --allow-remote` authorizes one run. With `modelshot watch`, `--allow-remote` authorizes the entire schedule.

### Run progress

Modelshot sends one request at a time. Stop a run to keep the responses received so far.

During a foreground run, navigation and most shortcuts are disabled. You can still open **Manual** with F1, collapse the sidebar or minimize the window.

Select **Stop after request**. The current request can finish and may incur charges. Modelshot saves the response, cancels any retry delay and marks unsent questions **Cancelled**.

Confirming **Close** also stops the active schedule. The window closes after Modelshot saves the results. See [Closing Modelshot](#closing-modelshot).

Modelshot also stops a run in these cases.

- Three consecutive failures have the same status, including retries. The applicable statuses are **Timeout**, **Rate limited**, **Transport error** and **Provider error**. Once a response arrives, an oversized question no longer counts toward this limit.
- The provider rejects the key or returns it in a response.
- The provider requests a delay longer than 30 seconds or longer than the configured timeout.
- The run reaches [Max requests](#max-requests) or [Stop after reported USD](#stop-after-reported-usd).

The results open automatically after a run. Rechecks open a comparison. If you see **No answer could be graded.** or **The run stopped after earlier failures**, check the [response statuses](#response-statuses) and [request errors](#requests-fail).

For cloud providers and local servers, Modelshot writes each response to disk as it arrives. If the final save fails or the computer loses power, [recover the interrupted run](#interrupted-damaged-and-duplicate-files).

Scheduled runs continue in the background. See [Active schedule](#active-schedule).

In the terminal, Modelshot prints one line per response. Ctrl+C stops the run after the current request.

## Repeat and schedule

### Recheck

Repeat a saved benchmark and compare the results with the original snapshot.

1. Open a snapshot and select **Recheck**. In a comparison, this repeats **Latest**. To reuse a fixed baseline, open that snapshot first.
2. Check **Model to ask**. Select **Change model** to compare models.
3. Review **Advanced settings** and the inherited request limits. Remove any test cap under [Max requests](#max-requests).
4. Select **Review snapshot**. Cloud runs require a key and fresh authorization. For simulations, **Capture snapshot** starts the run immediately.

Changing providers clears the model name and [server address](#server-address). To send the original [system prompt](#system-prompt) to the new provider, select **Send it here too**.

Replay questions stay fixed. **Fresh seed** controls the new sample. The benchmark, extra tasks, difficulty and number of attempts must match the original run. See [Seed](#seed) and [Compare two snapshots](#compare-two-snapshots).

After the run, Modelshot pins the snapshot you repeated as the [baseline](#baseline), even if the run stopped early or returned no complete answers. Examples and external files stay pinned only for this session. Leaving the form before starting restores the previous baseline and preserves the new snapshot form.

You can switch between simulated and real runs, but Modelshot cannot compare them. [Manual import](#manual-import) creates another answer sheet. Version 1 snapshots cannot be rechecked.

In the terminal, use `modelshot recheck SNAPSHOT`. You can specify `latest` or `baseline`.

### Schedule

Repeat a snapshot at a fixed interval while Modelshot is open. Each run saves a separate snapshot.

1. Open **Schedule** or press Ctrl+3.
2. Under **Snapshot to repeat**, select a [baseline](#baseline) from the 12 most recent snapshots. For an older snapshot, pin it on the [Snapshots page](#snapshots-page). **Choose a file…** pins an external file for this session.
3. Check **Questions to repeat** and **Model to ask**. Use **Choose another** to switch baselines or **Change model** to switch models.
4. Under **Timing**, set the [interval](#interval), [number of runs](#number-of-runs) and [first run](#first-run).
5. Check the inherited **Advanced settings**. Select **Review schedule**, verify request limits and choose **Start schedule**.

For cloud providers, one authorization covers the schedule. Modelshot keeps a copy of the key in memory until the schedule stops. Leaving the form before starting resets the model and settings to the baseline.

Each run repeats Replay questions and samples Fresh questions where available. Your pinned baseline stays fixed. See [Active schedule](#active-schedule) for the comparison used during each run.

Schedules require a compatible baseline. Version 1 snapshots and [manual imports](#manual-import) are unsupported. To switch from a simulated baseline to a real model, select **Take that snapshot** first. A simulation cannot repeat a real baseline.

> Closing Modelshot stops the schedule. Modelshot cannot wake the computer or prevent sleep. Disable automatic sleep if timing matters.

In the terminal, `modelshot watch SNAPSHOT --every 6h` runs until the schedule ends or the command stops. See [Capture and repeat commands](#capture-and-repeat-commands).

### Interval

Sets the time between scheduled starts. Runs never overlap.

Under **Every**, select **Hour**, **6 hours**, **Day** or **Week**. For a custom interval, enter a whole number followed by `s` (seconds), `m` (minutes), `h` (hours), `d` (days) or `w` (weeks). Use `90m` for an hour and a half. Fractional values such as `1.5h` are invalid.

If a scheduled run exceeds the interval, Modelshot skips any starts it missed. After sleep, one overdue run can start about 30 seconds after wake. Starts missed during another scheduled run stay skipped. Later runs keep their original times. See [Active schedule](#active-schedule).

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| `24h` | 1 second to 365 days | No | No |

In the terminal, use `modelshot watch SNAPSHOT --every 6h`.

### Number of runs

Sets the total number of scheduled runs, including an immediate first run.

Seven runs of the default **Quick** benchmark allow up to 84 requests without retries. Check the total on the review page.

A completed schedule may include **Partial** snapshots. Check coverage in **Snapshots** before comparing scores. To continue after the last run, start another schedule.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| 7 | 1 to 100,000 | No | No |

In the terminal, use `modelshot watch SNAPSHOT --every 6h --runs 7`.

### First run

Choose whether the first run starts immediately or after one interval.

**Start now** applies when you select **Start schedule**. The first run counts toward the total in either case.

For seven daily runs, the last run is due in six days with **Start now** and seven days without it. To schedule a particular time of day, start the schedule at that time.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Off | On or off | No | No |

In the terminal, `modelshot watch SNAPSHOT --every 6h --start-now` begins at once.

### Active schedule

Check the next start time, monitor progress or stop a schedule. You can use the rest of the app between scheduled runs.

The sidebar shows **Active** while waiting, a count such as **3/12** during a run and **Stopping** while the last request finishes. Open **Schedule** for details.

- **Next run** shows the time remaining or **Running now**.
- **Compared with** identifies the snapshot being repeated. The first run uses the baseline. Each later run uses its predecessor.
- **API key** indicates whether the schedule holds a copy of your key.
- **Spending stop** shows the balance remaining under [Stop after reported USD](#stop-after-reported-usd).

To compare any run with the pinned baseline, open it in **Snapshots** and select **Compare**.

You can take a snapshot between runs. A scheduled run waits for a manual run to finish. Stopping a manual run or encountering an error in it leaves the schedule active. Starting a snapshot during a scheduled run returns **A run is already in progress.**

Only one schedule can run at a time. Select **Stop schedule** before changing it. Modelshot finishes the current request and saves the responses. [Closing Modelshot](#closing-modelshot) also ends the schedule.

If **The schedule stopped.** appears, check the accompanying message.

| After The schedule stopped | What it means |
| --- | --- |
| **Provider-reported spending reached the session stop threshold.** | Check the reported total before starting another schedule. |
| **The provider did not report the whole cost of the last run, so the spending stop cannot work.** | Check for missing charges or separate billing in your provider account before restarting. |
| **Capture failed or stopped early. Check response statuses and the endpoint before restarting.** | No answer arrived complete, some questions were not sent, or a reply contained your API key and was discarded. |
| **No answer could be graded.** | Check the reported cause, such as a rejected API key. |

For capture or grading failures, check the latest [response statuses](#response-statuses) and [request errors](#requests-fail). Reaching [Max requests](#max-requests) alone does not end a schedule.

In the terminal, Modelshot prints the next start time. Press Ctrl+C to stop the schedule.

## Results

### Results page

Inspect scores, answers and settings for one snapshot or compare two runs.

Open a snapshot or select **Show snapshots**. The header shows the model, provider, UTC time and [status tags](#simulated-and-partial-tags). Use **This snapshot** or **Compare** to switch views.

| Key | Tab | Contents |
| --- | --- | --- |
| `1` | **Overview** | [Replay](#replay-score) and [Fresh](#fresh-score) scores, [answer map](#answer-map) and run summary |
| `2` | **Answers** | [Individual answers](#answers) or changes since the baseline |
| `3` | **Details** or **Analysis** | Recorded settings for one run or task groups for a comparison |

The shortcuts work when no text field has focus. The summary counts only graded answers. If **2 answers wait for your judgment** appears, [review the written answers](#review-an-answer).

**This run** shows the benchmark, question count and spending. **Exact spending unavailable** means you need to check the provider account. A local server can forward requests to a paid service.

Comparisons show the [exact test](#interpreting-score-changes) and [caveats](#caveats). **Recheck** and the bookmark apply to the latest snapshot. Use the bookmark to pin a [baseline](#baseline). To remove it, open the [Snapshots page](#snapshots-page).

Use **Share** to [create an image](#share-an-image) or **Export report** to [save a report](#export-a-report). Version 1 snapshots show answers and **Record** on one page. You can export them but cannot recheck them.

In the terminal, use `modelshot inspect SNAPSHOT` or `modelshot compare BASELINE LATEST`.

### Compare two snapshots

Compare the latest snapshot with a baseline from the same benchmark. The model and request settings can differ.

A [recheck](#recheck) opens the comparison automatically unless no complete answer arrived. To compare saved snapshots, follow these steps.

1. Select **Compare** on the [Snapshots page](#snapshots-page) or in an open result.
2. Select the earlier snapshot under **Baseline**. This also pins it.
3. Select the later snapshot under **Latest**.

The lists show the newest snapshots first. Use the ID prefix to distinguish runs started in the same second. Select the comparison title to change either snapshot. **Choose baseline file…** and **Choose latest file…** open external files. An external baseline lasts for this session only.

The summary reports drops first, even if other questions scored higher. Check excluded answers for missing grades, pending [reviews](#review-an-answer) or changes in grading method.

- **No comparable Replay scores** means no matching attempts have grades from the same method.
- **The same answers, graded again** identifies a reviewed or regraded copy. Only the grades can differ.
- **Both selections are the same snapshot.** Select another run.

For incompatible snapshots, check the rows marked **Differs**.

| Part | What has to match |
| --- | --- |
| **Answers** | Both simulated or both real. |
| **Benchmark** | Size, level, extra tasks, benchmark file and generator. |
| **Replay seed** | The number that chose the repeated questions. |
| **Attempts** | How often each question was asked. |
| **Grader** | The version of the grading rules. |

Similar benchmark names can hide different extra tasks. To get a compatible pair, open one snapshot and select **Recheck**. See [Two snapshots cannot be compared](#two-snapshots-cannot-be-compared).

Version 1 snapshots cannot be paired with newer ones. To compare two version 1 files, use **Export report**.

In the terminal, use `modelshot compare BASELINE LATEST`, for example `modelshot compare baseline latest`.

### Replay score

Replay measures performance on a fixed set of questions. Each graded question has equal weight, even when the number of graded attempts differs.

For each attempt, Modelshot divides points earned by points available. It averages graded attempts per question, then averages the question scores. Questions without a grade are excluded. Check [graded coverage](#graded-coverage) alongside the score.

Comparisons pair attempts by question and attempt number. Both attempts must have a grade from the same method. **Every graded answer:** shows each run's standalone score when it differs from the paired result.

Changes are in percentage points (**pp**). With six equally weighted questions, the score goes down by 16.7 pp if one answer drops from full credit to zero and the other five stay unchanged. See [Interpreting score changes](#interpreting-score-changes).

In the terminal, `modelshot inspect SNAPSHOT` and `modelshot compare BASELINE LATEST` include graded counts.

### Fresh score

Fresh scores a new sample of questions. A recheck excludes prompts from the snapshot it repeats. Other pairs of snapshots can share prompts.

A single run uses the [Replay scoring method](#replay-score). Comparisons group Fresh questions by category, skill and difficulty. Each group's weight is its planned question count. A group needs graded questions in both runs and one grading method across them.

**No skill is graded the same way in both runs** means no group qualifies. Fixed benchmarks have no Fresh score.

Fresh has no exact test. An exploratory interval requires all of the following.

- Each run has at least 12 graded questions across eligible groups and at least two in each included group.
- Scores vary enough within groups to estimate the interval.
- No Fresh prompt in the latest run appeared in the baseline. The snapshots come from separate runs.

Without [extra tasks](#extra-tasks), **Quick** has 6 Fresh questions, **Standard** has 25 and **Thorough** has 50. A group with a single graded extra task can prevent an interval. See [Benchmark size](#benchmark-size) and [Difficulty](#difficulty).

In the terminal, `modelshot compare BASELINE LATEST --fresh` also shows the latest Fresh answers.

### Graded coverage

Coverage is the share of planned attempts with a grade. Missing or ungraded attempts never count as incorrect.

Each attempt counts separately. With **4/6 graded**, a result of **100.0% on the graded answers** covers only four attempts. The other two outcomes are unknown.

A snapshot with missing grades is **Partial** and excluded from [score history](#score-history). Check for incomplete [responses](#response-statuses), written answers awaiting [review](#review-an-answer) or programs that could not [run to completion](#code-execution).

Modelshot does not retry missing answers after a run ends. Fix the cause and take a new snapshot.

In the terminal, `modelshot inspect SNAPSHOT --only ungraded --list` lists ungraded attempts.

### Right answers in the wrong format

Identifies responses that lost points solely because of formatting. The original score stands.

For **Exact text** and **JSON fields**, Modelshot extracts a final answer without consulting the reference, then compares the two. It recognizes formats such as bold text, code fences and the last line of an explanation. [Short answers](#grading) skip this check.

| Label | Meaning |
| --- | --- |
| **Format-only** | The extracted answer matches the reference. |
| **Unclear** | No unambiguous final answer could be extracted, for example **42 or 43**. The response gets no extra credit. |

Only built-in benchmarks and **JSON fields** report unclear answers. For a custom exact-text question, an unclassified miss may be incorrect or ambiguous.

Nonzero counts appear below the score. Compare both runs and inspect the affected answers before attributing a drop to formatting.

In the terminal, `modelshot inspect SNAPSHOT` shows counts overall and by category. Add `--skills` for counts by skill. Use `modelshot compare BASELINE LATEST` for both runs.

### Interpreting score changes

The exact test compares how often Replay answers gained or lost full credit. The exploratory interval estimates the change in average score, including partial credit.

McNemar's exact test uses only pairs that cross the full-credit boundary. For a fixed number of such pairs, the p-value is the probability of a split at least this uneven in either direction, assuming independent pairs and equally likely gains and losses. Nine losses and no gains give p = 0.0039 (rounded). Two losses and no gains give p = 0.5.

| Verdict | Meaning |
| --- | --- |
| **Unlikely if nothing changed** | The p-value is at or below the **5% threshold**. |
| **Inconclusive** | The p-value exceeds 0.05. A small benchmark can miss a real difference. |
| **Nothing to test** | No paired answer gained or lost full credit. |
| **No exact test** | Multiple attempts per question, no comparable pairs, or a regraded copy of the same run. |

With six Replay questions, all six must cross the full-credit boundary in the same direction to reach the threshold. A drop from 75% to 50% affects the score and interval but never counts as a loss in this test.

The **Exploratory 95% interval** uses 4,000 bootstrap resamples of paired Replay questions. Each resample draws questions with replacement and averages their score changes, including partial credit. **No 95% interval** indicates fewer than 12 comparable questions, too little variation in score changes, or a regraded copy of the same run.

An interval entirely below zero suggests a decrease. If it includes zero, the direction is uncertain. Neither result identifies the cause. A p-value gives neither the probability of a model change nor the size of the effect.

With independent pairs and equally likely gains and losses, the probability of a false positive is at most 5% per comparison. Repeated tests can increase the chance of at least one false positive. Correlated errors can make the evidence look stronger than it is.

In the terminal, `modelshot compare BASELINE LATEST` reports the Replay verdict and, when available, the counts and p-value.

### Answer map

Select a marker to open an answer. Each row represents a category, with separate columns for Replay and Fresh.

**Every answer** shows category scores next to the markers. In comparisons, solid markers indicate changes from the baseline.

| Status | Marker | Meaning |
| --- | --- | --- |
| **Scored lower** | Solid red, arrow down | Fewer points than in the baseline. |
| **Scored higher** | Solid green, arrow up | More points than in the baseline. |
| **Lost its grade** | Solid amber, dash | Graded in the baseline, not graded now. |
| **Newly graded** | Solid gray, plus | Not graded in the baseline, graded now. |
| **Grading method changed** | Solid gray, two arrows | The grading methods differ. These scores cannot be paired. |
| **Full credit** | Pale green, check mark | Every point. |
| **Below full credit** | Pale red, cross | At least one point lost. |
| **Format-only** | Red outline, lines of text | Right content in the wrong form. It still loses points. |
| **Ungraded** | Dashed amber outline, dash | Excluded from the score. Includes written answers awaiting [review](#review-an-answer), even if previously graded. |
| **Unchanged score** | Gray, equals sign | Stands beside a score, never in the map. |

On dense maps, triangles point down for lower scores and up for higher scores. A filled circle marks a lost grade, a ring a new grade and a diamond a change of grading method. Squares are pale for full credit, outlined for lower scores, lined for format errors and dashed for ungraded answers.

Hover over a marker to see the question ID, skill and score. To navigate by keyboard, press Tab to focus the map, use the arrow keys to move and press Enter to open an answer.

The legend counts attempts. The comparison summary counts questions. Multiple attempts or changes in grading method can produce different counts. Unchanged Replay scores retain their usual markers. Fresh markers open the latest run under **This snapshot**.

In the terminal, `modelshot inspect SNAPSHOT --list` prints one line for each answer.

### Caveats

Check for missing grades, different settings and overlapping Fresh prompts before interpreting a score change.

1. Check [graded coverage](#graded-coverage). Missing answers can bias the comparison.
2. If settings differ, select **View settings** to open **Analysis**. A lower output limit can truncate responses.
3. Inspect the changed answers for [formatting errors](#right-answers-in-the-wrong-format).
4. Read the [exact test](#interpreting-score-changes) and compare the direction of the [Fresh](#fresh-score) change.
5. [Recheck](#recheck) later to see whether the difference persists.

Report the result with the date, settings and number of comparable questions. One comparison cannot establish a lasting change. See [Limits of a comparison](#limits-of-a-comparison).

In the terminal, `modelshot compare BASELINE LATEST` prints the same warnings.

### Answers

Filter responses by score or grading status. Comparisons list Replay answers only.

| Filter | Shows |
| --- | --- |
| **Changed** | Changes to the score, grading status or grading method in a comparison. |
| **Below full credit** | Answers that lost at least one point. |
| **Ungraded** | Answers without a score. |
| **All** | Every answer. |

Select **This snapshot** to include Fresh answers. Modelshot selects the first nonempty filter. **Below full credit** and **Ungraded** appear only when applicable. Your filter selection lasts until you open another snapshot.

**Search answers** matches IDs, categories, skills and the opening words of custom questions. It does not search response text. Use **Search all answers** to include filtered results. **Clear search**, opening another snapshot or selecting an answer on **Overview** resets the search.

For repeated questions, check the attempt number beside the ID. **To judge** marks written answers awaiting [review](#review-an-answer). For missing grades, check the [response status](#response-statuses).

- Move with Down or J and Up or K. In the search field, use the arrow keys.
- Use **Next answer** or **Previous answer** above the response.
- Drag the divider or focus it with Tab and press Left or Right. The width is saved. Double-click to reset it.

In the terminal, use `modelshot inspect SNAPSHOT --list` with `--only below` or `--only ungraded` to filter. Use `modelshot compare BASELINE LATEST --only changed` for changes.

### Evidence for one answer

Shows the question, the expected answer, the model's response and the reason for each lost point.

Use the question ID and attempt number to identify a response.

- **Question** shows the prompt. **Expected answer** shows the reference used for grading.
- **Model response** displays the recorded text, including Markdown syntax. **Empty text** indicates a zero-length response.
- **Why this score** lists points by rule and explains deductions. The [grading method](#grading) is **Automatic check**, **Human review** or **AI judge**.

Select text to copy a passage or use the copy button for the full text. Content longer than 24 lines or about 3,200 characters can be expanded. Select **Show less** to collapse it.

In comparisons, **Before** and **After** highlight changed lines and words. A separate message identifies differences limited to line breaks.

For **No response**, check the [status](#response-statuses). Truncated and unconfirmed responses remain visible but ungraded. Complete responses can also show **No score**.

| Message | Meaning |
| --- | --- |
| **Awaiting a human or AI rubric review.** | A written answer needs a [review](#review-an-answer). |
| **Running code was not allowed for this run, so this program was saved and not run.** | [Code execution](#code-execution) was disabled. |
| **The sandbox was not available or failed, so this program has no score. The diagnostics say why.** | Check Docker and the [sandbox configuration](#code-execution). |
| **Sandbox deadline exceeded. No correctness score.** | Execution timed out. |

Expand the criteria to inspect individual deductions.

- **Response metadata** includes status, model, version, request ID, latency, tokens, failed attempts and reported charges. **unknown** indicates missing provider data.
- **Tests and diagnostics** lists program test cases. **Smallest observed failure, diagnostic** identifies an extra test that does not affect the score.
- **Original and review history** lists prior grades.
- **Unusable judge responses (grade unchanged)** lists rejected [AI judge](#ai-judge) responses.

For a complete response, select **Judge this answer** to assign a grade or **Review answer** under **This snapshot** to [revise a grade](#review-an-answer).

In the terminal, use `modelshot inspect SNAPSHOT --task ID`. Add `--text` for raw questions and responses or `--field answer` for the response alone.

### Response statuses

Each request has a status. Failed requests are excluded from the score.

| Status | Cause | Next step |
| --- | --- | --- |
| **Complete** | Full response received. | For missing grades, check [Evidence for one answer](#evidence-for-one-answer). |
| **Missing** | The answer sheet had no answer here. | Fill it in and import again. See [Manual import](#manual-import). |
| **Timeout** | The answer took too long. | Raise [Timeout](#timeout). |
| **Rate limited** | Provider rate limit reached. | Wait or adjust [Retries](#retries). |
| **Transport error** | Connection failure. | Check the network or local server. |
| **Provider error** | The provider returned an error. | Read its code, such as `HTTP 500`, in **Response metadata**. |
| **Refused** | The provider reported a refusal or a filter. | Read the text, if there is any. |
| **Truncated** | Output or context limit reached. | Check the [output token cap](#output-token-cap) and the model's context length. |
| **Over the limit** | A request or spending limit prevented dispatch. | Check [Max requests](#max-requests) and [Stop after reported USD](#stop-after-reported-usd). |
| **Cancelled** | The run was stopped before this question. | Let the next run finish. |
| **Interrupted** | The run ended before the answer was saved. | Run it again. |
| **Not sent** | The run stopped after earlier failures. | Find the cause in the failed answers before it. |
| **Discarded** | The reply contained your API key and was not kept. | Check the server and the system prompt. Consider a new key. |
| **Unconfirmed** | A local server did not say that the answer was complete. | Read the text. It is kept, but not graded. |
| **Invalid response** | Unusable text, a response over 32 KiB or an unknown cloud finish reason. | Inspect any saved text. For local servers, check the [address](#server-address). |

If a USD threshold is set, a missing charge or separate billing through a linked account also stops the run. Raising the threshold cannot resolve either issue.

The evidence, **Response metadata** and [Record](#record) use a longer name for four of them: **Skipped by request or spending limit**, **Not sent after earlier failures**, **Credential echo blocked (response discarded)** and **Unknown finish reason (completion unconfirmed)**.

Modelshot continues after **Invalid response**, **Truncated** or **Refused**. After receiving a response, it can also skip questions that exceed context or memory limits. If failures stop the run, remaining questions are **Not sent**. See [Run progress](#run-progress) for stop conditions.

> A request that failed may still have been billed. This applies to **Timeout** and **Interrupted** above all.

Saved statuses are final. [Troubleshoot the failure](#requests-fail), then recheck or take a new snapshot.

In the terminal, `modelshot inspect SNAPSHOT --only ungraded` shows statuses and any provider explanations.

### Grading

Most answers use automatic grading rules. Written answers require a human or AI review.

| Rule | Points | What earns them |
| --- | --- | --- |
| **Exact text** | 1 | The same characters as the expected answer. An extra space or word loses the point. |
| **JSON fields** | 1 for structure, 1 per matching value | One object with the exact key set earns the structure point. Values are scored separately. |
| **Short answer** | 1 | The extracted final answer matches the reference. See [Grading method](#grading-method) for accepted formats and exceptions. |
| **Written answer** | 1 per criterion | A person or a judge model says that it passed. |
| **Rust program** | 31 | 1 point for successful execution with one line per case, plus 1 per correct output across 30 tests. |

Compilation and runtime failures earn zero. Disabled execution, an unavailable sandbox or a timeout leaves the program ungraded.

The [Public example](#public-example) and older shared benchmarks retain **Short answer (BBEH v1)** for comparability. It accepts a standalone first line or text after the exact phrase `The answer is` or `The final answer is`, with an optional colon. `Answer: 42` and `**The answer is:** 42` fail. `1,000` differs from `1000`.

**No score** excludes the response from the average. See [Graded coverage](#graded-coverage).

Built-in JSON and policy questions use **JSON fields**. Other standard questions use **Exact text**. [Extra tasks](#extra-tasks) add JSON code repair, a written answer and a Rust program.

For **Exact text** and **JSON fields**, **Why this score** distinguishes **Content** from **Format**. A **match** or **mismatch** reports each check. **unclear** indicates an ambiguous final answer. **unverified** means the check could not determine the result.

**Read as** shows the extracted answer. [Format-only errors](#right-answers-in-the-wrong-format) still cost points.

A [review](#review-an-answer) takes the place of the automatic grade. The original stays in the file.

In the terminal, `modelshot inspect SNAPSHOT --task ID` shows each rule and its points.

### Review an answer

Grade a written answer or override an existing grade. Each review saves a new snapshot and preserves the original.

1. Open **This snapshot**, select **Answers** and choose a **Complete** response. You can also grade a pending answer in a comparison.
2. Select **Judge this answer** for an ungraded response or **Review answer** for an existing grade.
3. Enter your name or initials under **Reviewer name** (up to 256 bytes).
4. For each criterion, select **Passed** or **Did not pass** and fill in **Reason (required)** (up to 2,048 bytes).
5. Select **Save review**.

Written answers earn one point per criterion. For all other answers, a single criterion determines full or zero credit. **Does the answer fully satisfy the task, including its response format?**

Saving opens the new snapshot and preserves the search and filter. **Ungraded** advances to the next pending answer. The latest snapshot includes all reviews in the sequence. Earlier grades appear under **Original and review history**.

Escape closes an empty form. Select **Cancel** to discard edits. Closing Modelshot with unsaved edits requires confirmation.

> Your name and your reasons are saved in the snapshot and appear in full reports.

Modelshot rejects names and reasons that resemble API keys.

For a paired comparison, review the corresponding answer in both runs. Reviewed snapshots are excluded from [score history](#score-history).

In the terminal, `modelshot review SNAPSHOT` lists pending reviews. Use `modelshot review SNAPSHOT --task ID` for one answer.

### Record

Check the snapshot's origin, capture time, response counts, reported cost and file integrity.

| Line | Meaning |
| --- | --- |
| **Provider** | Service or local program queried. |
| **Captured** | UTC timestamp of capture or the latest review or regrade. |
| **Responses** | How many answers have each [status](#response-statuses). |
| **Design** | The questions per track and level, and the planned answers. |
| **Spending** | The cost, as far as it was reported. |
| **Billing** | Provider billing information and reporting limits. |
| **Kind** | How the snapshot was created. |
| **Integrity** | Whether the content matches its checksum. |
| **File** | Snapshot path. |

In **Design**, **6 Replay (2/2/2)** means two questions at each of the three difficulty levels. **Fresh N/A · fixed collection** identifies a fixed benchmark.

Only OpenRouter reports per-request charges. Under **Spending**, **total unavailable** indicates missing charges or possible separate billing. Check your provider account for the full cost. Simulated responses incur no charges.

| Kind | Origin |
| --- | --- |
| **First run** | New benchmark run |
| **Recheck** | Repeat of an earlier snapshot |
| **Review** | At least one accepted human or AI judgment |
| **Regrade** | Offline grading of saved answers |
| **Failed judgment** | No usable AI verdict |
| **Recovery** | Interrupted run |
| **Demo** | Version 1 snapshot |

**SHA-256 verified** confirms that the content matches the stored checksum. Anyone who changes the file can recompute it. The checksum cannot establish authorship or authenticate responses.

For a summary, open **This run** in **Overview**. To verify recorded grades, use [Regrade offline](#regrade-offline).

In the terminal, `modelshot inspect SNAPSHOT` starts with these facts. `modelshot verify SNAPSHOT` checks the content and the automatic grades.

### Regrade offline

Recompute automatic scores from saved responses and recorded program output. No model requests or code execution are required.

In **Details**, find [Record](#record) and select **Regrade offline**. If the scores match, Modelshot displays **Offline regrade verified every recorded score. No changes to save.** The app saves a new snapshot only if a score changes.

Regrading preserves [reviews](#review-an-answer) and cannot supply missing grades. Check [response statuses](#response-statuses) or [review an answer](#review-an-answer).

In the terminal, use `modelshot regrade SNAPSHOT`. Add `--out` to save a file even if all scores match. See [Grading and review commands](#grading-and-review-commands).

### AI judge

Use a second model to grade written answers. Start the judge from the CLI and inspect verdicts and costs in the app.

In **Details**, check the **Judge** provider and **Responses** count. **Original and review history** identifies the judge model. **Spending** is separate from the evaluated model's costs and includes previous judgments inherited from the source snapshot. Adding both snapshots' totals would double-count them.

**(partial)** indicates incomplete charge data. **Exact judge spending unavailable** means the provider reported no amount. See **Billing** for reporting limits.

This example grades one written answer with Ollama.

```sh
modelshot judge FILE --task replay-007 \
    --provider ollama --model NAME
```

Replace `FILE` with the snapshot and `replay-007` with the question ID from [Answers](#answers). The command saves a new snapshot.

> The judge receives the question, reference answer, criteria and model response. Cloud judges require `--allow-remote` and may bill each request.

Inspect **Why this score** for the judge's reasoning. Text in the response can mislead the judge. If the verdict is unusable, the command returns an error, preserves the existing grade and records the reply under **Unusable judge responses (grade unchanged)**.

In the terminal, use `modelshot judge SNAPSHOT --task ID --provider PROVIDER --model MODEL`. See [Grading and review commands](#grading-and-review-commands).

### Scores by skill

Compare scores, coverage and variation across skills within one snapshot.

Open **Details**. For comparisons, see [Changes by task group](#changes-by-task-group).

| Column | Meaning |
| --- | --- |
| **Skill** | The category and the skill, such as Reasoning / Precedence. |
| **Track** | **Replay** or **Fresh**. |
| **Score** | The average of the graded questions. A dash means none. |
| **Graded** | Graded and planned answers. Amber if some are missing. |
| **Range within task** | Mean score range across questions with repeated graded attempts. |

For **Range within task**, subtract the lowest attempt score from the highest for each eligible question, then average the differences. A dash means no question has two graded attempts. See [format-only and unclear answers](#right-answers-in-the-wrong-format) for the counts beside each score.

With **Quick**, each row represents a single question. Check the sample size before drawing conclusions about a skill.

For a skill with at least 12 questions in one track and complete coverage, Modelshot can flag two extremes.

- **Possible ceiling · all perfect** means the score cannot increase.
- **Possible floor · all zero** means the score cannot decrease.

Built-in benchmarks have too few questions per skill for these flags.

In the terminal, `modelshot inspect SNAPSHOT --skills` prints this table.

### Model and configuration

Compare the settings sent to the provider with the model details and usage it returned.

Under **Details**, **Requested** lists the run configuration.

| Line | Meaning |
| --- | --- |
| **Model** | The [model identifier](#model-identifier) you typed. |
| **Subject** | What was tested: **API**, **Local model**, **Simulation**, **Consumer application**, **Agent** or **Unknown**. |
| **Endpoint** | The [address](#server-address) of a local server, if you set one. |
| **Limits** | [Timeout](#timeout), [retries](#retries) and [request limit](#max-requests). |
| **Budget** | The [reported USD](#stop-after-reported-usd) after which the run stops, if you set it. |
| **Temperature**, **Top p**, **Reasoning effort** | The settings you chose. |
| **Output limit**, **System prompt** | The longest answer you allowed, and your text ahead of every question. |
| **Tools** | Whether the model could use other programs. Modelshot itself never allows it. |
| **Not set** | Settings you left empty, so the provider decided. |
| **Attempts**, **Seeds** | How often each question was asked, and the numbers that chose the questions. |

File-based benchmarks may also include **Benchmark**, **Author**, **License**, **Source**, **Selection** and **SHA-256**. Modelshot verifies the file checksum. Author-supplied metadata remains unverified.

**Returned** combines provider data with measurements from Modelshot.

| Line | Meaning |
| --- | --- |
| **Model**, **Version**, **Host** | The model that answered, its version and the service that ran it, in the words of the provider. |
| **Fingerprint** | A code some providers send for their current setup. |
| **Local digest** | The checksum of a model file in Ollama. |
| **Quantization** | How the model file is compressed, such as `Q4_K_M`. Only Ollama reports it. |
| **Latency** | The time per answer in milliseconds. |
| **Retries used** | Requests that had to be repeated. |
| **Input tokens**, **Output tokens**, **Reasoning tokens** | The pieces of text the provider counted, and in how many responses. |
| **Not reported** | Everything else that nobody stated. It does not mean zero or off. |

Separate rows identify different versions or hosts. **Latency** includes retries and retry delays. **median** and **p95** are the 50th and 95th percentiles.

For request options, see [Temperature](#temperature), [Top p](#top-p), [Output token cap](#output-token-cap), [Reasoning effort](#reasoning-effort), [System prompt](#system-prompt) and [Seed](#seed).

In **Analysis**, check **Settings that differ**. Identical names, versions or fingerprints cannot confirm that the same model served both runs. See [Limits of a comparison](#limits-of-a-comparison).

In the terminal, `modelshot inspect SNAPSHOT` lists what was requested and what the provider reported.

### Changes by task group

Compare category scores to identify which groups contributed to the overall change.

In **Analysis**, **Replay, all** and **Fresh, all** summarize each track. Category rows follow.

| Column | Meaning |
| --- | --- |
| **Before**, **After** | Comparable scores and counts of graded and planned attempts. |
| **Change** | The difference in percentage points. |
| Chart | Point estimate and 95% interval where available. Hidden in narrow windows. |
| **Exact test** | p for Replay. A category also has **Holm** below it. |

[Replay](#replay-score) uses matched attempts. [Fresh](#fresh-score) uses comparable groups. Both can differ from standalone scores. A dash in a score column indicates no comparable data.

A hollow point means the interval is unavailable. Hover over the row for the reason. See [Interpreting score changes](#interpreting-score-changes) for test and interval requirements.

Use the unadjusted p-value for **Replay, all**. For a category, use **Holm**, which adjusts for testing multiple Replay categories in this comparison. It does not adjust for repeated runs.

In a simulated **Standard** comparison, Replay fell by 36.0 pp (p = 0.0039). All five programming questions lost full credit (p = 0.0625, Holm-adjusted p = 0.3125). Only the overall result crossed the 5% threshold.

In the terminal, `modelshot compare BASELINE LATEST --skills` prints the scores of every skill in both snapshots.

### Limits of a comparison

Check which attempts and groups contributed to a comparison and what could bias the result.

Open **Analysis**, then **Interpretation**. Check the paired attempt count and any explanation of missing intervals. A larger [benchmark](#benchmark-size) can help with small samples. It cannot change the size of single-question [extra task](#extra-tasks) groups.

**Limits of this comparison** lists applicable warnings.

| Warning | Meaning |
| --- | --- |
| **SIMULATED** | Scripted answers. The scores do not measure a real model. |
| **PARTIAL** | Answers had a grade before and have none now. |
| **Excluded** | The number of answers that could not be compared. |
| **Self-comparison** | You chose the same snapshot twice. |
| **Reversed lineage** | Baseline and latest are in reverse order. Swap them. |
| **The second run is not a direct child** | The latest was not made as a recheck of exactly this baseline. The questions still match. |
| **Review history is present** | A person or a judge reviewed an answer in one of the files. Look at those answers. |
| **Both snapshots hold the same answers** | One is a regraded or reviewed copy of the other. The model answered only once, so there is no test and no interval. |
| **The AI judge or its settings are not the same** | Another judge, or the same one with other settings, can score the same answer differently. |
| **Not the same person graded both runs** | Two people can score the same answer differently. The names under **Reviewer name** differ. |
| **Fresh prompts overlap** | Some new questions were in both runs, so Fresh gets no interval. |
| **Fresh operation counts differ** | The mix of new questions changed. See [Fresh operations](#fresh-operations). |
| **Fresh groups with mixed grading methods** | Groups graded in different ways were left out. |
| **Replay and fresh scores diverged further** | The gap between the two scores grew by 5 points or more. |

A widening gap between tracks cannot establish prior exposure to benchmark questions. Provider load and other unrecorded conditions can also affect scores.

The [format-only count](#right-answers-in-the-wrong-format) identifies lower-scoring Replay attempts with matching content. Strict scores stand.

**Settings that differ** shows both values where available. Changes to the system prompt, app version and returned model name are flagged without displaying the values. Compare [spending thresholds](#stop-after-reported-usd) separately under **Budget** in each snapshot.

In the terminal, `modelshot compare BASELINE LATEST --details` lists warnings. Use `modelshot compare` with `--method` to restrict the comparison to one grading method. This filter is available only in the CLI.

### Fresh operations

Compare the types of Fresh questions at each difficulty level. A different mix can affect the Fresh score.

In **Analysis**, open **Fresh operations by design level**. For example, **integer-reasoning L1 / median · 1 to 1** means each run contains one [level 1](#difficulty) median question.

Rechecks normally preserve the mix of operations. Older snapshots can trigger **Fresh operation counts differ within design levels**. In that case, prioritize Replay. Equal counts cannot establish equal difficulty.

Only built-in questions with multiple operations appear here. File-based benchmarks omit this section.

In the terminal, `modelshot compare BASELINE LATEST --details` prints these counts too.

### Export a report

Export a snapshot or compatible comparison as a self-contained HTML report. Choose which private data to include.

1. Open a result and select **Export report**.
2. Choose **Full evidence** or **Aggregate only**. Check **Selected snapshots**.
3. Choose **Export snapshot HTML…** or **Export comparison HTML…**, then select a file name and folder.

| Option | Contents |
| --- | --- |
| **Full evidence** (default) | Questions, reference answers, responses, settings, costs and reviews. |
| **Aggregate only** | Scores, coverage, status counts and comparison warnings. Changed settings appear by name only. |

> Review full reports for private information before sharing. Aggregate reports omit model names, costs and response text, but the scores can still identify a run.

For file-based benchmarks, aggregate reports also omit category names. **Include history** is off by default and requires **Full evidence**. It adds dates and scores from matching complete snapshots, without earlier responses. At least two eligible snapshots are required. Reviewed, regraded, recovered and partial snapshots are excluded.

The default location is `exports` in the [data folder](#data-folder). Modelshot suggests a UTC timestamp, adds `.html` if needed and never overwrites an existing file.

Open the report in a browser with JavaScript enabled. It works offline. Use **Print report** to print or **Evidence** to search and filter full reports. Keep the original snapshot for rechecks.

In the terminal, use `modelshot export SNAPSHOT`. Add `--redact` for aggregate results. For JSON, see [Export and history commands](#export-and-history-commands).

### Share an image

Copy or save a result image without uploading it. Images omit prompts and responses.

1. Open **This snapshot** or **Compare** and select **Share**.
2. Preview the image in **Light** or **Dark**.
3. Select **Copy image** or **Save image…** for a PNG. Use **Copy text** for an accessible text version.

Sharing requires at least one grade. Version 1 files, incompatible pairs and comparisons with a reviewed or regraded copy of the same run are ineligible.

> On Linux, paste the image before closing Modelshot. The clipboard may lose it when the app exits.

| Part of the image | What it tells |
| --- | --- |
| Summary | Full-credit, [format-only](#right-answers-in-the-wrong-format) and ungraded counts, or the [exact test](#interpreting-score-changes) result for a comparison. |
| Score | Graded count and average. Incomplete single runs show a range. Comparisons use comparable grades only. |
| Scale | Score change and 95% interval when available. |
| Squares | [Answer map](#answer-map). Comparisons show Replay attempts only. Dashed squares mark excluded attempts. |
| Footer | Benchmark, model, provider, settings, grading method, versions and UTC time. Comparisons add Fresh scores, format errors and configuration changes. |

The question count and any available interval remain visible. Simulated runs always display **SIMULATED, NO REAL MODEL**. Reviewed or regraded snapshots show the grading time.

For Ollama, **Reported model version** includes the digest prefix shown by `ollama list` and the quantization. Other servers can return a model identifier. If the server omits it or echoes the requested name, the version may be absent or marked **not recorded**.

Images and reports use English. Images exclude server addresses, directories, seeds, costs and reviewer or judge names. File-based model names show only the file name. Unsupported characters become **…**. A fully unsupported name appears as **Model name not displayable**.

For file-based benchmarks, check **Show the name of the benchmark**. It defaults to on for the [public example](#public-example) and recognized [marketplace benchmarks](#find-a-shared-benchmark) after opening the list on this computer. Other custom names are hidden by default.

In the terminal, `modelshot share SNAPSHOT` saves the image, `--baseline BASELINE` shows the change, and `--copy` puts it on the clipboard. `--text` prints the words.

## Benchmarks

A benchmark defines questions and scoring rules. See [New benchmark](#new-benchmark) to create one.

### Benchmarks page

Browse built-in benchmarks, saved benchmarks and a public example without sending requests.

Select **Benchmarks** in the sidebar or press Ctrl+2.

| Task | Action |
| --- | --- |
| Choose a built-in benchmark | Under **Built in**, select **Quick**, **Standard** or **Thorough**. |
| Write questions | Select **New benchmark**. |
| Import spreadsheet columns | Select **New benchmark**, then **Paste questions from a spreadsheet**. |
| Open a file | Select **Import benchmark…**. |
| Find shared benchmarks | Select **Browse the marketplace**. |
| Preview a saved benchmark | Select a row under **Your library**. |
| Preview the **Public example** | Select **BIG-Bench Extra Hard**. See [Public example](#public-example). |

Modelshot preserves the preview or draft when you switch pages. Select **Back** to return to the lists. Modelshot asks before discarding changes.

In the terminal, run `modelshot benchmark list`.

### Built-in benchmarks

Modelshot generates three benchmark sizes locally. Each has equal numbers of Replay and Fresh questions.

| Size | Total questions | Replay and Fresh |
| --- | --- | --- |
| **Quick** | 12 | 6 and 6 |
| **Standard** | 50 | 25 and 25 |
| **Thorough** | 100 | 50 and 50 |

Built-in benchmarks cover programming, math, reasoning, instruction following and context. A [recheck](#recheck) repeats [Replay questions](#replay-score) and samples [Fresh questions](#fresh-score) again.

Select a size to open [New snapshot](#new-snapshot) and replace any custom benchmark in the form. No requests are sent. The table excludes any [extra tasks](#extra-tasks) enabled in the form. Start with **Quick** for a trial run. Larger [benchmarks](#benchmark-size) improve sensitivity to small changes but take longer and may cost more.

Modelshot generates questions from a [seed](#seed). You can't edit or export them here. Preview them in [Questions in a run](#questions-in-a-run) or [Request details](#request-details) before authorizing a run.

In the terminal, run `modelshot benchmark show quick`. Substitute `standard` or `thorough` for the other sizes.

### Your library

Select a saved benchmark to inspect its questions, run it, edit a copy or share it.

Use [Save benchmark](#save-a-benchmark) for drafts or **Add to library** for imported files and the public example. [Marketplace](#marketplace-page) downloads appear here automatically. Before you save your first benchmark, the list reads **No benchmarks of your own yet**.

Each row shows the name, version, question count and file age. Versions appear together, newest first. To distinguish similar entries, Modelshot adds the author, license or SHA-256 prefix. Select a row to validate the file and [preview it](#preview-a-benchmark). Expand **Source and verification** for full details, or check below the warning if a file lacks a checksum. Select **Refresh** to rescan immediately.

**This file cannot be read** appears beside the filename if validation fails. Select the row for details. See [A benchmark is not accepted](#a-benchmark-is-not-accepted).

To add or remove a benchmark manually, copy or delete its `.modelshot-pack` file in the `benchmarks` subfolder of your [data folder](#data-folder). There is no delete button in the app. The list updates automatically when files change, including downloads from the CLI. Each snapshot stores its own questions and answers, so you can still read, compare and recheck it after deleting the benchmark.

In the terminal, run `modelshot benchmark list` or `modelshot benchmark add FILE`.

### Import a benchmark

Preview a benchmark or spreadsheet before saving it. Modelshot never executes code from imported files.

Select **Benchmarks** › **Import benchmark…** or search for `import` and press Enter. Select a file and choose **Open**. The **Import benchmark** dialog defaults to Downloads or your home folder and remembers the last folder until you quit. You can also drop a file on the app except on Linux under Wayland.

| Extension | Action |
| --- | --- |
| `.modelshot-pack` | In the [preview](#preview-a-benchmark), select **Add to library** to save a copy or **Use in new snapshot** without saving it. Going back without choosing either option discards the preview. |
| `.csv`, `.tsv`, `.txt` | [Import from a spreadsheet](#import-from-a-spreadsheet) previews the questions for your current or new draft. |
| `.xlsx`, `.xls`, `.ods`, `.numbers` | Save as CSV or paste the question and answer columns. |

Select **All files** to show unsupported extensions. The size limit is 4 MiB for benchmarks and 1 MiB for text files. Modelshot [rejects](#a-benchmark-is-not-accepted) invalid files, checksum mismatches and API keys recognized in this session.

A matching checksum verifies content integrity. It cannot establish authorship, accuracy or redistribution rights.

In the terminal, use `modelshot benchmark add FILE`.

### Public example

The app includes 30 published level 3 reasoning questions from BIG-Bench Extra Hard. This selection is more difficult than the built-in benchmarks.

Select **BIG-Bench Extra Hard** for an offline [preview](#preview-a-benchmark) of `BBEH-Modelshot-30`. Every run uses the same 10 multistep arithmetic, 10 spatial reasoning and 10 temporal ordering questions. Each contributes about 3.33 points out of 100.

- A run uses roughly 32,000 to 36,000 input [tokens](#glossary), depending on the model. Paid providers charge for input.
- Truncated answers receive no grade. Raise the [output token cap](#output-token-cap) if needed.
- [Short answer (BBEH v1)](#grading) looks for the literal, unbolded `The answer is:`. Without it, the first line must contain only the answer. The questions omit this instruction. Use the same [system prompt](#system-prompt) in every run, for example `End your reply with one line in this form: The answer is: X`.
- Models may have memorized public questions during training. This small, unofficial subset cannot measure general ability or support comparisons with published scores.

When modifying or sharing this [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) selection, retain the author, license and source notice. Spatial questions include [SpatialEvalLLM](https://github.com/runopti/SpatialEvalLLM) text, Copyright (c) 2024 Yutaro Yamada. Include the [MIT License](https://github.com/runopti/SpatialEvalLLM/blob/main/LICENSE) text when redistributing it. The benchmark omits that license. The source notice requests exclusion from training data.

In the terminal, `modelshot benchmark show example` describes it, and `modelshot snapshot --pack example` uses it.

### Preview a benchmark

Inspect a benchmark's questions, expected answers, grading methods and credits before running it. Previewing sends no requests.

The **Benchmark** preview opens for library entries, marketplace downloads, saved drafts, imported benchmarks and the public example.

| Button | What it does |
| --- | --- |
| **Use in new snapshot** | Selects the benchmark in [New snapshot](#new-snapshot) without starting a run. |
| **Add to library** | Saves a local copy. Hidden if the [library](#your-library) already contains it. |
| **Edit** | Opens a copy in the [editor](#benchmark-editor). |
| **Back** | Returns to the marketplace, current draft or benchmark list. |

Check the name, version, question count, author, license and [question versions](#question-versions).

- **Source and verification** lists the source, selection method, **Sampling seed** (**unspecified** if absent) and checksum. **Verified SHA-256** confirms integrity only.
- **Share a copy** offers [export](#export-a-benchmark) and, after your first visit to **Marketplace**, [publication](#publish-a-benchmark).
- Expand a row under **Questions** to see its topic, skill if different, level, ID, full prompt, expected answer, explanation and applicable **Criteria**. Collapsed rows show the first prompt line and grading method. Expand long text to see it in full. Use the buttons to copy the question or answer. Only the question goes to the model during the benchmark.

**This file has no checksum of its own. Check the author and the license.** You can use the file as supplied. Editing and saving it adds credits and a checksum. Replace the placeholders `Unknown` and `Check original terms` first.

After **Use in new snapshot**, look for the benchmark name in the fourth tile under **Benchmark**. Choosing a custom benchmark hides [Extra tasks](#extra-tasks), [Difficulty](#difficulty) and [Save defaults](#save-defaults). Select a built-in size to switch back. Add the custom benchmark to your library to retain it after quitting.

To run a subset, select **Edit**, clear unwanted questions and select **Save new version**.

> If **Edit** opens another draft with **Discard unsaved changes?**, select **Keep editing** and save that draft first.

In the terminal, use `modelshot benchmark show NAME --questions`.

### Export a benchmark

Export a saved benchmark for use on another computer. The file stays local.

1. [Save](#save-a-benchmark) any draft and open its [preview](#preview-a-benchmark).
2. Open **Share a copy** and choose **Export benchmark…**.
3. In **Export benchmark**, accept the suggested path under `exports` in your [data folder](#data-folder) or choose another. Modelshot appends `.modelshot-pack` if omitted.
4. Select **Save**. **Saved benchmark to** shows the path.

Recipients can [import](#import-a-benchmark) the file. To publish it, see [Share your own benchmark](#share-your-own-benchmark).

Exports never overwrite files. Repeated exports get numbered names such as `Capitals-1-2.modelshot-pack`. Hover over a disabled **Save** button to check for **A file with this name already exists**. Choose another name. If the conflict appears only after Modelshot adds the extension, you'll see **already exists. Choose a new filename to preserve the original.** Reopen **Export benchmark…** and rename the file.

> The file includes all questions, expected answers, explanations, criteria and credits in plain text. Check for private data and confirm redistribution rights. Public answers may enter training data and compromise future tests.

Modelshot excludes settings, stored API keys, model responses and results. It rejects exports containing a key recognized in this session. Use `--pack` to [run the exported benchmark](#capture-and-repeat-commands).

In the terminal, use `modelshot benchmark export NAME --out FILE`.

## Marketplace

### Marketplace page

Browse and download community benchmarks free of charge without an account.

Open **Marketplace** (Ctrl+4) or select **Browse the marketplace** on the [Benchmarks](#benchmarks-page) page.

Select a row for [benchmark details](#benchmark-details). Each row shows the title, author, date, language and description. Each benchmark has one row for its latest version, newest additions first. Hover over the update date in narrow windows to see the original publication date. An @ identifies the GitHub publisher. **In your library** marks saved benchmarks.

| Column | What it shows |
| --- | --- |
| **Questions** | Outlined, lightly filled and solid tiles indicate easy, medium and hard questions. Narrow windows show only the count. |
| **Downloads** | Daily counts over 30 days on a shared scale. A line means zero, a dot predates publication and a gap marks a bar above scale. Hover for dates and counts. |
| **Rating** | Appears once any benchmark has a rating. Averages require five ratings. |

Only marketplaces with accounts show download and rating statistics. High download counts do not guarantee accurate answers.

Select **Refresh** to reload the list. **Reading…** indicates a pending request. If it fails, select **Try again**. For more than 60 matches, select **Show 60 more**. The final batch may be smaller. Marketplaces with accounts also offer [Sign in](#sign-in-to-a-marketplace), [Your account](#marketplace-account) and [Publish a benchmark](#publish-a-benchmark).

Opening this page fetches the list if the cached copy is missing or over a day old. Until then, Modelshot makes no marketplace requests. The `marketplace` subfolder of your [data folder](#data-folder) stores the list for offline browsing. Deleting it also signs you out locally.

> The default server, `api.modelshot.dev`, receives your network address and requests for listings, files and ratings. It counts daily downloads per benchmark without recording who downloaded it. Browsing sends no API keys, snapshots or personal benchmarks.

| Message | What it means |
| --- | --- |
| **The marketplace is not available** | No cached list is available. See the reason below the message. |
| **Check your internet connection and try again.** | The server didn't respond. Cached listings show their age or, after 30 days, the date. |
| **This benchmark is not published or was removed.** | The server couldn't find the file. |
| **It received too many requests. Try again in a few minutes.** | Wait before retrying. |
| **3 benchmarks need a newer version of Modelshot.** | Incompatible benchmarks are omitted. |
| **Nothing here yet** | No compatible benchmarks are available. |

To use a [team list](#share-your-own-benchmark), set `MODELSHOT_MARKETPLACE` to a folder or `https` URL before startup. The page footer identifies the source.

In the terminal, `modelshot marketplace list` shows the same list.

### Find a shared benchmark

Combine text, language and topic filters locally without sending requests.

**Search benchmarks** matches every search term against the title, description, author, English language name, topics, skills and short name. It excludes question text. Partial words match in any order, regardless of case or accents. For example, `sql english` finds English SQL benchmarks and `comprension` matches “comprensión”.

**Any language** and **Any topic** appear when multiple choices exist. Counts cover the full list regardless of other filters. Topics are limited to the 40 most common. If **Nothing matches**, try fewer terms or select **Clear the filters**. Filters persist until you quit.

On marketplaces with accounts, switch from **Newest first** to **Most downloaded, 30 days**, **Most downloaded, all time** or, when available, **Highest rated**. All-time sorting changes the **Downloads** counts. Bars still cover 30 days.

In the terminal, use `modelshot marketplace list --search WORDS`, `--topic NAME`, `--language en` or `--sort recent-downloads`.

### Benchmark details

Check the source, license, question types and sample before downloading a benchmark.

- **Author** is self-reported. **Published by** identifies the GitHub publisher. **Published** shows the first release date and **Version** shows the latest release and any update date.
- **Questions** breaks down author-assigned [difficulty levels](#difficulty). **Skills tested** describes the author's intended coverage. **Sample question** shows a prompt without its answer. Long prompts may be truncated. Use the adjacent button to copy it.
- **Downloads** shows 30-day and lifetime counts. Hover over a bar for daily figures. **Rating** shows the star distribution and, after five ratings, the average.
- **Grading** lists the methods in use. See [Grading method](#grading-method) for scoring rules and examples.

Expand **Details** for the full credits, language, up to five [filterable topics](#find-a-shared-benchmark), file size and license. Check **Earlier author** for original credits. Earlier license terms still apply. Under **Questions**, check which scores to expect.

- **The same ones in every snapshot.** Rechecks repeat all questions and report Replay only.
- **Each has variants, so a recheck can ask new ones.** Rechecks also report a [Fresh score](#fresh-score).

Read comments or [submit a rating](#rate-a-shared-benchmark) under **Ratings**. [Team lists](#share-your-own-benchmark) omit the publisher, download counts, ratings and reporting.

- **View all questions** opens the [preview](#preview-a-benchmark) with expected answers. If needed, Modelshot downloads a temporary copy. **Back** returns to the details.
- **Download** [saves a copy](#download-a-shared-benchmark) to your library.
- **Report a problem** [alerts moderators](#report-a-shared-benchmark).

Review questions before relying on scores. Integrity checks cannot establish correctness, fairness or ownership.

In the terminal, use `modelshot marketplace show NAME`, and `modelshot marketplace ratings NAME` for the stars and the comments.

### Download a shared benchmark

Modelshot verifies each download against the marketplace listing before saving it to your library.

1. Select **Download**. You can leave the page while **Downloading…** appears. If it fails, the notification identifies the benchmark, for example **Not saved to your library: Reading SQL queries.**
2. When the benchmark title appears with **is in your library**, select **Use in new snapshot** to open [New snapshot](#new-snapshot). This leaves model selection and authorization to you. The benchmark remains available offline in [Your library](#your-library).

Files must match the listing's checksum and description, fit within 4 MiB and pass [import checks](#import-a-benchmark). The checksum cannot verify authorship.

Copy **Terminal command** to download from the CLI. **Name and verification** shows the short name used in commands, snapshots and the library (for example `read-sql`), the version and the listed **SHA-256**.

**Download** reappears for updates. Each version has a separate library entry. Keep the original for repeat runs. Only snapshots using the same version are comparable.

| Message | What to do |
| --- | --- |
| **it differs from the one in the list. Refresh the list and try again.** | Select **Refresh** and retry. If the mismatch persists, don't use the file. |
| **its content differs from its description.** | Do not use it, and [report it](#report-a-shared-benchmark). |
| **the file is larger than expected.** | Nothing was saved. [Report it](#report-a-shared-benchmark). |
| **it needs a newer version of Modelshot.** | Install a newer version. |
| **Check your internet connection and try again.** | Nothing was saved. Choose **Download** again later. |

> Downloading is free and sends no questions to a model. A cloud run sends benchmark questions to the provider and may incur charges.

In the terminal, use `modelshot marketplace get NAME`.

### Share your own benchmark

Share a file directly, publish it on the marketplace or host a team list. Publication requires an explicit action.

To reach everyone using the marketplace, [publish your benchmark](#publish-a-benchmark). For direct sharing, open the benchmark in [Your library](#your-library) and select **Share a copy** › **Export benchmark…**. Recipients select **Import benchmark…**.

To host a team list on a shared drive or a web server, follow these [CLI examples](#marketplace-commands).

1. [Export the benchmark](#export-a-benchmark) and review all questions, answers, explanations and criteria.
2. Create an empty folder such as `my-marketplace`.
3. Run `modelshot marketplace prepare` with a title, description, topics, author and license.
4. Add the prepared file with `modelshot marketplace accept`.
5. Have team members set `MODELSHOT_MARKETPLACE` to the folder or its `https` URL, then open **Marketplace**.

| License | What it allows |
| --- | --- |
| `CC-BY-4.0` | Attribution required. Default. |
| `CC0-1.0` | Unrestricted reuse. |
| `CC-BY-SA-4.0` | Attribution and the same license for shared adaptations. |
| `MIT` | Retain the copyright and license notices. |
| `Apache-2.0` | Software license with a patent grant. |

Share only material you have permission to license. Modelshot retains earlier credits and terms, replacing **Private** or **Check original terms** with the chosen license.

> Everyone with access can read all prompts, expected answers, explanations, criteria and credits. Removing a benchmark leaves downloaded copies intact.

The file excludes snapshots, results, keys and other benchmarks. `prepare` blocks suspected API keys and flags email addresses and personal paths. Check for other private data manually.

Public questions may enter training data, making memorization a factor in future scores. Changing the author or terms creates a distinct benchmark. Download the shared version for subsequent comparisons. Its snapshots cannot be compared with the original's.

In the terminal, `modelshot marketplace prepare BENCHMARK` creates the listing file. `modelshot marketplace accept` adds it to a folder. `modelshot marketplace publish` submits it to a marketplace with accounts.

## Publish and rate benchmarks

A marketplace account lets you publish benchmarks, rate others' work and track signed reports. Browsing and downloading require no account. [Team lists](#share-your-own-benchmark) have no account features.

### Sign in to a marketplace

Sign in with a GitHub device code. Modelshot never receives your password.

1. Select **Marketplace** › **Sign in** › **Continue with GitHub**.
2. Select **Copy the code and open GitHub**. Paste the code at `https://github.com/login/device`.
3. Approve only if you initiated the request and GitHub identifies **Modelshot Marketplace**. The app requests public data only.
4. Return to Modelshot. Sign-in completes automatically.

> Never use a code someone else sent you. It would grant them access as you.

The marketplace receives your GitHub username, account ID and registration date. Your username appears beside publications and ratings. For expired or rejected codes, select **Continue with GitHub** again.

The app and CLI share a 90-day session on this computer. The private session file in the `marketplace` subfolder of your [data folder](#data-folder) is sent only to the issuing marketplace. After CLI sign-in, select **Sign in** or **Refresh** in an open app.

Selecting **Your account** › **Sign out** ends the local session even offline. Confirm to discard unsent publications, ratings and reports. If you have multiple sessions, use **Sign out everywhere** to revoke them, especially on lost or shared computers. If the response is lost, Modelshot reloads the account to check the outcome.

In the terminal: `modelshot marketplace login`, `modelshot marketplace logout` and `modelshot marketplace logout --everywhere`.

### Marketplace account

Manage published versions, ratings and signed reports from your marketplace account.

Open **Marketplace** › **Your account**.

- **Your benchmarks** lists submitted versions, and their status. **Waiting for approval** indicates a pending review. **Hidden by a moderator** includes the reason.
- **Your ratings** lists stars and comments.
- **Your reports** shows whether moderators have closed your signed reports.

Confirm **Delete…** to remove a rating or report. For hidden ratings, **Delete comment…** leaves the hidden stars in the list.

**Withdraw…** stops new downloads. Existing copies remain. Public versions stay listed and cannot be reused. Publish corrections under a higher version number.

**Delete your account** permanently removes your name, ratings and published benchmarks. Previously public benchmark names remain reserved. Local files are unaffected. See **What is kept** for retention details. If the response is lost, Modelshot checks the account again. After deletion, **Sign in** warns that continuing creates a new account.

Moderator-closed accounts retain read and deletion access but cannot publish or rate. The marketplace terms describe the appeal process.

In the terminal: `modelshot marketplace account`, `modelshot marketplace withdraw NAME VERSION` and `modelshot marketplace delete-account`.

### Publish a benchmark

Published benchmarks are publicly readable, downloadable and open to ratings. Modelshot sends the benchmark only when you publish.

> Check for personal data and confidential employer or client material. Withdrawing a version cannot recall downloaded copies.

1. Save the benchmark to [your library](#your-library).
2. Open **Marketplace** › **Publish a benchmark** and select it, or use **Share a copy** › **Publish to the marketplace…**.
3. Enter a searchable title, description and topics.
4. Choose a license, select both checkboxes and select **Publish**.

| Field | What it takes |
| --- | --- |
| **Title** | Unique, 3 to 80 characters, no leading or trailing spaces |
| **Description** | 20 to 280 characters |
| **Topics, separated by commas** | 1 to 5, such as `math, everyday life` |
| **Language of the questions** | Used for filters. Defaults to English. |
| **Author, shown to everyone** | Your preferred credit. GitHub username remains visible as publisher. |
| **License** | One of the [supported licenses](#share-your-own-benchmark). |
| **Name** and **Version** | ASCII letters, digits, hyphens, underscores and periods. Publication reserves the name. |

**Check the following.** flags email addresses, personal paths and possible keys. Suspected keys and any API key entered this session block publication. Review all other content yourself.

Existing credits and terms remain. Select **This is my own work** only if the previous author name is also yours.

Until your first approval, up to three versions can await moderation. Check **Your account** for decisions. Later submissions publish immediately unless a moderator previously hid your content or the same questions.

Published versions are immutable. Publish corrections under the same name with a higher version, such as 1.1 after 1.0. Limits are 10 versions per day and 10 MB per account, with 1 MB per file.

In the terminal: `modelshot marketplace prepare` writes the file and `modelshot marketplace publish` sends it. See [Marketplace account commands](#marketplace-account-commands).

### Rate a shared benchmark

Ratings are public and include your GitHub username. Your GitHub account must be at least 30 days old.

Under **Ratings**, select one to five stars, optionally add a comment of up to 500 characters, then select **Publish my rating**. Edit the rating at any time. To remove it, select **Delete…** and confirm.

Rate the questions in benchmarks you've used. You cannot rate your own work. If a moderator hides a comment, the reason appears there and in **Your account**.

Allow about ten minutes for updates. Averages require five ratings. **Highest rated** places benchmarks with fewer ratings last and weights the rest by rating count.

In the terminal: `modelshot marketplace rate`, `modelshot marketplace unrate` and `modelshot marketplace ratings`.

### Report a shared benchmark

Report incorrect answers, copied work, private data or harmful content without an account. Publishers cannot see who reported them.

Select **Report a problem**, choose a reason and identify the question in a description of at least 10 characters. Select **Send the report**.

If signed in, clear **Send it with my GitHub name** to omit your name. Only moderators see it. You can delete signed reports in **Your account**. Anonymous reports cannot be deleted by the sender.

A person reviews every report. Answered reports are deleted after 90 days. For a team list, contact its maintainer directly.

In the terminal: `modelshot marketplace report` and `modelshot marketplace unreport`.

### Moderation page

Only moderators can review pending submissions and resolve reports on this page.

Open **Your account** › **Moderation**.

- **Waiting for approval** lists submissions from accounts without an approved benchmark. Later submissions require [review](#publish-a-benchmark) if the account or the questions have a history of removed content. Select **View all questions** to enable **Approve**. Approval applies only to the file you read. Review changed submissions again. Duplicate public titles or question sets cannot be approved. **Reject…** requires a reason.
- **Reports** groups open reports by version. **Hide it…** removes the benchmark and closes related reports. Use **Hide every version** if all versions are affected. **Close the reports** leaves the benchmark unchanged.
- For a rating, select **Hide…** in the marketplace.
- For serious or repeated abuse, **Close the account…** hides all publications and ratings, closes associated reports and prevents further participation. You cannot close your own account here.

> Modelshot cannot undo these decisions. A hidden benchmark can return only after approval of a corrected version. The affected user sees your reason. Use at least 10 characters and explain how to address the problem.

In the terminal: `modelshot marketplace moderate`, with `list`, `read`, `approve`, `hide`, `ratings`, `hide-rating`, `close-reports` and `close-account`.

## Create a benchmark

Start with a question and an expected answer. The [benchmark editor](#benchmark-editor) includes a two-question example you can run offline.

### New benchmark

Write your own questions, import spreadsheet rows or edit an example. Choose a grading method for the first question.

Select **New benchmark** in [Benchmarks](#benchmarks-page) or [Search](#search). You can also use **Your own** › **Write a new benchmark** in a new snapshot, or **Write your own questions** in **Snapshots** or [First steps](#first-steps).

| Choice | Use for | Grading method |

| --- | --- | --- |
| **Short answers** | Words, numbers or options like `Paris`, `85` or `B` | **Short answer** |
| **Written answers** | Essays, summaries, translations or emails | **Written answer** |
| **JSON answers** | Structured values | **JSON fields** |

This sets the first question's method. Change [Grading method](#grading-method) per question to override it or use **Exact text**.

Under **Import or example**, select **Paste questions from a spreadsheet** for [columns or CSV files](#import-from-a-spreadsheet) using short answers. **Edit an example** opens **Everyday questions** with three editable questions and answers.

For written responses, select **Written answers** first, then **Paste from a spreadsheet**. Put the grading criteria in the second column.

An existing draft reopens automatically. Save or discard it before starting another. **Back** returns to the list.

In the terminal, `modelshot benchmark new --out quiz.json` creates an editable sheet.

### Benchmark editor

Edit questions, reference answers and grading methods locally. This example uses a free, offline simulation.

1. Select **Benchmarks** › **New benchmark** › **Short answers**.

2. Type a **Name**, for example `Delivery desk`.
3. In **Question**, paste the first text below. In **Correct answer**, type `Wednesday`.
4. In **Test an answer**, enter `The answer is: wednesday.` Expect **Correct. Full credit.**
5. Select **Add question**. Paste the second prompt below and enter `135` as the correct answer.
6. Select [Save benchmark](#save-a-benchmark) and correct any validation errors.
7. Select **Use in new snapshot**, choose **Simulation** and set **Simulated responses** to **All correct**. Select **Capture snapshot**. The simulation copies your reference answers, so full credit cannot establish their accuracy.
8. To test a real model, create another snapshot with a different [provider](#provider). Review the questions before sending.

**First question**

```
A parcel leaves on Friday and arrives 3 working days later.
The day it leaves does not count.
Saturday and Sunday are not working days.
On which weekday does it arrive?
```

**Second question**

```
Ana orders 3 chairs at 40 euros each. Delivery costs 15 euros.
What does she pay in euros? Give the number without the unit.
```

**New benchmark** and **Edit benchmark** share these controls.

| Part | What it does |
| --- | --- |
| **Name** | Identifies the benchmark in the library, snapshot form and results. |
| **Questions** | Expand a row by selecting the prompt's first line. |
| **Move up** | Moves a question up one position in the run order. |
| **Remove** | Removes a question. **Undo** restores removed questions in reverse order. |
| **Add question** | Appends a question using the previous grading method. |

| **Paste from a spreadsheet** | Adds [many questions at once](#import-from-a-spreadsheet). |
| **More options** | Holds [Version and credits](#version-and-credits) and [question versions](#question-versions). |

Saved names allow up to 64 ASCII letters, digits, hyphens, underscores and periods. Check the normalized name below the field. For `Historia de España`, the preview reads **It will be shown as “Historia-de-Espana”.**

When editing a benchmark with multiple questions, check the rows to include in the new version. **Select all** and **Clear selection** apply to every row. Unchecked questions remain in the draft and skip validation. The selection count, for example **3 of 3 selected**, updates as you edit. A message shows how many questions the saved version omits. The original stays intact. At 50 questions, controls for adding more disappear.

Questions carry equal weight. A single zero instead of full credit lowers a two-question score by 50 percentage points. With 20 questions, the same error costs five points. The [exact test](#interpreting-score-changes) needs at least six comparable pairs to reach the 5% threshold. Plan for at least 12 paired, graded questions to estimate an interval.

> Switching pages preserves the draft without saving it. When **Back** prompts **Discard unsaved changes?**, select **Keep editing** or **Discard draft**. [Closing Modelshot](#closing-modelshot) also prompts for unsaved changes.

In the terminal, `modelshot benchmark edit NAME --out quiz.json` exports an editable sheet. Save it with `modelshot benchmark save quiz.json`.

### Question and answer

Each question includes a prompt, an expected answer or grading criteria, and an optional explanation.

During a run, the model receives **Question** and any [system prompt](#system-prompt). Write a self-contained task. Include the facts, units, rounding and tie-breaking rules, and required output format. Choose tasks representative of your work. If every model gets full credit, the test cannot reveal improvements.

For example, `When does the parcel arrive?` omits the departure date and transit time. The [parcel example](#benchmark-editor) also defines working days and when to start counting.

The second field depends on the [grading method](#grading-method).

| Field | Used with | What to type |
| --- | --- | --- |
| **Correct answer** | **Short answer** | Only the answer, on one line, such as `Wednesday` or `135` |
| **Exact reply** | **Exact text** | The whole reply, letter by letter |
| **Correct answer, as JSON** | **JSON fields** | One JSON object, such as `{"city": "Paris"}` |
| **Reference answer (optional)** | **Written answer** | An example for the reviewer |

Check the reference answer before running the benchmark. For written answers, a person or an AI judge applies the criteria.

**Explanation (optional)** appears below the expected answer in results. For example, `Monday is day 1, Tuesday is day 2, Wednesday is day 3.` If you leave the field blank, results show **The author gave no explanation.**

Limits are 96 KiB per question, 8 KiB per answer and 4 KiB per explanation. Questions must be unique within the benchmark.

> Anyone with the benchmark file, a corresponding snapshot or a full report can read the expected answers and explanations. Omit passwords, names and other private data.

During a normal run these fields stay local. When you invoke the [AI judge](#ai-judge) from the CLI, Modelshot sends the judge the question, model response, reference answer and criteria.

In the terminal, the sheet has the fields `question`, `answer` and `explanation`. See [Benchmark commands](#benchmark-commands).

### Grading method

Each question has its own grading method. Modelshot divides earned points by available points so every question carries equal weight.

| Method | Use for | Points |
| --- | --- | --- |
| **Short answer** | A final word, number or option | 0 or 1 |
| **Exact text** | A fixed output format | 0 or 1 |
| **JSON fields** | Structured values | 1 for the key set and 1 per correct value |
| **Written answer** | Free text | 1 per satisfied criterion |

The [initial choice](#new-benchmark) applies to the first question. Later questions inherit the previous method. [Test an answer](#test-an-answer) before saving.

**Short answer** extracts the final answer. Supported markers include `The answer is: 42`, `Answer: 42`, `<answer>42</answer>` and `\boxed{42}`, plus equivalents in Spanish, French, German, Portuguese and Italian, such as `Respuesta: 42`.

Without a marker, put the answer alone on the first or last line or use a direct statement such as `So it is 42.` or `The capital of France is Paris.` A correction such as `Corrected answer: 43` supersedes the earlier answer. Retractions without replacements and unresolved alternatives earn no credit. Conditional answers count only when there's no alternative.

| Correct answer | Reply | Result |
| --- | --- | --- |
| `Paris` | `It lies on the Seine. The answer is: paris.` | Right |
| `Paris` | `Paris` | Right |
| `Paris` | `**Answer:** Paris` | Right |
| `Paris` | `Many people would say Paris` | No credit, the answer does not stand alone |
| `Paris` | `The answer is: Paris, France` | No credit, there is another word |
| `42` | `$\boxed{42}$` | Right, LaTeX marks an answer like this |
| `42` | `The answer is: 42 or 43` | No credit, there are two answers |
| `42` | `The answer is: 42. No, wait: 41` | No credit, the answer is taken back |
| `85` | `The answer is: 85.0` | Right, the numbers are equal |
| `1000` | `The answer is: 1,000` | Right, the separator does not matter |
| `10.5` | `The answer is: 10,5` | Right, the decimal sign does not matter |
| `0.25` | `The answer is: 1/4` | Right, the values are equal |
| `7` | `The answer is: seven` | Right, numbers in words count up to twenty |
| `08:30` | `The answer is: 8:30` | Right, the first zero does not matter |
| `08:30` | `The answer is: 8:30 AM` | Right, it is the same time |
| `15 March 2024` | `The answer is: March 15, 2024` | Right, it is the same date |
| `Ana, Ben, Eva` | `The answer is: Ana, Ben and Eva` | Right, it is the same list |
| `Velázquez` | `The answer is: Velazquez` | No credit, the accent is missing |

Short answers generally ignore case, a final period, bold and LaTeX markup, number formatting and `about` before numbers. Accents and extra words matter.

- Numeric values must match. `1/4` and `25%` match `0.25`, but `0.33` differs from `1/3`. Number words count through twenty.
- Use ungrouped thousands and a decimal point in reference answers. A response of `1,234` or `1.234` can match either `1234` or `1.234`. Modelshot flags ambiguous reference values and treats `1.234` as a decimal.
- Common date and time formats match unless the prompt requires a specific format such as `YYYY-MM-DD`. Ambiguous dates such as `5/4/2024` must match exactly. `8:30 PM` matches `20:30`. `1:25` does not match `85 minutes`.

The prompt also determines how Modelshot evaluates units, options and sentences.

| Question | Correct answer | Reply | Result |
| --- | --- | --- | --- |
| `How many minutes does it take?` | `85` | `85 minutes` | Right, the question names the unit |
| `How long does it take?` | `85` | `85 minutes` | Right, your answer has no unit, so the number decides |
| `How long does it take?` | `85 minutes` | `85` | No credit, the question names no unit |
| `A car drives 150 km in 2 hours. What is its speed?` | `75` | `75 mph` | No credit, the question uses kilometres |
| `How long does it take?` | `85 minutes` | `1 hour 25 minutes` | Right, it is the same amount |
| `How many minutes does it take?` | `85 minutes` | `1 hour 25 minutes` | No credit, the question asks for minutes |
| `Which one is a mammal? A) Shark B) Dolphin` | `B` | `Dolphin` | Right, it is the text of option B |
| `Which one is a mammal? A) Shark B) Dolphin` | `B` | `A) Dolphin` | No credit, A is another option |
| `What is the capital of France?` | `Paris` | `The capital of France is Paris.` | Right, the sentence repeats the question |
| `Where is the key?` | `kitchen` | `in the kitchen` | Right, small words before the answer do not matter |
| `What does print("Yes") show?` | `Yes` | `yes` | No credit, capital letters count in the output of a program |
| `Which version is installed?` | `3.10` | `3.1` | No credit, a version is not a decimal number |
| `Solve x² − 5x + 6 = 0.` | `2, 3` | `x = 3 or x = 2` | Right, the solutions can be in any order |

Specify units in the question or expected answer. Otherwise only the numeric value is checked. Label options with letters or numbers, for example `A) Shark`.

**Ask the model to end with “The answer is: …”** appends `End your reply with one line in this form: The answer is: X` in English to the saved, displayed and transmitted prompt. It defaults to on for new or converted short answers. Disable it if your prompt already specifies the ending.

**Exact text** requires identical case, spaces and line breaks. For `Wednesday`, responses such as `wednesday`, `Wednesday.`, `"Wednesday"` and `It is Wednesday` score zero. Specify `Reply with the weekday and nothing else.` The editor warns about leading or trailing whitespace because it must match too.

**JSON fields** requires a single JSON object. The exact set of keys earns one point. Each correct value earns another. For `{"chairs": 3, "total": 135}`, the maximum is three points.

| Reply | Points | Why |
| --- | --- | --- |
| `{"total": 135, "chairs": 3}` | 3 of 3 | The order does not matter |
| `{"chairs": 3, "total": 120}` | 2 of 3 | One value is wrong |
| `{"chairs": 3, "total": "135"}` | 2 of 3 | The quoted value is a string |
| `{"chairs": 3, "total": 135.0}` | 2 of 3 | `135` and `135.0` count as different |
| `{"chairs": 3, "total": 135, "currency": "EUR"}` | 2 of 3 | Extra key |
| `{"chairs": 3}` | 1 of 3 | Missing key and value |

| `The order is {"chairs": 3, "total": 135}` | 0 of 3 | There is text around the object |

Code fences or surrounding text score zero. Name the fields and specify `Return only the JSON object, without a code block.` String values are case-sensitive and array order matters. Use 1 to 12 keys of up to 64 ASCII letters, digits, hyphens, underscores or periods each.

**Written answer** requires [human review](#review-an-answer) or a CLI [AI judge](#ai-judge). Ungraded responses stay out of the average. Under **Criteria**, use **Add criterion** for up to 12 yes/no criteria of 1 KiB each, such as `Names the two causes` or `Has fewer than 100 words`. Select the cross to remove a criterion.

In the terminal, set `rule` to `short`, `exact`, `json` or `written`. For example, `modelshot benchmark new --rule exact --out quiz.json` creates an exact-text sheet. With `--from FILE`, the rule applies to all imported questions.

### Test an answer

Check a sample response against the run's grading rules. Modelshot neither sends nor saves the sample.

Enter a reference answer and a sample response. This field is unavailable for **Written answer**.

| Message | What it means |
| --- | --- |
| **Correct. Full credit.** | All criteria passed. |
| **No credit. The final answer differs.** | Check for extra words or missing accents. |
| **No credit. Only the unit differs.** | Specify the unit in the question. |
| **No credit. The reply gives more than one final answer.** | Resolve competing answers such as `42. Actually, 41.` |
| **No credit. The reply has to be only the answer, or end with “The answer is: …”.** | Make the final answer explicit. |
| **No credit. The text differs, spaces and signs included.** | Check each character in **Exact text**. |
| **No credit. It must be one JSON object with exactly these fields.** | Check for surrounding text, missing keys or extra keys. |
| **2 of 3 points. total should be 135.** | One field value differs. |

Test full sentences, units, accents and plausible wrong answers. If valid responses fail, clarify the prompt or change the [grading method](#grading-method). Multiline responses are supported. For [question variants](#question-versions), the editor tests **Version 1**.

In the terminal, use `modelshot benchmark try FILE --question 3 --answer TEXT`.

### Topic, level and ID

Use metadata to group results. These fields stay local during a run and do not affect grading.

Open **Topic, level and ID** below a question.

| Field | Purpose | Default |
| --- | --- | --- |
| **Topic** | Groups scores and changes by subject, such as `history`. | `general` |
| **Skill** | Identifies a task such as `dates`. [Scores by skill](#scores-by-skill) groups by topic and skill. | `general` |
| **ID** | Unique question identifier in files and previews. | `question-1`, `question-2`, etc. |
| **Level** | Author-assigned difficulty. 1 is easy, 2 medium and 3 hard. | 2 |

Spell topic names consistently. Levels carry equal weight. For [question versions](#question-versions), Fresh comparisons group questions by topic, skill and level.

Editing preserves IDs. Later versions may reuse deleted IDs. The answer list uses the first prompt line. Topic, skill and ID accept up to 64 ASCII letters, digits, hyphens, underscores and periods. The editor previews normalized labels, for example **Saved as Historia-de-Espana.**

In the terminal, the sheet has the fields `topic`, `skill`, `level` and `id`.

### Import from a spreadsheet

Preview spreadsheet rows before adding questions, answers and optional explanations to a draft.

1. Select **Paste questions from a spreadsheet** for a new benchmark or **Paste from a spreadsheet** in the editor. Import is unavailable with [question versions](#question-versions).
2. Paste columns for question, correct answer and optionally explanation. Alternatively, select **Choose a CSV file…**. Add or clear existing text first.
3. Check up to five preview rows below the total, for example **3 questions found**.
4. Select **Add 3 questions**. The number reflects the rows to add.

Supported files are `.csv`, `.tsv` and `.txt` up to 1 MiB. Export Excel, Numbers and OpenDocument files as UTF-8 CSV first.

**Parsing rules**

- Each row represents one question. Blank lines and an initial `sep=;` line are skipped.
- Tabs take precedence unless commas or semicolons better match the headers or consistently split a CSV file. Otherwise Modelshot chooses the delimiter yielding the most two- or three-column rows. Spaces after delimiters are optional. Double-quote cells containing delimiters or line breaks.
- Recognized headers include `Question` and `Answer`, `Prompt` and `Expected`, or `Pregunta` and `Respuesta`. Reversed columns are swapped. Remove unrecognized headers to avoid importing them as questions. Modelshot skips and counts up to five single-cell lines before headers and lines with excess delimiters.
- Modelshot detects numbering columns by headers such as `No`, `Nr`, `#` or `ID`. Other headings qualify if all entries are empty or identifiers like `1` or `q-1`. Without headers, numbering must be consecutive from 1. Check for **The first column, “No”, is left out. If the questions need it, write it into them.**
- Column three always supplies the explanation, even if labeled `Options` or `Topic`. For example, **The column “Options” is read as the reason and not sent to the model. If the questions need it, write it into them.** Move answer choices into the prompt before import.
- With `Solution` and `Answer`, the solution becomes the explanation. Ambiguous columns such as `Answer` and `Correct answer` block import. So do extra text columns before or between the required columns, including `Input` before `Question` and `Answer`. Merge that text into the prompt first.

Imported questions inherit the draft's last grading method or default to **Short answer**. For **JSON fields**, supply JSON objects in column two. For **Written answer**, supply grading criteria.

**Ask the model to end with “The answer is: …”** defaults to on for short answers. Clear it if the prompt already includes that [instruction](#grading-method).

| Message | What it means |
| --- | --- |
| **Every line needs a question and its answer. Copy both columns at once.** | Check that both columns are present. |
| **1 line without a question or an answer is left out: “Capital?”.** | The first incomplete row or title is quoted. |
| **1 line with too many columns left out. Copy only the question, the answer and the reason.** | Double-quote cells containing delimiters. |
| **A benchmark holds up to 50 questions. The first 50 are added.** | Existing questions reduce the available space. |

Added questions remain editable until [saving](#save-a-benchmark), when Modelshot flags duplicates. Unnamed benchmarks inherit the filename. **Back** retains pending text in an existing draft. For example, **3 pasted questions are not added yet.** or **3 questions of the file are not added yet.** indicates a pending import. Select **Show** to finish adding it or **Discard** to clear it before saving. If you started here, **Back** warns before discarding text.

In the terminal, `modelshot benchmark new --from FILE` imports CSV and `modelshot benchmark new --from - --name NAME` reads pasted rows. Both save to your library unless you specify `--out SHEET` to create an editable sheet.

### Question versions

Give each question multiple variants to compare responses to repeated prompts and different prompts of the same kind.

**More options** › **Write several versions of each question** applies to the whole benchmark and defaults to off.

| What changes | Off | On |
| --- | --- | --- |
| Versions per question | 1 | 3 to 128 |
| Requests per question per attempt | 1 | 2 |
| [Replay](#replay-score) | Every question | One fixed variant per question |
| [Fresh](#fresh-score) | None | One rotating variant per question |

Enabling variants doubles requests. Ten questions require 20 requests per attempt. The original becomes **Version 1** alongside two empty variants. **Add version** creates another. **Remove version** is irreversible and available only above three variants.

Each variant has its own prompt, answer and explanation. Variants share grading method, criteria, topic, skill, level and ID. **JSON fields** requires identical key names across variants.

Vary the facts while keeping the task and difficulty comparable. For a parcel arriving three working days after dispatch, excluding weekends, use these variants.

| Version | The parcel leaves on | Correct answer |
| --- | --- | --- |
| **Version 1** | Friday | `Wednesday` |
| **Version 2** | Monday | `Thursday` |
| **Version 3** | Thursday | `Tuesday` |

Difficulty differences can change scores independently of model behavior. The first [seed](#seed) selects the Replay variant, which may differ from **Version 1**. Each [recheck](#recheck) avoids the previous Fresh variant. With three versions, the two Fresh variants alternate. Use more for longer series.

Disabling variants saves only **Version 1**. Others remain in the draft until you save or leave.

In the terminal, `modelshot benchmark new --rotating --out quiz.json` writes a sheet with versions.

### Version and credits

Every saved revision gets a version identifier. The four credit fields have defaults you can replace before sharing.

Open **More options**. **Version** starts at `1`. When [editing](#preview-a-benchmark), Modelshot suggests the next available version, such as `2` after `1`, `1.10` after `1.9` or `beta-2` after `beta`. You can override it with up to 64 ASCII letters, digits, hyphens, underscores and periods. **Written as** previews any normalization.

| Field | Content | Default |
| --- | --- | --- |
| **Author** | Credit the original author for copied material. | `Local author` |
| **Question source** | Book, exam, URL or original work | `Original` |
| **License** | Usage terms, such as `CC BY 4.0` | `Private` |
| **Selection method** | How you selected the questions | `Manual` |

Complete the credits before sharing. They have no effect on grading. **License** records terms without enforcing access restrictions. Verify your redistribution rights.

Edits preserve the first three fields. **Selection method** defaults to `Manual selection or edit from SHA-256` followed by the original checksum. You may edit this value.

Each field requires one nonempty line of up to 4,096 bytes. Pasted line breaks become spaces. The [preview](#preview-a-benchmark) shows credits below the title and under **Source and verification**. [Question versions](#question-versions) are independent of benchmark versions.

In the terminal, the sheet has the fields `version`, `author`, `source`, `license` and `selection`.

### Save a benchmark

Saving validates the draft and adds a version to your library. Validation errors link to the affected fields.

Select **Save benchmark** or **Save new version**. On success, the [preview](#preview-a-benchmark) opens with **Saved to your library.**

Modelshot focuses the first invalid field. The summary shows the count and first error, for example **3 problems to fix before saving. Name: Give the benchmark a name.** Each affected question shows a warning icon. Red outlines identify invalid fields. Correct the highlighted entries with **Go to problem**. When **Nothing is missing now.** appears, save again.

| Message | What to do |
| --- | --- |
| **Use at least one letter from A to Z or one digit.** | Add an ASCII letter or digit to the name, topic, skill or ID. |
| **This asks the same as question 1.** | Edit or remove a duplicate. |
| **This repeats another version of the same question.** | Vary the facts. |
| **Add the correct answer.** | Only written answers may omit the reference. |
| **This cannot be checked as a short answer.** | Use one line with meaningful text or change the [grading method](#grading-method). |
| **A short answer has up to 500 characters. Choose Exact text for a longer one.** | Use [Exact text](#grading-method) for longer responses. |

| **The comma can mean thousands or decimals. Write the number without it, or with a point for decimals.** | `1,234` can be read in two ways. Write `1234` or `1.234`. |
| **Write only the answer, without “The answer is”.** | Remove the response marker from the reference. |
| **2 pasted questions are not added yet.** | Select **Show** to review them or **Discard** to clear them. |
| **Write the answer as JSON, such as {"city": "Paris"}.** | Check braces, quotes and commas. |
| **The same field stands there twice. Keep one.** | Remove the duplicate key. |
| **Use 1 to 12 fields.** | Split larger objects across questions. |
| **Rename the field** | Check key length and permitted characters. |

| **The number in** a field **is too long to be compared exactly. Put it in quotes.** | Write it as text, and ask the model for text too. |
| **Use the same field names in every version.** | Compare them with **Version 1**. |
| **Write 3 to 128 versions of this question.** | Adjust the [variant count](#question-versions). |
| **Add a criterion.** | Fill or remove empty criteria. |
| **Question 1 has the same ID.** | Change one [ID](#topic-level-and-id). |
| **Select at least one question.** | Check a row. |
| **A benchmark holds up to 50 questions. Remove some.** | Split the benchmark. |
| **Give it a version, such as 1.** | Include an ASCII letter or digit. |
| **Your library already has this version. Write another one.** | Change the name or version. |
| **Fill in the four credits, each on one line.** | Each [credit](#version-and-credits) requires 1 to 4,096 bytes. |
| **Shorten** | Limits are 96 KiB per question, 8 KiB per answer, 4 KiB per explanation and 1 KiB per criterion. |

For **pack exceeds 4 MiB**, split the benchmark. For **data containing a provider credential**, remove the API key from the text.

The file under `benchmarks` in your [data folder](#data-folder) stores selected questions, answers, explanations, criteria, labels and credits in plain text. It excludes unchecked questions and [test responses](#test-an-answer).

**Save new version** writes a separate file even without edits. [Short answer (BBEH v1)](#grading) upgrades to the current short-answer rule. If the snapshot form used the previous version, it switches automatically and displays **Saved to your library. New snapshot uses this version now.** Existing snapshots retain their questions.

> [Snapshots from different versions cannot be compared](#two-snapshots-cannot-be-compared), even if only credits changed. Review questions and verify answers before starting a series. Validation checks structure only.

In the terminal, `modelshot benchmark check FILE` lists validation issues. Run `modelshot benchmark save FILE` to save.

## Settings and tools

### Settings page

Customize app appearance and startup behavior. These preferences do not affect snapshots or requests.

Select **Settings** in the sidebar or press Ctrl+, (Command+, on macOS). Changes apply and save immediately. [Restore defaults](#restore-defaults) resets the interface.

- **Appearance** controls [language](#language), [text size](#text-size), [theme](#theme), [sidebar](#sidebar) and [motion](#reduce-motion).
- Change the [startup page](#startup-page) and [window size](#restore-window-size).
- Select **Take the tour** for a [simulated walkthrough](#guided-tour) or toggle the [First steps](#first-steps) checklist.
- Under **Data folder**, select **Copy path** to locate [your files](#data-folder).

Set provider, model and run options in [New snapshot](#new-snapshot). [Save defaults](#save-defaults) retains supported options.

**Settings** and **Tools** are unavailable during manually started runs. Text-size shortcuts still work. Scheduled runs leave these menus available.

If **These settings last until you close Modelshot. They could not be saved** appears, resolve the reported problem, such as insufficient space or permissions, then change a setting to retry.

In the terminal, `modelshot config` manages run defaults. Interface settings apply only to the desktop app.

### Language

The app supports English, Spanish, French, German, Portuguese and Italian. The default is English regardless of system language.

Select **Settings** › **Appearance** › **Language**. Before your first saved snapshot, you can also select a language at the bottom of **Snapshots**.

Menus, buttons, help, messages, dates and numbers update immediately. Numeric fields such as **Temperature** accept either decimal separator.

Changing languages preserves prompts, answers, reviews and names. Snapshot and export annotations remain in English. To change the language sent to a model, [write a benchmark](#new-benchmark) in that language.

In the terminal, output is always in English.

### Text size

Scale text and controls from 80% to 200%. The default is 110%.

To make letters bigger or smaller, open **Settings** › **Appearance**. The plus and minus buttons adjust the scale in 10 percentage point increments and disable **Automatic**. Clearing **Automatic** keeps the displayed scale.

These shortcuts work during runs. On macOS, use Command instead of Ctrl.

| Action | Shortcut |

| --- | --- |
| Adjust scale | Ctrl+mouse wheel or pinch the touchpad |
| Increase | Ctrl+`+` |
| Decrease | Ctrl+`-` |
| Reset to 110% | Ctrl+`0` |

**Automatic** is off by default. It uses the opening display's height in system units, which may differ from physical pixels.

| Height of the display | Size |
| --- | --- |
| Under 800 | 110% |
| 800 to 1299 | 120% |
| 1300 to 1899 | 140% |
| 1900 or more | 160% |

If display information is unavailable, **Automatic** uses 120%. After moving to another display, adjust the size manually if needed. Widen the window to keep sidebar labels visible at larger sizes.

In the terminal, use the terminal's font size setting.

### Theme

Follow the operating system theme or choose light or dark mode.

**System** is the default. It follows changes on Windows and macOS. On Linux, **System** always uses light colors. Override it with **Light** or **Dark** under **Appearance** in **Settings** or **Tools**.

[Search](#search) also offers **System theme**, **Light theme** and **Dark theme**.

In the terminal, use the terminal's color settings.

### Sidebar

Display names beside sidebar icons when space permits, or show icons only.

**Automatic** is the default. Select **Collapse sidebar** to switch to **Icons only** or **Expand sidebar** to restore **Automatic**. Ctrl+B (Command+B on macOS) toggles the setting, which persists across restarts.

If the expand button is hidden, widen the window, reduce [text size](#text-size) or close the manual. The shortcut restores **Automatic** and identifies any remaining space constraints.

In **Icons only** mode or a narrow window, hover over icons for names. The [navigation arrows](#back-and-forward) disappear, but keyboard and mouse shortcuts still work. **Recent** shows only the open snapshot. See [Snapshots](#snapshots-page) for the full list. A dot marks an [active schedule](#active-schedule).

In the terminal, sidebar settings have no effect.

### Reduce motion

Disable sliding switches, fading panels and pulsing progress indicators. Motion reduction is off by default.

Enable **Reduce motion** in Modelshot even if you have enabled the equivalent operating system preference. The app manages this setting independently.

In the terminal, motion settings have no effect.

### Startup page

Choose which page appears the next time you start Modelshot.

**Snapshots** is the default. Select **New snapshot** to open the form without sending requests, or **Benchmarks** to edit questions. Opening a file at startup overrides this preference.

In the terminal, commands start independently of the startup page.

### Restore window size

Reopen the app at its previous window size. This setting is on by default.

Modelshot remembers width, height and maximized state. The operating system controls placement. Modelshot reduces the window size if necessary to fit the display.

Turning this off clears the saved dimensions. Subsequent launches use the default size for the display.

In the terminal, the terminal controls its own window size.

### Restore defaults

Reset the interface and startup preferences without changing snapshots, benchmarks or API keys.

Select **Restore defaults** at the top right of **Settings**. The reset is immediate, without confirmation or undo. The confirmation reads **The interface is back to its defaults.**

| Setting | Default |
| --- | --- |
| [Language](#language) | English |
| [Text size](#text-size) | 110% |
| [Theme](#theme) | **System** |
| [Sidebar](#sidebar) | **Automatic** |
| [Reduce motion](#reduce-motion) | Off |
| [Startup page](#startup-page) | **Snapshots** |
| [Restore window size](#restore-window-size) | On |
| [First steps](#first-steps) | Shown up to the fifth snapshot or until every step is done |
| Answer list width | Initial width |

The pinned [baseline](#baseline), [saved models](#saved-models), [settings profiles](#settings-profiles) and run defaults remain unchanged. To update the snapshot form's defaults, edit the form and select [Save defaults](#save-defaults).

In the terminal, `modelshot config --reset` resets run defaults only.

### Tools menu

Open files, run an offline comparison, rebuild the index or change the theme from the sidebar.

Select **Tools** at the bottom of the sidebar. Manually started runs disable this menu until they finish. Scheduled runs leave it available.

| Item | What it does |
| --- | --- |
| **Open snapshot…** | Open a [snapshot](#open-a-snapshot-file) or benchmark file with Ctrl+O. |
| **Take the tour** | Follow a [guided tour](#guided-tour) using simulated data. |
| **Run offline example** | Compare two simulated snapshots. |
| **Rebuild index** | [Rescan snapshot files](#rebuild-index). |
| **System**, **Light**, **Dark** | Change the [theme](#theme). |
| **Keyboard shortcuts** | View [shortcuts](#keyboard-shortcuts). |
| **About Modelshot** | View version, copyright and license. **License and source code** opens GitHub. **Typeface license** displays the font license. |

**Run offline example** requires no account, API key or network. Each run uses the same simulated 12-question example. The first snapshot earns full credit and the second contains errors.

Examples have separate folders under `examples` in the [data folder](#data-folder). They stay out of the saved list. Use **Open snapshot…** to reopen one or delete its folder to remove it. Switching sidebar pages or opening another snapshot restores any previously pinned [baseline](#baseline).

In the terminal, related commands include `modelshot manual`, `modelshot paths` and `modelshot --version`.

### Keyboard shortcuts

Navigate the app and adjust the interface using the keyboard. No shortcut authorizes or starts a run.

Select **Tools** › **Keyboard shortcuts** or press Ctrl+/. On macOS, substitute Command for Ctrl.

| Anywhere | Keys |
| --- | --- |
| New snapshot | Ctrl+N |
| Search | Ctrl+F or Ctrl+K |
| Snapshots | Ctrl+1 |
| Benchmarks | Ctrl+2 |
| Schedule | Ctrl+3 |
| Marketplace | Ctrl+4 |
| Open a snapshot file | Ctrl+O |
| Back or forward | Alt+Left or Alt+Right |

| Reading results | Keys |
| --- | --- |
| Overview, Answers or the last tab | 1, 2 or 3 |
| Next answer | Down or J |
| Previous answer | Up or K |
| Navigate the answer map | Arrow keys |
| Open selected answer | Enter |

| Interface | Keys |
| --- | --- |
| Next control | Tab |
| Previous control | Shift+Tab |
| Activate focused control | Space |
| Scroll | Page Up, Page Down, Home or End |
| Increase, decrease or reset text size | Ctrl+`+`, Ctrl+`-` or Ctrl+`0` |
| Adjust text size | Ctrl+mouse wheel |
| Toggle sidebar | Ctrl+B |
| Settings | Ctrl+, |
| Close a panel | Esc |
| List shortcuts | Ctrl+/ |

| Help | Keys |
| --- | --- |
| Focused control or current page | F1 |
| Specific control | Ctrl+click |

An outline marks keyboard focus. Hold Ctrl to highlight controls with [contextual help](#contextual-help).

- While typing, 1, 2, 3, J and K are inactive. Up and Down still navigate answers during a search.
- Tab to the divider between the answer list and response. Use Left and Right or drag to resize it. Double-click to reset.
- On macOS, Command+Left and Command+Right [navigate](#back-and-forward) except in text fields, where they move the cursor. Command+W closes the window and Command+M minimizes it.
- Global shortcuts in the first table, **Settings** and the shortcut list are unavailable during manual runs, **Review answer**, searches, dialogs and the overlaid manual. Ctrl+B has the same restrictions except during runs.
- Shortcuts follow typed characters. For example, on a Spanish keyboard press Ctrl+Shift+7 for Ctrl+/. Greek and Russian layouts use the corresponding US key positions.
- Digits 1 to 4 and 0 work even where typing them requires Shift, as in France. If those keys produce `+`, `-` or `/`, use the numeric keypad for those symbols.
- During the [guided tour](#guided-tour), Left and Right change steps. Esc exits.

In the terminal, press Ctrl+C once to stop a run after the current request.

### Rebuild index

Rescan saved snapshots and rebuild the history index without modifying snapshot files.

Modelshot monitors the `snapshots` folder at startup and after changes, including CLI saves. It lists only `.modelshot` files directly in that folder.

Select **Tools** › **Rebuild index** if files are missing from the list or **Index unavailable. Reading local files directly.** appears. Reading files directly can be slower.

- **Re-read snapshot files and rebuilt history.** The index is current.
- **Re-read snapshot files. The index could not be written, so they are read every time.** Check [data folder](#data-folder) permissions and free space.

Invalid files remain in place as **Invalid snapshot**. [Duplicate snapshots](#interrupted-damaged-and-duplicate-files) count once. Deleted files require a [backup](#back-up-or-move-your-data).

The `history.sqlite3` index stores filenames, times, providers, model names, benchmark names and scores. It excludes questions and answers. Damaged indexes are preserved with the prefix `history-damaged`.

In the terminal, `modelshot history --rebuild` rebuilds the index and prints the list.

## Files and privacy

### Data folder

Modelshot stores snapshots, benchmarks, reports and settings locally. Uninstalling the app leaves this folder intact.

Open **Settings** › **Your files** › **Data folder**. Select **Copy path** to use the path in a file manager or terminal.

| System | Default location |
| --- | --- |
| Windows | `%LOCALAPPDATA%\Modelshot\data` |
| macOS | `~/Library/Application Support/io.github.occarjlg6.Modelshot` |
| Linux | `~/.local/share/modelshot` |

Linux respects `XDG_DATA_HOME`. Windows and macOS retain existing folders from early previews.

| File or folder | Contents |
| --- | --- |
| `snapshots` | One file per snapshot. `.pending` indicates an active or interrupted run. |
| `benchmarks` | Saved and downloaded [benchmarks](#your-library). |
| `exports` | Default destination for reports and other exports. |
| `examples` | Simulated snapshot pairs from the tour and **Run offline example**. Safe to delete. |
| `recovered` | Interrupted run files retained after **Recover offline**. |
| `marketplace` | Cached [list](#marketplace-page) and [session](#sign-in-to-a-marketplace). Deleting this folder signs you out locally. |
| `preferences.json` | Snapshot form [defaults](#save-defaults). |
| `saved.json` | [Saved models](#saved-models) and [settings profiles](#settings-profiles). |
| `interface.json` | [Interface settings](#settings-page) and window size. |
| `kept-keys.json` | Provider names for saved keys. Contains no keys. |
| `baseline.id` | Pinned [baseline](#baseline) ID. |
| `unsaved-benchmark.json` | Recovery draft after an unexpected exit. Starting Modelshot without another file restores the draft and removes this file. |
| `history.sqlite3` | Rebuildable [history index](#rebuild-index). |
| `.lock` | Coordinates app and CLI writes. |

Modelshot creates files as needed. Unreadable files are preserved under `preferences-before-reset`, `saved-before-reset`, `interface-damaged`, `history-damaged` or `unreadable-benchmark` prefixes, or with a `.damaged` suffix in `benchmarks`. Delete these only after recovering any needed data.

Linux and macOS restrict newly created files and folders to your account. Windows inherits parent-folder permissions.

To isolate projects, set `MODELSHOT_HOME` to an absolute path before launching the app or CLI. Both use the same folder.

```sh
export MODELSHOT_HOME="$HOME/modelshot-work"
modelshot-desktop
```

**Windows PowerShell**

```powershell
$env:MODELSHOT_HOME = "$HOME\modelshot-work"
modelshot-desktop
```

In the terminal, `modelshot paths` lists file locations. Use `modelshot paths --only data` for the data folder.

### Back up or move your data

Back up the data folder manually before moving or restoring your files. Modelshot does not create backups.

1. Wait for all runs to finish. In **Settings**, select **Copy path** for the [data folder](#data-folder), then close the app.
2. Copy the folder to private storage. Copy files saved elsewhere separately.

For a selective backup, include the following files as needed.

| Copy | To keep |
| --- | --- |
| `snapshots` and `baseline.id` | Your results and the pinned [baseline](#baseline) |
| `benchmarks` | Your own and downloaded questions |
| `exports` | Reports and other files that you saved there |
| `preferences.json` and `saved.json` | Saved defaults, models and settings profiles |
| `interface.json` | Text size, theme and the other choices in **Settings** |

Skip `history.sqlite3` and `marketplace`. Modelshot rebuilds the index and refetches the list. Sign in again on the destination. Never include `marketplace` in a shared backup. Its [session](#sign-in-to-a-marketplace) may grant access for up to 90 days.

The system password store holds [saved API keys](#remember-a-key) separately. Reenter them on the destination computer.

**Restore or migrate**

1. Install the same or a newer Modelshot version. Older releases may reject newer files.
2. Start the app once to create the data folder, then close it.
3. Copy files into the corresponding locations. Preserve any existing files you need.
4. Reopen Modelshot. Duplicate snapshots appear once. Verify an individual file with the following command.

```sh
modelshot verify before.modelshot
```

Keep the active data folder on a local disk. Real-model runs require file locks, which some network drives lack.

> Backups are unencrypted. Anyone with access can read the questions and answers. Cloud synchronization also sends them to the storage provider.

### Private information

Modelshot collects no usage data. Run settings, marketplace activity and shared files determine what others can see.

| Action | Data and recipient |

| --- | --- |
| Cloud run | The selected provider receives your questions, system prompt, settings and API key. For OpenRouter runs, Modelshot can query a missing charge by request ID. |
| Local run | The server receives questions, system prompt and settings. It may forward them without Modelshot's knowledge. |
| **Load models** or Enter in **API key** | The provider or server receives a model list request. Cloud providers also receive the key. No benchmark questions are sent. |
| CLI [AI judge](#ai-judge) | The designated judge receives the question, reference answer, criteria and model response. |
| **Marketplace** | `api.modelshot.dev` or your selected server receives listing, file and rating requests and sees your network address. |
| Marketplace account | The marketplace receives your sign-in and any publications, ratings, comments or reports you submit. |
| External links such as **Get a key** | Your browser opens the destination. |

Modelshot requires [authorization](#data-sent-to-providers) before sending questions to a cloud provider. See [Marketplace page](#marketplace-page) for marketplace requests. Saved reports open offline.

> Local files and backups are unencrypted. Anyone with access can read their contents.

| File | What it can reveal |
| --- | --- |
| Snapshot or `.pending` | Questions, expected answers, model responses, system prompt, settings and reported costs |
| Benchmark | Questions, expected answers, explanations and criteria |
| `saved.json` | Model names, server addresses and profile system prompts |
| `preferences.json` and index | Filenames, times, scores, model names and server address |
| Session file in `marketplace` | GitHub username and account access until sign-out, for up to 90 days |
| Answer sheet | Questions and entered responses |
| `.private.json` | Expected answers for an answer sheet |
| Full report | Nearly all snapshot data |

[Aggregate-only reports](#export-a-report) omit questions, answers, names and settings. Review small totals for possible disclosures before sharing.

Modelshot keeps [API keys](#api-key) in memory until the app closes. [Remembered keys](#remember-a-key) use the system password store, separate from Modelshot files. Other programs running under your account may still access them.

**Key detection**

- Modelshot discards responses that echo a recognized key and blocks runs containing one in a question or system prompt.
- It rejects affected benchmarks, saved models, settings profiles and defaults.
- Report checks cover typed, remembered and [environment](#api-key) keys. Snapshot opening checks only environment keys.

Detection requires a complete, unmodified key of at least eight characters. A locked password store prevents checking remembered keys. Never put keys in prompts, questions, model identifiers or commands. Revoke potentially exposed keys with the provider.

Before uninstalling, clear **Save this key securely in …** for each provider. Otherwise the system password store retains [saved keys](#remember-a-key).

Checksums detect accidental changes but cannot identify authors. Report vulnerabilities privately through the [security page](https://github.com/occarjlg6/modelshot/security).

### Damaged preferences

If Modelshot cannot read preferences, it keeps the original file and switches to offline defaults. Snapshots are unaffected.

**Could not read preferences.json. Started with offline defaults.** can indicate manual edits, invalid values, disk damage or a file from a newer release.

The snapshot form defaults to simulation and hides **Save defaults**. Commands that load preferences, such as `modelshot snapshot`, stop with **cannot read preferences.json safely.**

1. Finish any draft snapshot and stop active runs or schedules. Resetting also clears the form.
2. Select **Keep old file and reset defaults**.
3. The path after **Restored offline defaults. Previous settings saved at** identifies a folder beginning with `preferences-before-reset` in your [data folder](#data-folder). Use a text editor to retrieve earlier values.
4. Configure a [new snapshot](#new-snapshot). Select **Advanced settings** › **Save defaults**.

| Setting | Offline default |

| --- | --- |
| Provider and model | Simulation, all correct |
| Benchmark size | Quick |
| Attempts per task | 1 |
| Output token cap | 512 |
| Extra tasks and server address | None |

**Other settings files**

- For a damaged `saved.json`, the form shows **The saved models and profiles cannot be read.** Select **Details** › **Keep old file and start over**. The original moves to a folder beginning with `saved-before-reset`. Saved lists reset to empty. You can still enter model IDs manually.
- For damaged `interface.json`, Modelshot silently resets **Settings** and preserves the file with the prefix `interface-damaged`. Reapply your preferences.

In the terminal, `modelshot config --reset` resets preferences and `modelshot saved reset` resets saved models and profiles. Restart any open app afterward.

## Command line

### Command line basics

The Modelshot CLI runs benchmarks, compares snapshots and manages the same files as the desktop app. It works without a graphical desktop.

From the app folder, use `./modelshot` on Linux or macOS and `.\modelshot.exe` in PowerShell. To install from source, run `cargo fetch --locked` followed by `cargo install --path crates/modelshot-cli --frozen`.

Try these offline commands without an API key.

```sh
modelshot demo
modelshot snapshot --model mock:perfect --seed 42
modelshot history
```

| Command | Effect |
| --- | --- |
| `init`, `config`, `paths` | [Set up the data folder and your defaults](#setup-commands) |
| `demo` | Compares two simulated snapshots |
| `manual` | Displays the manual |
| `snapshot`, `recheck`, `watch` | [Capture and repeat commands](#capture-and-repeat-commands) |
| `prepare`, `import` | [Manual answer commands](#manual-answer-commands) |
| `inspect`, `compare`, `find`, `verify` | [Reading commands](#reading-commands) |
| `regrade`, `review`, `judge` | [Grading and review commands](#grading-and-review-commands) |
| `export`, `share`, `history`, `baseline`, `trend`, `recover` | [Export and history commands](#export-and-history-commands) |
| `benchmark` | [Benchmark commands](#benchmark-commands) |
| `marketplace` | [Marketplace commands](#marketplace-commands) |
| `key`, `models`, `saved` | [Key and model commands](#key-and-model-commands) |
| `calibrate`, `power`, `sandbox` | [Study design commands](#study-design-commands) |

`modelshot help` and `modelshot --help` list commands, environment variables and exit codes. Use `modelshot snapshot --help` for command options and `modelshot --version` for the version and license.

Replace uppercase placeholders with values. Decimals accept `0.7` or `0,7`. Integers accept `1000` or `1,000`. In PowerShell, omit the trailing `\` and enter each command on one line.

**The app and the terminal**

The CLI and app share snapshots, benchmarks, defaults, saved models, settings profiles, stored keys and the pinned baseline. Restart the app to pick up changes to defaults and stored keys.

**Permission and keys**

- Runs start without a confirmation prompt. For unattended scripts, avoid interactive options such as `--key-from ask`. Marketplace sign-in requires browser approval.
- Cloud model providers require `--allow-remote`. Local servers need no authorization flag.
- Keep API keys out of command arguments and shell history. Use an environment variable, a [saved key](#key-and-model-commands), `--key-from ask` or `--key-from stdin`. Modelshot rejects or ignores suspected keys, but skips checks on `--out` filenames. Replace any key you enter on the command line.

**Files**

- Results never overwrite existing files. If you see **already exists. Choose a new filename to preserve the original**, change the output name.
- Create the destination directory first. Only `demo` creates its output directory.
- Use the expected file extension. Modelshot rejects `answers.csv` for a snapshot or `quiz.modelshot` for a sheet. The `.json` extension also works except for `benchmark export` and `manual`. Commands append extensions only where noted below.
- `export` and `benchmark export` accept directories and generate filenames. If you see **is a folder**, supply the suggested file path.
- Snapshots default to `snapshots`. If Modelshot cannot save the result to `--out`, follow the recovery instructions for the adjacent `.pending` file. If that file is also missing, check the fallback path printed under `snapshots`.

**Output and exit codes**

Results go to standard output. Redirect them with `>`. Errors and live progress go to standard error.

| Exit code | Meaning |
| --- | --- |
| 0 | Success, including partial runs with at least one complete response. |
| 1 | Command or check failed. The message starts with `modelshot:`. |
| 2 | Invalid arguments. Messages start with `error:` or, for a suspected key, `modelshot:`. |
| 130 | Ctrl+C or a closed output pipe. |

Modelshot saves the result and prints its path before returning 1 if a real run has no complete responses or a judge returns no usable grade.

**Stop a run**

Press Ctrl+C once to finish the current request and save received responses. Press it twice to exit immediately. Check the final message.

- **The answers so far are kept.** Run the suggested `modelshot recover` command.
- **No answer had arrived.** You can delete the named file. The last request may still incur charges.
- **Nothing was saved.** The judge request may still incur charges.
- **The snapshot is saved in** gives the completed snapshot's path.

A closed pipe, for example when `head` exits, acts like one Ctrl+C. Windows checks for this only before the first request.

Closing a Windows terminal stops the run immediately. Use `modelshot recover` to save received responses.

On Linux and macOS, use `nohup` to keep `watch` running after logout. On Linux, `kill` with the process ID stops the run and saves responses. On macOS, it stops immediately. Use `modelshot recover` to save responses.

**Variables for the folders**

| Variable | What it changes |
| --- | --- |
| `MODELSHOT_HOME` | Absolute path to the [data folder](#data-folder). Defaults to the system-specific location. |
| `MODELSHOT_MARKETPLACE` | [Marketplace](#marketplace-page) directory or `https` URL. Defaults to `https://api.modelshot.dev/v1/`. |

Set these variables before starting the CLI or app. On Linux or macOS, create a separate data folder with this command.

```sh
MODELSHOT_HOME="$HOME/trial" modelshot init
```

### Name a snapshot

Identify a snapshot by file path, unique ID prefix, latest snapshot or pinned baseline.

| Argument | Snapshot |
| --- | --- |
| `before.modelshot` | File at the specified path |
| `63152ef1` | Unique ID prefix of at least four characters in `snapshots` |
| `latest` | Newest snapshot in `snapshots` |
| `baseline` | [Pinned baseline](#baseline) |

`SNAPSHOT` accepts any of these forms. A matching file in the current directory takes precedence. Prefix filenames starting with a hyphen with `./`. Find IDs with `modelshot history`.

> This simulation replaces your pinned baseline.

```sh
modelshot snapshot --model mock:perfect --seed 42
modelshot baseline latest
modelshot recheck baseline --model mock:regressed
modelshot compare baseline latest
```

`modelshot baseline SNAPSHOT` pins a file in `snapshots`. Copy external files there first. Omit the argument to show the current baseline or use `--clear` to unpin it.

### Setup commands

Set up local storage, change snapshot defaults and read the manual offline.

`init` creates the [data folder](#data-folder) and prints its path. Other commands create it as needed. `paths` lists locations. For one path, use `modelshot paths --only snapshots` or substitute `data`, `preferences`, `index`, `benchmarks`, `saved` or `exports`.

`config` displays defaults. Options update them for both the CLI and the app.

```sh
modelshot config --provider ollama --model llama3.2
modelshot config --preset standard --writing true
```

| `config` option | Default | Effect |
| --- | --- | --- |
| `--provider NAME` | `mock` | [Provider](#provider). Include `--model` when switching. |
| `--model NAME` | `perfect` | [Model identifier](#model-identifier) |
| `--saved-model NAME` | None | [Saved model](#saved-models) instead of provider and model. Aliases require this option. |
| `--endpoint URL` | `usual` | Local [server address](#server-address). Use `usual` to reset it. |
| `--preset NAME` | `quick` | [Benchmark size](#benchmark-size), `quick`, `standard` or `thorough` |
| `--repeats N` | 1 | [Attempts per task](#attempts-per-task), 1 to 10 |
| `--max-output-tokens N` | 512 | [Output token cap](#output-token-cap), 1 to 32768 |
| `--code`, `--writing`, `--repository` | `false` | Set each [extra task](#extra-tasks) to `true` or `false`. |
| `--reset` | Off | Moves the old file aside and restores offline defaults. Use alone. |

`mock` is the name of the [simulation](#simulated-responses).

| `demo` option | Default | Effect |
| --- | --- | --- |
| `--out FOLDER` | New directory under `modelshot-runs` | Must not exist. The demo pair stays outside snapshot history. Relative paths start in the working directory. |
| `--seed N` | 42 | Question seed |
| `--legacy` | Off | Three-question demo from the first release |

`manual` lists sections. `modelshot manual seed` prints a matching section. Other terms trigger a search.

| `manual` option | Effect |
| --- | --- |
| `--search` | Forces a search even for exact section titles |
| `--all` | Prints the full manual |
| `--out FILE` | Saves the full manual as a `.pdf` file |

### Capture and repeat commands

Run a benchmark once, recheck a saved snapshot or schedule repeated runs.

```sh
modelshot snapshot --model mock:perfect --seed 42
modelshot recheck latest --model mock:regressed
modelshot watch latest --every 1s --runs 2
```

These examples use simulated models. For a real model, preview the provider, settings, request limit and key availability with `--dry-run`. This sends nothing.

```sh
modelshot snapshot --provider openai --model MODEL_ID --dry-run
```

> Replacing `--dry-run` with `--allow-remote` sends the questions to the cloud provider. Charges may apply.

**Questions for a snapshot**

`modelshot config` shows your defaults. Rechecks repeat Replay questions verbatim and resample Fresh questions.

| Option | Default | Effect |
| --- | --- | --- |
| `--preset NAME` | Configured | [Size](#benchmark-size), `quick`, `standard` or `thorough` |
| `--seed N` | From the clock | Integer [seed](#seed) for question selection |
| `--repeats N` | Configured | [Attempts per question](#attempts-per-task), 1 to 10 |
| `--difficulty N` | Mixed | [Level](#difficulty) 1, 2 or 3 for all questions |
| `--code` | Configured | Add one Replay and one Fresh [Rust task](#extra-tasks). Disable with `--no-code`. |
| `--writing` | Configured | Add two [written responses](#extra-tasks) for human or AI grading. Disable with `--no-writing`. |
| `--repository` | Configured | Add two [repository tasks](#extra-tasks). Disable with `--no-repository`. |
| `--pack NAME` | None | Use a library [benchmark](#benchmark-commands), file or `example`. Only `--seed` and `--repeats` above apply. Alias `--benchmark`. |

**Model, for all three commands**

`recheck` and `watch` inherit snapshot settings and limits. When switching providers, specify `--model`. Modelshot lists the settings it drops by default, including the system prompt, `--stop-at` and unsupported options.

| Option | Default | Effect |
| --- | --- | --- |
| `--provider NAME` | Configured | `mock`, `ollama`, `compatible`, `openai`, `openrouter`, `anthropic` or `gemini` |
| `--model NAME` | Configured | [Model ID](#model-identifier). Simulations support `mock:perfect`, `mock:regressed` and `mock:flaky`. |
| `--saved-model NAME` | None | [Saved model](#saved-models) instead of provider and model. Aliases require this option. |
| `--endpoint URL` | Configured | [Server address](#server-address) for `ollama` or `compatible`. Reconfirm custom addresses unless saved as defaults. |
| `--saved-profile NAME` | None | Apply a [profile](#settings-profiles). Explicit options take precedence. |
| `--default-settings` | Off | Restore built-in settings. Keep the system prompt and `--stop-at`. |
| `--system TEXT` | None | [System prompt](#system-prompt). An empty string clears it. |
| `--system-file FILE` | None | Read the system prompt from a UTF-8 file up to 16 KiB. |
| `--temperature N` | Not sent | [Temperature](#temperature), 0 to 2, or 0 to 1 for `anthropic` |
| `--top-p N` | Not sent | [Top p](#top-p), 0 to 1 |
| `--reasoning-effort WORD` | Not sent | [Reasoning effort](#reasoning-effort), `minimal`, `low`, `medium`, `high` or `xhigh`. Only for `openai`, `openrouter` and `compatible`. |
| `--max-output-tokens N` | Configured | [Output token cap](#output-token-cap), 1 to 32768 |
| `--timeout-seconds N` | 90 | [Timeout](#timeout) for each request, 1 to 900 seconds |
| `--retries N` | 0 | [Retries](#retries) after a failed request, 0 to 3 |
| `--max-requests N` | No limit | [Max requests](#max-requests) for each snapshot, retries included |
| `--stop-at USD` | None | [Spending threshold](#stop-after-reported-usd) for `openrouter`. Applies across all `watch` runs. |
| `--budget USD` | None | Rejected without sending requests. A hard spending limit cannot be guaranteed. |
| `--allow-remote` | Off | Authorize cloud requests, which may incur charges. |
| `--key-from WHERE` | `auto` | [Cloud key source](#key-and-model-commands). Choose `auto`, `env`, `saved`, `ask` or `stdin`. |

Simulations reject the options from `--endpoint` through `--stop-at` except `--default-settings`.

**Only for recheck and watch**

| Option | Default | Effect |
| --- | --- | --- |
| `--keep-system-prompt` | Off | Forward the snapshot's system prompt when switching providers. |
| `--unset NAME` | None | Clear an inherited `system`, `temperature`, `top-p`, `reasoning-effort`, `max-output-tokens`, `max-requests` or `stop-at` value. Repeatable. Overrides profiles and conflicts with setting the same option. |
| `--fresh-seed N` | From the clock | For `recheck`. If this seed repeats prior questions, Modelshot prints and uses a replacement. |
| `--every TIME` | Required | [Interval](#interval) for `watch`. Use an integer followed by `s`, `m`, `h`, `d` or `w`, e.g. `30m`. Range `1s` to `365d`. |
| `--runs N` | No limit | [Run count](#number-of-runs) for `watch`. Required for cloud providers. |
| `--start-now` | Off | Start `watch` immediately. |

**Running and saving**

| Option | Default | Effect |
| --- | --- | --- |
| `--dry-run` | Off | Shows the plan and stops |
| `--show-questions` | Off | With `--dry-run`, print the system prompt and questions. `watch` previews Replay only. Fresh questions are selected at run time. |
| `--execute-code` | Off | [Run generated Rust programs](#code-execution) in an isolated container. |
| `--out FILE` | `snapshots` folder | Output file. `watch` always uses the default folder. |

`recheck` prints a comparison after saving unless the pair mixes real and simulated runs. `watch` prints one comparison line per run.

Keep the terminal open. `watch` skips overlapping runs and ends after the final run, when spending reaches `--stop-at` or if a run fails or stops early.

### Manual answer commands

Export an answer sheet for an external model, then import the responses for grading.

1. Run the first command below. Keep `sheet.json.private.json` beside the sheet. It contains expected answers. Never send it to the model.
2. Start a new conversation for each `prompt`. Enter the response as a quoted JSON string in `answer`. Escape line breaks (`\n`), quotes (`\"`) and backslashes (`\\`). Leave missing responses as `null`.
3. Run the second command to import the sheet.

```sh
modelshot prepare --seed 42 --out sheet.json
modelshot import sheet.json --model "my chat" --subject consumer
```

`prepare` accepts [snapshot](#capture-and-repeat-commands) question options, including `--preset`, `--writing` and `--pack`.

| Option | Default | Effect |
| --- | --- | --- |
| `--out FILE` | Required | Name of the new sheet |
| `--baseline SNAPSHOT` | None | Reuse Replay questions and resample Fresh questions, if available. |

With `--baseline`, `--seed` applies only to Fresh questions. Other question options are unavailable.

| `import` option | Default | Effect |
| --- | --- | --- |
| `--model NAME` | Required | Recorded model name. Alternatively, use `--saved-model NAME`. |
| `--subject NAME` | `unknown` | Source only, with no effect on grades. Use `consumer` for chat apps, `local` for local models, `agent` for agents, `api` for API calls or `unknown`. |
| `--execute-code` | Off | [Runs submitted Rust programs](#code-execution) |
| `--out FILE` | `snapshots` folder | Where to save the snapshot |

Edit only the answer value. This example abbreviates the prompt.

```json
{
  "task": "replay-002",
  "attempt": 1,
  "prompt": "Solve 9 * (x + (40)) - (-15) = 141 for x...",
  "answer": "-26"
}
```

Keep entries in order and each response within 32 KiB. `null` means **Missing** and receives no grade. Imports with `--baseline` count as rechecks. Comparison requires a nonsimulated baseline. See [Manual import](#manual-import).

Neither command sends requests. Your chat provider receives anything you paste into its service.

### Reading commands

Inspect, compare, search and verify snapshots offline without changing the files.

- `inspect` displays settings, scores, questions, answers and grades.
- `compare` shows changes and uncertainty. Pass the older snapshot first. Add `--details` to include unchanged answers.
- `find` searches questions and answers.
- `verify` checks the checksum, questions and automatic scores.

```sh
modelshot inspect latest --list
modelshot inspect latest --task replay-001 --text
modelshot compare baseline latest --only changed
modelshot find latest "train" --limit 5
modelshot verify latest
```

| `inspect` and `compare` option | Effect |
| --- | --- |
| `--list` | One row per answer, like the [answer map](#answer-map) |
| `--task ID` | Select by task ID (`replay-001`), benchmark ID or question number. IDs take precedence. Choose an attempt with `--attempt N`. Alias `--question`. |
| `--only KIND` | Filter by `below` full credit, `ungraded`, `waiting` for review, `all` or, for comparisons, `changed`. |
| `--failures` | Exclude full-credit answers. Comparisons include Replay answers below full credit or newly ungraded. |
| `--search WORDS` | Match ID, category, skill or title. Combine category and skill as `programming/rust-iterators`. |
| `--text` | Preserve line breaks in the question, expected answer and response. |
| `--field PART` | With `--task`, print only `question`, `expected`, `answer` or, for comparisons, `before`. |
| `--skills` | Show scores by skill instead of individual answers. |
| `--method NAME` | Restrict [grading](#grading) to `deterministic` (automatic), `ai` (judge) or `human` (review). |

Answers without a grade from the selected method count as ungraded.

For rotating benchmarks, disambiguate question numbers with task IDs such as `replay-001` or `fresh-001`.

| `compare` option | Default | Effect |
| --- | --- | --- |
| `--details` | Off | Include category scores and [tests](#changes-by-task-group), run details, settings differences and unchanged answers. |
| `--diff` | Off | Show line-by-line response differences. |
| `--fresh` | Off | Include the newer snapshot's unpaired Fresh answers. |
| `--threshold N` | 0.05 | Minimum practical change, from 0 to 1. The default is 5 percentage points. |
| `--fail-on-regression` | Off | Exits with code 1 if any Replay question scores lower, no Replay attempts are comparable, or the inputs are the same snapshot or a regraded copy of the same run. |

A drop on one Replay question triggers `--fail-on-regression` regardless of `--threshold` or statistical significance. Without this flag, a successful comparison exits with code 0 even if scores fall. See [Interpreting score changes](#interpreting-score-changes).

`find` matches all search terms, including substrings, ignoring case and accents. It searches questions, titles and answers. Add `--baseline SNAPSHOT` to search earlier responses. `--limit N` defaults to 50.

`verify` prints **Verified** or an error for each snapshot. It cannot establish authorship.

For version 1 files from `modelshot demo --legacy`, use `inspect` without options or `compare` with only `--failures` or `--fail-on-regression`. For these files, `--fail-on-regression` checks only for a lower Replay score.

For **incompatible runs**, see [Two snapshots cannot be compared](#two-snapshots-cannot-be-compared).

### Grading and review commands

Regrade saved responses or add a human or AI review. New grades go into a separate snapshot.

- `regrade` reapplies automatic rules offline. It saves a new file if grades change or you supply `--out`. See [Regrade offline](#regrade-offline).
- `review` adds a [human grade](#review-an-answer).
- `judge` sends one written response to an [AI judge](#ai-judge).

Use `review` to list pending answers, inspect a question and its criteria, then submit marks.

```sh
modelshot snapshot --model mock:perfect --preset quick \
    --writing --seed 42
modelshot review latest
modelshot review latest --task replay-007
modelshot review latest --task replay-007 --reviewer "Ana" \
    --mark "pass:Explains R1 correctly." \
    --mark "pass:Explains the hold under R2." \
    --mark "fail:Leaves out the limit in R3."
```

Only complete answers qualify. Enter `pass` or `fail` followed by a colon and up to 2,048 bytes of evidence. For written answers, supply one mark per criterion in order. For other answers, a single mark overrides automatic grading.

| Option | Default | Effect |
| --- | --- | --- |
| `--task ID` | Required for `judge` | Question for `review` or `judge`. Accepts the same identifiers as `inspect`. |
| `--attempt N` | 1 | Attempt number for `review` or `judge` |
| `--reviewer NAME` | Required for a grade | Reviewer's name, stored in the snapshot by `review` |
| `--mark MARK` | None | Repeat for each `review` criterion. |
| `--verdict FILE` | None | Read marks from a file up to 64 KiB or `-` for standard input. |
| `--offline` | Always on | `regrade` always runs offline. |
| `--out FILE` | `snapshots` folder | Where to save the new snapshot |

Use this JSON structure with `--verdict`.

```json
{
  "marks": [
    { "pass": true, "evidence": "Explains R1 correctly." },
    { "pass": true, "evidence": "Explains the hold under R2." },
    { "pass": false, "evidence": "Leaves out the limit in R3." }
  ]
}
```

`judge` requires a complete written response and a real model. Supply `--provider` and `--model` or `--saved-model`. The [model options](#capture-and-repeat-commands) from `--provider` through `--key-from` apply. Cloud requests require a key and `--allow-remote`. Preview the request and missing requirements offline with `--dry-run`.

> The judge receives the question, grading rules, expected answer and model response. Cloud requests may incur charges.

If the verdict is unusable, Modelshot saves the reply and previous grade in the new snapshot and exits with code 1.

### Export and history commands

Export reports and images, inspect score history or recover interrupted runs.

```sh
modelshot history --last 5
modelshot trend
modelshot export latest --baseline baseline --out report.html
modelshot share latest --baseline baseline --copy
```

| `export` option | Default | Effect |
| --- | --- | --- |
| `--baseline SNAPSHOT` | None | Compare with an earlier snapshot. |
| `--format NAME` | File extension or `html` | `html` for browsers or `json` for data processing |
| `--redact` | Off | Exclude questions, answers, names and setting values. |
| `--with-history` | Off | Include earlier comparable scores. Incompatible with `--redact` and `--method`. |
| `--method NAME` | Newest valid grade | Select `deterministic`, `ai` or `human` grades. The last two omit answers without matching grades. Comparisons retain an answer graded in either run. |
| `--out FILE` | See below | Report path or directory. Modelshot appends `.html` or `.json` when omitted. |

Without `--out`, file paths place reports beside the snapshot. Other identifiers use the data folder's `exports` directory.

> Full reports contain all questions and answers. Review [Private information](#private-information) before sharing.

`--with-history` requires at least two complete comparable runs in `snapshots`, including the selected run. Otherwise Modelshot warns and saves the report without the chart.

`share` creates a [results image](#share-an-image) without questions or answers.

| `share` option | Default | Effect |
| --- | --- | --- |
| `--baseline SNAPSHOT` | None | Show the change from an earlier snapshot. |
| `--copy` | Off | Copy the image to the clipboard. |
| `--text` | Off | Print the result as text. |
| `--dark` | Off | Use a dark background. |
| `--benchmark-name WHEN` | `show` for the example and marketplace benchmarks, otherwise `hide` | Include or omit the benchmark name. |
| `--out FILE` | See below | PNG file or destination directory |

Without `--out`, `--copy` or `--text`, images use the report location. Linux keeps copied images until the clipboard changes, even after the command exits. On systems without a desktop, save to a file.

| `history` option | Default | Effect |
| --- | --- | --- |
| `--search WORDS` | All | Match all words across model, provider, benchmark, type and date. |
| `--model NAME` | All models | Exact model name |
| `--since TIME` | All | Filter by age (`7d`) or date (`2026-12-01`). |
| `--last N` | All | Most recent N snapshots |
| `--json` | Off | Include full snapshot IDs and file paths. |
| `--threshold N` | 0.05 | Minimum Replay change, from 0 to 1 |
| `--rebuild` | Off | [Rebuilds the index](#rebuild-index) first |

`history` lists files in `snapshots` oldest first, with ID prefix, time, scores and model. Files saved elsewhere with `--out` are excluded. Unreadable files, duplicates and interrupted runs appear separately. Use `inspect` or `--json` for full paths.

`trend` compares runs with matching models, settings and questions. It defaults to the latest complete run and accepts `--threshold` and `--json`. With at least three runs, it reports three descriptive measures in percentage points.

- **change per run** is the slope of the fitted line.
- **largest step** is the signed change between consecutive runs with the greatest difference in score.
- **largest fall from an earlier high** is the largest drop from a previous peak.

Modelshot checks nonzero changes against `--threshold` in this order.

1. **abrupt change** for a single step in either direction.
2. **gradual change** for the total fitted change from first to last run.
3. **fall from an earlier high** for a drop from a previous peak.

If none reaches the threshold, the result is **below threshold**.

Interrupted real runs leave a `.pending` file in `snapshots` or beside the `--out` path. `modelshot recover` lists pending files in `snapshots` and explains any damage. Pass a pending file or the original output path to recover responses offline.

```sh
modelshot recover capture-1700000000000-4242.pending
```

Recovery sends no requests. The in-flight request may still incur charges. The partial snapshot marks the first unanswered question **Interrupted** and the rest **Cancelled**. Pending files in `snapshots` move to `recovered` unless you specify `--keep` or `--out FILE`. External pending files stay in place. After verifying recovery, remove any retained `.pending` file before reusing its name. See [Interrupted, damaged and duplicate files](#interrupted-damaged-and-duplicate-files).

### Benchmark commands

Create, validate and test benchmarks offline. Manage versions in the local library.

```sh
modelshot benchmark new --example --out quiz.json
modelshot benchmark check quiz.json
modelshot benchmark try quiz.json --question 1 --answer 85
modelshot benchmark save quiz.json
modelshot snapshot --model mock:perfect --pack Everyday-questions
```

Edit the `.json` sheet in a text editor before checking and saving it.

| Command | Effect |
| --- | --- |
| `list` | List built-in sizes, the public example and [your library](#your-library). |
| `show NAME` | Show benchmark details. Add `--questions` for all questions. |
| `new` | Start from scratch, an example or a spreadsheet. |
| `edit NAME` | Create a version without modifying the original. |
| `check FILE` | Validate a sheet, benchmark or table. |
| `try FILE` | Test an answer and explain the score. |
| `save SHEET` | Save the sheet as a benchmark in your library. |
| `add FILE` | [Import a benchmark](#import-a-benchmark). |
| `export NAME --out FILE` | [Writes a copy to share](#export-a-benchmark) |

`NAME` accepts a library name, versioned name (`Quiz@2`), `example` or file path. Names select the latest version. For duplicate names and versions, use a path from `list`.

**Read a benchmark**

`list` supports `--search WORDS` and `--json`.

| `show` option | Effect |
| --- | --- |
| `--questions` | All questions and answers |
| `--question N` | One question by ID or number |
| `--version-of-question N` | Select a question variant. |
| `--field PART` | Print only `question`, `answer` or `explanation`. |
| `--hide-answers` | Omit answers, explanations and criteria. |
| `--seed N` | Choose the questions for a built-in size. |

**Write a benchmark**

`new` imports CSV or TSV columns in order. Supply the question, answer and an optional explanation.

```sh
modelshot benchmark new --from questions.csv --out my-quiz.json
```

| `new` and `edit` option | Effect |
| --- | --- |
| `--out SHEET` | Write an editable sheet. Otherwise save directly to the library, which requires at least one question. |
| `--from FILE` | Read a table from a file or `-` for standard input. |
| `--name TEXT` | Benchmark name |
| `--rotating` | Gives each question [several versions](#question-versions) |
| `--no-finish` | Omit the instruction to end with "The answer is: X". For `edit`, applies only to questions imported with `--from`. Change `ask_to_finish` in the sheet for other questions. |
| `--example` | Start `new` with three sample questions. |
| `--rule RULE` | Set the [grading method](#grading-method) for `new` to `short`, `exact`, `json` or `written`. |
| `--dry-run` | Preview `new` without writing a file. |
| `--only LIST` | For `edit`, retain selected numbers (`1-10,15`) or IDs. |
| `--fixed` | For `edit`, retain only the first variant of each question. |

For `new` and `save`, `--next-version` resolves version conflicts and skips unchanged benchmarks. For `add`, `--keep-both` preserves conflicting files and prints both paths. Use those paths to distinguish them. Adding a higher version makes it the default.

Include the version for benchmarks named `quick`, `standard` or `thorough`, e.g. `quick@1`.

`try` requires `--question N` and either `--answer TEXT` or `--answer-file FILE`. Select a variant with `--version-of-question N`.

A sheet contains benchmark metadata (`name`, `version`, `author`, `source`, `license`) and a list of questions. For a fixed question, supply `question` and `answer`. With `rule` set to `written`, provide at least one nonempty criterion in `criteria`. The sample answer is optional. For rotating questions, put each variant in `versions`. Optional fields include `rule`, `ask_to_finish`, `explanation`, `topic`, `skill`, `level` and `id`.

### Marketplace commands

Browse and download shared benchmarks or maintain a marketplace on disk.

```sh
modelshot marketplace list --search sql
modelshot marketplace show read-sql
modelshot marketplace get read-sql
```

- `list` shows names, versions, titles, summaries, authors, dates, question counts, languages and licenses. Marketplaces with accounts add publishers' GitHub names, ratings and downloads. The 30-day charts share a scale.
- `show NAME` lists authorship, terms, versions, skills and a sample question, including earlier credits where available. Its 30-day chart uses a separate scale. Dashes mark zero downloads and dots mark days before publication.
- `get NAME` verifies the download and adds it to [your library](#your-library). Repeat downloads leave existing copies unchanged.

`NAME` defaults to the latest version. Specify a version with `read-sql@1`.

> By default, these commands contact `api.modelshot.dev`, which sees your IP address. They send no API key, snapshot or benchmark and incur no fees. Use `--offline` with `list` or `show` for cached results.

| Option | Default | Effect |
| --- | --- | --- |
| `--search WORDS` | All | `list` matches all words in descriptions. |
| `--language NAME` | All | Filter `list` by language code or English name, e.g. `es` or `Spanish`. |
| `--topic NAME` | All | Filter `list` by topic. Repeatable. |
| `--topics` | Off | Count benchmarks by language and topic in `list`. |
| `--sort ORDER` | `newest` | Sort `list` by `newest`, `recent-downloads` (30 days), `downloads` (all time) or `rating` (fewer than five ratings last). Only `newest` works without accounts. |
| `--json` | Off | Print `list` as JSON. |
| `--version V` | The newest | Pin a version for `show` or `get`, equivalent to `NAME@V`. |
| `--questions` | Off | `show` downloads and prints credits, questions and expected answers without saving the file. |
| `--offline` | Off | `list` and `show` use the cached catalog. |
| `--out FILE` | Your library | `get` writes a new file outside the library. |
| `--keep-both` | Off | `get` keeps conflicting benchmarks with identical names and versions. Select by file path. |
| `--from PLACE` | Modelshot marketplace | Select an `https` URL or directory. Overrides `MODELSHOT_MARKETPLACE`. |

Test a downloaded benchmark with a simulated run.

```sh
modelshot snapshot --model mock:perfect --pack read-sql
```

**A list of your own**

A marketplace contains `index.json` and a `listings` directory with one file per benchmark. Host it on a shared drive or `https` server. This offline example uses the library benchmark `my-quiz`.

```sh
mkdir my-marketplace
modelshot marketplace prepare my-quiz \
    --title "Dates and calendars" \
    --summary "Counts days and compares time zones." \
    --author "Ana" --topics "dates, planning" --out dates.json
modelshot marketplace accept dates.json --catalog my-marketplace
modelshot marketplace index --catalog my-marketplace --check
modelshot marketplace list --from my-marketplace
```

`prepare` writes a new file with the benchmark and listing details, leaving the original intact.

| `prepare` option | Default | Description |
| --- | --- | --- |
| `--title TEXT` | Required | Listing title, 3 to 80 characters |
| `--summary TEXT` | Required | Benchmark scope, 20 to 280 characters |
| `--author NAME` | From the benchmark | Public author name, 2 to 200 characters |
| `--topics LIST` | Required | One to five comma-separated topics of 2 to 24 letters, digits or hyphens each. Modelshot lowercases letters, removes accents and replaces spaces with hyphens. |
| `--language CODE` | `en` | Two or three lowercase letters. Use `mul` for multiple languages. |
| `--name NAME` | Benchmark name | Override the short name. |
| `--version V` | Benchmark version | Override the version. |
| `--own-work` | Off | Omit previous author credit only if you are that author. |
| `--terms NAME` | From the benchmark, or `CC-BY-4.0` | [License](#share-your-own-benchmark) options include `CC-BY-4.0`, `CC0-1.0`, `CC-BY-SA-4.0`, `MIT` and `Apache-2.0`. Earlier terms remain in the file and listing except `Private` and `Check original terms`. |
| `--out FILE` | Required without `--dry-run` | New file path |
| `--dry-run` | Off | Validate without writing. |

`prepare` rejects suspected API keys. **Check before you share it** flags email addresses and personal paths by question number, plus existing authorship and terms. Warnings still allow saving. Fix issues and prepare a new file under a different name. Share only if earlier terms permit it.

`accept FILE` validates the file, copies it into the catalog and updates the index. Run `index` to rebuild after removing a listing.

| Option | Default | Effect |
| --- | --- | --- |
| `--catalog FOLDER` | Required | Existing marketplace directory for `accept` and `index` |
| `--check` | Off | Validate with `index` without making changes. Invalid files or index entries return exit code 1. |

Both commands enforce the following rules.

- Published versions are immutable. Publish corrections as a [new version](#version-and-credits).
- The original author retains the short name.
- Different short names must have distinct titles and cannot duplicate an ordered set of questions and answers.

> Published files include every question and expected answer. Removing a listing leaves downloaded copies intact.

### Marketplace account commands

Sign in once to use the same marketplace account in the app and terminal.

```sh
modelshot marketplace login
modelshot marketplace prepare my-quiz \
    --title "Dates and calendars" \
    --summary "Counts days, finds weekdays and compares time zones." \
    --author "Your name" --topics "dates, planning" --out dates.json
modelshot marketplace publish dates.json
```

The last command prints the terms URL and date without publishing. To accept the terms and confirm you have permission to share the file, repeat it with the displayed date, such as `--accept-terms 2026-12-22`.

| Command | Effect |
| --- | --- |
| `login` | Shows a code to [sign in](#sign-in-to-a-marketplace) and waits |
| `logout` | Signs out locally or, with `--everywhere`, on all computers |
| `account` | Lists the benchmarks, ratings and reports in [your account](#marketplace-account) |
| `publish FILE` | [Publishes](#publish-a-benchmark) a file created by `prepare` |
| `withdraw NAME VERSION` | Withdraws a version with `--yes` |
| `ratings NAME` | Shows the star distribution and recent ratings and comments |
| `rate NAME` | [Rates](#rate-a-shared-benchmark) with `--stars N`. Use `--text` to add or edit a comment, omit it to keep the comment or pass `--text ""` to delete it. |
| `unrate NAME` | Deletes your rating. If a moderator hid it, only the text is deleted. |
| `report NAME` | [Reports](#report-a-shared-benchmark) a problem with `--reason` and `--detail` |
| `unreport NUMBER` | Deletes your report by number. Find it with `account`. |
| `delete-account` | Deletes your account and its publications with `--yes` |
| `moderate` | Runs [moderation commands](#moderation-page) |

| Option | Effect |
| --- | --- |
| `--accept-terms DATE` | Accepts the terms dated `DATE` when publishing |
| `--accept-remarks` | Allows email addresses and personal paths in the published file. Keys always block publication. |
| `--version VERSION` | Selects the version to report or hide. Reports default to the latest version. |
| `--reason NAME` | `wrong`, `copied`, `private`, `harmful` or `other` |
| `--detail TEXT` | Explains the issue to moderators in at least 10 characters |
| `--nameless` | Leaves your GitHub name out of the report |
| `--yes` | Confirms `withdraw`, `delete-account` and `moderate close-account`. Omit to preview. |
| `--from ADDRESS` | Selects another marketplace by `https` address. Suggested commands include that address. |

Start with `moderate list`. Use `moderate read NAME VERSION` to review the credits and all questions. The last line gives the approval command with the file's `--sha256`.

> Neither hide command asks for confirmation. Both are irreversible.

- `moderate hide NAME` requires `--version` or `--every-version` and a reason in `--note`. It also closes open reports on the hidden versions.
- `moderate ratings NAME` lists account numbers. Pass one to `moderate hide-rating NAME` with `--account`.
- `moderate close-reports NAME VERSION` closes reports through the number specified by `--report`.
- `moderate close-account NUMBER` requires `--yes`.

> **The answer did not arrive, so this may have been done.** means the connection failed after Modelshot sent the request. Check `account` before retrying. After `delete-account`, signing in again creates a new account.

### Key and model commands

Manage API keys, list available models and save models and settings profiles.

**Which key a run uses**

Runs check the provider's environment variable first. If it's unset, they use the key saved in the app or terminal. An invalid variable blocks fallback. The variables are `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `GEMINI_API_KEY` and `OPENROUTER_API_KEY`.

> Every cloud run requires `--allow-remote`, even with a saved key.

| Value of `--key-from` | Where the key comes from |
| --- | --- |
| `auto` | Environment variable, then saved key |
| `env` | Environment variable only |
| `saved` | Saved key only |
| `ask` | Hidden prompt. The key is never saved. |
| `stdin` | One line from standard input |

**Save a key**

`key` uses the [same password store as the app](#remember-a-key) on Windows and on Linux with GNOME Keyring. On macOS, use an environment variable or `--key-from ask`. Modelshot can't save keys there.

| Command | Effect |
| --- | --- |
| `key list` | Shows each provider's key source without opening the store or contacting the provider |
| `key save PROVIDER` | Prompts privately and saves the key. Use `--stdin` for standard input or `--from-env` for the environment variable. |
| `key check PROVIDER` | Checks the key with the provider without sending benchmark questions |
| `key unlock` | Unlocks the system password store |
| `key forget PROVIDER` | Removes the saved key for this provider across all data folders. Revoke the key separately with the provider. |

**Models of a provider**

```sh
modelshot models --provider ollama
```

Filter the provider's [model list](#model-list) with `--search WORDS`, check for one model with `--model ID` or print JSON with `--json`.

`key check` and `models` require `--allow-remote` for cloud providers. They send the key without any benchmark questions.

**Saved models**

```sh
modelshot saved model add ollama llama3.2 --name home
modelshot snapshot --saved-model home
```

`saved model` supports `list`, `add`, `edit` and `delete`. The app shares the same [saved models](#saved-models).

| Option | Effect |
| --- | --- |
| `--name NAME` | Sets a short name (`add`, `edit`) |
| `--endpoint URL` | Sets the local server address (`add`, `edit`) |
| `--from SNAPSHOT` | Saves the model from a snapshot (`add`) |
| `--id ID` | Changes the model ID (`edit`) |
| `--unset WORD` | Removes the `name` or `endpoint` (`edit`) |
| `--provider NAME` | Filters by provider (`list`) |
| `--json` | Prints JSON (`list`) |

**Settings profiles**

```sh
modelshot saved profile add careful --temperature 0 --retries 2
modelshot snapshot --saved-profile careful --dry-run \
    --provider ollama --model llama3.2
```

`saved profile` supports `list`, `show`, `add`, `edit`, `copy` and `delete`. Both `add` and `edit` accept [snapshot settings](#capture-and-repeat-commands) from `--system` to `--max-requests`.

- `add --from SNAPSHOT` copies settings. Include `--with-system-prompt` to copy the system prompt.
- `edit` accepts `--name` to rename the profile and `--unset` to restore a setting's default.
- `show` previews the request for `--provider` and `--model` or for `--saved-model`.

If `saved.json` is unreadable, `modelshot saved reset` moves it aside and starts an empty list.

### Study design commands

Check difficulty levels, estimate how many questions you need and test the code execution sandbox.

`calibrate` groups Fresh scores by skill and difficulty level. Use several snapshots with the same model, settings and attempt count. Each distinct question counts once.

```sh
modelshot calibrate latest
```

| `calibrate` option | Default | Effect |
| --- | --- | --- |
| `--method NAME` | `deterministic` | Selects `deterministic`, `ai` or `human` grades |
| `--json` | Off | Prints per-question scores as JSON without question text |

A 95% interval requires at least 12 graded questions in the group and some variation in scores. Otherwise, Modelshot shows **95% interval unavailable**. A few snapshots give limited evidence about difficulty. Fixed benchmarks have no Fresh questions to group.

`power` estimates how often a comparison would detect a real change for a given sample size.

| `power` option | Default | Effect |
| --- | --- | --- |
| `--pairs N` | Required | Number of Replay questions, 1 to 256 |
| `--discordance N` | Required | Proportion of questions that change in either direction, greater than 0 and at most 1 |
| `--effect N` | Required | Difference between the proportions lost and gained, in either order. Its magnitude cannot exceed discordance. |

```sh
modelshot power --pairs 50 --discordance 0.30 --effect 0.15
```

With 50 questions, 30% discordance and a 15 percentage point gap between losses and gains, power is 40.67%. Most studies of this size would miss the change. Reversing the sign gives the same result. The estimate assumes independent questions with one right-or-wrong attempt each.

`sandbox` takes no options. It checks whether Docker can run model-generated Rust code in an isolated Linux container. It names the required image but never downloads it. Missing prerequisites produce a message and exit code 1. Only runs with `--execute-code` need the [sandbox](#code-execution).

## Troubleshooting

### The app does not start

If the app closes immediately or no window opens, check the startup log. Saved snapshots are unaffected.

Start the app from a terminal. Check the last line for the cause.

```sh
modelshot-desktop
```

For a packaged build, open a terminal in the package folder and look for a line starting with `Modelshot desktop`.

- Linux `./modelshot-desktop`
- macOS `./Modelshot.app/Contents/MacOS/modelshot-desktop`
- Windows PowerShell `.\modelshot-desktop.exe 2>&1 | ForEach-Object { "$_" }`. The pipeline is required to display output.

| The line contains | What to do |
| --- | --- |
| **A graphical session is required.** | Start from a graphical desktop session or use the [command line](#command-line-basics). |
| **Missing Linux keyboard libraries.** | Install the packages below. |
| **MODELSHOT_HOME must be an absolute path** | Set an absolute path such as `/home/ana/work` or unset the variable. |
| **could not find a user data folder. Set MODELSHOT_HOME** | Set the [data folder](#data-folder) explicitly. The system reported no home directory. |
| **cannot save a file in the folder** | Check the reported cause, folder permissions and free space. |
| **Failed to open connection to X server** | `DISPLAY` points to an unreachable screen. Start Modelshot from a terminal in your desktop session. |
| **winit** or **glutin** | Update the graphics driver. On Linux, also install the packages below. |

On Debian or Ubuntu, install the required packages.

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

Windows requires Direct3D 12. Update Windows and your graphics driver. On systems without a GPU, including some virtual machines, software rendering can delay updates by a second or more.

Check that the package matches your operating system and CPU architecture. Packages lack a verified publisher signature. Keep system protections enabled and never dismiss warnings about damaged or harmful software. Verify the checksum against the [Releases page](https://github.com/occarjlg6/modelshot/releases) or build from source.

Use Ctrl with `-` or `+` to adjust [text size](#text-size) and Ctrl with `0` to reset it. [Restore defaults](#restore-defaults) resets all appearance settings.

If the app opens with a warning, follow the corresponding steps below.

- **The pinned snapshot is missing or changed, so nothing is pinned now. Choose a baseline in Snapshots.** The file was moved, deleted or edited. Pin another [baseline](#baseline).
- **Could not read preferences.json. Started with offline defaults.** See [Damaged preferences](#damaged-preferences).
- **Modelshot closed before you saved this benchmark. Here it is again.** Save or discard the draft in **Benchmarks**. Modelshot also restores pending spreadsheet text unless it detects a possible API key, in which case it warns you and omits the text.
- **Could not open** followed by a filename. See [A file does not open](#a-file-does-not-open).

### A run does not start

If the run button is disabled or validation fails, Modelshot sends no questions and incurs no run charges.

Check the message below the disabled button.

| Line below the button | What to do |
| --- | --- |
| **Enter a model identifier to continue.** | Enter the provider's exact [model ID](#model-identifier) or select it with **Load models**. |
| **Enter a model name to import answers.** | Name the model that produced the answers. |
| **Correct the problem above to continue.** | Fix the field marked in red. |
| **Fix the problem beside this panel to continue.** | Check the error beside the panel. |
| **Still needs an API key and your authorization.** | Enter the [API key](#api-key) and [authorize the run](#authorize-a-run). The message lists only missing items. |
| **Correct the interval to continue.** | Enter a number and unit for the [interval](#interval), such as `30m`. |
| **The baseline and the model must both be real or both simulated.** | Match the scheduled model to the [baseline](#baseline) or change the baseline. |
| **Manual imports cannot run on a schedule. Choose another provider.** | Select a provider that can answer automatically. |

Check the ranges in **Advanced settings** or on the run page, for example **Temperature must be between 0 and 2.** Decimals accept `0.7` or `0,7`. Optional fields can stay blank.

- **The server address must be http://**. Use a local [server address](#server-address) like `http://127.0.0.1:8080`. Omit paths such as `/v1`.
- **System prompt exceeds 16 KiB.** Shorten the [system prompt](#system-prompt).
- **Seed must be a whole number from 0 to 18446744073709551615.** You can also leave the [seed](#seed) empty.
- **Not a model identifier of Google Gemini. Write it without "models/" in front.** Enter only the model ID.
- **Refusing to use or save data containing a provider credential** Remove the key from the question, name or system prompt.
- **Cannot generate a distinct challenge** Choose a different [seed](#seed) to generate a unique question.

Check the key against the selected provider.

| Message | What to do |
| --- | --- |
| **This looks like a key for OpenRouter, not for OpenAI.** | Select the provider that issued the key. |
| **The key is incomplete or contains spaces. Copy it again.** | Copy the complete key without surrounding text. |
| **OpenAI did not accept this key. Copy it again or create a new one.** | Check whether the key is still active in your provider account. |

If **Load models** fails, enter the exact model ID manually.

| Message | What to do |
| --- | --- |
| **No server responded at http://127.0.0.1:8080. Start it, or change the address in Advanced settings.** | Check the local [server](#server-address) and port. |
| **Could not reach OpenAI. Check the internet connection and try again.** | Check your connection, firewall and proxy. Modelshot uses `HTTPS_PROXY` first, then manual Windows or macOS proxy settings. It cannot read proxy setup scripts. Set `HTTPS_PROXY` explicitly, for example to `http://proxy.example:8080`. |
| **OpenAI is limiting requests. Wait a moment and try again.** | Wait or enter the model ID manually. |
| **OpenAI does not let this key list models. You can still type the exact ID.** | The key may still authorize runs. |
| **Your local server asks for a key, and Modelshot sends none to local servers.** | Disable key authentication on the local server. |
| **The list of Ollama is empty. You can still type an exact ID.** | Install a model in Ollama. |

If Modelshot can't [save a key](#remember-a-key), the key remains available until you close the app.

| Message | What to do |
| --- | --- |
| **Your key is saved. The password store is locked.** | Select **Unlock** and enter the password when prompted, or enter the key for this session. |
| **The password store stayed locked, so the key was not saved.** | Select the checkbox again and enter the password when prompted. |
| **No password store is available on this computer, so the key was not saved.** | On Linux, start GNOME Keyring in your desktop session or enter the key at each launch. |
| **Your password store has no password, so it would keep the key as readable text. The key was not saved.** | Set a password for the store in system settings, then select the checkbox again. |
| **Your saved key could not be read.** | Enter the key again. |

After you start a run, check for these errors.

- **Could not initialize a verified HTTPS client.** Update your system. Modelshot couldn't use its certificates.
- **Files on this disk cannot be locked, so two programs could change one at the same time.** Move the [data folder](#data-folder) to a local disk.
- **A run is already in progress.** Stop the current run or wait for it to finish.

The following errors appear only in the terminal.

- **remote access requires explicit --allow-remote** Add the flag to authorize sending questions and possible charges.
- **there is no key for OpenAI** or **OPENAI_API_KEY is set, but its text is too short to be a key**. Supply a valid key as described in [Key and model commands](#key-and-model-commands).
- **the key in OPENAI_API_KEY cannot be used** Correct or unset the variable. Modelshot won't fall back to another key.
- **select --provider explicitly for this model** The default is a simulation. Specify the provider.
- **specify --model when switching providers** Add `--model`. If you see **this snapshot was taken at** followed by an address, specify the server with `--endpoint`.
- **a simulation sends no requests** Remove the unsupported setting or select a real model. For **reasoning effort is unsupported by this provider**, omit that setting.
- **is the short name of a model you saved** Use `--saved-model` instead of `--model`. For a different model with that exact ID, include `--provider`. The message shows how to save it.
- **this name is taken by** A `.pending` file may belong to an active or interrupted run. Choose another name or [recover the interrupted run](#export-and-history-commands) before deleting the file.
- **cannot save a file in the folder** Free disk space or change folders. **Nothing was sent** confirms the error preceded the first request. Otherwise, check which answers were saved.
- **The judge answered, but its verdict could not be kept.** The request may still incur charges. **The last answer is lost** includes a command to recover earlier answers. **no answer of this run is kept** means none are recoverable.
- **the output could not be written** Output is incomplete. Check free disk space. A snapshot was saved only if the message names it.
- **the snapshot could not be saved in the file you named, so it is in your history** All answers are in the file named in the message.
- **the run ended early, because the file for its answers took no more** Earlier answers are saved. Free disk space and start a new snapshot. If the file hit the 64 MiB snapshot limit, reduce the number of questions or attempts.
- **the snapshot is saved in** a file, **but the file with the answers of its run could not be moved away**. The snapshot is complete. Delete the leftover `.pending` file.
- **the schedule ended after 1 of 3 runs** If `watch` stops early, use the suggested command to resume the remaining runs. Reapply your other options. There's no resume command once `--stop-at` is exhausted.

### Requests fail

Failed requests leave answers ungraded. They never count as wrong answers.

If no complete answer arrives, **No answer could be graded.** precedes the first error.

| Reason | What to do |
| --- | --- |
| **The provider did not accept the API key (HTTP 401).** | The key may be invalid, revoked or unauthorized for this model. HTTP 403 and HTTP 400 API_KEY_INVALID can also indicate key problems. Try another [API key](#api-key). |
| **The local server asks for a password or a key (HTTP 401).** | Disable authentication on the local server. Modelshot sends it no key. |
| **The provider’s rate limit rejected the request.** | For HTTP 429, wait or check account quotas and credit. |
| **The model or the address was not found (HTTP 404).** | Verify the exact [model ID](#model-identifier). |
| **The provider returned an error (HTTP 500).** | For 5xx errors, retry later or check local server logs. For HTTP 400, verify the [model ID](#model-identifier) and omit unsupported options such as [temperature](#temperature) or [reasoning effort](#reasoning-effort). |
| **The question and its answer do not fit in the context of the model.** | Choose a longer context window or increase it on the local server. Modelshot requests enough context from Ollama automatically. With **Mixed** difficulty, allow up to 8,000 tokens for **Quick** or 35,000 for **Standard** and **Thorough**. Level 3 needs 35,000 for all sizes. Add any output allowance above 512 tokens. |
| **The provider could not be reached.** | Check your internet connection. |
| **The local server did not answer.** | Start the server and verify the port in the [server address](#server-address). |
| **The model did not answer in time.** | Increase [Timeout](#timeout) or check server load. |
| **The answers were cut off at the output token cap.** | Increase the [output token cap](#output-token-cap), especially for reasoning models. |
| **The answers were cut off because the context of the model was full.** | Increase the local context window or choose a model with a larger one. Raising the output cap won't help. |
| **The provider reported a refusal instead of an answer.** | Try another model. The model or a filter declined the request. |
| **The reply could not be read as an answer, or it was longer than 32 KiB.** | Verify the provider matches the server. For oversized answers, lower the [output token cap](#output-token-cap). |
| **The provider did not confirm that its answer was complete.** | Check **Answers** for an unexpected finish status. |
| **The reply repeated a credential, so it was discarded.** | Create a new key and revoke the exposed one. |

For partial failures, open **Answers** and select **Ungraded**. Check [response statuses](#response-statuses) such as **Timeout** and **Rate limited**. Complete answers awaiting [review](#review-an-answer) also appear here.

Find the HTTP status, such as `HTTP 429`, after `finish` in **Response metadata** below the answer.

**The run stopped after earlier failures** lists the cause and how many questions were **Not sent**. Modelshot stops in these cases.

- HTTP 401, 403 or 400 API_KEY_INVALID.
- A reply repeats your key.
- Three consecutive failures of the same type (**Timeout**, **Rate limited**, **Transport error** or **Provider error**). Once a question has been answered, an oversized question doesn't count toward this limit.
- The provider requests a delay longer than 30 seconds or your timeout.
- With a [USD limit](#stop-after-reported-usd), the last request's cost is unknown. Check for **The last request failed and its cost is not known** or **The provider did not report the whole cost of the last request**.

The snapshot keeps earlier answers. Fix the issue and take another snapshot or [recheck](#recheck) the baseline. [Retries](#retries) automatically repeat requests after transient failures. Each attempt may incur charges.

> Your provider may bill timed-out or stopped requests. Check usage before repeating a run.

If no snapshot was saved, check for a recovery message.

- **The run was not saved as a snapshot. Solve the problem and choose Recover offline in Snapshots to save the answers that are kept.** Check the preceding error for the cause and whether the last answer was lost.
- **A run was interrupted** On the Snapshots page, **Recover offline** saves received answers without sending requests. See [Interrupted, damaged and duplicate files](#interrupted-damaged-and-duplicate-files).

**The schedule stopped.** Earlier runs are saved.

| Reason | What it means |
| --- | --- |
| **No answer could be graded.** | The last run received no complete answers. Resolve the reported error before restarting the [schedule](#schedule). |
| **The run stopped after earlier failures** or **Capture failed or stopped early.** | Inspect the partial snapshot and fix the error before restarting. |
| **Provider-reported spending reached the session stop threshold.** | The session reached [Stop after reported USD](#stop-after-reported-usd). |
| **The provider did not report the whole cost of the last run, so the spending stop cannot work.** | A charge is missing or billed separately. Check account usage before restarting. |

**The marketplace is not available** indicates a problem loading benchmarks from `api.modelshot.dev`. Follow the message, such as **Check your internet connection and try again.** or **It received too many requests. Try again in a few minutes.** Select **Try again** when ready. Downloaded benchmarks work offline. See [Marketplace page](#marketplace-page).

### A file does not open

Modelshot leaves files unchanged if it can't read or verify them.

Keep a [backup](#back-up-or-move-your-data). Modelshot can't repair damaged snapshots.

The app shows **Could not open** and the filename. Terminal errors start with **cannot read** and give a brief reason, such as **The file was changed or damaged after it was saved.**

| Message | What it means and what to do |
| --- | --- |
| **There is no such file.** | The file moved, was renamed or was deleted. To remove a stale entry, select **Rebuild index** in **Tools**. |
| **Snapshot SHA-256 mismatch.** | The content changed. Copy the file again from its source. |
| **The file is not a snapshot, or it is damaged.** | Check the file type and whether the copy is complete. |
| **Invalid snapshot JSON** | Fields are missing or unrecognized. Copy the original again. |
| **A newer version of Modelshot wrote this file. Update Modelshot.** | Update Modelshot before opening this file. |
| **Inconsistent evidence, execution cases, configuration or scoring.** | Internal checks failed. Don't rely on the scores. |
| **The saved tasks differ from the generator output.** | The questions don't match the seed. Don't rely on the scores. |
| **Snapshot exceeds the 64 MiB limit.** | Modelshot can't open snapshots above this limit. |
| **Snapshot I/O failed** | Check the reported disk or permission error. |
| **Refusing to use or save data containing a provider credential** | The file contains a key used on this computer. Revoke it with the provider in case it was exposed. |

Invalid files in `snapshots` appear as **Invalid snapshot**. See [Interrupted, damaged and duplicate files](#interrupted-damaged-and-duplicate-files).

File drops are blocked during a run or while **Review answer** is open.

- **Wait for the end of this run, then drop the file again.**
- **Save or cancel the review of the answer, then drop the file again.**

For interrupted runs, check the recovery status.

- **This run is still going on. Wait until it ends, or stop it.** Check other windows and terminal sessions.
- **The answers in this file cannot be read.** Update Modelshot or move the file aside. It may be damaged or from a newer release.
- **This is a finished snapshot, so there is nothing to recover.** Open it normally or pass its name to `modelshot inspect`.
- **This run is no longer waiting.** The run finished or another window recovered it.

[Manual import](#manual-import) requires the answer sheet and its `.private.json` companion in the same folder.

| Message | What to do |
| --- | --- |
| **It needs the file** followed by a `.private.json` filename | Restore the companion beside the sheet. Include the sheet's full filename, as in `sheet.json.private.json`. |
| **the private file beside it do not belong together** | Use the original pair of files. |
| **has 11 entries instead of 12** | Restore the original entries. |
| **manual sheet entry 2 (replay-002) has a mismatched task, prompt or attempt, or an answer over 32 KiB** | Restore the original question and position, or shorten the answer. |
| **unknown field** or another error with a line and column | Check that location for a typo, missing quote or comma. |

If necessary, regenerate the sheet with the same [seed](#seed) and settings to reproduce the questions, then copy your answers.

Modelshot won't overwrite a result. For **already exists. Choose a new filename to preserve the original** or **Report already exists. Choose a different filename.**, choose another name. **Could not save report** includes the cause. For **Windows cannot give a file the name**, avoid reserved names such as `CON` and characters such as `:` and `?`.

### Two snapshots cannot be compared

Comparisons require matching Replay questions, attempt counts and grading rules.

When Modelshot reports **These snapshots cannot be paired, because they did not ask the same questions in the same way.** check the table for rows marked **Differs** instead of **Same**.

| Line | What has to match |
| --- | --- |
| **Answers** | Both **Simulated** or both **Real** |
| **Benchmark** | Benchmark, version, size, level and extra tasks |
| **Replay seed** | Seed used to select Replay questions |
| **Attempts** | Attempt count per question |
| **Grader** | Grader version and [grading methods](#grading-method) |

Choose a compatible pair or run a recheck.

- For **Answers**, choose two real runs or two simulations.
- For any other mismatch, open the older snapshot and select [Recheck](#recheck) to repeat the run with matching settings.

Models and settings may differ. See **Settings that differ** in **Analysis** and [Limits of a comparison](#limits-of-a-comparison).

If the table is missing, at least one snapshot uses the original file format. Legacy snapshots don't support **Recheck**. Take a new baseline.

For two legacy snapshots, Modelshot displays **Open Export report to compare both legacy examples offline.** See [Export a report](#export-a-report) or run `modelshot compare`.

Check the run form for simulation mismatches.

- **A simulation cannot be compared with a real run.** You can inspect the new snapshot separately from the pinned [baseline](#baseline).
- **The baseline has real answers. A simulation cannot repeat it.** Choose a real model for this schedule.
- **The baseline is a simulation. Take one snapshot with OpenAI first, then schedule it.** The message names your provider. Select **Take that snapshot** to open the form with your model.

Terminal errors identify the mismatch.

- **incompatible runs: simulation and real results cannot be combined** Choose two real runs or two simulations.
- **incompatible runs: use recheck to preserve replay seed, suite, repetitions and grader** Recheck the older snapshot.
- **cannot compare different snapshot schemas** One snapshot uses the legacy format.
- **no comparable replay answers. Regression check is inconclusive.** No matching Replay pair has two grades.
- **both snapshots hold the same answers, and only the grades can differ. Regression check is inconclusive.** Compare independent runs. Regrading or reviewing a snapshot reuses its answers.
- **observed a lower replay task score.** At least one Replay score fell, triggering `--fail-on-regression`.

### A benchmark is not accepted

Modelshot validates benchmarks when you save, import or download them.

The [benchmark editor](#benchmark-editor) flags the affected field or question.

| Message | What to do |
| --- | --- |
| **Give the benchmark a name.** | Include at least one letter from A to Z or a digit. |
| **Select at least one question.** or **Add a question.** | Select an existing question or write one. |
| **A benchmark holds up to 50 questions. Remove some.** | Split the questions across benchmarks. |
| **This asks the same as question 3.** | Edit or remove the duplicate. |
| **Add the correct answer.** | Supply the expected answer for this [grading method](#grading-method). |
| **This cannot be checked as a short answer.** | Use a single line. The grader ignores most punctuation, so punctuation alone may never match. Revise the answer or change the grading method. |
| **The comma can mean thousands or decimals. Write the number without it, or with a point for decimals.** | For `1,234`, enter `1234` or `1.234` as appropriate. |
| **Shorten the question to 96 KiB.** | Other limits are 8 KiB per answer, 4 KiB per explanation and 1 KiB per criterion. |
| **Write 3 to 128 versions of this question.** | See [Question versions](#question-versions). |
| **Add a criterion.** | Human and AI grading require 1 to 12 criteria. |
| **Write the answer as JSON, such as {"city": "Paris"}.** | Supply an object with 1 to 12 named fields. |
| **Your library already has this version. Write another one.** | Increment the [version](#version-and-credits). |
| **Fill in the four credits, each on one line.** | Enter author, source, selection and license. |

Limits apply to bytes. Accented characters can take multiple bytes.

For [spreadsheet imports](#import-from-a-spreadsheet), check the format, columns and file size.

- **Save the spreadsheet as CSV and choose that file, or copy its two columns and paste them in a new benchmark.**
- **Every line needs a question and its answer. Copy both columns at once.**
- **This file is larger than 1 MiB. A benchmark holds up to 50 questions, so keep only their rows.**

File errors include the filename, **invalid benchmark:** and a reason. Correct the file or request a new copy from its author.

| Message | What it means |
| --- | --- |
| **supply a name, version and 1 to 50 families** | Each name and version needs 1 to 64 ASCII letters, digits, hyphens, underscores or periods. A family groups one question with its versions. |
| **expected schema 1 and one unique identifier per problem** | Check for duplicate question IDs. |
| **this benchmark needs a newer version of Modelshot.** | Update Modelshot to read this file format. |
| **provide author, license, source and selection as single lines** | A credit is missing or spans multiple lines. |
| **duplicate prompt, empty or oversized field** | Check for repeated questions, empty fields and length limits. |
| **the difficulty must be 1, 2 or 3** or errors about category, skill or variants | Labels allow 1 to 64 ASCII letters, digits, hyphens, underscores or periods. All questions must have one version each or all must have 3 to 128 each. |
| **BBEH requires a versioned manifest** | The [Short answer (BBEH v1)](#grading) rule requires credits. |
| **a short answer has one line**, **a short answer has up to 500 characters**, **a comma before three digits can mean thousands or decimals** or **no reply could match this short answer** | Check the expected answer against the [short answer rules](#grading-method). |
| **written tasks need 1 to 12 explicit criteria** | Supply 1 to 12 criteria for each written question. |
| **json_fields expects an object with 1 to 12 named fields** | Use a JSON object with named fields. |
| **json_fields variants in a family must use the same field names** | Use identical field names in every version of a question. |
| **executable pack content is unsupported** | Benchmark files support text only. |
| **community pack SHA-256 mismatch** | The file changed. Download the original again. |
| **It is larger than the limit of 4 MiB** | Split the file into smaller benchmarks. |

Check the reported line and column for **unknown field**, **missing field** or **invalid JSON or unexpected field type**. **Unknown value** may indicate a grading rule from a newer release. Modelshot also rejects files containing your API key.

Library and marketplace errors may require a new copy or an update.

- **This file cannot be read**. Import or download a fresh copy into [your library](#your-library).
- **This benchmark cannot be used: it differs from the one in the list. Refresh the list and try again.** Select **Refresh** on the [Marketplace page](#marketplace-page).
- **3 benchmarks need a newer version of Modelshot.** The list excludes only the incompatible benchmarks.

Validation checks file structure. To verify expected answers, [test an answer](#test-an-answer) and [preview the benchmark](#preview-a-benchmark).
