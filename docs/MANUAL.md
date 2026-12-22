# Modelshot manual

Every screen, option and setting of Modelshot, and what each of them does with your data and your money. Every option in the application has a "?" that opens its section here.

## Start here

### What Modelshot does

Modelshot asks an AI model a set of questions and saves every answer on this computer. Ask again later, and it shows which answers changed and why each one lost or gained points.

A model is the program behind an AI chat or a similar service. You send it text and it answers with text. The company that offers it can change it at any time, and one model can also answer the same question differently twice. An impression from a chat cannot tell these two apart. A record of the same questions, asked twice, gives you something to check.

The work has three steps:

1. **Take a snapshot**: pick a model and a benchmark, which is a set of questions with known answers. Modelshot asks the questions, grades the answers and saves everything in one file. See [New snapshot](#new-snapshot).
2. **Recheck later**: Modelshot asks the same questions again, and new ones of the same kind. See [Recheck](#recheck).
3. **Read what changed**: each changed answer stands beside the earlier one, with the reason for its score. See [Results page](#results-page).

There are two scores, and they stay apart. **Replay** covers the questions that are repeated word for word, so each answer can be compared with the earlier one. **Fresh** covers new questions of the same kind. A benchmark with fixed questions has only the first.

What the results cannot tell you:

- A lower score does not prove that the model itself changed. Chance, settings, missing answers and changes on the side of the provider can all move a score. See [How sure a comparison is](#how-sure-a-comparison-is).
- A score covers the questions in that benchmark. It does not rate the model in general.

Your files stay on this computer. Modelshot sends questions and answers only to a cloud provider that you authorized, or to a server on this computer, which could pass them on. There is no Modelshot account. See [Where prompts go](#where-prompts-go) and [Private information](#private-information).

This manual describes the desktop application. Most of the same work can be done with typed commands. See [Command line basics](#command-line-basics).

### Your first five minutes

The offline example shows the main screens with scripted answers. It needs no account, key or network, and it costs nothing.

1. Choose **Run offline example** on the welcome screen. If you already have saved snapshots, find it under **Tools**, at the bottom of the sidebar. Two simulated snapshots open as a comparison. The second one was scripted to get some answers wrong.
2. Read the first line: **2 of 6 Replay questions scored lower**. Below it, **Replay** is 66.7% and was 100.0% on the same questions. **Fresh** shows the same two scores on different questions. The text **6/6 graded in each run** means that no answer is missing.
3. Look at **How sure is this?** It says **Inconclusive**. Two lost answers are too few to rule out chance.
4. Look at **Every answer**. Each sign is one answer. A solid sign with an arrow pointing down scored lower than before. A pale sign with a cross is a wrong answer to a new question, which has no earlier answer. Each sign also leads to its answer.
5. Choose **Read 2 changed answers**. The list is on the left. Beside it are the question, the expected answer, the responses **Before** and **After**, and **Why this score**. Press the down arrow key for the next answer.
6. Choose **Analysis** for the numbers of each task group. Then choose **This snapshot**, **Answers** and **All** to read the second snapshot alone. This list also holds its Fresh answers.
7. Take a snapshot of your own. Choose **New snapshot** in the sidebar. On a new installation **Simulation**, **All correct** and **Quick** are already selected. Choose **Capture snapshot**. It opens with **All 12 answers earned full credit**.
8. Choose **Recheck**, open **Change model**, choose **Some incorrect** and then **Capture snapshot**. Modelshot repeats the questions, takes a second snapshot and opens both as a comparison.

The numbers in these steps are simulated. They say nothing about a real model.

The snapshots you took in steps 7 and 8 are listed in **Snapshots**. The example is not. It is saved apart from your own work, in the `examples` folder of the [data folder](#data-folder).

To ask a real model, start with [Provider](#provider). Before anything is sent, a review page shows the largest number of requests. For a cloud provider you also have to authorize the run there. See [Review before sending](#review-before-sending).

### The window

The sidebar on the left moves between pages. The sheet beside it shows one page, with its title and its actions at the top.

The sidebar holds, from top to bottom:

- **New snapshot** opens the form for a [new snapshot](#new-snapshot) from any page.
- **Jump to…** finds a page, a snapshot or an action by name. See [Jump to anything](#jump-to-anything).
- **Snapshots**, **Benchmarks** and **Schedule** are the main pages. **Schedule** carries the word **Active** while a schedule is set.
- **Recent** lists up to seven of the newest snapshots, or fewer in a low window. Choose one to open it. The open snapshot stands first when it is older or its file is in another folder. A bookmark sign marks the baseline. The note at the right is the age, such as **now**, **5m** for minutes, **3h** for hours, **2d** for days or **1y** for years.
- **Manual** opens this manual to read from the start, or closes it. See [Help beside every option](#help-beside-every-option).
- **Tools** opens a menu with files, appearance and shortcuts. See [Tools menu](#tools-menu).

In a window narrower than 1000 points, or when the open manual takes the room, the sidebar becomes a strip of icons. Rest the pointer on an icon to read its name. A dot marks an active schedule. Of the recent snapshots, the strip shows only the open one. A point is a unit of size on the screen. The window cannot be made smaller than 880 by 600 points.

Hold Ctrl and press `+` or `-` to zoom, or `0` to return to the normal size. On macOS, press Command wherever this manual says Ctrl. A larger zoom can also turn the sidebar into icons. The next start is at the normal size again.

Messages have fixed places:

- Problems and warnings stand above the page and stay until you choose the cross, **Dismiss**, or do something else. See [A file does not open](#a-file-does-not-open) and [Requests fail](#requests-fail).
- Confirmations stand in the lower right corner, in the same way.
- If your saved settings cannot be read, a notice offers **Keep old file and reset defaults**. See [Damaged preferences](#damaged-preferences).
- A scheduled run works in the background. A line such as **Scheduled recheck, answer 4 of 12** stands above the page. **Stop after request** beside it also ends the schedule.
- A run you start yourself takes the place of the page. In the sidebar only **Manual** works until it ends. See [A run in progress](#a-run-in-progress).

If you close the window during a run, Modelshot first stops the run and stays open to save the answers it has. Close the window again when the run has ended. A schedule ends when you close the window. For more keys, see [Keyboard shortcuts](#keyboard-shortcuts).

### Jump to anything

One search field for every page, every saved snapshot and the common actions. Type a few letters, then press Enter to go there.

Press Ctrl and K, or choose **Jump to…** in the sidebar. The list opens over the page with the field **Jump to a page, a snapshot or an action**.

The list has four groups:

- **Go to** holds **New snapshot**, **Snapshots**, **Compare snapshots**, **Benchmarks**, **Schedule** and **Manual**.
- **Saved snapshots** holds every snapshot listed in **Snapshots**, newest first, with its provider and its age, or its date after 30 days.
- **Actions** holds **Open snapshot…**, **Import pack…**, **Run offline example**, **Rebuild index**, **Keyboard shortcuts** and **About Modelshot**. **Import pack…** reads a benchmark file. See [Import a benchmark](#import-a-benchmark). The others are also in the [Tools menu](#tools-menu).
- **Appearance** holds **Light theme**, **Dark theme** and **System theme**. See [Appearance](#appearance).

Type part of a name to shorten the list. With several words, every word has to match the name or the gray text beside it. For example, `ollama days` finds snapshots from Ollama that are some days old. **Nothing matches.** means that no line holds all your words.

Press the up and down arrow keys to move, and Enter to choose the marked line. You can also choose a line with the pointer. Escape, or a click outside the list, closes it without doing anything.

The list never sends a question to a model and never authorizes a run. **New snapshot** only opens the form. While a run that you started is in progress, the list does not open.

### Help beside every option

Every option that this manual explains can open its own section, beside the page. You can read about a control before you use it.

There are three ways to ask:

- Choose the **?** sign beside an option or a title. The section that explains it opens. Rest the pointer on the sign to read the short answer first.
- Hold Ctrl for a moment. Everything on the screen that has a section is marked. With Ctrl still held, click any of them to open its section. The control itself is not activated, so you can ask about **Capture snapshot** without starting a run.
- Press F1. It opens the section for the control the keyboard is on, or for the page. The Tab key moves the keyboard from one control to the next, and an outline shows where it is.

The manual opens beside the page. The form stays as it was, with everything you typed or chose, so you can read and fill it in at the same time. In a narrow window the manual covers a part of the page until you close it.

To read from the start, choose **Manual** in the sidebar. The manual then takes the place of the page, with its contents at the left. Closing it brings the page back as you left it.

In the manual you can:

- follow a link to another section, and go back with the arrow beside the title,
- search for one or more words, and press Enter to open the best match,
- open the contents with the list icon,
- change between a panel beside the page and the whole page,
- save everything as a PDF to print or share.

The manual is part of the application, so it works without a network. Escape closes it.

If you do not know a word, look in [Words used in the app](#words-used-in-the-app). If something failed, look in [When something goes wrong](#when-something-goes-wrong).

### Words used in the app

The terms on the screens and in this manual, each in one short sentence. A term with a link has a section of its own.

| Word | Meaning |
| --- | --- |
| [API key](#api-key) | The secret code for your provider account. |
| [Attempt](#attempts-per-task) | One of several answers to one question. |
| [Baseline](#baseline) | The snapshot that others are compared with. |
| Benchmark | A set of questions with expected answers. |
| Category, skill | Two labels for the kind of question. |
| Checkpoint | The saved answers of an unfinished run. |
| Checksum | A code that reveals a changed file. |
| [Coverage](#graded-coverage) | How many planned answers are graded. |
| Criterion | One rule of a grade, worth one point. |
| [Docker](#code-execution) | A program that runs code in isolation. |
| [Endpoint](#server-address) | The address that requests go to. |
| [Exact test, p](#how-sure-a-comparison-is) | How often chance alone looks this uneven. |
| [Expected answer](#evidence-for-one-answer) | The known answer, also called reference. |
| [Family](#variants) | One problem in one or more versions. |
| [Fixed](#fixed-or-rotating) | A benchmark that repeats every question. |
| Format-only | Right content in the wrong form. |
| [Fresh](#fresh-score) | New questions of the same kind. |
| Full credit | Every point earned. |
| Graded, ungraded | With a score, or without one. |
| [Grading](#how-answers-are-graded) | Giving points to an answer. |
| [Index](#rebuild-index) | A rebuildable list of your snapshots. |
| [Interval](#interval) | The time between scheduled runs. |
| [Interval, 95%](#how-sure-a-comparison-is) | An estimated range for a change. |
| [Judge](#ai-judge) | A model that grades written answers. |
| Latency | How long an answer took. |
| Latest | The snapshot compared with the baseline. |
| [Level](#difficulty) | The planned difficulty, from 1 to 3. |
| Local server | A model program on this computer. |
| Model | The program that answers. |
| Pack | A benchmark in one file. |
| Pin | To make a snapshot the baseline. |
| pp | Percentage points. 80% to 75% is 5 pp lower. |
| [Preset](#benchmark-size) | A built-in size, such as **Quick**. |
| Prompt | The text sent to a model. |
| [Provider](#provider) | What runs the model. |
| [Reasoning effort](#reasoning-effort) | How long some models think before answering. |
| [Recheck](#recheck) | A repeat of an earlier snapshot. |
| [Regrade](#regrade-offline) | To grade saved answers again. |
| [Replay](#replay-score) | Questions repeated word for word. |
| [Retry](#retries) | A request repeated after a failure. |
| [Review](#review-an-answer) | A grade from a person. |
| [Rotating](#fixed-or-rotating) | A benchmark that also asks new questions. |
| [Rubric](#grading-rules) | The rules for grading an answer. |
| Run | One pass through the questions. |
| [Schedule](#schedule) | Rechecks at a set interval. |
| Score | The average share of points earned. |
| [Seed](#seed) | The number that decides the generated questions. |
| Simulated | Scripted answers, without a real model. |
| Snapshot | One saved run with its grades. |
| [Status](#response-statuses) | What happened to a request. |
| [System prompt](#system-prompt) | An instruction sent with every question. |
| Task | A question with its grading rules. |
| [Temperature](#temperature) | How much a model varies its words. |
| [Timeout](#timeout) | How long to wait for an answer. |
| Token | A piece of text that providers count. |
| [Top p](#top-p) | A limit on unusual words. |
| Track | Either Replay or Fresh. |
| [Variant](#variants) | One version of a problem in a family. |

## Saved snapshots

### Snapshots page

This page lists every snapshot saved on this computer, newest first, with its two scores. Choose a row to open that snapshot.

With no saved snapshots the page shows a welcome instead, with **Run offline example**, **New snapshot** and **Open a snapshot file…**. See [Your first five minutes](#your-first-five-minutes).

At the top of the page:

- The text **3 saved on this computer** counts the list. Rest the pointer on it to see the folder.
- **Search snapshots** looks for your text in the names of models and providers. If nothing fits, **No matching snapshots** appears with **Clear search**.
- The folder icon opens a file from anywhere. See [Open a snapshot file](#open-a-snapshot-file).
- **Compare** shows the open snapshot against the baseline, or asks you to choose two snapshots. See [Compare two snapshots](#compare-two-snapshots).
- **New snapshot** also appears here in a window narrower than 1000 points.

Notices about unfinished or damaged files come next, then the [score history](#score-history), then the list. Rows are grouped under **Last 24 hours**, **Last 7 days**, **Last 30 days** and **Older**. The [baseline](#baseline) has its own group at the top. It is called **Baseline, from another folder** when its file is not one of the saved ones, as with the offline example.

Each row shows:

- An icon for the source of the answers: a cloud for an online provider, a computer for a server on this computer, a flask for a simulation and a sheet for imported answers. The baseline has a tinted icon.
- The model, with the tags **Simulated** and **Partial** where they apply. See [Simulated and partial tags](#simulated-and-partial-tags).
- The provider and the age, or the date after 30 days. Rest the pointer on them for the exact time in UTC, which may differ from your local time.
- The **Replay** and **Fresh** scores. In a wide window a small bar shows the same score. The text **6/6 graded** counts the answers behind it. A dash means that there is no score, because the snapshot has no such questions or none of the answers has a grade.

At the end of a row, the bookmark pins the snapshot as the baseline, and the filled one removes the pin. The two arrows, **Compare with the baseline**, appear on the other rows once there is a baseline.

Nothing in the application deletes a snapshot. To remove one, open it, choose **Details** and read its path beside **File**. Delete that file yourself, then choose **Rebuild index** under **Tools**.

> Modelshot cannot bring back a file that you deleted. Keep a copy if you may need it again.

### Open a snapshot file

A snapshot is one file, so you can open one from any folder, such as a backup or a file a colleague sent you. Opening it only reads the file.

Any of these opens a file:

- **Open snapshot…** under **Tools**, or Ctrl and O.
- The folder icon on the [Snapshots page](#snapshots-page), or **Open a snapshot file…** on the welcome screen.
- Dropping the file on the window. If you drop several, only the first one opens. Dropping does nothing while any run is in progress.
- Starting the application with the path of the file.

```sh
modelshot-desktop before.modelshot
```

The file dialog starts in your `snapshots` folder and shows files of every kind. Snapshot files usually end in `.modelshot`. A file that ends in `.modelshot-pack` is a benchmark. See [Import a benchmark](#import-a-benchmark).

Before anything is shown, Modelshot checks the file against its checksum and works out the automatic scores again from the saved answers. Nothing is sent, and no program inside the file is run. If a check fails, a message above the page says why, and what you had open stays open. See [A file does not open](#a-file-does-not-open).

A passed check means that the file is whole and its scores fit its answers. It does not prove who wrote the file or that a model really gave those answers.

The snapshot opens under **This snapshot**. If you use the dialog while **Compare** is on the screen, the file becomes the **Latest** snapshot of that comparison instead.

The file stays where it is, and it is not added to the list in **Snapshots**. To keep it there, copy it into the `snapshots` folder of your [data folder](#data-folder) under a name that is not in use and ends in `.modelshot`. Then choose **Rebuild index** under **Tools**.

Files from the first version of Modelshot open in a simpler view. You can read and export them, but not recheck them.

### Score history

This chart shows how the scores of comparable snapshots moved over time. It appears once the newest snapshot has at least one comparable snapshot before it.

The title gives the model and the number of **comparable snapshots**. The solid line with filled points is **Replay**. The dashed line with open points is **Fresh**. The latest value of each stands at the right. A benchmark with fixed questions has no Fresh line. Where both scores are nearly equal, the open point becomes a ring around the filled one. The scale runs from 0% to 100%, and the dates below are the first and the last run, in UTC.

Rest the pointer on a point to see the scores, their coverage and the time. Choose the point to open that snapshot. A pale halo marks the snapshot that is open. The chart needs a pointer. With the keyboard, open the same snapshots from the list below.

Snapshots are comparable when they share the provider, the model, its settings, the benchmark, the Replay questions, the number of attempts and the grading rules. A change to any of them starts a new series, even a change to the timeout or to the request limit.

The chart leaves out:

- Partial and recovered snapshots, because missing answers could move the line.
- Snapshots made by a [review](#review-an-answer), a [judge](#ai-judge) or a [regrade](#regrade-offline).
- Files from the first version of Modelshot.

It follows only the newest snapshot. If that one is left out, or is the first of its kind, no chart appears.

Points are evenly spaced in the order of the runs. The distance between two points does not show how much time passed. A falling line is a reason to look closer. It is not proof that the model changed.

### Baseline

The baseline is the snapshot that others are compared with. You have one at a time, and pinning it does not change its file.

Choose a complete snapshot, without the **Partial** tag, of the model you want to follow. Keep the same one for as long as you want to measure against the same point.

Any of these sets it:

- The bookmark on a row of the [Snapshots page](#snapshots-page), or at the top of an open snapshot.
- The **Baseline** menu when you [compare two snapshots](#compare-two-snapshots).
- **Choose baseline…** on the [Schedule](#schedule) page.
- **Recheck**, which makes the open snapshot the baseline, and the offline example, which brings its own. These two last until you choose another baseline or close the application. At the next start the baseline you pinned yourself returns.

A filled bookmark marks the baseline. To remove it, choose the filled bookmark on its row in **Snapshots**. The same sign at the top of an open snapshot only shows the state.

What it changes:

- **Compare** shows the open snapshot against it, if both asked the same questions in the same way.
- A new schedule repeats its questions. An active schedule goes on as before.
- Your form for a new snapshot keeps its settings.

Messages after you pin:

- **Baseline pinned. Open another run to compare or start a recheck.** The pin is saved and returns the next time you start.
- **Pinned for this session. Only personal snapshot pins are restored on restart.** The file is not in your saved list. It is the baseline until you close the application. The pin saved before is cleared, so the next start has no baseline.
- **PARTIAL baseline pinned. Missing answers may bias comparisons.** Some answers have no grade, so a complete snapshot is a better choice. If the file is not in your saved list, this pin too ends when you close the application.

If **The pinned snapshot is missing or changed. Choose a baseline in Snapshots.** appears at the start, the file was moved, deleted or altered. Pin another one.

### Simulated and partial tags

These two tags warn you before you read a score. Simulated means that no real model answered. Partial means that some answers have no grade.

They stand beside the model name in lists, on forms and at the top of a result. In a comparison a tag appears when it is true for either snapshot.

**Simulated**

The answers were scripted by the **Simulation** provider or by the offline example. They show how the application works and say nothing about a real model. A simulated snapshot cannot be paired with a real one.

**Partial**

Some planned answers are missing or ungraded, or the snapshot was recovered from an interrupted run. The usual reasons are:

- Requests failed, timed out, were refused or were cut off. See [Response statuses](#response-statuses).
- The run was stopped, or it reached its request or spending limit.
- An imported answer was left empty.
- A written answer waits for a review. A snapshot with **Written rubric** therefore starts as partial. See [Review an answer](#review-an-answer).
- A Rust submission, a program that the model wrote, was saved without being run, or ran out of time. See [Code execution](#code-execution).

A missing answer never counts as wrong. It is left out of the score, so a partial score can look better or worse than a complete one would. Read the count beside it, such as **4/6 graded**, before you trust the number. See [Graded coverage](#graded-coverage).

To find the gaps, open the snapshot, choose **Answers** and then **Ungraded**. A partial snapshot does not appear in the [score history](#score-history). Modelshot cannot ask only the missing questions. If requests failed, solve the cause first. Then recheck your baseline again, or take a new snapshot if you have no baseline yet.

### Interrupted, damaged and duplicate files

Notices at the top of the Snapshots page tell you about files that need attention. Modelshot never deletes any of them.

**A run was interrupted**

The application or the computer stopped during a run, or another run is still going, for example in a terminal. Only runs with a cloud provider or a server on this computer leave such a file. The name of the file ends in `.pending`. It holds every answer recorded before the stop.

Wait until any run has ended, then choose **Recover offline**. It sends no request. The saved answers become a partial snapshot, which opens. The first unanswered question gets the status **Interrupted**, because that request may have been billed. The rest are **Cancelled**, because they were never sent. The original file moves to the `recovered` folder, and a message shows where.

- **checkpoint is busy or this filesystem cannot lock it** means that the run is probably still going.
- **invalid or damaged capture checkpoint** means that the file cannot be recovered. It stays in place.

**Invalid snapshot**

The file could not be verified. It may be cut off, edited by hand, larger than 64 MiB or written by a newer version. Modelshot also refuses a file that contains a provider key set in the environment of this computer. The file is left out of the list and stays in place. Rest the pointer on the file name to see the full path. Open the file to read the exact reason, and replace it from a backup if you have one.

**Duplicate files counted once**

Two or more files hold the same snapshot. The list shows it once. Open the line to see the paths of the extra copies. You can keep them or delete them.

**Index unavailable. Reading local files directly.**

The list still works, but it can take longer to load. Your snapshots are not affected. See [Rebuild index](#rebuild-index).

If you moved or replaced files yourself, choose **Rebuild index** under **Tools** to update these notices.

## Take a snapshot

### New snapshot

A snapshot is one saved set of questions, answers and scores for one model. On this page you choose the model and the questions, and you see at once how many there are and where they go.

Open the page with **New snapshot** in the sidebar, or with Ctrl and N. At the first start **Simulation**, **All correct** and **Quick** are already chosen, so you can take a snapshot without an account, a network or a cost.

The form has these parts:

- **Model** is who answers. See [Provider](#provider) and [Model identifier](#model-identifier).
- **Benchmark** is what gets asked. See [Benchmark size](#benchmark-size).
- **Advanced settings** holds everything else. For a first snapshot you can leave it closed.
- **Review questions** shows every question before it is asked. For a cloud provider or a local server with a built-in benchmark, you find it on the next page instead. See [Questions in a run](#questions-in-a-run).

The panel beside the form, or below it in a narrow window, sums up your choices.

- The large number counts the questions. A filled cell is a question that will **repeat on every recheck**. An empty cell is one that will be **new on every recheck**. Answers to repeated questions can be compared one by one. New questions show whether a result also holds elsewhere.
- Below the cells you see where the questions go. See [Where prompts go](#where-prompts-go).
- **Code execution** appears only when a benchmark contains programs. See [Code execution](#code-execution).

The button at the end of the panel depends on the provider:

| Provider | Button | What it does |
| --- | --- | --- |
| Simulation | **Capture snapshot** | Runs at once, on this computer |
| Cloud, Ollama or Local server | **Review snapshot** | Opens the review. Nothing is sent yet. |
| Manual import | **Prepare answer sheet…** and **Import answers…** | See [Manual import](#manual-import) |

If the button is gray, the line below it says what is missing:

- **Enter a model identifier to continue.** The name of the model is empty.
- **Enter a model name to import answers.** Manual import needs a label for the answers.
- **Correct the problem above to continue.** The red box explains it.
- A sentence in red names a setting that cannot be used, for example a temperature above 2.

A text field with a red outline holds a value that cannot be used. In a number field, use the minus and plus buttons, type a value or drag it.

The form keeps your entries while the application is open. To start with them next time, use [Save defaults](#save-defaults).

When the run ends, the result opens. The file is in the `snapshots` folder of your [data folder](#data-folder). To measure the model again later, choose [Recheck](#recheck) in the result. A second new snapshot normally gets other questions, and then the two cannot be compared.

### Provider

The provider is the service or program that runs the model you want to ask. It decides where your questions go and whether they can cost money.

If you are not sure, start with **Simulation**. It shows how everything works and costs nothing.

**Cloud** providers are online services. The form marks them with **may charge your account**. You need an account there and an [API key](#api-key).

- **Anthropic**, **OpenAI** and **Google Gemini** each run the models of that company.
- **OpenRouter** passes your request on to one of many hosts. The snapshot records which host answered, if OpenRouter reports it. OpenRouter is the only provider that can report a charge for each request, so only here you can use [Stop after reported USD](#stop-after-reported-usd).

**On this computer** holds four choices that need no API key:

- **Simulation** produces scripted answers. No model is asked. See [Simulated responses](#simulated-responses).
- **Ollama** is a separate program that runs models on your own computer. Install it, download a model and start it first. The snapshot records the digest, a fingerprint of the model file, if Ollama reports the same one before and after an answer.
- **Local server** is any other program on this computer that offers an address in the format of OpenAI, called an OpenAI-compatible endpoint. Modelshot never sends a key to it, so a server that demands one cannot be used.
- **Manual import** is for answers that you collect yourself, for example from a chat window. See [Manual import](#manual-import).

Rest the pointer on a tile to read what it means. On the review page **Simulation** is called **Simulation (offline)**. **Local server** is called **Local OpenAI-compatible** everywhere else.

Modelshot sends text only. It turns no tools on, so a model cannot search the web or run programs through it.

When you choose another provider, the form empties the model identifier, the key, the permissions, the server address, the reasoning effort, the spending stop and the system prompt. It keeps the benchmark and the other settings.

The cloud connections were tested with prepared replies, not with paid requests. For your first cloud run, a small number under [Max requests](#max-requests) keeps a surprise small.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Simulation | One of the eight | Yes | Yes |

### Model identifier

The exact name by which your provider knows the model. Modelshot sends it with every question and saves it with the answers.

Copy it from the list of models at your provider. The name in a chat window is often a different one.

- **OpenRouter** uses names of the form `VENDOR/MODEL`.
- **Google Gemini** needs the bare name, without `models/` in front. Otherwise the review page shows **Invalid provider model ID.**
- **Ollama** and **Local server** use the names of the models that you installed there.
- **Manual import** calls the field **Model name**. Any label will do.

On a recheck or schedule the name of the earlier snapshot is filled in. **Change model** opens the field.

Modelshot does not check the name before a run. A wrong name usually leads to the status **Provider error**, and the run stops after three identical failures.

Some names are aliases, which a provider can move to a newer model at any time. So Modelshot also records the name and version that an answer reports. See [Model and configuration](#model-and-configuration).

Never type an API key here, because this field is saved. A name that is too long shows **Model ID must be 1 to 256 bytes without control characters.**

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Empty | 1 to 256 bytes, about as many letters | Yes | Yes |

### Simulated responses

Chooses which scripted answers the simulation gives. No model is asked, so the scores show how the application works and nothing else.

- **All correct** gives the expected answer to every question.
- **Some incorrect** gives a wrong answer to the first and third of every six questions. With **Quick**, 4 of 12 answers are wrong, and both scores are 66.7%.
- **Some unavailable** gives no answer to the first two of every six questions. They get the statuses **Timeout** and **Rate limited**. The score of the remaining answers is still 100%, but the snapshot is **Partial**. This shows why you should read the number of graded answers beside a score.

To see a complete comparison, capture **All correct**, choose **Recheck** in the result, and capture again with **Some incorrect**. You find the choice under **Change model**.

Two kinds of [extra tasks](#extra-tasks) get no grade at first, even with **All correct**. They need a person or a container.

Every such snapshot carries the tag **Simulated**, and its model is called `perfect`, `regressed` or `flaky`. It cannot be compared with a real one.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| All correct | One of the three | Yes | Yes |

### Benchmark size

Decides how many questions the model gets. More questions take longer and cost more with a paid provider, and they make a small change easier to tell from chance.

| Choice | Questions | Input, about |
| --- | --- | --- |
| **Quick** | 6 Replay and 6 Fresh | 6,000 tokens |
| **Standard** | 25 Replay and 25 Fresh | 39,000 tokens |
| **Thorough** | 50 Replay and 50 Fresh | 98,000 tokens |

Replay questions repeat in every recheck, and Fresh ones are new each time. A token is a piece of a word, the unit providers count. The estimate assumes four letters for each. It is for mixed difficulty and one attempt, without the answers.

Use **Quick** to check that a connection works, and a larger size to follow a model over time. With enough questions, a comparison also shows a range of uncertainty. **Standard** can give it for the Replay questions and **Thorough** also for the Fresh ones. **Quick** gives none. See [How sure a comparison is](#how-sure-a-comparison-is).

Choose before your first snapshot. A [recheck](#recheck) keeps the size and the Replay questions, so the two can be compared.

**Your own** opens a file instead. The tile then shows its name and number of problems, and [Extra tasks](#extra-tasks), [Difficulty](#difficulty) and [Save defaults](#save-defaults) disappear. Choose a built-in size to stop using the file. See [Write your own benchmark](#write-your-own-benchmark).

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Quick | A built-in size or a file | Yes, but not a file | Yes |

### Advanced settings

The settings behind this line have good defaults, so a first snapshot needs none of them. Open it to add longer tasks, ask each question more than once, or change what is sent with every question.

What you see depends on the provider and on the benchmark:

| Option | Shown for |
| --- | --- |
| [Extra tasks](#extra-tasks), [Difficulty](#difficulty) | A new snapshot with a built-in benchmark |
| [Attempts per task](#attempts-per-task) | A new snapshot |
| [Seed](#seed) | A new snapshot, unless the benchmark is [fixed](#fixed-or-rotating) |
| [Server address](#server-address) | Ollama and Local server |
| [Output token cap](#output-token-cap), [Retries](#retries), [Timeout](#timeout), [Temperature](#temperature), [Top p](#top-p), [System prompt](#system-prompt) | Cloud providers, Ollama and Local server |
| [Reasoning effort](#reasoning-effort) | OpenAI, OpenRouter and Local server |
| [Save defaults](#save-defaults) | A new snapshot with a built-in benchmark |

A schedule repeats the questions of its baseline, so it offers only the settings of the requests. The line is missing when none of these options applies.

A closed line can hide a wrong value. The message **Correct the problem above to continue.** or a red outline then tells you to open it.

### Extra tasks

Adds longer tasks to a built-in benchmark. Each one adds two questions, one that repeats in every recheck and one that is new each time.

- **Written rubric** asks for a short explanation under an invented company policy, worth 3 points. A person or a second model has to grade it. Until then it shows **Awaiting a human or AI rubric review.** See [Review an answer](#review-an-answer).
- **Rust submission** asks for a complete program in the language Rust, worth 31 points. Modelshot grades it only if you let the program run in a container. See [Code execution](#code-execution).
- **Multi-file repair** shows three small Rust files with two mistakes and asks for the repairs and the results, worth 6 points. Modelshot grades it at once and runs no code.

An answer without a grade makes the snapshot **Partial** and keeps it out of the [score history](#score-history), even if you review it later. Add the first two only if you plan to grade them.

A graded extra task also removes the range of uncertainty for the Fresh score, because it has no second question of its kind.

In the list of questions they are called **Grounded explanation**, **Rust stdin** and **Rust repository repair**. In the score each counts as one question, whatever its points.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| All off | On or off, each | Yes | Yes |

### Difficulty

Sets how hard the questions of a built-in benchmark are, from 1 to 3. Higher levels use longer lists, more rules and longer documents.

- **Mixed** takes the three levels in turn. **Quick** then has two questions of each level among the repeated ones and two among the new ones. Keep it if you have no reason for another.
- **1** is short. All questions of **Quick** together are about 1,400 tokens long.
- **2** is in between.
- **3** contains long texts to search. All questions of **Quick** together are about 26,000 tokens long, and one alone can have 12,000. That takes more time, costs more with a paid provider, and has to fit into what your model can read at once.

Choose a fixed level if a model solves everything at **Mixed**, or almost nothing. A score that is always 100% or 0% cannot show a change.

The levels are steps in how the questions are built. Nobody has measured how hard they are for people or models. Level 3 is not three times as hard as level 1.

A [recheck](#recheck) keeps the difficulty. Snapshots with different ones cannot be compared.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Mixed | Mixed, 1, 2 or 3 | No | Yes |

### Attempts per task

How many times the model answers each question in one run. Several attempts show whether it gives the same answer every time.

A model can answer the same question differently twice. With one attempt you cannot tell a stable mistake from an unlucky one. With several, the score of a question is the average of its graded attempts, and the results show the range within a task. See [Scores by skill](#scores-by-skill).

The number multiplies the requests, the time and the possible cost. **Quick** with 3 attempts sends 36 requests instead of 12. The panel then says **3 attempts per question, 36 in total.**

Each attempt is a separate request. The model does not see its earlier answers.

One attempt is enough for a first look. It is also the only setting with which a comparison shows the exact test. A recheck keeps the number, because snapshots with different numbers cannot be compared.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| 1 | 1 to 10 | Yes | Yes |

### Seed

A number that decides which questions are generated. The same number gives the same questions again, and another number gives different ones.

Leave the field empty. It then shows **Automatic**, and the current date and time become the seed.

Type a number if someone else should get your exact questions, or if you want to test two models on the same ones. For example, `42` always gives the same questions with the same size, extra tasks and difficulty, as long as the version of the question generator is the same.

The seed never reaches the model, and it does not make the answers repeat.

On a recheck the field is called **Fresh seed**. It chooses only the new questions, because the Replay questions stay as they are. If your number would repeat an earlier question, Modelshot takes another one. A message that starts with **Fresh seed** names it.

A benchmark with fixed questions has no seed. The snapshot shows both of its seeds in the row **Seeds**. See [Model and configuration](#model-and-configuration).

If the text is not a whole number, the panel shows **Seed must be a whole number of at most 19 digits.**

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Automatic | Empty, or a whole number of up to 19 digits | No | Yes |

### Server address

Tells Modelshot where your local model server listens. You need it only if the server does not use its usual address on this computer.

The field **Server address on this computer** appears for **Ollama** and **Local server**. Leave it empty if the gray address in it is right:

- `http://127.0.0.1:11434` for Ollama
- `http://127.0.0.1:8080` for Local server

The number at the end is the port, which is like the number of a door. The server usually prints its port when it starts. If yours says 1234, type `http://127.0.0.1:1234`.

Three forms are allowed. Replace `PORT` with a number from 1 to 65535:

- `http://127.0.0.1:PORT`
- `http://localhost:PORT`
- `http://[::1]:PORT`

Leave out any path such as `/v1` and the slash at the end. Modelshot adds the rest. An address on another computer or on the internet is refused, and so is `https`. The message is **Local endpoints must be HTTP loopback origins with an explicit port.** Loopback means this same computer.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| The usual address | An address on this computer | Yes | Only if you type one |

### Output token cap

The longest answer the model may give to one question, counted in tokens. It limits how much each answer can cost and cuts off an answer that runs too long.

A token is a word or a piece of one. In English it is about four letters, so 512 tokens are about 2,000 letters. Most answers here are far shorter.

An answer that reaches the cap gets the status **Truncated**. Modelshot keeps the text but gives it no grade.

Raise the cap if you see that status. This often happens with models that reason before they answer, because many providers count the hidden reasoning as output. Such a model can use up the whole cap and return no text at all. Try 4,096 in that case.

A higher cap also raises the most that a run can cost. The review page shows the cap multiplied by the number of requests as **output tokens at most**.

The buttons change the value in steps of 128.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| 512 | 1 to 32,768 | Yes | Yes |

### Retries

How many times Modelshot may ask the same question again after a temporary failure. It never repeats a question because the answer was wrong.

A retry follows a lost connection, a timeout, a reply that says you sent too many requests, or an error inside the server. The first one waits half a second, the second one second and the third two seconds. If the provider asks for a longer pause, Modelshot waits that long. A pause of more than 30 seconds, or longer than your [timeout](#timeout), ends the run instead.

Use 1 or 2 for a connection or provider that fails now and then. Keep 0 if you prefer a missing answer to a second request. The result shows how many retries were used.

A failed request can still be billed, and so can each retry. Retries also count toward [Max requests](#max-requests).

After three identical failures in a row, across all questions, the run stops, and the rest are listed as **Not sent**. Retries count too. With 2 or 3 of them, one question that keeps failing in the same way ends the run.

A value in [Stop after reported USD](#stop-after-reported-usd) turns retries off.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| 0 | 0 to 3 | No | Yes |

### Timeout

How many seconds Modelshot waits for one answer. An answer that takes longer is lost and counts as missing, not as wrong.

The field is called **Timeout (s)**. Modelshot asks for the whole answer in one piece, so a reply usually begins only when the answer is complete. If no reply has begun when the time is over, the status is **Timeout**. A provider can also report a timeout of its own. If a reply begins and then pauses for the same time, the status is **Transport error**.

Raise it for a slow local model, or for a model that reasons for a long time before it answers. If several answers have the status **Timeout**, try 300. A model on your own computer can also need extra time for the first question, while it loads.

A long timeout makes a run with a dead connection last longer. After three timeouts in a row the run stops.

A provider can finish and bill an answer that you no longer wait for.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| 90 | 1 to 900 seconds | No | Yes |

### Temperature

Controls how much a model varies its words. Low values make the answers to the same question more alike, and high values make them more varied.

Leave the field empty. It then shows **Default**, Modelshot sends no temperature, and the provider decides. That is right if you want to see the model as most people use it.

Type `0` if you want the answers to vary as little as the model allows. It is not a guarantee. Many models can still answer differently at 0.

Some models refuse a temperature. Then the requests fail with **Provider error**. Modelshot never changes the value on its own to avoid this. Empty the field and run again.

Keep the same value for snapshots that you want to compare. A change in temperature can change the score without any change in the model.

Use a point for decimals, as in `0.7`. Anything else shows **Temperature must be a number from 0 to 2.** or **Temperature must be between 0 and 2.**

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Default, not sent | 0 to 2 | No | Yes |

### Top p

Limits a model to its more likely words. A low value removes unusual words, and 1 allows all of them.

At each step a model has a list of possible next words, each with a probability. With `0.9`, it chooses only among the most likely words that together make up 90%.

Leave the field empty. It then shows **Default**, Modelshot sends no value, and the provider decides.

If you want to influence how varied the answers are, change [Temperature](#temperature) or this value, but not both. Otherwise you cannot tell which of them had an effect. Some models refuse one of them or the two together, and then the requests fail.

Keep the same value for snapshots that you want to compare.

Use a point for decimals. Anything else shows **Top-p must be a number from 0 to 1.** or **Top-p must be between 0 and 1.**

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Default, not sent | 0 to 1 | No | Yes |

### Reasoning effort

Tells some models how long to think before they answer. More effort can solve harder questions, but it takes longer and usually uses more paid tokens.

The field appears only for **OpenAI**, **OpenRouter** and **Local server**.

- **Default** sends nothing, and the provider decides.
- **minimal**, **low**, **medium**, **high** and **xhigh** ask for more and more thinking.

Not every model knows this setting, and not every model knows all five words. If yours does not, the provider may refuse the request or ignore the setting. Modelshot cannot tell whether it was ignored.

The hidden thinking can count toward the [output token cap](#output-token-cap). If you choose more effort and answers become **Truncated**, raise the cap. If they become **Timeout**, raise the [timeout](#timeout).

Two snapshots with different effort show the effect of the setting together with any change in the model. Keep it the same if you want to follow one model.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Default, not sent | Default or one of five levels | No | Yes |

### System prompt

An instruction that the model receives before every question, such as a role or a rule. It lets you test a model the way you use it in your own work.

Leave it empty for a plain test of the model. Fill it in if your application always sends the same instruction and you want to know how the model does with it.

An instruction can lower the scores without any fault of the model. The questions ask for exact forms, such as only a number. If your text says "always explain your answer", correct answers can miss the required form.

The text goes out with every question and adds to the input tokens each time. An instruction of 400 letters adds about 100 tokens to every request.

The caption says **System prompt (optional, saved with the snapshot)**. The full text is stored in the snapshot, readable for anyone who gets the file. Do not put passwords or private data in it. The review page shows it again under **System prompt included**.

Choosing another provider empties the field. A longer text shows **System prompt exceeds 16 KiB.**

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Empty | Up to 16 KiB, about 16,000 letters | No | Yes |

### Save defaults

Remembers the main choices of this form, so that a new snapshot starts with them the next time you open Modelshot. It never saves keys or permissions.

| Remembered | Not remembered |
| --- | --- |
| Provider and model identifier | Difficulty and seed |
| Benchmark size and extra tasks | Retries and timeout |
| Attempts per task | Temperature, top p and reasoning effort |
| Output token cap | System prompt |
| Server address, for a local server | Max requests and the spending stop |

After you choose it, a message confirms: **Saved model, endpoint, preset, extra tasks, repetitions and token cap. Permissions are never saved.** Endpoint means the server address, preset the benchmark size and repetitions the attempts.

The model identifier must not be empty. Otherwise you see **model ID must be 1 to 256 bytes without control characters**, and nothing is saved. The choices go to the file `preferences.json` in your [data folder](#data-folder). The command line uses the same file, except for the server address and the extra tasks in it.

The button is at the end of **Advanced settings**. It is missing when you use your own benchmark, on a recheck or schedule, and while the preferences file is damaged. See [Damaged preferences](#damaged-preferences).

### Questions in a run

A built-in benchmark tests six skills, and every question has one known answer. Half of the questions repeat on every recheck, half are new each time, and you can read them all before you start.

The repeated ones are called **Replay**. They stay the same word for word, so each answer can be compared with the earlier one. The others are called **Fresh**. They show whether a result also holds on questions that were not in the earlier snapshot. The panel beside the form draws them as filled and empty cells.

The six skills take turns:

- **Rust iterators** asks what a few lines of a program print.
- **Integer reasoning** asks for a calculation. At level 3 it is called **Inventory flow** and follows the stock of a warehouse over eight days.
- **Precedence** asks for the order of some letters, given clues.
- **JSON constraints** asks to filter and sort a list and to return it in an exact form.
- **Two hop retrieval** asks to find a value in a long text, by way of a second table.
- **Fictional policy** asks to apply invented rules to a case.

The numbers, texts and rules are generated, so knowing facts about the world does not help.

First come all Replay questions, then all Fresh ones. Modelshot sends one question at a time and waits for the answer. Each request holds one question alone. The model does not see the other questions or its earlier answers.

**Review questions** opens the list. For a cloud provider or local server with a built-in benchmark it is on the review page, inside **Request details and questions**. The first line sums up the plan, for example **12 tasks · design levels 1/2/3 · 6 Replay (2/2/2) · 6 Fresh (2/2/2) · 12 planned attempts**. The numbers in brackets count the questions of levels 1, 2 and 3.

Below it stands every question with its name, such as `replay-001`, its skill and its full text. **Show all 516 lines** or **Show the whole text** opens a long one, and **Show less** closes it. What you see is exactly what will be asked. Changing the form can change the questions.

For a schedule the list is called **Benchmark details**. It says **Replay questions repeat. Fresh questions are selected at run time.** With a built-in benchmark it shows only the Replay questions. With your own benchmark it shows every version that a run may ask.

The questions of your own benchmark are the ones in the file. See [Fixed or rotating](#fixed-or-rotating).

### Where prompts go

Shows who receives your questions, before anything is sent. A prompt is the text sent to a model. The answer depends only on the provider you choose.

- **Stays on this computer** stands for **Simulation**. Scripted answers are used. Nothing is sent and nothing is billed.
- **You collect the answers** stands for **Manual import**. Modelshot sends nothing. What you paste into a chat goes to the service behind it.
- **Goes to a server on this computer** stands for **Ollama** and **Local server**. Modelshot contacts only that server. The server itself could pass the text on to the internet, for example if it offers cloud models. Modelshot cannot see that, so use a server you trust.
- **Goes to Anthropic**, **Goes to OpenAI**, **Goes to Google Gemini** or **Goes to OpenRouter** stands for a cloud provider. The questions travel over an encrypted connection to a fixed address of that company. OpenRouter passes them on to another host.

Each request to a model contains:

- the model identifier and the text of one question
- your [system prompt](#system-prompt), if you entered one
- the output token cap, and temperature, top p or reasoning effort if you set them
- your [API key](#api-key), for cloud providers only and only for the provider it belongs to

The expected answers, the grading rules, the hidden tests and the seeds are never sent to the model you test. If you start an [AI judge](#ai-judge) later, that second model receives one written answer with its question, expected answer and rules. There is no Modelshot server and no Modelshot account.

For **OpenRouter**, Modelshot may ask a second time for the charge of a request. For **Ollama**, it asks for the list of installed models before and after a question. Neither contains a question.

> Your system prompt and the questions of your own benchmark reach the provider word for word. It can keep what it receives. Leave out anything you may not share.

After a run, the questions and answers are also in the snapshot file on this computer. See [Private information](#private-information).

### Code execution

Lets Modelshot run programs that the model wrote, inside a closed container, so that they can be graded. Without it, the programs are saved without a grade.

This part appears only if the benchmark includes **Rust submission**, one of the [extra tasks](#extra-tasks). For **Simulation** and **Manual import** it stands beside the form. For the other providers, and for every schedule, it is on the review page.

The box **Run Rust submissions only with verified Docker limits** is empty at every start. It empties again when you leave the page, change a limit or the key, or start a run. It is never saved.

A program written by a model can contain anything, so Modelshot never runs one directly on your computer. It needs Docker, a separate program that runs software in containers, which are closed off from your files. To prepare it:

1. Install Docker on this computer, with Linux containers. A Docker on another computer is refused.
2. Download the one image that Modelshot accepts. An image is the ready-made content of a container. Modelshot never downloads it by itself.
3. Check the result with `modelshot sandbox`. It prints **Docker prerequisites available** or **sandbox unavailable**.

```sh
digest=996ea1f6b13cbc7c6af06cca5e109a178aadc9717bfcd58ca64240f9bbc15e7c
docker pull rust@sha256:$digest
modelshot sandbox
```

These lines are for a terminal on Linux or macOS. On Windows, type the long number directly after `sha256:`.

Each program gets a new container without network and without access to your files. It may use one processor, 768 MiB of memory, 15 seconds to compile and 3 seconds to run.

- A program that does not compile, or that stops with an error, gets no points.
- A program that takes too long gets no grade. The answer shows **Sandbox deadline exceeded. No correctness score.**
- If no code ran, there is no grade either. The answer shows **No safe execution backend. See sandbox diagnostics.**

**Tests and diagnostics** below the answer holds the reason. **Code execution disabled** means that the box was empty. **Requires local Linux Docker** means that Docker, the image or one of the limits is missing. For a program that ran, it holds every test. Modelshot then runs the program once more with small inputs, to find a simple example of a mistake. That does not change the score.

Decide before the run. A program that was saved without running cannot be run later. Only a person can still grade it. See [Review an answer](#review-an-answer).

A container is not a perfect barrier. It shares the core of its system with other programs, and nobody has certified this protection independently. If you are in doubt, leave the box empty.

### Manual import

For answers you collect yourself, for example from a chat or a program that Modelshot cannot reach. Modelshot writes the questions to a file, you fill in the answers, and it grades them.

1. Choose **Manual import** and a benchmark. **Quick** means 12 answers to collect.
2. Choose **Prepare answer sheet…** and save the file. The dialog starts in the `exports` folder and suggests the name `answers.json`. A second file, `answers.json.private.json`, appears beside it.
3. Open `answers.json` in a text editor. Give the model one `prompt` at a time, best in a new chat for each, so that earlier answers do not help.
4. Put each answer in place of `null`, between double quotes. Save the file.
5. Return to the form, choose **Manual import**, enter a **Model name** and choose **Import answers…**. Select `answers.json`.

One filled entry looks like this:

```json
{
  "task": "replay-001",
  "attempt": 1,
  "prompt": "The question, already filled in",
  "answer": "First line\nSecond \"quoted\" line"
}
```

Write a line break as `\n`, a double quote as `\"` and a backslash as `\\`. Leave `null` where you have no answer. It gets the status **Missing** and no grade. Empty quotes count as an answer and are graded.

Change nothing else in the file, neither the order nor the questions. An answer can be up to 32 KiB long.

> The file that ends in `.private.json` holds the expected answers. Keep it beside the sheet, and never give it to the model or to anyone who answers.

The questions come from these two files, not from what the form shows at the time of the import. If the benchmark has a **Rust submission** and you want it graded, tick that extra task on the form again before the import, so that [Code execution](#code-execution) appears.

Messages you may see:

- **Answer sheet saved. Keep the .private.json companion local and share only individual prompts.** The sheet is ready.
- **output … already exists. Choose a new filename to preserve the original** means that nothing was written.
- **manual sheet entry 3 (replay-003) has a mismatched task, prompt or attempt, or an answer over 32 KiB** names the entry to repair.
- **invalid JSON or unexpected field type at line 8, column 21** points to a writing mistake, often a missing double quote or a line break that is not written as `\n`.
- **could not read** and a name that ends in `.private.json` mean that the second file is not beside the sheet.
- **plan ID does not match the private companion** means that the two files do not belong together.
- **expected 12 entries, found 11** means that an entry was removed or added.

Modelshot cannot check who gave the answers. To repeat such a snapshot, choose **Recheck** and prepare a new sheet. A schedule cannot do it.

## Review and run

### Review before sending

Shows how many requests and output tokens a run can use at most, and about how much text it sends. Nothing leaves this computer until you choose the button at the end.

This page follows **Review snapshot** or **Review schedule**. It appears for cloud providers and local servers, and for every schedule. The note **Nothing has been sent yet** stays at the top. **Back** returns to the form with your entries. A key you typed and the boxes you ticked are cleared.

Below the model and its provider stand three amounts:

- **12 requests at most** is the number of questions times the attempts. Each retry you allow adds the same number again, so with 1 retry it is 24. [Max requests](#max-requests) can lower it.
- **6,144 output tokens at most** is that number multiplied by the [output token cap](#output-token-cap). Most answers are much shorter.
- **input tokens** is an estimate for the full plan, with your system prompt and possible retries. It counts four letters as one token. The real number can differ, above all for code or languages other than English. A request limit does not lower this number.

A schedule shows the number of runs, the requests of all runs together, and the output tokens of one run. The input tokens of one run are under **Request details and questions**. A simulated schedule shows **0 requests**.

Modelshot shows no price, because it does not know the prices of a provider. For a rough estimate of the most it can cost, look up the prices for input and for output there. Multiply each token amount by its own price and add the two. For a schedule, multiply the sum by the number of runs.

For a local server, **Destination** shows the address.

**Limits** holds **Max requests** and, for OpenRouter, [Stop after reported USD](#stop-after-reported-usd). **System prompt included** shows your instruction, if there is one. **Request details and questions** shows the rest. See [Request details](#request-details).

The panel beside it depends on the provider:

- **Authorize** is for cloud providers. It asks for a key and your consent. See [API key](#api-key) and [Authorize a run](#authorize-a-run).
- **Ready** is for local servers and simulations. It shows where the questions go. For a local server it also says **Exact spending unavailable.** Modelshot cannot see whether the server passes requests on to a paid service.
- **Code execution** appears if the benchmark contains programs. See [Code execution](#code-execution).

Then choose **Capture snapshot**, or **Start schedule** for a schedule. If a red box explains a problem instead, the panel says **Fix the problem beside this panel to continue.** Correct the limit on this page, or go back to the form.

### Max requests

Sets the largest number of requests that one run may send. It stops a run early. It is not a limit on money, because each request can cost a different amount.

Leave the field empty. It then shows **Full plan**, and every question can be asked.

Type a small number for a first test. With `2`, Modelshot sends two requests, and you learn whether the key, the model and the settings work. The other questions are listed as **Over the limit**, and the snapshot is **Partial**.

If the number is too small for the whole plan, a red box says how far it reaches, for example **PARTIAL · At most 2/12 tasks (2 Replay + 0 Fresh), 2/12 attempts. Retries consume requests. A request cap does not cap cost.** Replay questions come first.

Every retry counts as a request, so a run can reach the limit even without that box. In a schedule the number applies to each run. A recheck starts with the number of the earlier snapshot, so empty the field after a test. Changing it clears your consent.

A wrong entry shows **Maximum requests must be a positive whole number.** or **Max-requests must be at least 1.**

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Full plan | A whole number from 1 | No | Yes |

### Stop after reported USD

Ends a run once the charges that OpenRouter reports reach this amount in US dollars. The last request can go above it, so this is a stop, not a guaranteed limit.

The field exists only for **OpenRouter**, because no other provider reports a charge for each request.

Modelshot adds up the charges after each answer. For example, with `0.50` it stops before the next question once 0.50 USD or more was reported. The rest are listed as **Over the limit**.

The run also stops if a charge is missing, or if OpenRouter says that another account of yours pays a part. Modelshot does not guess an amount. A failed request has no charge, so a single failure ends the run.

A value here turns [retries](#retries) off. In a schedule the amount covers all runs together, and the page says **The USD threshold applies to the whole schedule.**

For a firm limit, set one in your account at the provider as well.

A wrong entry shows **Stop threshold must be a positive USD amount.** or **Stop-at must be greater than zero USD.** Changing the amount clears your consent.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Empty, no stop | More than 0, with up to 18 decimals | No | Yes |

### Request details

Lists the settings and limits of the requests, and every question. Read it to be sure that the run uses what you meant.

Open **Request details and questions** on the review page:

- **Input** is the estimated size of all questions, in tokens. Wrappers are the small additions that a provider puts around a question.
- **Limits** shows the timeout, the retries and the request limit.
- **Budget** shows the amount at which the run stops, if you set one. Post-call means that it is checked after each answer.
- **Temperature**, **Top-p** and **Reasoning effort** appear if you set them.
- **Output limit** is the output token cap.
- **Tools** says **Disabled**. The model cannot search the web or run programs through Modelshot.
- **Not set** lists the settings that are not sent. The provider decides them, and it can change its choice later.

To change a setting, choose **Back**. Only the values under **Limits** can be changed on this page.

**Review questions** shows each question in full. For a schedule it is called **Benchmark details**. See [Questions in a run](#questions-in-a-run).

The same settings are saved with the answers. See [Model and configuration](#model-and-configuration).

### API key

The secret text that lets Modelshot use your account at a cloud provider. Whoever has it can spend your money, so Modelshot keeps it in memory and never saves it.

You create a key on the website of the provider, in the settings of your account. It is not your password, and a subscription to a chat service does not always include one. Use a key made for this purpose, which you can revoke, and set a spending limit there.

There are two ways to give it to Modelshot:

- **Paste it.** The field **Temporary API key** is on the review page, in the panel **Authorize**. The text stays hidden. You need to paste it again for the next run.
- **Set an environment variable** before you start Modelshot. That is a named value your system hands to programs. The line below the field then says **Using OPENAI_API_KEY from the environment**, or the name for your provider. Without a key it says **Enter a key or set OPENAI_API_KEY**.

| Provider | Environment variable |
| --- | --- |
| Anthropic | `ANTHROPIC_API_KEY` |
| OpenAI | `OPENAI_API_KEY` |
| Google Gemini | `GEMINI_API_KEY` |
| OpenRouter | `OPENROUTER_API_KEY` |

If you have both, the key in the field wins. Modelshot does not read `.env` files. Local servers get no key.

The key goes only to the provider you chose. It is never written to a snapshot, a report, the preferences or any other file of Modelshot. Copies in the clipboard are outside its control.

A pasted key is cleared when you choose **Clear key**, leave the review page, choose another provider or start a run. A schedule keeps its own copy in memory until it ends.

The page says **Authentication is unchecked**, because Modelshot does not test the key. Problems show up like this:

- **provider requires a valid OPENAI_API_KEY in the environment or temporary key field** appears after you start if the key is shorter than 8 characters or contains a space. Nothing was sent.
- If the provider rejects the key, the first answer gets the status **Provider error** and the run stops. The rest are listed as **Not sent**. Under **Response metadata**, the answer shows `HTTP 401` or `HTTP 403`. The first usually means a wrong or revoked key, the second a missing right. A provider can also answer with another number. Then the run stops after three failures.
- **Discarded**, in full **Credential echo blocked (response discarded)**, means that a reply contained your key. Modelshot threw it away and stopped.
- **Refusing to use or save data containing a provider credential** means that you typed a key into another field, such as the system prompt. Remove it there.

See also [Requests fail](#requests-fail).

### Authorize a run

Your consent to send the questions and to pay for them. Modelshot asks for it again before every run with a cloud provider and never remembers it.

Tick **I authorize sending these prompts and paying for this run.** For a schedule it says **I authorize sending prompts and paying for all runs in this schedule.** One consent then covers every run in it.

The button stays gray until you have done both parts. The line below it names what is missing: **Still needs an API key.**, **Still needs your authorization.** or **Still needs an API key and your authorization.**

The box empties when you change a limit or the key, or leave the page. Tick it last.

A note says what is known about the cost:

- For Anthropic, OpenAI and Google Gemini it begins with **Exact spending unavailable.** They do not report a charge for each request, so look at the billing page of your account.
- OpenRouter reports a charge for each request. Some can be missing, and linked accounts at other companies may bill separately.

> Modelshot cannot promise what a run will cost. Set a spending limit in your account at the provider before you start.

Local servers and simulations need no consent here.

### A run in progress

Shows how far the run is while the model answers. You can stop it, and you keep every answer that has already arrived.

The page shows the provider, the model, one cell for each answer, **Answer 5 of 12** and the time so far. Questions go out one at a time. The sidebar and the shortcuts wait until the run ends, except F1 for this manual. You can minimize the window.

**Stop after request** ends the run. It does not interrupt the request that is under way, nor the retries of that question. That request may still finish and can cost money. The answers so far are saved as a **Partial** snapshot. The rest get the status **Cancelled**. The message says **Stopped. An in-flight request may still complete.**

Closing the window does the same. Modelshot stays open until the answers are saved. Then close it again.

A run also ends early by itself:

- after three identical failures in a row
- when the provider rejects the key, or a reply contains it
- when the provider asks for a pause of more than 30 seconds, or longer than your timeout
- at the limit from [Max requests](#max-requests) or [Stop after reported USD](#stop-after-reported-usd)

In each case the snapshot is saved, and every question without an answer has a status that says why. See [Response statuses](#response-statuses).

When the run ends, the result opens. After a recheck, the comparison with the earlier snapshot opens. If not one answer arrived in full, a red message says **No completed requests. Evidence saved in Snapshots. Check endpoint, credentials and response statuses.** See [Requests fail](#requests-fail).

With a cloud provider or a local server, each answer is written to a file at once. If the computer loses power, you can recover the answers up to that point. See [Interrupted, damaged and duplicate files](#interrupted-damaged-and-duplicate-files).

A run of a schedule works in the background instead. See [Active schedule](#active-schedule).

## Repeat and schedule

### Recheck

Asks the questions of an earlier snapshot again and compares the answers. This is how you find out whether a model still answers as it did before.

1. Open a snapshot and choose **Recheck** at the top.
2. Check **Model to ask**. Usually you leave it as it is.
3. Go on as with a new snapshot. A cloud provider needs your key and your consent again.
4. When the run ends, the comparison opens. See [Compare two snapshots](#compare-two-snapshots).

The Replay questions are repeated word for word. The Fresh questions are new, and none of them was in the snapshot you repeat. A benchmark with fixed questions repeats all of them.

What the page **Recheck snapshot** shows:

- **Questions to repeat** names the snapshot, with its time and the tags **Partial** and **Simulated**. It is now the [baseline](#baseline) until you choose another or close the application. The baseline you pinned yourself returns at the next start.
- **Model to ask** says **The same model as the baseline.** or **Not the model of the baseline. The result will compare two models.**
- **Change model** lets you ask another model the same questions. Choosing another provider also empties the system prompt, the server address, the reasoning effort and the spending stop. Enter them again if both models should have them.
- **Advanced settings** starts with the settings of the earlier snapshot, including its system prompt. Its limits return on the review page, including a small one from a test. Leave everything as it is if you want to see changes in the model and not in the settings. **Fresh seed** chooses the new questions. See [Seed](#seed).
- **Review questions** shows the questions, as on the form for a new snapshot.

You cannot change the benchmark, the extra tasks, the difficulty or the number of attempts here. The two snapshots could not be compared then.

**Start new instead** leaves the recheck, and so does any other page in the sidebar. Changes you made here are lost. Your own form for a new snapshot is as you left it.

If you choose **Recheck** in a comparison, it repeats the **Latest** snapshot, not the baseline. To measure against the same baseline each time, open that snapshot and recheck it there.

**A simulation cannot be compared with a real run.** appears if you mix the two. You can still run it, but you get no comparison.

A snapshot from [Manual import](#manual-import) gives you a new answer sheet instead of a run. Files from the first version of Modelshot cannot be rechecked.

One recheck with a lower score is not proof that the model changed. See [Before you conclude](#before-you-conclude).

### Schedule

Repeats one snapshot at fixed times, for example once a day for a week. It works only while Modelshot stays open.

A schedule is useful for a model that you depend on, because a change shows up without you having to remember. Open **Schedule** in the sidebar, or press Ctrl and 3.

If there is no baseline, the page says **Choose a baseline first**. Use **Choose baseline…** to select a file, or pin a snapshot in **Snapshots**. See [Baseline](#baseline).

Then fill in **Schedule rechecks** from top to bottom:

- **Questions to repeat** shows the baseline. **Choose baseline…** selects another one.
- **Model to ask** and **Change model** work as in a [recheck](#recheck).
- **Timing** has three options: [Interval](#interval), [Number of runs](#number-of-runs) and [First run](#first-run).
- **Advanced settings** holds the settings of the requests, for cloud providers and local servers. They start with those of the baseline.
- **Benchmark details** shows the questions for a simulation or your own benchmark. In other cases it is on the review page.

The panel counts the questions and shows the plan, for example **7 runs, one every day** and **First run in 1 day, last one in 7 days.** Choose **Review schedule**, check the amounts for all runs together, and choose **Start schedule**. For a cloud provider, one consent and one key cover the whole schedule. If you open another page before the start, the model and the settings return to those of the baseline.

Each run repeats the Replay questions and draws new Fresh ones. It is saved like any other snapshot. Your baseline stays the same, so you can compare every run with it.

Messages that can stop you:

- **Manual imports cannot run on a schedule. Choose another provider.**
- **Choose a provider of the same kind as the baseline.** A simulated baseline needs a simulation, and a real one needs a real model.
- **Correct the interval to continue.**

A schedule does not survive closing the application. Modelshot installs nothing that runs in the background and does not start by itself. It also does not keep the computer awake. Turn off automatic sleep if a run has to be on time.

For repeats without the window, the command line has a similar command. See [Capture and repeat commands](#capture-and-repeat-commands).

### Interval

The time from the start of one scheduled run to the start of the next. Shorter intervals find a change sooner and send more requests.

The option is called **Every**. Choose **Hour**, **6 hours**, **Day** or **Week**, or type your own in the field beside them. Type a whole number and one letter, without a space:

- `s` for seconds
- `m` for minutes
- `h` for hours
- `d` for days
- `w` for weeks

For example, `30m` is every 30 minutes and `2d` is every other day. `1.5h` does not work, but `90m` does.

A day is a good start for a paid model. A run every hour sends 24 times as many requests.

If a run takes longer than the interval, the missed times are skipped. The next run starts at the next regular time. Two runs never overlap.

A wrong entry shows **Enter an interval between 1 second and 365 days, such as 30m.**

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| `24h` | 1 second to 365 days | No | No |

### Number of runs

How many times the schedule takes a snapshot before it ends. All of them together decide the largest number of requests you can be charged for.

The option is called **Runs**. The first run counts, also with **Start now**. The panel draws a dot for each run, up to 12, and a number such as **+18** for the rest.

With **Every** on **Day** and 7 runs, the schedule lasts a week. With **Quick**, that is 7 times 12, so 84 requests at most without retries. The review page shows this total before you start.

Every schedule has an end. To go on after the last run, start another one.

A few runs already help you. They show how much the score moves while nothing has changed. Without that, you cannot judge a later drop.

After the last run, the message **Run limit reached.** appears. It is red if that run has answers without a grade, and then you should read its [statuses](#response-statuses).

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| 7 | 1 to 100,000 | No | No |

### First run

Decides whether the schedule begins at once or waits for one interval. The first run counts toward the number of runs either way.

- With **Start now** ticked, the first run begins as soon as you choose **Start schedule**. Use it if the baseline is old, or to see at once whether the connection works.
- Without it, the first run begins after one interval. With **Every** on **Day**, that is the same time tomorrow. Use it if you took the baseline a moment ago.

The panel shows the effect. With 7 runs, one every day, it says **First run now, last one in 6 days.** or **First run in 1 day, last one in 7 days.**

You cannot type a time of day. To run every morning at nine, start the schedule at nine.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Off | On or off | No | No |

### Active schedule

Shows when the next scheduled run starts and how many are done. You can work on any other page in the meantime, as long as Modelshot stays open.

While a schedule is set, the sidebar shows **Active** beside **Schedule**, and the page has the tag **Running**. It shows:

- **Next run**, for example **in 5 h 59 min**, or **Starting** for as long as a run is under way
- a row of dots for the first 12 runs, filled for those that have started
- the count, for example **2 of 7 runs started, one every 24h**
- **Model**, which is the provider and the model
- **Compared with**, which is the most recent run, or the baseline before the first one
- **Spending stop**, which is the amount left, if you set [Stop after reported USD](#stop-after-reported-usd)

Results go to **Snapshots** and do not change the page you are on.

During a run, a line above every page says **Scheduled recheck, answer 4 of 12**. **Stop after request** in that line ends the current run and also the whole schedule.

**Stop schedule** ends it at any time. If a run is under way, it ends after the current request, and its answers are saved. To change anything in a schedule, stop it and start a new one. There can be only one at a time.

You can take other snapshots between two runs. If one is still going when a scheduled run is due, the scheduled run waits. If you start one during a scheduled run, you only read **A run is already in progress.** If you stop a run of your own, or it breaks off before a snapshot is saved, the schedule ends too.

Closing the application ends the schedule. If no run is under way, it closes without asking.

The schedule also ends by itself, with a message above the page or in the lower right corner:

- **Run limit reached.** All runs are done.
- **Provider-reported spending reached the session stop threshold.** The amount in US dollars is used up.
- **Spending is incomplete or linked upstream. Stopped before another run.** A charge was missing, or another account pays a part.
- **Capture failed or stopped early. Check response statuses and the endpoint before restarting.** Some questions were not sent.
- **No completed requests. Evidence saved in Snapshots. Check endpoint, credentials and response statuses.** The whole run failed.

After the last two, open the newest snapshot and read its statuses. See [Requests fail](#requests-fail).

## Read the results

### Results page

Shows the scores of one snapshot, or of two side by side, and leads to every single answer. Start here to see what a run found.

A [snapshot](#words-used-in-the-app) is the saved record of one run. This page opens when a run you started ends, or when you open a snapshot. If it says **No snapshot is open**, choose **Show snapshots** and pick one.

At the top of the page:

- The model name, the provider and the time. The time is in UTC, so it can differ from your clock. Rest the pointer on the name to see all of it.
- **Simulated** marks scripted answers, and **Partial** marks missing or ungraded ones. See [Simulated and partial tags](#simulated-and-partial-tags).
- **Recheck** makes this snapshot the baseline and opens the form to ask the same questions again. See [Recheck](#recheck).
- **Export report** saves the result as one file. See [Export a report](#export-a-report).
- The bookmark sign pins this snapshot as the [baseline](#baseline). On the baseline itself, choosing it changes nothing. You remove the pin on the [Snapshots page](#snapshots-page).
- **This snapshot** and **Compare** change between one and two snapshots. See [Compare two snapshots](#compare-two-snapshots).

Below that are three tabs. Press `1`, `2` or `3` to change between them while you are not typing.

- **Overview** holds the main finding, the scores and a map of all answers.
- **Answers** holds the evidence. The number beside it counts all answers, or the changed ones in a comparison. See [Answers](#answers).
- **Details** holds the recorded facts and settings. In a comparison it is called **Analysis** and holds the numbers of each task group.

The first line of **Overview** is the finding, for example **3 of 12 answers fell below full credit** or **All 12 answers earned full credit**. Full credit means every point. **No answer has a score yet** means that nothing is graded. The button beside it, such as **Read 3 answers** or **See 2 ungraded answers**, opens those to read first.

Below stand the two scores, [Replay](#replay-score) and [Fresh](#fresh-score), then **This run** and the [answer map](#answer-map).

**This run** names the **Benchmark**, the number of **Questions** and the **Spending**. Simulated runs say **None, simulated**. Only OpenRouter reports what a request cost. With any other provider you read **Exact spending unavailable**. For a cloud provider this does not mean that the run was free, so look at your account there.

In a comparison, [How sure is this?](#how-sure-a-comparison-is) stands in place of **This run**, and the page adds [Before you conclude](#before-you-conclude). **Recheck** and the bookmark then use the latest snapshot.

A snapshot from the first version of Modelshot has no tabs. It shows its answers and its **Record** on one page. You can read and export it, but not recheck it.

### Compare two snapshots

Shows which answers changed between two snapshots of the same benchmark. One is the baseline, which is the earlier reference, and the other is the latest.

The surest way is a [recheck](#recheck). It repeats the Replay questions word for word and adds new Fresh ones. The comparison opens when the run ends. If no request completed, you see the new snapshot alone.

To compare snapshots you already have:

1. Choose **Compare** on the [Snapshots page](#snapshots-page), or the **Compare** switch on an open result.
2. Under **Baseline**, open the list and pick the earlier snapshot. This also pins it as the baseline.
3. Under **Latest**, pick the later one.

A field reads **Select a saved snapshot** while nothing is chosen, and an empty list says **No saved snapshots yet.**

Once there is a baseline, the sign **Compare with the baseline** on any other row of the Snapshots page opens the pair at once.

The folder buttons, **Choose baseline file…** and **Choose latest file…**, open a file from another place. As a baseline it stays pinned only until you close the application. To change either snapshot later, choose the model name at the top of the comparison.

The first line counts the repeated questions, for example **2 of 6 Replay questions scored lower**. If any question scored lower, this line names those, even when others scored higher. The next line gives the rest, and the button opens the changed answers. **No comparable Replay scores** means that no repeated question has a grade in both. An amber line warns you: **Both selections are the same snapshot.** or **Partial coverage. Missing answers may bias the comparison.**

You may compare different models and settings, but the questions must be the same and asked in the same way. If they are not, you read **These snapshots cannot be paired, because they did not ask the same questions in the same way.** A table then marks each part as **Same** or **Differs**:

| Part | What has to match |
| --- | --- |
| **Answers** | Both simulated or both real. |
| **Benchmark** | Size, level, extra tasks, benchmark file and generator. |
| **Replay seed** | The number that chose the repeated questions. |
| **Attempts** | How often each question was asked. |
| **Grader** | The version of the grading rules. |

The generator is the part of Modelshot that writes the built-in questions. Two texts under **Benchmark** can look alike and still differ, for example in the extra tasks.

You cannot repair a mismatch in saved files. Open one of the two and choose **Recheck**. See [Two snapshots cannot be compared](#two-snapshots-cannot-be-compared).

Two snapshots of the first version cannot be shown side by side. Choose **Export report** to compare them in a file.

### Replay score

The average score on the questions that every recheck repeats word for word. It is the score to compare over time, because each answer has an earlier answer to the identical question.

The score is made like this:

- An answer earns a share of its points. With 3 of 4 points it earns 75%.
- A question asked several times earns the average of its graded attempts.
- The score is the average of all questions that have a grade. Every question counts the same.

A dash in place of the score means that no answer has a grade.

In a comparison you also see:

- the change in percentage points, written **pp**, with a plus or a minus sign. From 100.0% to 64.0% it is minus 36.0 pp.
- a sign: an arrow down for lower, an arrow up for higher, an equals sign for no change.
- the earlier score, such as **Was 100.0%**, and a bar from 0 to 100% with a mark at that score. The part that was lost is tinted red, and a gained part is green.

A comparison counts only answers that were graded in both runs by the same method. So a score can differ from the one that the snapshot shows alone.

A small benchmark moves in big steps. With six Replay questions, one lost question is about 17 points. Read [How sure a comparison is](#how-sure-a-comparison-is) before you trust a difference.

### Fresh score

The average score on new questions of the same kind, chosen anew for each run. It shows whether a result also holds on questions that were not in the earlier snapshot.

Fresh questions follow the same patterns as the repeated ones, with other numbers and words. In a benchmark from a file they are other versions of its problems. The score is made like the [Replay score](#replay-score).

Read the two scores together. If both fall, the drop is not limited to the repeated questions. If only one falls, the cause may lie in a few particular questions, so read those answers first.

The Fresh questions of two runs are normally different, so no answer has a partner to compare with. A comparison works with groups of the same category, skill and level instead, and gives larger groups more weight. It leaves out a group that has no graded answer on one side, or that was graded by different methods.

What to expect:

- There is no exact test for Fresh, and the range of uncertainty is often missing. It needs at least 12 graded questions on each side and two in each group. **Quick** never has that many, and **Standard** only with one fixed [level](#difficulty). A graded [extra task](#extra-tasks) removes the range in every size, because it is a group of one.
- If the two snapshots happen to share some Fresh questions, the values describe the runs and nothing more.
- A [fixed benchmark](#fixed-or-rotating) has no Fresh questions, so this score is absent.

Without extra tasks, **Quick** has 6 Fresh questions, **Standard** has 25 and **Thorough** has 50. See [Benchmark size](#benchmark-size).

### Graded coverage

How many of the planned answers have a grade. Answers without one are left out of the score and never count as wrong, so a high score with low coverage can mislead you.

The text under each score reads like this:

| Text | Meaning |
| --- | --- |
| **25/25 graded** | Every planned answer has a grade. |
| **25/25 graded, 1 format-only miss** | One of them has the right content in the wrong form. |
| **Partial, 5/6 graded** | One of six has no grade. |
| **6/6 graded in each run** | In a comparison: both have the same numbers. |
| **6/6 graded before, 4/6 after** | The latest snapshot lacks two grades. |

The numbers count answers. A question with three attempts counts three times. A warning sign and amber text mean that at least one grade is missing.

An example: 12 answers were planned, 8 are right and 4 never arrived. The score says 100%. With all 12 answers it could have been anything from 67% to 100%.

An answer has no grade for one of three reasons:

- It did not arrive, or not in full. See [Response statuses](#response-statuses).
- It is a written answer that nobody has judged yet. See [Review an answer](#review-an-answer).
- It is a program that was not run, or that ran too long. See [Code execution](#code-execution).

Missing answers are not asked again later. Fix the cause and take a new snapshot. Partial snapshots are left out of the [score history](#score-history).

### How sure a comparison is

Shows how often chance alone would split the repeated questions this unevenly between lost and gained. Even a very small number does not prove that the model changed.

Answers vary by chance, even when nothing changed. **How sure is this?** stands with the scores of a comparison and covers Replay only. It is missing if no question has a grade in both runs.

The exact test works like coin tosses. It takes every answer that moved between full credit and less, and tosses a fair coin for each one: lost or gained. How often is the split at least this uneven, in either direction? For nine lost and none gained you read 0.39% of the time (p = 0.0039). For two lost and none gained it is 50%. The dot on the scale is p.

| Verdict | Meaning |
| --- | --- |
| **Unlikely if nothing changed** | p is 5% or less, left of the dashed **5% threshold**. |
| **Inconclusive** | Chance alone does this too often to rule it out. |
| **Nothing to test** | No answer moved between full credit and less. |
| **No exact test** | The questions were asked several times each. |

The smallest splits that pass are 6 to 0, 8 to 1 and 10 to 2. With six Replay questions, all six would have to move the same way. Take **Standard** or **Thorough** if smaller changes matter to you.

The **Exploratory 95% interval** shows how far the average change depends on which questions were asked. Modelshot picks the same number of questions at random 4,000 times, so some occur twice and some not at all. The interval holds the middle 95% of the changes it finds. If all of it lies below zero, nearly all picks show a drop. If it includes zero, the direction is open. **No 95% interval** gives the reason: fewer than 12 compared questions, or changes that hardly vary.

After **Unlikely if nothing changed** you may say that chance alone would rarely give this split. You may not conclude:

- That the model was changed. Settings, a busy service or the route of a request can move answers too.
- That p is the chance that nothing changed.
- That the change is large, or that it will last.

**Inconclusive** does not mean that nothing changed. The benchmark may be too small to show it.

Questions of one kind can fail together, so the result can look more certain than it is. And if you compare often, up to one in 20 comparisons passes the line although nothing changed.

The test ignores moves between partial scores, such as 75% to 50%. The interval counts them, so the two can disagree.

### Answer map

Every answer as one small sign, grouped by category. One look shows where answers lost points or changed, and choosing a sign opens the answer behind it.

The card is called **Every answer**. Each row is a category, and each column is **Replay** or **Fresh**. The score stands before the signs, in a comparison the earlier and the later one. There a solid sign differs from the baseline.

| Sign | Look | Meaning |
| --- | --- | --- |
| **Scored lower** | Solid red, arrow down | Fewer points than in the baseline. |
| **Scored higher** | Solid green, arrow up | More points than in the baseline. |
| **Lost its grade** | Solid amber, dash | Graded in the baseline, not graded now. |
| **Newly graded** | Solid gray, plus | Not graded in the baseline, graded now. |
| **Full credit** | Pale green, check mark | Every point. |
| **Below full credit** | Pale red, cross | At least one point lost. |
| **Format-only** | Red outline, lines of text | Right content in the wrong form. It still loses points. |
| **Ungraded** | Dashed amber outline, dash | No score. It does not count as wrong. |
| **Unchanged score** | Gray, equals sign | Stands beside a score, never in the map. |

With many answers the signs shrink and lose their icons. Then a triangle pointing down scored lower, one pointing up scored higher, a filled circle lost its grade and a ring is newly graded. A pale square has full credit, and one with an outline is below it. An outline with a line inside is format-only, and a dashed one is ungraded.

The line above the map explains the signs that occur and counts them, for example **2 scored lower** or **2 lost their grade**. Format-only is called **right content, wrong format** there.

Rest the pointer on a sign to read the question ID, the skill and the score. Choose it to read the answer. With the keyboard, press Tab until a sign in the map is outlined, move with the arrow keys and press Enter.

In a comparison:

- A Replay answer with the same score as before has a pale or outlined sign, which shows that score. It still counts as changed if the grading method is another one.
- The Fresh column shows the **latest run** only. A Fresh sign opens under **This snapshot**, because it has no earlier answer.
- The map counts answers, while the first line of the page counts questions. The numbers differ when questions have several attempts, or when an answer was graded by another method than before.

### Before you conclude

The cautions that apply to this comparison. Read them before you say that a model got better or worse, because a lower score has many possible causes.

The list stands beside the answer map, or below it in a narrow window. It names what Modelshot found in these two files, such as simulated data, excluded answers or Fresh questions that were in both runs. [Limits of a comparison](#limits-of-a-comparison) explains each line.

One caution is always there: **One comparison cannot establish a lasting change in a model. Recheck again to see whether it holds.**

If settings differ, a line such as **2 settings differ between the two runs.** follows. **See which** opens the **Analysis** tab, where they are listed under **Settings that differ**.

A good order to check a drop:

1. Look at the [coverage](#graded-coverage). Missing answers can move a score.
2. Look at the settings that differ. A lower output limit can cut answers off.
3. Read the changed answers. The right content in a new form is not the same as a wrong answer.
4. Read [how sure](#how-sure-a-comparison-is) the difference is.
5. See whether [Fresh](#fresh-score) moved the same way.
6. Recheck at another time.

Then say what you saw, not why it happened. "Nine of 25 repeated questions scored lower on this date with these settings" is what the files show. "The model was made worse" is not.

### Answers

The list of answers at the left, with the one you are reading at the right. Filters and a search shorten the list, and the arrow keys take you from answer to answer.

The filters stand under the search field, each with its number of answers:

| Filter | Shows |
| --- | --- |
| **Changed** | Only in a comparison: another score, a grade gained or lost, or another grading method. |
| **Below full credit** | Answers that lost at least one point. |
| **Ungraded** | Answers without a score. |
| **All** | Every answer. |

**Below full credit** and **Ungraded** appear only when there are such answers. The list opens with the first filter in this table that has any.

A comparison lists only Replay answers, because Fresh questions differ between runs. To read the Fresh answers, choose **This snapshot**.

**Search answers** looks at question IDs, categories and skills, not at the text of an answer. What you typed stays until you delete it or open another snapshot. If an answer you expect is not in the list, look at this field first. When nothing fits, you read **No matching answers** and can choose **Clear search**.

Each row shows the sign, the skill, the score or **No grade**, and the question ID. The ID is followed by the attempt, such as **attempt 2**, if questions were asked several times. A small note says what is special: the old score, such as **was 100.0%**, **Newly ungraded**, **Newly graded**, **Grading method changed**, **Format-only**, **Ungraded** or a [response status](#response-statuses).

To move through the list:

- Press the down arrow or J for the next answer, and the up arrow or K for the previous one. While you type in the search field, only the arrows do this.
- Or use the two arrow buttons above the evidence, **Next answer** and **Previous answer**. **3 of 12** beside them is your place in the list.

Drag the line between the list and the evidence to give one of them more room. A double click on the line restores the first width. With the keyboard, press Tab until the line is marked, then the left or right arrow.

### Evidence for one answer

The question, the expected answer, what the model wrote and the reason for every lost point. Read this before you trust a score, because it shows what the number is made of.

The first lines name the skill, the category, the question ID and, if there are several, the attempt. Below them:

- **Question** is the text that the model was asked.
- **Expected answer** is the known right answer. The model never received it. Gray text below explains it.
- **Model response** is what came back, exactly as recorded. **Empty text** means that it had no characters.
- **Why this score** lists each rule with its points, such as **1/1 Exact answer**. For a lost point it also shows what was expected and what was found.

Beside **Why this score** stands who graded: **Automatic check**, **Human review** or **AI judge**. See [How answers are graded](#how-answers-are-graded).

In a comparison, **Before** and **After** stand side by side with their scores, or one below the other if there is little room. Tinted text differs between them. The tint does not affect the score. If nothing differs, you read **Both responses are identical, character by character.**

Each text has a button that copies all of it. A long text is shortened until you choose **Show all 40 lines** or **Show the whole text**. **Show less** folds it again.

If nothing came back, you read **No response** and the [status](#response-statuses). An answer that was cut off or not confirmed is shown, but **No score** says that it is left out. For a complete answer, **No score** gives one of these reasons:

| Message | Meaning |
| --- | --- |
| **Awaiting a human or AI rubric review.** | A written answer needs a [review](#review-an-answer). |
| **No safe execution backend. See sandbox diagnostics.** | The program was not run. See [Code execution](#code-execution). |
| **Sandbox deadline exceeded. No correctness score.** | The program took too long. |

Some parts are folded. Choose a line to open it:

- **28 more criteria lost points** and **3 criteria earned full points** shorten a long list of rules.
- **Response metadata** has the status, the model name, version and request number that came back, the time in milliseconds, the tokens, earlier failed tries and any reported charge. Tokens are the pieces of text that providers count. **unknown** means that the provider did not say.
- **Tests and diagnostics** has the test cases of a program. Above it stands the simplest case that went wrong, as **Smallest observed failure, scored** or **Smallest observed failure, diagnostic**. Diagnostic cases are extra tests that never change the score.
- **Original and review history** has every earlier grade.
- **Unusable judge responses (grade unchanged)** has replies of an [AI judge](#ai-judge) that could not be used.

**Review answer** lets you [judge it yourself](#review-an-answer).

### Response statuses

Says what happened to a request, and why an answer may have no grade. A request that failed never counts as a wrong answer.

| Status | What happened | What you can do |
| --- | --- | --- |
| **Complete** | The answer arrived in full. | Nothing. If it has no grade, see [Evidence for one answer](#evidence-for-one-answer). |
| **Missing** | The answer sheet had no answer here. | Fill it in and import again. See [Manual import](#manual-import). |
| **Timeout** | The answer took too long. | Raise [Timeout](#timeout). |
| **Rate limited** | You asked more often than the provider allows. | Wait, or raise [Retries](#retries). |
| **Transport error** | The request failed on the way. | Check the network or your local server. |
| **Provider error** | The provider returned an error. | Read its code, such as `HTTP 500`, in **Response metadata**. |
| **Refused** | The provider reported a refusal or a filter. | Read the text, if there is any. |
| **Truncated** | Cut off at the output limit, or at the size the model can handle. | Raise [Output token cap](#output-token-cap). |
| **Over the limit** | Not sent. The run reached a limit you set. | Raise [Max requests](#max-requests) or the [USD limit](#stop-after-reported-usd). |
| **Cancelled** | The run was stopped before this question. | Let the next run finish. |
| **Interrupted** | The run ended before the answer was saved. | Run it again. |
| **Not sent** | Modelshot gave up after earlier failures. | Find the cause in the failed answers before it. |
| **Discarded** | The reply contained your API key and was not kept. | Check the server and the system prompt. Consider a new key. |
| **Unconfirmed** | A local server did not say that the answer was complete. | Read the text. It is kept, but not graded. |
| **Invalid response** | The reply had no usable text, or was longer than 32 KiB, about 32,000 letters. | Check the [address](#server-address) of a local server. |

A USD limit also stops the run after a request whose cost was not reported, or was billed to a linked account. Then a higher limit does not help.

The evidence, **Response metadata** and [Record](#record) use a longer name for four of them: **Skipped by request or spending limit**, **Not sent after endpoint or credential failure**, **Credential echo blocked (response discarded)** and **Unknown finish reason (completion unconfirmed)**.

Modelshot gives up after a rejected key, a discarded reply or three equal failures in a row. It also gives up when the provider asks for a wait of more than 30 seconds, or more than your timeout. The remaining questions become **Not sent**, also when the cause was a rate limit.

> A request that failed may still have been billed. This applies to **Timeout** and **Interrupted** above all.

A status in a saved file cannot be changed. Fix the cause, then recheck or take a new snapshot. [Requests fail](#requests-fail) goes through the causes in detail.

### How answers are graded

Fixed rules check most answers, so the same answer always gets the same score. Only written answers need a person or another model to judge them.

Each question has one of these rules:

| Rule | Points | What earns them |
| --- | --- | --- |
| Exact match | 1 | The same characters as the expected answer. An extra space or word loses the point. |
| JSON fields | 1 for the form, 1 per field | Exactly the fields that were asked for, each with the right value. |
| BBEH v1 | 1 | The final answer in the text is right. Capitals and some formatting do not matter. |
| Written review | 1 per criterion | A person or a judge says that it passed. |
| Rust submission | 31 | The program runs, and each of 30 test cases is right. |

JSON is a strict way to write named values, such as `{"total": 7}`. BBEH is a public collection of hard questions, see [Public example](#public-example). Rust is a programming language. A program that cannot be built, or that stops with an error, earns nothing. A program that was not run has no grade.

**No score** in place of the points means that there was nothing to grade, or that nobody has judged it yet. Such an answer is left out of the average. See [Graded coverage](#graded-coverage).

In the built-in benchmark, the JSON and policy questions use JSON fields, and the others need an exact match. Repairs of code, written answers and programs come only with [extra tasks](#extra-tasks). The score of an answer is its points divided by the points available.

An answer can hold the right content and still lose points for its form, for example a right number between code marks. The points stay lost, because the question asked for that form. For an exact match and for JSON fields, a line under **Why this score** keeps the two apart, such as **Content match · Format mismatch**, and gives the reason:

- **match** or **mismatch** after **Content** says whether the substance was right.
- After **Format** it says whether the form was right.
- **unverified** means that this check could not tell.

Modelshot marks an answer as **Format-only** when it can tell that the content is right. It recognizes only simple cases. If the model wrapped a right answer in sentences, the line can say **unverified**, and only you can see it.

A [review](#review-an-answer) takes the place of the automatic grade. The original stays in the file.

### Review an answer

Judge one answer yourself and record why. Use it for written answers, which have no automatic score, or when you disagree with an automatic grade.

1. Open the snapshot, choose **This snapshot**, then **Answers**, and pick the answer.
2. Choose **Review answer**. The button is there only for answers with the status **Complete**. In a wide window the form shows the question and the answer beside it.
3. Type your name or initials under **Reviewer name**.
4. For each criterion choose **Passed** or **Did not pass**. **Did not pass** is selected at first.
5. Write your reason in the field **Supporting evidence, required**, for example the sentence that decided it.
6. Choose **Save review**.

A written question has its own criteria, worth one point each. Any other question has only one: **Does the answer fully satisfy the task, including its response format?** Your verdict then gives full credit or none.

Saving creates a new snapshot and opens it. The snapshot you started from stays as it was, and the original grade stays with the answer under **Original and review history**. One review covers one answer. To judge several, go on in the new snapshot. **Cancel** or Escape closes the form and discards what you typed.

> Your name and your reasons are saved in the snapshot and appear in full reports.

Two messages can stop you: **Enter a reviewer name (up to 256 bytes).** and **Add evidence to criterion 1 (up to 2048 bytes).** A byte is about one letter.

A comparison pairs only answers that were graded by the same method. If you review an answer in one snapshot, review the same answer in the other. Snapshots with a review are left out of the [score history](#score-history).

### Record

The basic facts of one snapshot: who answered, when, how much was asked and what is known about the cost. It is the first part of the Details tab.

| Line | Meaning |
| --- | --- |
| **Provider** | The service or program that was asked. |
| **Captured** | When the snapshot was made, in UTC. |
| **Responses** | How many answers have each [status](#response-statuses). |
| **Design** | The questions per track and level, and the planned answers. |
| **Spending** | The cost, as far as it was reported. |
| **Billing** | What this provider does and does not report. |
| **Kind** | How the snapshot came about. |
| **Integrity** | Whether the content matches its checksum. |
| **File** | Where the file is. |

**Design** calls questions tasks. In **6 Replay (2/2/2)**, the three numbers are the questions at level 1, 2 and 3. **Fresh N/A · fixed collection** means that the benchmark has no Fresh questions.

**Spending** says **Exact spending unavailable** if nothing was reported. Only OpenRouter reports what a request cost. The amount can be a partial sum. **total unavailable** means that some attempts had no reported charge, or that a linked account may bill separately. For a simulated run it says **None. Simulated answers are never billed.**

**Kind** is one of these:

- **Baseline**: a first snapshot. It does not have to be the one you pinned.
- **Recheck**: a repeat of an earlier snapshot.
- **Review**: an answer was judged by a person or a model.
- **Regrade**: the saved answers were graded again.
- **Failed judgment**: an AI judge gave no usable verdict.
- **Recovery**: saved from an interrupted run.
- **Demo**: written by the first version of Modelshot.

**SHA-256 verified** means that the content fits the checksum stored with it, so the file was not damaged or changed by accident. It does not prove who wrote the file, or that the answers are real. Someone who alters a file on purpose can compute a new checksum.

The **Overview** tab shows a short form of this under **This run**, with the name of the **Benchmark** and the number of **Questions**. Below the list, **Regrade offline** checks the scores again. See [Regrade offline](#regrade-offline).

### Regrade offline

Grades the saved answers again on this computer and compares the result with the saved scores. It sends nothing and costs nothing.

The button is in **Details**, under [Record](#record). Expect this message: **Offline regrade verified every recorded score. No changes to save.** It means that every automatic score follows from the saved answer and the rules.

A new snapshot is saved only if a score changes. This should not happen, because Modelshot makes the same check each time it opens a file and refuses a file with other scores.

Regrading does not:

- ask the model again.
- run a saved program again. It uses the output that was recorded.
- change a [review](#review-an-answer) or ask an [AI judge](#ai-judge).

To get a grade for an answer that has none, see [Response statuses](#response-statuses) and [Review an answer](#review-an-answer). Regrading cannot supply it.

The command `modelshot regrade` does the same, but always writes a new file. See [Grading and review commands](#grading-and-review-commands).

### AI judge

A second model that grades written answers. The application shows its verdicts and their cost, but only a typed command can start a judge.

The section appears in **Details** only if a judge was used. It has these lines:

- **Judge** is the provider of the judge. The model name is with the answer, under **Original and review history**.
- **Responses** counts its replies, and how many came **without a usable verdict**.
- **Spending** is the reported cost, as **Reported USD** and the amount. **(partial)** means that some of it is unknown. **Exact judge spending unavailable** means that nothing was reported.
- **Billing** says what this provider does and does not report.

This money is separate from the spending of the model you test. A judged snapshot also contains the earlier judge costs of the one it was made from, so do not add up the amounts of both.

The command judges one written answer at a time:

```sh
modelshot judge FILE --task replay-007 \
    --provider ollama --model NAME
```

`FILE` is the snapshot, and `replay-007` is the question ID from the list in [Answers](#answers). The judge receives the question, the expected answer, the criteria and the answer. A hosted provider also needs `--allow-remote`. The result is a new snapshot. See [Grading and review commands](#grading-and-review-commands).

> A hosted judge receives your question and its expected answer, and its provider can bill you for each request.

The verdict is the opinion of another model. It can be wrong, and words in the answer can mislead it. Read some of its reasons yourself. They stand under **Why this score**, marked **AI judge**.

If the reply of the judge cannot be used, the old grade stays and the command ends with an error. The reply is still saved with the answer, under **Unusable judge responses (grade unchanged)**.

### Scores by skill

The score of every kind of question in one snapshot. It shows whether the lost points gather in one skill or are spread over all of them.

It is part of the **Details** tab. A comparison shows [Changes by task group](#changes-by-task-group) in its place.

| Column | Meaning |
| --- | --- |
| **Skill** | The category and the skill, such as Reasoning / Precedence. |
| **Track** | **Replay** or **Fresh**. |
| **Score** | The average of the graded questions. A dash means none. |
| **Graded** | Graded and planned answers. Amber if some are missing. |
| **Range within task** | Only with several attempts: how much the scores of one question differ. |

After the count you can read **1 format-only miss**: right content in the wrong form.

For the range, Modelshot takes the highest minus the lowest score of each question and averages these differences. At 0.0% every repeated question got the same score each time. A high range means that single answers of this model say little. A dash means that no question has two graded answers.

With **Quick**, every row holds a single question. A low or a full score there is one answer, not a skill. The note **Extreme scores may limit sensitivity.** below the table means that a score of 100% cannot show an improvement, and one of 0% no decline.

Two notes can appear under a skill with at least 12 questions in one track, all graded:

- **Possible ceiling · all perfect**: the questions may be too easy to show an improvement.
- **Possible floor · all zero**: the questions may be too hard to show a decline.

The built-in benchmark has fewer questions per skill, so you meet these notes only with a benchmark from a file. Harder or easier problems in that file can then show more. Simulated runs never get them.

### Model and configuration

What you asked for, which model the provider says answered, and the settings sent with every request. Look here when two runs differ and you want to know why.

| Line | Meaning |
| --- | --- |
| **Requested** | The [model identifier](#model-identifier) you typed. |
| **Subject** | What was tested: **API**, **Local model**, **Simulation**, **Consumer application**, **Agent** or **Unknown**. |
| **Returned**, **Version**, **Host** | What the provider said about the model that answered. |
| **Fingerprint** | A code some providers send for their current setup. |
| **Local digest** | The checksum of a model file in Ollama. |
| **Endpoint** | The [address](#server-address) of a local server, if you set one. |
| **Limits** | [Timeout](#timeout), [retries](#retries) and [request limit](#max-requests). |
| **Budget** | The [reported USD](#stop-after-reported-usd) after which the run stops. |
| **Temperature**, **Top-p**, **Reasoning effort** | The settings you chose. |
| **Output limit**, **System prompt** | The longest answer you allowed, and your text ahead of every question. |
| **Tools** | Whether the model could use other programs. Modelshot itself never allows it. |
| **Latency** | The time per answer in milliseconds. |
| **Retries used** | Requests that had to be repeated. |
| **Input tokens**, **Output tokens**, **Reasoning tokens** | The pieces of text the provider counted, and in how many responses. |
| **Not reported** | Everything else that nobody stated. |
| **Attempts**, **Seeds** | How often each question was asked, and the numbers that chose the questions. |

If answers came from several versions or hosts, their lines repeat.

In **Latency**, half of the answers took at most the **median**, and 95 of 100 took at most **p95**. The time includes retries and the pauses between them.

The settings have sections of their own: [Temperature](#temperature), [Top p](#top-p), [Output token cap](#output-token-cap), [Reasoning effort](#reasoning-effort), [System prompt](#system-prompt) and [Seed](#seed).

**Not reported** does not mean zero or off. For a setting it means that you left it empty and the provider decided. For a name or a version it means that the provider said nothing. An empty system prompt is not listed at all.

A benchmark from a file adds **Benchmark**, and if the file has them **Author**, **License**, **Source**, **Selection** and **SHA-256**. The first four of these are statements of its author. **SHA-256** is a checksum of the file's content, which Modelshot checks.

In a comparison, the **Analysis** tab names the differences under **Settings that differ**. See [Limits of a comparison](#limits-of-a-comparison).

A provider can keep the name of a model and change what is behind it. An equal name, version or fingerprint does not prove that the same model answered.

### Changes by task group

The scores before and after for every category, with each change drawn on one scale. It shows which kinds of questions a difference comes from.

It is the main part of the **Analysis** tab in a comparison. **Replay, all** and **Fresh, all** cover the whole benchmark, and the categories stand below each.

| Column | Meaning |
| --- | --- |
| **Before**, **After** | The two scores. Small numbers are graded and planned answers, amber if some are missing. |
| **Change** | The difference in percentage points. |
| The chart | A point at the change. A bar shows the 95% interval. |
| **Exact test** | p for Replay. A category also has **Holm** below it. |

A point is red for lower, green for higher and gray for no change. A hollow point has no interval. The usual reasons are too few questions, answers that hardly differ, or Fresh questions that were in both runs. Rest the pointer on a row to read the reason.

The exact test and the interval are explained in [How sure a comparison is](#how-sure-a-comparison-is). A dash means that there is no test. This is so for all of Fresh, and for questions that were asked several times.

With several categories, one of them can pass the 5% line by luck. **Holm** is p after a correction for that. It is never smaller than p. For a category, read **Holm**. For **Replay, all**, read p.

An example from a simulated run with **Standard**: **Replay, all** fell by 36.0 pp with p = 0.0039. Programming lost all five of its questions, which gives p = 0.0625 and Holm 0.3125. So the overall drop would be rare by chance, but five questions are too few to be sure about programming alone.

Pick your question before you look. If you search many rows for the largest change, luck alone will often show you one.

### Limits of a comparison

Lists what can make this comparison misleading, as found in the two files. Each line names something to check before you trust the difference.

It is in the **Analysis** tab, below the table or beside it under **How to read this**. First you read how many answers were paired, such as **25/25 Replay attempts paired.**, and why an interval is missing. The usual reasons are too few questions, or answers that hardly vary. The advice **Try the thorough preset** means the size **Thorough**. It does not help with graded [extra tasks](#extra-tasks), because each is a Fresh group of one.

Then **Limits of this comparison** lists what applies:

| Line starts with | What it means for you |
| --- | --- |
| **SIMULATED** | Scripted answers. Nothing here is about a real model. |
| **PARTIAL** | Answers had a grade before and have none now. |
| **Excluded** | The number of answers that could not be compared. |
| **Self-comparison** | You chose the same snapshot twice. |
| **Reversed lineage** | Baseline and latest are the wrong way round. Swap them. |
| **The second run is not a direct child** | The latest was not made as a recheck of exactly this baseline. The questions still match. |
| **Review history is present** | A person or a judge reviewed an answer in one of the files. Look at those answers. |
| **Fresh prompts overlap** | Some new questions were in both runs, so Fresh gets no interval. |
| **Fresh operation counts differ** | The mix of new questions changed. See [Fresh operations](#fresh-operations). |
| **Fresh groups with mixed evaluation methods** | Groups graded in different ways were left out. |
| **Replay and fresh scores diverged further** | The gap between the two scores grew by 5 points or more. |

The last line uses the word contamination. It means that a model has seen the questions before, for example in training. A growing gap alone does not show that.

If groups were left out, you can compare by one grading method with `modelshot compare` and its option `--method`. The application has no such choice.

One more line counts lower scores in which only the form was wrong, for example **3/9 lower-scoring replay attempts have matching content with a format violation.** Read those answers before you call them wrong.

**Settings that differ** lists each setting with its value in both runs, such as `temperature from unset to 0.2`. A changed setting can explain a changed score. A different system prompt, application version or returned model name is only mentioned, without the values. If the provider reports nothing, Modelshot cannot see a change on its side.

**Fresh operations by design level** closes the list. See [Fresh operations](#fresh-operations).

An empty list does not make a comparison safe. The files do not show everything that can differ, such as how busy the service was.

### Fresh operations

Counts how many new questions of each variety the two runs contained. If the mix differs, the Fresh score can move without any change in the model.

An operation is a variety of one kind of question. The integer questions, for example, ask for an equation, a median or a number of pairs. The list stands at the end of the **Analysis** tab under **Fresh operations by design level**, and reads like this:

- **integer-reasoning L1 / median · 1 to 1**

This means: level 1, one such question in the baseline and one in the latest. **L1** to **L3** are the [levels](#difficulty).

What to do with it:

- Equal numbers are normal. A recheck plans the same varieties and changes only the numbers and words in them.
- Different numbers can occur in snapshots from an older version of Modelshot. Then **Fresh operation counts differ within design levels** also stands among the [limits](#limits-of-a-comparison). Trust the Replay score more in that case.

Equal numbers do not prove that both sets were equally hard. The list covers only the built-in questions that have varieties. It is absent for a benchmark from a file.

### Export a report

Saves a snapshot or a comparison as one web page file that anyone can open in a browser without a network. You choose how much private text goes into it.

1. Open the result and choose **Export report**. The button is missing while two snapshots cannot be compared.
2. Choose **Full evidence** or **Aggregate only**.
3. Open **Selected snapshots** to check what goes in.
4. Choose **Export snapshot HTML…** or **Export comparison HTML…**, then a folder and a name. At first it is `modelshot.html` in the folder `exports`.

A confirmation starts with **Saved report to**. An existing file is never replaced. If a report with the suggested name is already there, the save button stays off, and resting the pointer on it shows **A file with the name already exists**. Type another name.

| Choice | What the file holds |
| --- | --- |
| **Full evidence** | Questions, expected answers, responses, settings, cost and reviews. |
| **Aggregate only** | Scores, coverage, number of answers per status, and the cautions of a comparison. |

**Full evidence** is selected at first.

> A full report contains private prompts, responses, settings and review evidence. Read the file yourself before you send it to anyone.

**Aggregate only** leaves out the model, the cost and all texts. The scores remain, and someone who knows the benchmark may still recognize the run.

**Include history** is there with **Full evidence** and is off at first. It adds the scores and dates of earlier complete snapshots with the same benchmark, model and settings, but not their answers. They come from your saved snapshots. The report draws a chart if there are at least two points. Reviewed, regraded, recovered and partial snapshots have no history.

The report is one page with **Overview**, **Metrics** and **Evidence**, and a **Print report** button. Under **Evidence** you can search and filter the answers. **Aggregate only** has no such part. The report loads nothing from the internet, but it needs JavaScript, the program part of a web page. Without it, for example in some previews, you see only a line that asks you to enable it. Save the file and open it in a browser.

A report is for reading. Modelshot cannot open or recheck it, so keep the snapshot too. For a JSON file, use the command `modelshot export`. See [Export and history commands](#export-and-history-commands).

## Benchmarks

A benchmark is a set of questions with known answers. Every snapshot asks one. This chapter shows where to find benchmarks, how to look inside one and how to share one.

To make your own from the first field to the first result, go to [Benchmark editor](#benchmark-editor).

### Benchmarks page

The place for all your question sets. Look inside one, start a snapshot with it, write your own, or open one that somebody sent you. Nothing on this page contacts a model or costs money.

Choose **Benchmarks** in the sidebar, or press Ctrl and 2.

Not sure where to begin? Find your case here:

| You want to | Choose |
| --- | --- |
| Measure a model and write nothing | **Quick**, **Standard** or **Thorough** under **Built in** |
| See what a finished benchmark looks like | **BBEH · Modelshot subset** under **Public example** |
| Write questions about your own work | **New collection** |
| Write questions that also change between snapshots | **New rotating collection** |
| Open a benchmark file from another person | **Import pack…** |
| Use a benchmark you saved earlier | Its row under **Your library** |

If you want your own questions and do not know which button to take, take **New collection**. It needs the least writing. [Fixed or rotating](#fixed-or-rotating) explains the difference.

The page has three lists:

- **Built in**: [questions that Modelshot makes itself](#built-in-benchmarks).
- **Your library**: [benchmarks you saved on this computer](#your-library).
- **Public example**: [published problems that come with the application](#public-example).

A few words that you meet here:

- A pack is a benchmark in a file. The file name ends in `.modelshot-pack`.
- A problem is one entry of a benchmark: a question, its expected answer and the rule that grades it.
- A Replay question is asked again in every [recheck](#recheck). A Fresh question changes each time. See [Replay score](#replay-score) and [Fresh score](#fresh-score).

You can visit other pages and come back. A benchmark you were reading or writing is still there. Choose **Benchmarks** a second time to leave a preview. While you have an open draft, this page shows it in place of the lists. Leave the draft with **Back**.

### Built-in benchmarks

Three question sets that are ready to use and differ in how many questions they ask. They let you measure a model without writing anything.

| Row | Questions | Replay and Fresh |
| --- | --- | --- |
| **Quick** | 12 | 6 and 6 |
| **Standard** | 50 | 25 and 25 |
| **Thorough** | 100 | 50 and 50 |

The questions cover programming, math, reasoning, instructions and context. Choosing a row opens [New snapshot](#new-snapshot) with that size selected. It starts nothing. If a benchmark file was selected there, the built-in set takes its place. [Extra tasks](#extra-tasks) that are switched on there add to the numbers above.

Start with **Quick** to see how everything works. More questions take longer, cost more with a paid provider, and make the result less uncertain. [Benchmark size](#benchmark-size) helps you decide.

Modelshot generates these questions on your computer from a number called the [seed](#seed). They are not a file, so you cannot preview, edit or export them on this page. You can still read each question before a run: open **Review questions** in **New snapshot** when you use a simulation or a manual import, or [Request details](#request-details) when you use a real model.

### Your library

The benchmarks you saved on this computer. Choose one to check it, read its questions and use it again.

A benchmark gets here when you open its [preview](#preview-a-benchmark) and choose **Add to library**. The message is **Saved to the local library.** Before the first one, the list says **No saved benchmarks yet**.

Each row shows a file name, for example `pack-delivery-desk-1-` followed by 16 letters and digits and `.modelshot-pack`. It is made of the name, the version and the start of a checksum. A checksum is a short code computed from the content, so it changes when the content does. Two rows with the same name and version and different endings are different benchmarks, even if only a credit was changed. Adding the same benchmark twice keeps one file.

- Choose a row to open its preview. Modelshot reads the file again and checks it. A damaged file, or one that no longer matches its checksum, shows a red message and does not open. See [A benchmark is not accepted](#a-benchmark-is-not-accepted).
- **Refresh** reads the folder again. Use it after you add or remove a file outside the application.

The files are in the folder `benchmarks` inside your [data folder](#data-folder). The page has no button to delete one. Delete the file in that folder, then choose **Refresh**. You can also copy a `.modelshot-pack` file into the folder.

Modelshot never changes a saved file. When you edit a benchmark and save it, you get a second file beside the first. Snapshots keep their own copy of the questions, so deleting a file here does not damage old results.

### Import a benchmark

Opens a benchmark file from another person or another computer. You see everything inside it first. Nothing is saved, sent or run until you say so.

1. On the **Benchmarks** page choose **Import pack…**. It is also in [Jump to anything](#jump-to-anything).
2. The window **Import benchmark pack** opens in your folder of snapshots. Go to the folder that has the file, select it and choose **Open**. The window lists every kind of file, so look for the ending `.modelshot-pack`.
3. Read the [preview](#preview-a-benchmark): the credits, the questions and the expected answers.
4. Choose **Add to library** to keep it, or **Use in new snapshot** to run it once. If you go back without either, nothing is kept.

Modelshot treats the file as text and never runs anything from it. It refuses a file that breaks a rule, is larger than 4 MiB, does not match its own checksum, or contains an API key that Modelshot knows in this session. The message starts with **could not read** or with **refusing to use or save**. [A benchmark is not accepted](#a-benchmark-is-not-accepted) lists the causes.

A checksum is a short code computed from the content. It shows that the content did not change by accident or on the way. It does not prove who wrote the file, that the answers are right, or that you may share it.

Use the button for this. A benchmark file dropped on the window is taken for a snapshot and refused with **invalid JSON document**.

If your questions are in another program, you can write the file yourself. It can be as short as this one. Such a file is always rotating, so each entry of `families` needs 3 to 128 variants:

```
{
  "name": "parcel-days",
  "version": "1",
  "families": [
    {
      "category": "shop",
      "skill": "delivery-days",
      "difficulty": 1,
      "rubric": {"type": "exact"},
      "variants": [
        {
          "prompt": "Which weekday is 3 days after Friday? One word.",
          "reference": "Monday",
          "rationale": "Saturday, Sunday, Monday."
        },
        {
          "prompt": "Which weekday is 3 days after Monday? One word.",
          "reference": "Thursday",
          "rationale": "Tuesday, Wednesday, Thursday."
        },
        {
          "prompt": "Which weekday is 3 days after Sunday? One word.",
          "reference": "Wednesday",
          "rationale": "Monday, Tuesday, Wednesday."
        }
      ]
    }
  ]
}
```

For two other [grading rules](#grading-rules), write `{"type": "json_fields"}` or `{"type": "written", "criteria": ["Names the day"]}` after `"rubric":`. **BBEH v1** does not work in such a file. If you misspell a field, the message names it and its line.

A file like this has no credits. Its preview says **Legacy pack · no embedded digest. Check author and redistribution terms.** Choose **Edit or select subset** to add them. The editor fills in `Unknown`, `Legacy private pack` and `Check original terms`, so replace these texts.

### Public example

A finished benchmark of 30 published reasoning problems. Open it to see what a complete benchmark looks like, or run it to try a harder test than the built-in ones.

The row is **BBEH · Modelshot subset** under **Public example**. It comes with the application, so nothing is downloaded. Choosing it opens the [preview](#preview-a-benchmark).

BBEH is short for BIG-Bench Extra Hard, a public collection of difficult problems. This selection has 10 problems each on multi-step arithmetic, spatial reasoning and temporal sequences. All have level 3, all are [fixed](#fixed-or-rotating), and all use the grading rule [BBEH v1](#grading-rules). Each problem is worth 3.33 points of a score out of 100. In **New snapshot** and in the results the name is `BBEH-Modelshot-30`.

Know this before you run it with a real model:

- The questions are long. One run sends about 27,000 [tokens](#words-used-in-the-app) of text by the estimate of the application, before any answer. A paid provider charges for them.
- A model can need a long answer to solve one. An answer that is cut off gets no grade. If that happens, raise the [output token cap](#output-token-cap), which starts at 512.
- The problems are public. A model may have seen them in training, so a high score can be memory.
- The selection is unofficial and small. Do not compare its score with published BBEH results, and do not read it as a measure of general ability.

The problems belong to their authors and are shared under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). If you edit or pass on a copy, keep the author, the reuse terms and the text in **Source**. That text asks to keep the data out of training.

### Preview a benchmark

Shows everything inside a benchmark before you use it: who wrote it, every question, every expected answer and how each one is graded. Reading it sends nothing.

The preview opens when you import a file, choose a row of your library, choose the public example, or check your own draft.

| Button | What it does |
| --- | --- |
| **Use in new snapshot** | Opens [New snapshot](#new-snapshot) with this benchmark selected. Nothing starts yet. |
| **Add to library** | Keeps a copy in [your library](#your-library). The message is **Saved to the local library.** |
| **Edit or select subset** | Opens a copy in the [editor](#benchmark-editor), to change it or to take only some problems. |
| **Back** | Returns to your draft if one is open, otherwise to the lists. |

From top to bottom you see:

- The name, the version, the number of problems, and **Fixed** or **Rotating**. See [Fixed or rotating](#fixed-or-rotating).
- The author and the reuse terms. A file without them shows a warning that starts with **Legacy pack**. See [Import a benchmark](#import-a-benchmark).
- **Source and verification**: where the questions come from, how they were chosen, and the checksum. See [Credits and reuse terms](#credits-and-reuse-terms).
- **Share a copy**: the button **Export pack…**. See [Export a benchmark](#export-a-benchmark).
- **Problems**: one row for each problem, with its ID, category, skill, level and number of variants. Choose a row to open it.

An open row shows the grading rule, where **Exact** is called **Exact match**, and the criteria of a written answer. Then come **Prompt**, **Reference** and the explanation. The prompt is the question that a model receives. The reference is the expected answer, which a model does not receive. Both have a button to copy them. Long text is cut and has a link to show all of it. In a rotating benchmark the variants follow each other in order.

When you use a benchmark in a new snapshot, its name appears in the fourth tile under **Benchmark**. To stop using it, choose a built-in size. Extra tasks, difficulty and **Save defaults** are hidden while a benchmark file is selected, because they belong to the built-in questions. With a fixed benchmark the seed is hidden too. The selection is forgotten when you close the application, so add the benchmark to your library.

To run only part of a large benchmark, choose **Edit or select subset**, clear the boxes of the problems you do not want, raise the [version](#name-and-version) and choose **Validate and preview**.

> **Edit or select subset** replaces the draft that is open in the editor, without a question. If you imported this file while a draft was open, that draft is lost. If this preview came from your draft, the problems you left out are lost.

### Export a benchmark

Saves a benchmark as one file, so that another person or another computer can ask exactly the same questions.

1. Open the [preview](#preview-a-benchmark). For your own draft, choose **Validate and preview** first.
2. Open **Share a copy** and choose **Export pack…**.
3. The window **Export benchmark pack** suggests the folder `exports` and the name `benchmark.modelshot-pack`. Give it a name you will recognize and keep the ending `.modelshot-pack`.
4. Choose **Save**. The message is **Saved benchmark to** with the place of the file.

Modelshot does not send the file anywhere. You decide how to deliver it. The other person opens it with [Import pack…](#import-a-benchmark).

An existing file is never replaced. If the name is taken, the window says **A file with the name already exists** and you choose another.

> The file contains the questions, the expected answers, the explanations, the grading criteria and your credits in readable text. Check it for private information, and check that you are allowed to share what you copied from others.

It does not contain your API key, server address, model answers or results. Exporting is refused if the text of the benchmark contains an API key that Modelshot knows in this session.

Once a benchmark is public, its answers can end up in the training of a model. For a test you want to trust for a long time, do not publish it.

The command line reads the same file with `--pack`. See [Capture and repeat commands](#capture-and-repeat-commands).

## Write your own benchmark

You write questions whose right answers you already know. Modelshot asks them, compares each answer with yours, and can ask them again later.

[Benchmark editor](#benchmark-editor) takes you through a first benchmark of two problems, with text you can copy for every field. The sections after it explain each field: what to type, why it exists, and what happens when it is wrong.

### Benchmark editor

The form where you write a benchmark: its name, its problems, the expected answers and how they are graded. Nothing is sent to a model from here.

Follow these steps once with the example. Then write your own.

1. On the **Benchmarks** page choose **New collection**. The page **Edit benchmark** opens with one empty problem, `item-1`.
2. In **Name** replace the text with `delivery-desk`. Leave `1` in **Version**.
3. Open **Credits and reuse terms** and replace three texts: **Author / credits** with `Delivery team`, **Source** with `Written by us for this test`, and **Selection** with `Two questions we answer every day`. Leave `Private` in **Reuse terms**.
4. Under **Problems**, fill in the first problem from the table below. Some fields already hold a text. Replace it.
5. Choose **Add problem**. A closed row `item-2` appears. Choose the row to open it and fill in the second problem.
6. Choose **Validate and preview**. If a red message appears, [Validate and preview](#validate-and-preview) says what to change.
7. Open each row, read it, then choose **Add to library**.
8. Choose **Use in new snapshot**. Under **Model** choose **Simulation**, and under **Simulated responses** choose **All correct**. Then choose **Capture snapshot**. This is free and sends nothing. The score is 100.0%, because the simulation copies your references. It proves that the file works, not that your references are right.
9. To measure a real model, repeat the snapshot with another [provider](#provider). You see the questions before anything is sent.

| Field | First problem | Second problem |
| --- | --- | --- |
| **ID** | `weekday-1` | `order-1` |
| **Category** | `shop` | `shop` |
| **Skill** | `delivery-days` | `order-totals` |
| **Level** | 1 | 2 |
| **Grading** | **Exact** | **JSON fields** |
| **Prompt sent to model** | First text below | Second text below |
| **Reference (private during evaluation)** | `Wednesday` | `{"chairs": 3, "total": 135}` |
| **Explanation** | `Monday is day 1, Tuesday is day 2, Wednesday is day 3.` | `3 times 40 is 120. Delivery adds 15.` |

The first prompt:

```
A parcel leaves on Friday and arrives 3 working days later.
The day it leaves does not count.
Saturday and Sunday are not working days.
On which weekday does it arrive?
Reply with the English name of the weekday and nothing else.
```

The second prompt:

```
Ana orders 3 chairs at 40 euros each. Delivery costs 15 euros.
Return only a JSON object with exactly two keys:
"chairs", the number of chairs, and
"total", the price in euros with delivery.
Both values are whole numbers. No other text and no code fence.
```

What each part is for: [Name and version](#name-and-version), [Credits and reuse terms](#credits-and-reuse-terms), [ID, category, skill and level](#id-category-skill-and-level), [Grading rules](#grading-rules), [Prompt and reference](#prompt-and-reference).

To change a benchmark you already have, choose **Edit or select subset** in its [preview](#preview-a-benchmark). This form opens with a copy, and the original stays as it is.

> There is no button to save a draft. If you close Modelshot before you choose **Add to library**, the draft is lost without a question.

You can visit other pages while you write. **Back** asks **Discard this draft? Edits that were not added to the library are lost.** Scroll to the top of the form if you do not see it. Choose **Keep editing** or **Discard draft**. It asks even when the benchmark is already in your library. That saved copy stays.

### Fixed or rotating

Decides whether every snapshot asks exactly the same questions, or whether some of them change. You choose it when you create a benchmark, and it cannot be changed afterwards.

| What changes | Fixed | Rotating |
| --- | --- | --- |
| Button | **New collection** | **New rotating collection** |
| You write for each problem | 1 question | 3 to 128 versions of it |
| A snapshot asks for each problem | 1 question | 2 questions |
| **Replay**, the same each time | Every problem | One version of every problem |
| **Fresh**, changes each time | None | Another version of every problem |

Take fixed for your first benchmark. It is less to write, each run is shorter, and you always compare answers to the same questions.

Take rotating when you plan to measure the same model many times and worry that a better score only holds for the questions you keep repeating. The Fresh questions show whether the result also holds for other versions. The price is more writing and twice as many requests. See [Replay score](#replay-score) and [Fresh score](#fresh-score).

Example: 10 problems ask 10 questions in each snapshot when fixed and 20 when rotating. [Attempts per task](#attempts-per-task) multiplies both.

The preview shows **Fixed** or **Rotating** beside the version. In the editor, the line under **Problems** starts with **Fixed problems, Replay only.** or **Families of variants, for Replay and Fresh.** A family is a problem with all its versions. There is no switch between the two. If you change your mind, create the other kind and copy your text into it.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| None, you choose a button | Fixed or rotating | No | Yes |

### Name and version

The label of your benchmark. It tells you which questions produced a score when you look at a result months later or on another computer.

**Name**

- What to type: a short name without spaces, such as `delivery-desk`.
- Why: it appears in the preview, in **New snapshot**, in the results and in the file name.

**Version**

- What to type: `1` for the first one. After a change use `2`, or a form such as `1.1`.
- Why: a score only means something together with the questions behind it. If you change a question, an expected answer or a grading rule, it is a different test. Give it a new version.
- Modelshot does not raise the version for you. The form says **Save edits under a new version.** and does not check it. If you forget, you have two different benchmarks with the same label.

Snapshots made before and after a change cannot be compared. This is so for any change, even of a credit or the order, and also if you kept the version. So correct your questions before you start a long series, not in the middle of it. See [Two snapshots cannot be compared](#two-snapshots-cannot-be-compared).

Both fields accept only letters from A to Z in either case, digits, hyphens, underscores and dots. With a space, an accent, more than 64 characters or an empty field, the check stops with **supply a name, version and 1 to 50 families**. The message is the same for all of these, so look for a space first. `Delivery desk` and `delivery#1` are refused. `delivery-desk` is accepted.

| Field | Default | Allowed | Recorded in the snapshot |
| --- | --- | --- | --- |
| **Name** | `my-benchmark` | 1 to 64 characters | Yes |
| **Version** | `1` | 1 to 64 characters | Yes |

### Credits and reuse terms

Four short notes that stay with the benchmark: who wrote it, where the questions come from, who may reuse them and how you chose them.

They change nothing in how a model is tested. They matter when you share the file, or when you open it a year later and ask where it came from. The part is closed at first, so choose **Credits and reuse terms** to open it. Fill it in before the first snapshot. The notes belong to the benchmark, so snapshots from before and after a change of them cannot be compared.

- **Author / credits**: who wrote the questions. Example: `Delivery team`. Name the original authors too if you copied something.
- **Source**: where the questions come from. Example: `Written by us for this test`. For copied questions, give the title or the web address.
- **Reuse terms**: what others may do with them. Example: `Private`, or the name of a license such as `CC BY 4.0`. This is a note and not a lock. It does not stop anyone who has the file.
- **Selection**: how you chose these questions. Example: `Two questions we answer every day`. It helps a reader see what the score covers and what it leaves out.

When you open an existing benchmark with **Edit or select subset**, the credits stay and **Selection** changes to **Manual selection or edit from SHA-256** with the checksum of the original. That shows where your copy comes from. You can add to it.

None of the four can be empty. Each is one line, so Enter does nothing here and a pasted line break becomes a space. An empty field, a longer text or a pasted tab stops the check with **provide author, license, source and selection as single lines**.

In the [preview](#preview-a-benchmark), author and reuse terms stand under the name, and the rest is in **Source and verification**. **Sampling seed** there is a number that an author used to pick the questions. It is **unspecified** for a benchmark you started here. **Verified SHA-256** is a checksum, a short code computed from the content. The content matches it, which does not prove who wrote the file.

Modelshot cannot tell whether you have the right to share a text. Check that yourself.

| Field | Default | Allowed | Recorded in the snapshot |
| --- | --- | --- | --- |
| **Author / credits** | `Local author` | 1 line, up to 4,096 bytes | Yes |
| **Source** | `Original` | 1 line, up to 4,096 bytes | Yes |
| **Reuse terms** | `Private` | 1 line, up to 4,096 bytes | Yes |
| **Selection** | `Manual` | 1 line, up to 4,096 bytes | Yes |

A plain letter is one byte. An accented letter is two or more.

### Problems

The list of questions in your benchmark. Add, open, order, leave out or remove them here.

Each row is one problem, with its ID, category, skill and number of variants. Choose the row to open its fields or to close them.

- **Add problem** puts a new empty problem at the end. It disappears at 50, the most a benchmark can have.
- The box at the start of a row decides whether the problem is part of the benchmark. Without a mark, the problem stays in your draft, is not tested for mistakes, and does not reach the preview, the library or the file.
- **Select all** and **Clear selection** set every box. The count beside them, such as **2 of 2 selected**, shows the result.
- **Move up**, the arrow on a row, moves the problem one place up. The first row has none. The order decides the numbers in the results: the first problem with a mark is `replay-001`.
- **Remove**, the cross on a row, deletes the problem at once. There is no undo. To set a problem aside, clear its box.
- **Preview selected problems** does the same as [Validate and preview](#validate-and-preview).

How many to write? Two are enough to learn the form and not enough to judge a model. Every problem weighs the same. With 2 problems, one failure costs half of the score. With 20 it costs 5 points of 100. When you [compare two snapshots](#how-sure-a-comparison-is), 5 problems or fewer never get past the verdict **Inconclusive**, even if every answer changes. A range for the change needs at least 12 problems with a grade in both snapshots. So plan 12 or more.

A good problem:

- Looks like the work you want the model to do.
- Has one right answer, which you have checked yourself.
- Gives all the facts, the units, the rounding and what to do with a tie.
- Says what form the answer must have.
- Is hard enough that some models fail. If every answer is right, a better model cannot show it.

With no box marked, the message is **Select at least one problem.**

| Default | Allowed | Recorded in the snapshot |
| --- | --- | --- |
| 1 empty problem | 1 to 50 | Yes |

### ID, category, skill and level

Four labels that sort your problems. They tell you later which kind of question a model fails. They are not sent to the model and do not change how an answer is graded.

- **ID** names one problem so that you can find it in the editor and in the preview. Each ID can appear once in a benchmark. Example: `weekday-1`. The results pages do not show it. They use the place in the list, such as `replay-001`.
- **Category** is the broad subject. Example: `shop`. A comparison shows the change for each category.
- **Skill** is the ability that the problem tests. Example: `delivery-days`. Results group scores by category and skill, so give the same skill to problems that belong together. See [Scores by skill](#scores-by-skill).
- **Level** is your own opinion of how hard the problem is: 1 for easy, 2 for medium, 3 for hard. Nobody checks it. A level 3 problem is worth the same as a level 1 problem. Use the buttons beside the number, or choose the number and type.

In a [rotating](#fixed-or-rotating) benchmark, problems with the same category, skill and level form a group when Fresh scores are compared. The comparison can only give a [range for the change](#how-sure-a-comparison-is) if each snapshot has at least 2 graded problems in every group and 12 in total. So write two or more of each kind.

ID, category and skill accept letters from A to Z in either case, digits, hyphens, underscores and dots, without spaces. A repeated, empty or badly written ID stops the check with **expected schema 1 and one unique identifier per problem**. For a wrong category or skill the message says **invalid category, skill, difficulty** and more.

| Field | Default | Allowed | Recorded in the snapshot |
| --- | --- | --- | --- |
| **ID** | `item-1`, `item-2` and so on | 1 to 64 characters | Yes |
| **Category** | `reasoning` | 1 to 64 characters | Yes |
| **Skill** | `custom` | 1 to 64 characters | Yes |
| **Level** | 2 | 1, 2 or 3 | Yes |

### Grading rules

Decides how an answer is compared with yours. The right rule depends on the form of the answer: one exact text, several named values, a final answer, or free writing.

| Rule | You type | Passes | Fails |
| --- | --- | --- | --- |
| **Exact** | `Wednesday` | `Wednesday` | `Wednesday.` |
| **JSON fields** | `{"chairs": 3, "total": 135}` | `{"total": 135, "chairs": 3}` | `The total is 135` |
| **BBEH v1** | `135` | `The answer is 135` | `135 euros` |
| **Written review** | `Says it arrives on Wednesday` | `Expect it on Wednesday.` | `It will arrive soon.` |

**Exact** wants the same characters, including capitals, spaces and line breaks. `wednesday` and `It arrives on Wednesday` also fail. Use it for one word, a number or a code, and tell the model to reply with nothing else.

**JSON fields** is for several values at once. JSON is a way to write named values, and a name is called a key. There is 1 point for the shape, which means exactly the keys you typed, and 1 for each right value. The example has 3 points, and a wrong total earns 2 of them. Order and spacing do not matter. `135`, `135.0` and `"135"` are three different values. Any text around the object costs all points. So does a code fence, the three backticks that a model may put around code. The reference must be one object with 1 to 12 keys without spaces.

**BBEH v1** is the rule of the [public example](#public-example), for a short answer after some reasoning. It reads the line that follows `The answer is` or `The final answer is`, with a capital T. If neither is there, it reads the first line. It ignores capitals in the answer and accepts `135.` and `135.0` for `135`, but any other word makes it fail. So ask for that sentence in your question.

**Written review** is for free text, such as a reply to a customer. Type one thing to look for, a criterion, in each field under the rule. **Add criterion** adds a field, up to 12, and **Remove last criterion** takes one away. Each is 1 point. These answers have no score until you [review them](#review-an-answer) or use an [AI judge](#ai-judge) from the command line. An empty criterion, or one over 1,024 bytes, stops the check with **written tasks need 1 to 12 explicit criteria**.

**Exact** and **BBEH v1** give 1 point or none. Every graded problem weighs the same, so 2 of 3 points count as two thirds of a problem. Start with **Exact** or **JSON fields** when you can, because they need no work after the run. A change from **Written review** to another rule deletes the criteria at once.

| Default | Allowed | Recorded in the snapshot |
| --- | --- | --- |
| **Exact** | One of the four rules for each problem | Yes |

### Prompt and reference

The question that the model receives, the answer you expect and the reason why it is right. The model never sees the last two.

**Prompt sent to model**

- What to type: the whole question. The model knows nothing about you or the other problems, so include every fact.
- Why: this text is all the model gets, together with a [system prompt](#system-prompt) if you set one.
- Weak example: `When does the parcel arrive?` It has no dates and no form for the answer.
- Good example: the first prompt in [Benchmark editor](#benchmark-editor). It gives the day, says what counts as a working day and ends with `Reply with the English name of the weekday and nothing else.`

**Reference (private during evaluation)**

- What to type: the right answer in the form that the [grading rule](#grading-rules) needs. Examples: `Wednesday` for **Exact**, `{"chairs": 3, "total": 135}` for **JSON fields**. For **Written review**, type an example of a good answer for the person who reviews.
- Why: every answer is compared with it. A wrong reference makes right answers look wrong, and Modelshot cannot notice that. Work it out twice or ask a second person.
- Do not press Enter after it. A line break at the end counts as part of the answer. The check accepts it and a simulation passes, but with **Exact** a real model that answers `Wednesday` then fails.

**Explanation**

- What to type: how you get to the answer. Example: `Monday is day 1, Tuesday is day 2, Wednesday is day 3.`
- Why: the results show it under the expected answer, so you can see why an answer failed without solving the problem again.

None of the three can be empty or over its limit, and no two prompts in a benchmark can be the same. Otherwise the check stops with **duplicate prompt, empty or oversized field**. The message does not say which one.

> A prompt goes to the provider you choose for the run. The reference and the explanation are not sent, but they are readable in the benchmark file and in every snapshot made with it. Leave out names, passwords and other private data.

The one exception is the [AI judge](#ai-judge), which you start yourself. It receives the prompt, the reference, the answer and the criteria.

| Field | Default | Allowed | Recorded in the snapshot |
| --- | --- | --- | --- |
| **Prompt sent to model** | Empty | 1 to 98,304 bytes | Yes |
| **Reference (private during evaluation)** | Empty | 1 to 8,192 bytes | Yes |
| **Explanation** | Empty | 1 to 4,096 bytes | Yes |

A plain letter is one byte. An accented letter is two or more.

### Variants

Different versions of the same problem, so that a rotating benchmark can ask another one each time. A fixed benchmark has one version of each problem, so it has no variants to add or remove.

You see **Variant 1**, **Variant 2** and so on in a benchmark made with **New rotating collection**. Each has its own prompt, reference and explanation. The labels, the level and the grading rule are shared. Messages and files call a problem with its variants a family.

Change the facts and keep the task. With the first prompt of [Benchmark editor](#benchmark-editor), change the day the parcel leaves:

| Variant | Day in the prompt | Reference |
| --- | --- | --- |
| **Variant 1** | Friday | `Wednesday` |
| **Variant 2** | Monday | `Thursday` |
| **Variant 3** | Thursday | `Tuesday` |

The first snapshot asks one variant as the Replay question and another as the Fresh question. Every recheck asks the same Replay question and picks a new Fresh one, different from the Fresh question of the run before. With 3 variants, the Fresh question goes back and forth between the other two. Write more for a long series.

- **Add variant** adds an empty one at the end, up to 128.
- **Remove variant** deletes one at once, without undo. With fewer than 3 the check stops with **invalid category, skill, difficulty** and more.

Keep all variants equally hard. If one is harder, the score moves although the model did not change. Modelshot cannot check this.

Every prompt must differ from all others in the benchmark. With **JSON fields**, all variants of a problem need the same keys, or the message is **json_fields variants in a family must use the same field names**.

| Default | Allowed | Recorded in the snapshot |
| --- | --- | --- |
| 3 empty variants | 3 to 128, or 1 when fixed | Yes, all of them |

### Validate and preview

Checks the selected problems against the rules and then shows the finished benchmark. It does not save anything, and your draft stays open behind the preview.

The button is at the top of the editor. **Preview selected problems** at the end of the form does the same. If something is wrong, you stay in the editor and a red message appears above it. Most messages begin with **invalid private pack**. A pack is your benchmark, and a family is one of its problems. The rest says what to look for:

| Message | What to change |
| --- | --- |
| **supply a name, version and 1 to 50 families** | A space, an accent or nothing in [Name or Version](#name-and-version). |
| **expected schema 1 and one unique identifier per problem** | Two problems share an [ID](#id-category-skill-and-level), or one has a space or is empty. |
| **provide author, license, source and selection as single lines** | An empty field or a pasted tab in [Credits and reuse terms](#credits-and-reuse-terms). |
| **invalid category, skill, difficulty** and more | A space in [Category or Skill](#id-category-skill-and-level), or fewer than 3 [variants](#variants). |
| **duplicate prompt, empty or oversized field** | An empty or too long [prompt, reference or explanation](#prompt-and-reference), or equal prompts. |
| **json_fields expects an object with 1 to 12 named fields** | The reference is not a valid [JSON object](#grading-rules). |
| **json_fields variants in a family must use the same field names** | Variants with different [keys](#variants). |
| **written tasks need 1 to 12 explicit criteria** | An empty [criterion](#grading-rules), or a very long one. |
| **Select at least one problem.** | No box is marked in [Problems](#problems). |
| **pack exceeds 4 MiB** | Too much text in total, about 4 million characters. |
| **refusing to use or save data containing** and more | An API key is in your text. Remove it. |

You get one message at a time, and it does not name the problem. To find it, clear the box of half of the problems and check again. Repeat with the half that fails. If both halves pass alone, two IDs or two prompts are the same, one in each half.

If the preview is open, the check passed, even if an old red message is still there. Dismiss it with the cross.

The check cannot tell that a reference is wrong or a question unclear. So read every row in the preview as if you were the model: can you answer from the text alone, and is your answer the reference?

Then choose **Add to library**, and try the benchmark once with a [simulation](#simulated-responses). **All correct** should score 100.0%. **Some incorrect** shows how a wrong answer looks. Written answers stay without a grade until somebody reviews them. To change something, choose **Back** to return to your draft.

## Tools and settings

### Tools menu

The Tools menu holds the actions that belong to no single page. It opens a file, runs the offline example, rebuilds the list of snapshots and changes the appearance.

Choose **Tools** at the bottom of the sidebar. In a narrow window, or with this manual beside the page, it can be an icon without its name. **Manual**, the line above it, opens this manual, also during a run.

- **Open snapshot…** opens a `.modelshot` file from any folder. The dialog starts in your `snapshots` folder. Ctrl and O does the same. See [Open a snapshot file](#open-a-snapshot-file).
- **Run offline example** creates two simulated snapshots of 12 questions each and opens them as a comparison. It needs no account, key or network. See [Your first five minutes](#your-first-five-minutes).
- **Rebuild index** reads every saved snapshot file again and makes a new list. See [Rebuild index](#rebuild-index).
- **System**, **Light** and **Dark** choose the colors. See [Appearance](#appearance).
- **Keyboard shortcuts** shows the list of keys. See [Keyboard shortcuts](#keyboard-shortcuts).
- **About Modelshot** shows the version. In the same panel, **Typeface license** opens the license of the letters used on the screen.

The offline example always asks the same questions, so its result is always the same. Each time you choose it, Modelshot saves a new pair in its own folder inside `examples`, in the [data folder](#data-folder). The pair is not added to your saved snapshots. Use **Open snapshot…** to open one of its files later.

The first snapshot of the pair is the baseline until you close the application or choose another. Until then the list in **Snapshots** can show it under **Baseline, from another folder**. The baseline you pinned before returns at the next start.

While a run you started is in progress, the menu waits until it ends. A scheduled run does not block it.

### Appearance

Choose whether Modelshot uses light colors, dark colors, or the setting of your computer. Only the look of the window changes.

Choose **Tools**, then one of these under **Appearance**:

- **System** follows the light or dark setting of Windows or macOS, also when it changes. On Linux the application does not receive this setting, so **System** always means light colors. Choose **Dark** yourself if you want it.
- **Light** shows dark text on a light page.
- **Dark** shows light text on a dark page.

The change is visible at once. In [Jump to anything](#jump-to-anything) the same three are called **System theme**, **Light theme** and **Dark theme**.

If the text is too small, hold Ctrl and press `+`. Each press changes the size by 10%, up to 500%. Ctrl and `-` makes it smaller, down to 20%. Ctrl and `0` returns to the normal size.

Neither choice is saved. The next start uses **System** and the normal size.

| Default | Allowed | Kept by Save defaults |
| --- | --- | --- |
| System | System, Light or Dark | No |

### Keyboard shortcuts

These keys open pages, move through results and change the zoom without the pointer. No shortcut starts a run or gives permission to send anything.

To see the list in the application, choose **Tools** and **Keyboard shortcuts**, or press Ctrl and `/`. On macOS, press Command instead of Ctrl.

| Anywhere | Keys |
| --- | --- |
| New snapshot | Ctrl and N |
| Jump to a page, snapshot or action | Ctrl and K |
| Snapshots | Ctrl and 1 |
| Benchmarks | Ctrl and 2 |
| Schedule | Ctrl and 3 |
| Open a snapshot file | Ctrl and O |

| Reading results | Keys |
| --- | --- |
| Overview, Answers or the last tab | 1, 2 or 3 |
| Next answer | Down or J |
| Previous answer | Up or K |
| Move through the answer map | The four arrow keys |
| Open the marked answer of the map | Enter |

| Interface | Keys |
| --- | --- |
| Next control | Tab |
| Previous control | Shift and Tab |
| Use the marked control | Space |
| Zoom in, out or reset | Ctrl and +, - or 0 |
| Close a panel or this manual | Esc |
| Show the list of shortcuts | Ctrl and / |

| Help | Keys |
| --- | --- |
| Help for the control in use, or for the page | F1 |
| Help for anything on the screen | Ctrl and a click on it |
| Scroll the open manual | Page Up, Page Down, Home, End |

An outline marks the control that the keyboard is on. See [Help beside every option](#help-beside-every-option).

What else to know:

- The keys 1, 2, 3, J and K do nothing while you type in a field. The up and down arrows still move the list of answers while you search in it.
- The line between the list of answers and the answer itself is a control too. Move to it with Tab, then press left or right to change the width of the list.
- The keys in the first table, and Ctrl and `/`, do nothing while a run you started is in progress. The same is true while the **Review answer** form, a file dialog, the jump list or another panel is open, and while the manual covers a part of the page.

### Rebuild index

The index is a small file that lets the list of snapshots open fast. Rebuilding reads every snapshot file again and makes a new index. It does not change any snapshot.

Rebuild it when the list does not match the files on the disk:

- You copied, renamed, replaced or deleted files in the `snapshots` folder. Only files directly in it whose names end in `.modelshot` are listed.
- A command in a terminal saved a snapshot while the application was open.
- The page shows **Index unavailable. Reading local files directly.** The index is damaged or cannot be opened. The list still works, but can take longer to load.

Choose **Tools**, then **Rebuild index**. With many or large files this can take a while. The list is also read again at each start and after each run. At the end the message **Re-read snapshot files and rebuilt history.** appears.

Every file in the folder is checked on the way. A file that fails is listed as **Invalid snapshot** and stays where it is. See [Interrupted, damaged and duplicate files](#interrupted-damaged-and-duplicate-files).

The index is the file `history.sqlite3` in the [data folder](#data-folder). It holds file names, times, model names and scores, but no questions or answers. A damaged one is not deleted. It moves to a new name that starts with `history-damaged`.

Rebuilding cannot bring back a snapshot whose file is gone. For that you need a [backup](#back-up-or-move-your-data).

In a terminal, this command does the same and prints the list:

```sh
modelshot history --rebuild
```

## Files and privacy

### Data folder

Everything Modelshot saves for you is in one folder on this computer: snapshots, your own benchmarks, reports and defaults. Removing the application leaves this folder in place.

| System | Usual place |
| --- | --- |
| Windows | `%LOCALAPPDATA%\Modelshot\data` |
| macOS | `~/Library/Application Support/io.github.occarjlg6.Modelshot` |
| Linux | `~/.local/share/modelshot` |

On Linux the variable `XDG_DATA_HOME` can move it. On Windows and macOS the folder of an early preview stays in use if you have one.

To see the real place, run `modelshot init` and read the line that starts with **Personal data**. In the application, rest the pointer on a text such as **3 saved on this computer** at the top of [Snapshots](#snapshots-page). It shows the `snapshots` folder, which is inside the data folder. The text is there as soon as you have a saved snapshot.

| In the folder | What it holds |
| --- | --- |
| `snapshots` | Your snapshots, one file each. A file that ends in `.pending` belongs to a run in progress or an interrupted one. |
| `benchmarks` | The benchmarks in [your library](#your-library). |
| `exports` | The suggested place for reports and other files you save. |
| `examples` | Pairs made by **Run offline example**. |
| `recovered` | Files of interrupted runs, kept after **Recover offline**. |
| `preferences.json` | Your [saved defaults](#save-defaults). |
| `baseline.id` | Which snapshot is the pinned baseline. |
| `history.sqlite3` | The [index](#rebuild-index). |

Folders appear when they are first needed. Names that start with `preferences-before-reset` or `history-damaged` are old files that Modelshot kept.

On Linux and macOS, Modelshot creates its folders and files so that only your user account can read them. On Windows, the permissions of the parent folder apply.

To use another folder, set the variable `MODELSHOT_HOME` to a full path before you start the application or a command. Both use it. This keeps separate projects apart:

```sh
export MODELSHOT_HOME="$HOME/modelshot-work"
modelshot init
```

In PowerShell on Windows:

```powershell
$env:MODELSHOT_HOME = "$HOME\modelshot-work"
modelshot init
```

### Back up or move your data

Your snapshots exist only on this computer until you copy them. A copy of the data folder is a backup of all of them, and the same copy moves your work to another computer.

To make a backup:

1. Let every run end, then close the application.
2. Find the [data folder](#data-folder).
3. Copy it to a private place, such as a disk that only you use.

Files you saved in other folders are not part of it. Copy them too.

If you want less than everything, take `snapshots`, `benchmarks` and the reports you need from `exports`. Add `preferences.json` for your defaults and `baseline.id` for the pinned baseline. You never need `history.sqlite3`, because it can be made again.

To move to another computer or to restore a backup:

1. Install Modelshot there and run it once, so that the data folder exists. Then close it.
2. Copy your files into the same places inside that folder. Do not replace a file you still need.
3. Start the application and choose **Rebuild index** under **Tools**.

The snapshots now appear in the list. The same snapshot under two names counts once. To check one file, give its path to this command:

```sh
modelshot verify before.modelshot
```

An older version of Modelshot may refuse files from a newer one, so install the same version or a newer one.

Keep the data folder itself on a disk of this computer. A run with a real model needs to lock a file there, and some network disks cannot do that. A folder that is copied to a cloud service sends your questions and answers there.

> A backup is not encrypted. Whoever can open it can read every question and answer in it.

### Private information

Modelshot has no account and sends no usage data. Its files are not encrypted, so anyone who can open them can read your questions and the answers.

Text leaves Modelshot only in these cases:

- A run with a cloud provider sends the questions, your system prompt and the settings.
- A run with a server on this computer sends the same to that server. The server may pass it on. Modelshot cannot see that.
- An AI judge receives the question, the expected answer, the grading rules and the answer.

See [Where prompts go](#where-prompts-go) and [AI judge](#ai-judge). A saved report loads nothing from the network when you open it.

| File | What it can reveal |
| --- | --- |
| Snapshot, or a file ending in `.pending` | Questions, expected answers, answers, system prompt, settings and reported costs |
| Benchmark | Questions, expected answers and explanations |
| Index and defaults | File names, times, scores, model names and the server address |
| Answer sheet | The questions and the answers you typed |
| File ending in `.private.json` | The expected answers of an answer sheet |
| Full report | Nearly everything in the snapshot |

A report with **Aggregate only** leaves out questions, answers, names and settings. Small totals can still reveal something, so read it before you share it. See [Export a report](#export-a-report).

An [API key](#api-key) is never saved in a file. If an answer repeats your key, Modelshot discards the answer. It also refuses to start a run whose text contains the key in use, and to open a file that contains a key set as a variable. The check finds only a complete key of at least 8 characters, not a part of it or a changed form.

- Never type a key into a question, a model identifier, a system prompt or a command.
- If a key may have been seen by others, revoke it on the website of the provider.

A checksum shows that a file was not altered by accident. It does not prove who wrote it.

If you find a security problem, do not describe it in the public list of problems. Report it through the [security page](https://github.com/occarjlg6/modelshot/security).

### Damaged preferences

If the file with your defaults cannot be read, Modelshot starts with safe offline defaults. Your snapshots are not affected, and the old file is kept.

This message then stands above the page: **Could not read preferences.json. Started with offline defaults.** The usual cause is an edit by hand, a value outside its limits, a damaged disk or a file from a newer version.

You can work as usual. The form starts with a simulation, so nothing is sent by mistake. Until you solve the problem, **Save defaults** is not shown, and commands that use the defaults, such as `modelshot snapshot`, stop with **cannot read preferences.json safely.**

To solve it:

1. Stop a run or a schedule, if one is active. The button waits for that.
2. Choose **Keep old file and reset defaults**.
3. Read the message. **Restored offline defaults. Previous settings saved at** is followed by the new place of the old file.
4. Fill in the form for a [new snapshot](#new-snapshot) again and choose **Save defaults**.

The old file moves to a folder whose name starts with `preferences-before-reset`, inside the [data folder](#data-folder). You can open it with a text editor to look up your earlier values. The form also returns to its first state.

The offline defaults are:

| Setting | Value |
| --- | --- |
| Provider and model | Simulation, all correct |
| Benchmark size | Quick |
| Attempts per task | 1 |
| Output token cap | 512 |
| Extra tasks and server address | None |

In a terminal, this command does the same. If the application is open, start it again afterwards.

```sh
modelshot config --reset
```

## Command line

### Command line basics

The modelshot command does the main work of the application from a terminal. It suits scripts and computers without a screen, and it uses the same saved files.

The command is included in the package with the application. In that folder, type `./modelshot` on Linux and macOS or `.\modelshot.exe` in PowerShell instead of `modelshot`. From the source code, run `cargo fetch --locked` and then `cargo install --path crates/modelshot-cli --frozen`.

Commands to begin with:

- `modelshot init` creates the [data folder](#data-folder) and shows where it is.
- `modelshot demo` saves a simulated pair of snapshots and compares them.
- `modelshot config` shows your defaults. With options it changes them, also for the application.
- `modelshot manual` lists the sections of this manual. `modelshot manual seed` prints one, and other words are searched for. `--out manual.pdf` saves all of it as a PDF.
- `modelshot --help` lists all commands, `modelshot snapshot --help` explains one, and `modelshot --version` shows the version.

```sh
modelshot init
modelshot demo --out example
modelshot config --max-output-tokens 1024
```

| Option of `demo` | Default | What it does |
| --- | --- | --- |
| `--out FOLDER` | New folder in `modelshot-runs`, where you are | A new folder for the pair. It is not added to your saved snapshots. |
| `--seed N` | 42 | Which questions to use |
| `--legacy` | Off | Makes the three-question example of the first version |

| Option of `config` | At first | What it does |
| --- | --- | --- |
| `--provider NAME` | `mock` | [Provider](#provider). Give `--model` too when it changes. |
| `--model NAME` | `perfect` | [Model identifier](#model-identifier) |
| `--preset NAME` | `quick` | [Benchmark size](#benchmark-size) |
| `--repeats N` | 1 | [Attempts per task](#attempts-per-task), 1 to 10 |
| `--max-output-tokens N` | 512 | [Output token cap](#output-token-cap), 1 to 32768 |
| `--reset` | Off | Keeps the old file and restores the offline defaults. Use it alone. |

Rules for every command:

- A cloud provider is used only with `--allow-remote`. A server on this computer needs no such option.
- A key is read only from a variable: `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `GEMINI_API_KEY` or `OPENROUTER_API_KEY`. Do not type it into a command.
- A result never replaces a file. An output file needs a new name, in a folder that exists. Otherwise you read **already exists. Choose a new filename to preserve the original** or **output directory does not exist**.
- Without `--out`, a new snapshot goes to your `snapshots` folder.
- A failure prints a line that starts with `modelshot:` and ends with exit code 1. A command that was not understood prints `error:` and ends with 2. Success is 0.

### Capture and repeat commands

The snapshot command asks the questions of a benchmark and saves the answers. The recheck command repeats a saved snapshot once, and the watch command repeats it at a set interval.

```sh
modelshot snapshot --seed 42 --out before.modelshot
modelshot recheck before.modelshot --model mock:regressed \
    --out after.modelshot
modelshot watch before.modelshot --every 1s --runs 2
```

These are simulations. Before a real run, add `--dry-run`. It shows the largest number of requests, needs no key and sends nothing. With the name of your model:

```sh
modelshot snapshot --provider openai --model MODEL_ID --dry-run
```

> With a cloud provider, `--allow-remote` instead of `--dry-run` sends the questions and can cost money.

Preferences means the value that `modelshot config` shows. Saved extra tasks and a saved server address are not used.

Questions, for `snapshot`:

| Option | Default | What it does |
| --- | --- | --- |
| `--preset NAME` | Preferences | [Size](#benchmark-size): `quick`, `standard` or `thorough` |
| `--seed N` | From the clock | [Seed](#seed) |
| `--repeats N` | Preferences | [Attempts](#attempts-per-task), 1 to 10 |
| `--difficulty N` | Mixed | [Level](#difficulty) 1, 2 or 3 |
| `--code` | Off | Adds [Rust programs](#extra-tasks) |
| `--writing` | Off | Adds [written answers](#extra-tasks) |
| `--repository` | Off | Adds [repository tasks](#extra-tasks) |
| `--pack FILE` | None | Your own [benchmark](#benchmarks-page), only with `--seed` and `--repeats` |

Model, for all three commands. `recheck` and `watch` take the values of the baseline instead, as long as the provider stays the same:

| Option | Default | What it does |
| --- | --- | --- |
| `--provider NAME` | Preferences | `mock`, `ollama`, `compatible`, `openai`, `openrouter`, `anthropic` or `gemini` |
| `--model NAME` | Preferences | [Model identifier](#model-identifier). A simulation is `mock:perfect`, `mock:regressed` or `mock:flaky`. |
| `--endpoint URL` | Usual local port | [Server address](#server-address). Repeat it for a recheck. |
| `--system-file FILE` | None | [System prompt](#system-prompt) from a text file, up to 16 KiB |
| `--temperature N` | Not sent | [Temperature](#temperature), 0 to 2 |
| `--top-p N` | Not sent | [Top p](#top-p), 0 to 1 |
| `--reasoning-effort WORD` | Not sent | [Reasoning effort](#reasoning-effort): `minimal`, `low`, `medium`, `high` or `xhigh` |
| `--max-output-tokens N` | Preferences | [Output token cap](#output-token-cap) |
| `--timeout-seconds N` | 90 | [Timeout](#timeout), 1 to 900 |
| `--retries N` | 0 | [Retries](#retries), 0 to 3 |
| `--max-requests N` | No limit | [Max requests](#max-requests) for each snapshot |
| `--stop-at USD` | None | [Stop after reported USD](#stop-after-reported-usd), OpenRouter only, for all runs of `watch` together |
| `--budget USD` | None | Always refused. No provider guarantees a fixed limit. |
| `--allow-remote` | Off | Permits a cloud provider |

A simulation accepts none of the options from `--endpoint` to `--stop-at`, except `--timeout-seconds`, which has no effect on it.

Running and saving:

| Option | Default | What it does |
| --- | --- | --- |
| `--out FILE` | `snapshots` folder | Where to save. Not for `watch`. |
| `--dry-run` | Off | Shows the plan only. Not for `watch`. |
| `--execute-code` | Off | [Runs submitted Rust programs](#code-execution) |
| `--fresh-seed N` | From the clock | Seed of the new questions, for `recheck` |
| `--every TIME` | Required | [Interval](#interval) of `watch`, such as `30m` |
| `--runs N` | No limit | [Number of runs](#number-of-runs) of `watch`. Required for a cloud provider. |
| `--start-now` | Off | First run of `watch` at once |

`recheck` prints the comparison after it saves. `watch` works until you press Ctrl and C, a limit is reached or a run fails. You can [recover](#export-and-history-commands) a real run that you stopped.

### Manual answer commands

Use these when you can reach a model only through its own page or program. One command writes a sheet of questions, and the other reads the answers you put into it.

1. Write the sheet. A second file, `sheet.json.private.json`, holds the expected answers. Keep both together and do not show the second one to the model.
2. Ask each `prompt` in a new conversation and put the reply in its `answer`, between quotation marks. Inside it, write a line break as `\n` and a quotation mark as `\"`. Leave `null` where you have no answer.
3. Import the sheet.

```sh
modelshot prepare --seed 42 --out sheet.json
modelshot import sheet.json --model "my chat" --subject consumer
```

`prepare` accepts the question options of [snapshot](#capture-and-repeat-commands) and these:

| Option | Default | What it does |
| --- | --- | --- |
| `--out FILE` | Required | Name of the new sheet |
| `--baseline FILE` | None | Repeats the questions of a snapshot and adds new ones |

With `--baseline`, the option `--seed` chooses only the new questions. The other question options are refused.

| Option of `import` | Default | What it does |
| --- | --- | --- |
| `--model NAME` | Required | The name to record for the model |
| `--subject NAME` | `unknown` | Where the answers came from: `consumer`, `local`, `agent`, `api` or `unknown` |
| `--execute-code` | Off | [Runs submitted Rust programs](#code-execution) |
| `--out FILE` | `snapshots` folder | Where to save the snapshot |

An entry in the sheet looks like this, shortened. Change only the last line:

```json
{
  "task": "replay-002",
  "attempt": 1,
  "prompt": "Solve 9 * (x + (40)) - (-15) = 141 for x...",
  "answer": "-26"
}
```

An answer may have at most 32 KiB. An answer left as `null` becomes **Missing**, not wrong. Do not change the order of the entries. A sheet made with `--baseline` is imported as a recheck, so you can compare it with that snapshot, unless that one is a simulation. The application does the same work under [Manual import](#manual-import).

### Reading commands

These commands show what a snapshot holds, check that its file is intact and compare two snapshots. They send nothing and change nothing.

- `inspect` shows the settings, the scores and every question with its answer and grade.
- `verify` checks the checksum, the questions and the automatic scores.
- `compare` shows what changed between two snapshots. The older one comes first.

```sh
modelshot inspect before.modelshot --task replay-001
modelshot verify before.modelshot
modelshot compare before.modelshot after.modelshot --failures
```

| Option of `inspect` | Default | What it does |
| --- | --- | --- |
| `--task ID` | All tasks | Shows one task |
| `--failures` | Off | Shows only answers below full credit and answers without a grade |
| `--method NAME` | Newest valid grade | Uses only `deterministic`, `ai` or `human` grades |

`deterministic` means the automatic rules. See [How answers are graded](#how-answers-are-graded).

| Option of `compare` | Default | What it does |
| --- | --- | --- |
| `--failures` | Off | Of the Replay answers, shows only those below full credit in the newer snapshot and those that lost their grade |
| `--method NAME` | Newest valid grade | As above |
| `--threshold N` | 0.05 | The smallest change that you would care about, 0 to 1. The value 0.05 is 5 percentage points. |
| `--fail-on-regression` | Off | Ends with exit code 1 if any Replay question scored lower, or if none can be compared |

`--fail-on-regression` is for scripts. It reacts to one lost answer, which chance alone can cause. It is not proof that the model changed. See [How sure a comparison is](#how-sure-a-comparison-is).

`verify` has no options. It prints a line that starts with `Verified`, or it says what is wrong. It cannot tell who wrote the file.

`inspect` and `compare` print whole questions and answers on the screen.

### Grading and review commands

These commands add or repeat a grade without changing the snapshot you name. The result is a new file, so the earlier grade can always be read again.

- `regrade` runs the automatic rules again on the saved answers. It saves a new file even if no score changes. See [Regrade offline](#regrade-offline).
- `review` adds a grade from a person. See [Review an answer](#review-an-answer).
- `judge` sends one written answer to a second model for a grade. See [AI judge](#ai-judge).

```sh
modelshot regrade before.modelshot --out regraded.modelshot
modelshot snapshot --preset quick --writing --seed 42 \
    --out written.modelshot
modelshot review written.modelshot --task replay-007 \
    --reviewer "Ana" --verdict verdict.json --out reviewed.modelshot
```

`modelshot inspect` shows the name of each task. The file `verdict.json` needs one mark for each criterion of a written answer, in the same order, or one mark in total for any other task. Each mark needs a reason of up to 2048 bytes, and the answer must be complete:

```json
{
  "marks": [
    { "pass": true, "evidence": "Explains R1 correctly." },
    { "pass": true, "evidence": "Explains the hold under R2." },
    { "pass": false, "evidence": "Leaves out the limit in R3." }
  ]
}
```

| Option | Default | What it does |
| --- | --- | --- |
| `--task ID` | Required | The task to grade, for `review` and `judge` |
| `--attempt N` | 1 | Which attempt, for `review` and `judge` |
| `--reviewer NAME` | Required | Who gives the grade, for `review` |
| `--verdict FILE` | Required | The marks, for `review`, up to 64 KiB |
| `--offline` | Always on | For `regrade`. It has no effect, because `regrade` never sends anything. |
| `--out FILE` | `snapshots` folder | Where to save the new snapshot |

`judge` accepts only a complete written answer. It also takes the [model options](#capture-and-repeat-commands). `--provider` and `--model` are required and name the judge. A simulation cannot be a judge. A cloud provider needs `--allow-remote` and its key.

> A judge receives the question, the grading rules, the expected answer and the answer. Each request to a cloud provider can cost money.

### Export and history commands

Write a report that others can read without Modelshot, list the snapshots you have saved, and save the answers of a run that was interrupted.

```sh
modelshot export after.modelshot --baseline before.modelshot \
    --out report.html
modelshot history
```

| Option of `export` | Default | What it does |
| --- | --- | --- |
| `--baseline FILE` | None | Adds a comparison with this earlier snapshot |
| `--format NAME` | `html` | `html` for reading, `json` for other programs |
| `--redact` | Off | Leaves out questions, answers, names and settings |
| `--with-history` | Off | Adds the scores of earlier comparable snapshots from your list. Not together with `--redact` or `--method`. |
| `--method NAME` | Newest valid grade | Uses only `deterministic`, `ai` or `human` grades |
| `--out FILE` | Beside the snapshot | Where to save the report. The usual name is that of the snapshot, ending in `.html` or `.json`. |

A full report holds all questions and answers. Read [Private information](#private-information) before you share one.

| Option of `history` | Default | What it does |
| --- | --- | --- |
| `--model NAME` | All models | Lists one model. Write the exact name. |
| `--threshold N` | 0.05 | How far the Replay score must move to be called a change, 0 to 1 |
| `--rebuild` | Off | [Rebuilds the index](#rebuild-index) first |

After the list, a line that starts with `Trend` describes each series of at least three complete snapshots with the same model, settings and questions. It does not explain why a score moved.

`recover` saves the answers of an interrupted run. If the program or the computer stops during a run with a real model, a file that ends in `.pending` stays in the `snapshots` folder, or beside the file you named with `--out`. Turn it into a snapshot:

```sh
modelshot recover capture-1700000000000-4242.pending
```

`modelshot history` shows the full path of a file in the `snapshots` folder. `--out FILE` chooses where to save the result, otherwise it goes to that folder too. Nothing is sent again. The new snapshot is partial. The first question without an answer is **Interrupted**, the rest are **Cancelled**. The `.pending` file stays in place. Delete it yourself when you have checked the result. The request that was open at the end may still be charged. See [Interrupted, damaged and duplicate files](#interrupted-damaged-and-duplicate-files).

### Study design commands

These commands help you plan a careful study. They check whether the levels of difficulty behave as planned, estimate how many questions you need, and test the protection for submitted programs.

`calibrate` helps you see whether level 3 is really harder than level 1. It groups the scores of the Fresh questions by skill and level. Give it several snapshots of the same model with the same settings and the same number of attempts. A question that appears twice counts once.

```sh
modelshot calibrate before.modelshot
```

| Option | Default | What it does |
| --- | --- | --- |
| `--method NAME` | `deterministic` | Which grades to use: `deterministic`, `ai` or `human` |
| `--json` | Off | Prints the score of every question for other programs |

A 95% range appears only for a group with at least 12 graded questions whose scores are not all equal. Otherwise you read **95% interval unavailable**. A few snapshots say little about the levels in general.

`power` helps you decide how many questions you need. It estimates how often a comparison would notice a real change. You state what you expect:

| Option | Default | What it does |
| --- | --- | --- |
| `--pairs N` | Required | Number of Replay questions, 1 to 256 |
| `--discordance N` | Required | Share of questions that change in either direction, above 0 and up to 1 |
| `--effect N` | Required | Lost share minus gained share, or the reverse. It cannot be larger than the discordance. |

```sh
modelshot power --pairs 50 --discordance 0.30 --effect 0.15
```

Here 30% of 50 answers change, and one direction leads by 15 percentage points. The result is 40.67%. A study of this size would miss such a change more often than find it. Write a negative number with an equals sign, as in `--effect=-0.15`. The estimate assumes one attempt per question, right or wrong, and independent questions.

`modelshot sandbox` checks whether this computer can run Rust programs written by a model in an isolated container. It prints the name of the required image, which Modelshot never downloads by itself. If something is missing, it ends with exit code 1. Runs without `--execute-code` do not need it. See [Code execution](#code-execution).

## When something goes wrong

### The app does not start

If no window opens, start the application from a terminal and read the last line. It names the missing part. Your saved snapshots are not affected.

```sh
modelshot-desktop
```

The line starts with `Modelshot desktop`. On Windows the application prints nothing, so run `modelshot init` in PowerShell. It shows the messages about the data folder.

- **A graphical session is required.** You are on a computer without a screen or in a remote terminal. Start the application from the desktop, or use the [command line](#command-line-basics).
- **Missing Linux keyboard libraries.** Install the packages below.
- **MODELSHOT_HOME must be an absolute path**: the variable holds a path such as `work`. Write it in full, such as `/home/ana/work`, or remove the variable.
- **could not find a user data folder. Set MODELSHOT_HOME**: the system does not report a home folder. Set the variable. See [Data folder](#data-folder).
- **app creation error: local storage error**: the data folder cannot be created or read. The rest of the line gives the reason, such as a missing permission or a full disk.
- Any other line, for example with **glutin error** or **winit error**, points to the graphics driver or to the session of your desktop. Update the driver, and on Linux install the packages below. Windows needs Direct3D 12.

On Debian or Ubuntu:

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

If the system says that the program cannot run, the package may be for another processor or system. Take the one for yours. The review packages are not signed by a verified publisher, so your system may warn you. Keep its protection on, and never dismiss a warning that the application is damaged or harmful. Compare the package with its checksum on the [Releases page](https://github.com/occarjlg6/modelshot/releases), or build from the source code.

If the window opens with a message, the application works:

- **The pinned snapshot is missing or changed. Choose a baseline in Snapshots.** Pin another [baseline](#baseline).
- **Could not read preferences.json. Started with offline defaults.** See [Damaged preferences](#damaged-preferences).
- A message about a file you opened together with the application. See [A file does not open](#a-file-does-not-open).

### A run does not start

If the main button is gray, the line below it says what is missing. If choosing it only shows a message, nothing was sent.

The line below the button:

- **Enter a model identifier to continue.** Type the exact [name](#model-identifier) that the provider uses. For a manual import any name will do.
- **Correct the problem above to continue.** or **Fix the problem beside this panel to continue.** The reason stands there in red.
- **Still needs an API key and your authorization.** Enter the [API key](#api-key) and [authorize the run](#authorize-a-run). The line names only what is missing.
- **Correct the interval to continue.** Write the [interval](#interval) as a number and a unit, such as `30m`.
- **Choose a provider of the same kind as the baseline.** A simulation cannot be compared with a real model.

For a schedule, **Manual imports cannot run on a schedule. Choose another provider.** replaces the button.

A value outside its limits is named in red, such as **Temperature must be between 0 and 2.** Write decimals with a point, as in `0.7`. Optional fields can stay empty. Also in red:

- **Local endpoints must be HTTP loopback origins with an explicit port.** The [server address](#server-address) must look like `http://127.0.0.1:8080`, without a path.
- **System prompt exceeds 16 KiB.** Shorten the [system prompt](#system-prompt).
- **Seed must be a whole number of at most 19 digits.** You can leave the [seed](#seed) empty.
- **Invalid provider model ID.** Google Gemini takes only the bare name, without `models/` or spaces.

Messages about keys and files:

- **provider requires a valid OPENAI_API_KEY in the environment or temporary key field**: the key is missing, shorter than 8 characters, or contains a space.
- **refusing to use or save data containing a provider credential**: your key stands in a question, a name or a system prompt. Remove it.
- **could not initialize a verified HTTPS client**: the certificates of your system cannot be used.
- **checkpoint is busy or this filesystem cannot lock it**: use a [data folder](#data-folder) on a disk of this computer.
- **cannot generate a distinct challenge**: use another [seed](#seed).

Messages only in a terminal:

- **remote access requires explicit --allow-remote** asks for your permission.
- **select --provider explicitly for this model**: your default is a simulation. Name the provider too.
- **specify --model when switching providers** and **specify --endpoint explicitly to re-use a custom local endpoint**: add the option that is named.
- **mock profiles do not support request or sampling parameters** and **reasoning-effort is unsupported by this provider**: leave the option out.
- **invalid simulation or provider settings** after `config`, and **invalid interval or run limits**: a number is outside its limits. A cloud schedule also needs `--runs`.
- **a pending capture exists.** An interrupted run used this name. [Recover it](#export-and-history-commands) or choose another name.

### Requests fail

A failed request leaves an answer without a grade. It never counts as wrong. The snapshot keeps the reason beside each answer, and what arrived before stays saved.

Open the snapshot, choose **Answers** and then **Ungraded** to read the reasons. **Ungraded** also lists complete answers that wait for a [review](#review-an-answer).

| Status | What to do |
| --- | --- |
| **Timeout** | Raise [Timeout](#timeout), or check that the server is not overloaded. |
| **Rate limited** | Wait. Your provider allows fewer requests. [Retries](#retries) can help. |
| **Transport error** | Check the network, the [server address](#server-address), and that the local server runs. |
| **Provider error** | Read the HTTP number below. |
| **Truncated** | Raise the [output token cap](#output-token-cap). |
| **Refused** | The model or a filter declined. Read the reply, if there is one. |
| **Invalid response** | Check that the server speaks the chosen protocol. |
| **Unconfirmed** | A local server did not say that the reply is whole. Read it. |
| **Not sent** | Solve the first failure in the list. |
| **Over the limit** | Raise [Max requests](#max-requests) or the spending limit. |
| **Discarded** | The reply contained your key. Consider a new key. |
| **Cancelled** or **Interrupted** | The run was stopped. Take a new snapshot. |
| **Missing** | Your answer sheet has no answer here. |

Some statuses have longer names beside the answer and in a terminal. See [Response statuses](#response-statuses).

The HTTP number is under **Response metadata** below the answer, after the word `finish`, as in `HTTP 401`. 401 and 403 mean that the key is wrong or has no access. 404 often means a wrong model name or address. Numbers from 500 usually mean a problem at the provider.

Modelshot does not send the remaining questions after HTTP 401 or 403, after the same failure three times in a row, after a reply that repeats your key, or when the provider asks for a long wait. They are listed as **Not sent**.

- **No completed requests. Evidence saved in Snapshots. Check endpoint, credentials and response statuses.** Not one answer arrived in full. A terminal says **no requests completed.**
- **judge returned no usable verdict. Evidence saved and previous grade retained**: the [AI judge](#ai-judge) did not answer in the required form.
- **No safe execution backend. See sandbox diagnostics.** A Rust program was not run. See [Code execution](#code-execution).

A schedule ends with its reason. **Run limit reached.** means that all runs were made. The others are problems:

- **Capture failed or stopped early. Check response statuses and the endpoint before restarting.**
- **Provider-reported spending reached the session stop threshold.**
- **Spending is incomplete or linked upstream. Stopped before another run.** The provider did not report every cost.

> A request that timed out or was stopped may still be charged. Check the usage page of your provider before you repeat a run.

### A file does not open

Modelshot checks every file before it shows it. If a check fails, the message says why and the file stays as it is. No tool repairs a damaged snapshot, so keep a backup.

For a snapshot:

- **snapshot SHA-256 mismatch**: the content changed after it was saved, by an edit or by a damaged copy. Copy the file again from its source.
- **invalid JSON document**: the file is cut off or is not a snapshot. A benchmark or an answer sheet also gives this message.
- **invalid snapshot JSON**: fields are missing or unknown. The file may come from a newer version.
- **unsupported schema or grading version** and **unsupported benchmark version**: a newer version wrote it. Update Modelshot.
- **inconsistent evidence, execution cases, configuration or scoring** and **the saved tasks differ from the generator output**: the parts of the file do not fit together. Do not trust its scores.
- **snapshot exceeds the 64 MiB limit**: the file is too large.
- **snapshot I/O failed**: the file cannot be read. It was moved, is a folder, or you have no permission.
- **invalid or damaged capture checkpoint** appears for a `.pending` file that cannot be recovered. **checkpoint is busy or this filesystem cannot lock it** usually means that its run is still going.
- **refusing to use or save data containing a provider credential**: the file holds a key that is set on this computer. Treat that key as exposed.

A file in your `snapshots` folder that fails is listed as **Invalid snapshot**. See [Interrupted, damaged and duplicate files](#interrupted-damaged-and-duplicate-files).

For an answer sheet, most messages start with **could not read** and the name of the file:

- **No such file or directory** or a similar text after a name ending in `.private.json`: the companion file is missing. Put it beside the sheet, under the name it had.
- **plan ID does not match the private companion**: the two files do not belong together. Keep the pair that was saved together.
- **expected 12 entries, found 11**: an entry was removed or added.
- **manual sheet entry 2 (replay-002) has a mismatched task, prompt or attempt, or an answer over 32 KiB** names the entry. Put back its question and its place, or shorten the answer.
- A message with a line and a column points at a typing mistake, often a missing quote or comma.

If the sheet cannot be repaired, prepare a new one. The same [seed](#seed) and settings give the same questions, so you can copy your answers into it. See [Manual import](#manual-import).

When you save a file, **A file with the name already exists** or **already exists. Choose a new filename to preserve the original** asks for a new name. **Could not save report** is followed by the reason.

### Two snapshots cannot be compared

A comparison is fair only when both snapshots asked the same questions in the same way. Otherwise Modelshot refuses it and shows what differs.

The page then says **These snapshots cannot be paired, because they did not ask the same questions in the same way.** The table below it marks each line with **Same** or **Differs**:

| Line | What has to match |
| --- | --- |
| **Answers** | Both simulated or both real |
| **Benchmark** | The same benchmark and version, size, level and extra tasks |
| **Replay seed** | The same number |
| **Attempts** | The same number of attempts per task |
| **Grader** | The same version of the grading rules |

The model and its settings may differ. Those differences are listed under [Model and configuration](#model-and-configuration).

If **Answers** differs, choose two snapshots of the same kind. In all other cases, open the older snapshot and choose [Recheck](#recheck). It repeats the same questions, and the new snapshot fits.

Other messages:

- **A simulation cannot be compared with a real run.** This warns you on a form, before the run. You can still take the snapshot, but not compare it with this [baseline](#baseline). A schedule does not start.
- **Choose a baseline first** on the [Schedule](#schedule) page, although you have one: it comes from the first version of Modelshot and cannot be repeated. Take a new snapshot and pin it.
- **Open Export report to compare both legacy examples offline.** Two files of the first version can be compared only in a report.

Messages only in a terminal:

- **incompatible runs: use recheck to preserve replay seed, suite, repetitions and grader** and **incompatible snapshots for a paired report** have the same cause and remedy.
- **incompatible runs: simulation and real results cannot be combined**: one of the two is a simulation.
- **cannot compare different snapshot schemas**: one of the two comes from the first version.
- **no comparable replay answers. Regression check is inconclusive.** The questions match, but no pair has two grades.
- **observed a lower replay task score.** This is the result you asked for with `--fail-on-regression`, not a defect.
- **use the same model configuration, generator, pack, grader, repetitions and observed model identity for calibration**: give `calibrate` only snapshots of one model with one set of settings.

### A benchmark is not accepted

Modelshot checks a benchmark before it uses or saves it. The message names the first problem. In the editor, correct it and validate again. For a file, ask its author.

The message contains **invalid private pack:** and then one of these. For a file, its name comes first.

- **supply a name, version and 1 to 50 families**: name and version may have up to 64 letters, digits and the signs `-`, `_` and `.`, without spaces. A family is one problem.
- **expected schema 1 and one unique identifier per problem**: give each problem its own ID, by the same rule.
- **provide author, license, source and selection as single lines**: fill in all four, without line breaks. See [Credits and reuse terms](#credits-and-reuse-terms).
- **invalid category, skill, difficulty**: a category or skill breaks the rule for names above, the level is not 1, 2 or 3, or the number of variants is wrong. A fixed benchmark has 1 for each problem, a rotating one 3 to 128. See [Variants](#variants).
- **duplicate prompt, empty or oversized field**: two questions are equal, a field is empty, or a text is too long. The limits are 96 KiB for a question, 8 KiB for the expected answer and 4 KiB for the explanation.
- **written tasks need 1 to 12 explicit criteria**: write each criterion on its own, with up to 1 KiB.
- **json_fields expects an object with 1 to 12 named fields**: the expected answer must be a JSON object such as `{"total": 12}`. The rule for names applies here too.
- **json_fields variants in a family must use the same field names**: all variants of a problem need the same names.
- **BBEH requires a versioned manifest**: the grading rule **BBEH v1** works only in a benchmark that has credits. See [Grading rules](#grading-rules).
- **executable pack content is unsupported**: a benchmark holds only data. Remove the programs.
- **community pack SHA-256 mismatch**: the file was edited after its export. Get the original again, or make your changes in the [editor](#benchmark-editor) and export a new file.
- **pack exceeds 4 MiB**, or **input exceeds the 4 MiB limit** for a file: split it into two benchmarks.

A file with a mistake in its form gives a line and a column:

- **unknown field** or **missing field**: a name in the file is misspelled or left out.
- **invalid JSON or unexpected field type**: a comma, a quote or a bracket is missing, or a number stands where text belongs.

**Select at least one problem.** appears in the editor when no problem is selected. See [Validate and preview](#validate-and-preview).

An accepted benchmark has the right form. That does not mean that its expected answers are right.
