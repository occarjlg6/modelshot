# Modelshot manual

Reference for every screen, option and command of Modelshot. To open the section of a control in the app, select the "?" beside it or hold Ctrl and click the control.

## Get started

### Overview

Modelshot runs a benchmark against an AI model and saves the questions, answers and scores as a snapshot. Run the benchmark again later to compare both snapshots answer by answer.

A model can answer the same question differently in two runs, and a provider can change a hosted model without notice. Snapshots record the evidence needed to compare runs.

1. **Take a snapshot.** Select a model and a benchmark. Modelshot sends the questions, grades the answers and saves everything in one file. See [New snapshot](#new-snapshot).
2. **Recheck.** Modelshot repeats the questions of the snapshot. Most benchmarks also add new questions of the same kind. See [Recheck](#recheck).
3. **Compare.** Each changed answer is shown beside the earlier one, with the reason for its score. See [Results page](#results-page).

Every snapshot has up to two scores. **Replay** covers the questions that repeat word for word, so each answer can be paired with an earlier one. **Fresh** covers new questions of the same kind. Benchmarks with fixed questions have only a Replay score.

Limits of the results:

- A lower score does not prove that the model changed. Random variation, settings, missing answers and changes to the provider's service can also affect a score. See [Interpreting score changes](#interpreting-score-changes).
- A score applies to the questions of that benchmark. It is not a general rating of the model.

You can use the built-in benchmarks, [create your own](#new-benchmark) or download one from the [Marketplace](#marketplace-page).

Files are stored on this computer. Questions are sent only to the cloud provider that you authorize for a run, or to a local server, which can forward them. See [Data sent to providers](#data-sent-to-providers) and [Private information](#private-information).

This manual describes the desktop app. Lines that begin with "In the terminal" name the equivalent command. See [Command line basics](#command-line-basics).

### Quickstart

Create two simulated snapshots and compare them. No account, API key or network connection is required, and nothing is billed.

While no snapshot is saved, the **Snapshots** page shows these options:

| Option | Result |
| --- | --- |
| **Take the tour** | Shows the main screens on a simulated example. The label changes to **Take the tour again** when you finish the tour. See [Guided tour](#guided-tour). |
| **New snapshot** | Opens the form for a snapshot. |
| **Open a snapshot file…** | Opens an existing file. See [Open a snapshot file](#open-a-snapshot-file). |
| **Write your own questions** | Creates a benchmark. See [New benchmark](#new-benchmark). |

To create and compare two snapshots:

1. Select **New snapshot**. On a new installation, **Simulation**, **All correct** and **Quick** are selected.
2. Select **Capture snapshot**. The result shows **All 12 answers earned full credit**.
3. Select **Recheck**, open **Change model**, select **Some incorrect** and then **Capture snapshot**. Modelshot repeats the questions, saves a second snapshot and opens the comparison.
4. Check the result: **2 of 6 Replay questions scored lower**. The **Replay** score dropped from 100.0% to 66.7% on the same questions. The **Fresh** score shows the same values on different questions. **6/6 graded in each run** means that no answer is missing.
5. Check **Exact test**. The result is **Inconclusive**, because two lost answers are too few to rule out random variation.
6. Select **View 2 changed answers**. Each answer shows the question, the expected answer, the responses **Before** and **After**, and **Why this score**. Press the down arrow key for the next answer.
7. Select **Analysis** to see the scores of each question group.

These numbers are simulated and do not measure a real model.

**Run offline example**, under **Tools**, opens a similar comparison without creating your own snapshots. Each time, it saves two small files in the `examples` folder of your [data folder](#data-folder). They are not listed in **Snapshots**.

To test a real model, select a [Provider](#provider). A review page shows the maximum number of requests before anything is sent. Cloud runs also require your authorization, because they may be billed. See [Review requests](#review-requests).

In the terminal, `modelshot demo` creates the example and prints the comparison.

### Guided tour

An eight-step introduction to the main parts of the app, on a simulated example. It sends no requests and nothing is billed.

Any of these starts it:

- **Take the tour** on the welcome page, under **Tools**, or in [Settings](#settings-page).
- The same name in the list of [first steps](#first-steps).
- The same name in the [search](#search).

Each step outlines one part of the window and dims the rest. A card beside it explains what you see. The card has these controls:

| Control | Key | What it does |
| --- | --- | --- |
| **Next** | Right arrow or Enter | Goes to the next step. |
| **Previous** | Left arrow | Goes back one step. The first step has no such button. |
| **Finish** | Right arrow or Enter | Ends the tour at the last step. |
| The cross, **End the tour** | Escape | Ends the tour early. |

**1 of 8** shows the current step. Clicks outside the card have no effect during the tour. The question mark on the card, or F1, opens this manual.

Steps 1 to 4 explain a comparison: the result, the two scores, the exact test and the answer map. Step 5 opens one answer. Step 6 shows **Recheck**. Steps 7 and 8 show the form for a new snapshot and what it says before anything is sent.

After **Finish** the form for a new snapshot stays open, with the entries you made before. The example closes, and the snapshot and the [baseline](#baseline) you had are back. If you end the tour early, you return to the page where you were. If you had nothing open and nothing saved, the example stays open so that you can look around.

The tour takes no snapshot of your own and gives no permission to ask a model. It saves two small files in the `examples` folder of your [data folder](#data-folder) each time it starts.

If you end the tour early and had a form for a recheck open, you return to the snapshot instead of the form. The tour cannot start while a run that you started is in progress. A file that you drop on the window ends the tour and opens.

In the terminal, there is no tour. `modelshot demo` makes the same simulated example and says what to run next.

### First steps

A checklist of four introductory tasks at the top of the Snapshots page. Each item is ticked when you complete it.

| Step | What it does | It is done when |
| --- | --- | --- |
| **Take the tour** | Starts [guided tour](#guided-tour). | You reached the end and chose **Finish**. |
| **Take a snapshot** | Nothing more to do. The list appears only after your first snapshot. | A snapshot is saved. |
| **Recheck it** | Opens the form that repeats the newest snapshot. No question is sent until you start the run there. | A saved snapshot is a [recheck](#recheck), also one from a schedule or a terminal. |
| **Write your own questions** | Opens the page for a [new benchmark](#new-benchmark). | You saved a benchmark that you wrote or changed in the app. |

A text such as **2 of 4 done** counts the ticks. A step that is done stays in the list, but you cannot choose it. A benchmark that you only imported or downloaded does not count as your own questions.

The list is there while you have one to five saved snapshots. It goes away by itself when all four steps are done, or with the sixth snapshot.

To put it away earlier, choose **Hide**. To see it again, open [Settings](#settings-page) and turn on **First steps** under **Getting started**. [Restore defaults](#restore-defaults) also brings it back. Hiding the list changes nothing else.

In the terminal, the same steps are `modelshot snapshot`, `modelshot recheck latest` and `modelshot benchmark new --out quiz.json`.

### Interface overview

The sidebar opens the pages of the app. The main area shows the current page, with its title and actions at the top.

The sidebar holds, from top to bottom:

| Item | What it opens |
| --- | --- |
| **New snapshot** | The form for a [new snapshot](#new-snapshot). |
| **Search…** | One search for pages, options, snapshots and answers. See [Search](#search). |
| **Snapshots** | Your saved results. See [Snapshots page](#snapshots-page). |
| **Benchmarks** | The sets of questions. See [Benchmarks page](#benchmarks-page). |
| **Schedule** | Repeats at a set interval. **Active** beside it means that a [schedule](#active-schedule) is set. A count such as **3/12** shows the answers of a run it is making. |
| **Marketplace** | Benchmarks that other people shared. See [Marketplace page](#marketplace-page). |
| **Recent** | Up to seven of your newest snapshots, fewer in a low window. |
| **Manual** | This manual. Choose it again to close it. See [Contextual help](#contextual-help). |
| **Settings** | Text size, colors and more. See [Settings page](#settings-page). |
| **Tools** | A small menu for files, the tour and other actions. See [Tools menu](#tools-menu). |

The arrows beside the name Modelshot go [back and forward](#back-and-forward) between screens.

Under **Recent**, choose a snapshot to open it. The open one stands first when it is older or its file is in another folder. A bookmark marks the [baseline](#baseline). The note at the right is the age, such as **now**, **5m** for minutes, **3h** for hours, **2d** for days or **1y** for years. Rest the pointer on a line to see its benchmark, its provider and the exact time in UTC.

In a narrow window the sidebar becomes a strip of icons. That happens when less than 940 points are left for the window, not counting this manual beside the page. A point is a unit that grows with the text size, so larger text needs a wider window. Rest the pointer on an icon to read its name and its keys. A dot marks an active schedule, and of the recent snapshots only the open one is shown. When it shows the names, you can also collapse it yourself, with the button beside the name Modelshot or with Ctrl and B. See [Sidebar](#sidebar).

To make everything larger or smaller, hold Ctrl and press `+` or `-`. See [Text size](#text-size). On a Mac, press Command wherever this manual says Ctrl. For more keys, see [Keyboard shortcuts](#keyboard-shortcuts).

Messages have fixed places:

- Problems and warnings stand above the page. Confirmations stand in the lower right corner. Both stay until you choose the cross, **Dismiss**, or do something else. After you save a file, **Show in folder** in the confirmation opens the folder that holds it.
- If your saved choices cannot be read at the start, a notice offers **Keep old file and reset defaults**. See [Damaged preferences](#damaged-preferences).

A run that you start takes the place of the page. Until it ends, only **Manual** and the button that collapses the sidebar work in it, and most shortcuts wait too. See [Run progress](#run-progress). A scheduled run works in the background and leaves your page as it is.

In the terminal, type `modelshot --help` to list the commands. They read and write the same files as the window.

### Back and forward

Goes back to the previous screen, and forward again. Results open at the same tab, filter and answer, and a form keeps what you typed.

| Way | Back | Forward |
| --- | --- | --- |
| Arrows beside the name Modelshot | Left arrow | Right arrow |
| Keys | Alt and Left | Alt and Right |
| Mouse with side buttons | Rear side button | Front side button |

On a Mac, press Command instead of Alt. While you type in a field, these keys move the cursor. The mouse buttons and the arrows still work, and so do the Back and Forward keys that some keyboards have.

- A different page, snapshot, benchmark, tab or manual section is a step. A filter, an answer or a search is not.
- Going back never starts or repeats a run and never restores a permission. A form that comes back needs its permissions again, and the review before a run is not a step.
- A draft of a benchmark with changes stays until you save or discard it.
- Over the manual beside a page or on top of it, the side buttons turn to the previous and next section of the manual, also during a run. Beside a page, they move the page when no section is left on that side, except during a run.
- Otherwise nothing happens during a run that you started or while a dialog, the search, the tour or the **Review answer** form is open. An open menu or small panel, such as the one of **Export report**, closes.
- The last 50 steps are kept until you close the app.

In the terminal, there are no pages and no command for this.

### Search

Searches pages, settings, snapshots, models, benchmarks and answers. Type a few letters and press Enter to open the selected result.

Choose **Search…** in the sidebar, or press Ctrl and K, or Ctrl and F. On a Mac, press Command instead of Ctrl. A list opens over the page, with a field to type in. With an empty field it shows the pages, all saved snapshots, the common actions, the color themes and the sidebar. As you type, it shows only what fits, and a name with your words comes first.

| Group | What it holds |
| --- | --- |
| **Go to** | Every page, a comparison and this manual. |
| **Settings** | The options of a snapshot, of a schedule and of the settings page. With a snapshot open also **Recheck**, **Share**, **Export report** and the parts of its result. |
| **Saved snapshots** | Every snapshot listed in **Snapshots**, newest first, with its benchmark, its provider and its age. |
| **Saved models** | The models you keep in a list. See [Saved models](#saved-models). |
| **Settings profiles** | Your saved groups of options. See [Settings profiles](#settings-profiles). |
| **Benchmarks** | The built-in ones and your library. |
| **Actions** | Things to do, such as **New benchmark**, **Open snapshot…** and **Rebuild index**. |
| **Appearance** | **Light theme**, **Dark theme** and **System theme**, which change the colors at once, and **Collapse sidebar** or **Expand sidebar**. |
| **In the manual** | Up to five sections of this manual that hold what you typed. A whole question works too. Type at least three letters. |
| **Answers in the open snapshot** | Up to 50 answers that contain your words. Type at least two letters. |

Type part of a name. With several words, every word has to match the name or the gray text beside it. Settings and the page **Schedule** also answer to related words: "money" finds **Stop after reported USD**. **Nothing matches.** means that no line holds all your words.

What a line does when you choose it:

- A page or a snapshot opens. An action happens, as if you had chosen it in its menu.
- A setting is shown where it belongs. Its page opens, scrolls to it and marks it for a moment. Its value stays as it is.
- A setting that does not apply says why in gray, such as **Simulation (offline) sends no requests.** Choosing it leads to the option that you would have to change first.
- An answer opens with your words marked in it.

The search for answers reads the questions, the expected answers and the responses of the snapshot you opened last. In a comparison it also reads what the earlier run answered to the questions that both runs asked. It does not read the answers of other saved snapshots.

The up and down arrow keys move, and Enter chooses the marked line. Escape, or a click beside the list, closes it without doing anything.

The search works on this computer only. It never sends a question to a model and never authorizes a run. It does not open while a run that you started is in progress, or while another dialog is open. To search only this manual, use the field **Search the manual** inside it.

In the terminal, `modelshot find SNAPSHOT WORDS` looks in the answers of a snapshot, `modelshot history --search WORDS` in the snapshots, `modelshot benchmark list --search WORDS` in the benchmarks and `modelshot manual WORDS` in this manual.

### Contextual help

Every control documented in this manual links to its section. Opening the help does not activate the control.

There are three ways to ask:

- Choose the question mark beside an option or a title. The section that explains it opens. Rest the pointer on the sign to read a short answer first.
- Hold Ctrl, or Command on a Mac, for a moment. Everything on the screen that has a section gets an outline, and a label such as **Manual: Provider** names the section under the pointer. With the key still held, click to open it. The control itself is not used, so you can ask about **Capture snapshot** without starting a run.
- Press F1. It opens the section for the control the keyboard is on, or for the page. The Tab key moves the keyboard from one control to the next, and an outline shows where it is.

In a wide window, from about 1160 points, the manual opens beside the page, and you can go on working there. In a narrower one it lies over the page. Click beside it to close it. In both cases the form keeps everything you typed or chose. A point is a unit that grows with the text size.

To read the whole manual, choose **Manual** in the sidebar. It opens at the start, or at the section you opened last, and takes the place of the page, with its contents at the left. During a run that you started it stands beside the run instead. Closing it brings the page back as you left it.

| Control in the manual | What it does |
| --- | --- |
| **Search the manual** | Finds the sections that hold all your words. You can also type a question or paste a message you saw. Enter opens the best match. |
| **Contents** | Shows the list of all sections. |
| **Back** | Returns to the section you came from. It appears after you follow a link. |
| **Read the whole manual** | Gives the manual the whole page. |
| **Read beside the page** | Makes it a panel beside your page again. |
| **Save as PDF…** | Saves the whole manual as one file to print or share. |
| **Close the manual** | Closes it. Escape does the same, and F1 too if the manual covers the page. |

**Read the whole manual** and **Save as PDF…** are not offered while a run is in progress, or while the manual lies over a panel such as **Review answer**.

The manual is part of the app, so it works without a network. A link to a website is not opened. Modelshot copies its address, and you paste it into your browser.

For terms, see [Glossary](#glossary). For errors, see [Troubleshooting](#troubleshooting).

In the terminal, `--help` after a command explains its options, and `modelshot manual WORDS` prints a section of this manual.

### Closing Modelshot

Modelshot asks for confirmation if closing it would end a run or a schedule, or discard an unsaved benchmark or review, or an unsent publication, rating or report. Otherwise it closes immediately.

The dialog **Close Modelshot?** lists everything that would end or be lost.

- **Keep it open** returns to the page you were on, with everything as it was. Escape does the same.
- **Close** discards what the dialog lists and closes the window. Closing the window a second time does the same, once the question has been there for two and a half seconds. A double click on the cross is not an answer, and neither is a key held down.

On a Mac, **Quit** and Command with Q end Modelshot without this question, and so does signing out. An unsaved benchmark opens again the next time you start Modelshot without a file, and the answers that a run had received can be [recovered](#interrupted-damaged-and-duplicate-files). Everything else in the list is lost.

**An active schedule.** A schedule runs only while Modelshot is open. The dialog says how much would end, for example **This ends the schedule. 7 runs are left.** The snapshots it already took stay saved. To go on another day, set the [schedule](#schedule) again.

**A run in progress.** The dialog says **This stops the run. The answers that have arrived are saved.** For a run of a schedule it says **This ends the schedule and the run it is making.** After **Close**, the dialog changes to **Closing Modelshot**, and the window closes by itself when the request in progress has ended and its answer is saved. In the meantime:

- **Keep it open** leaves the window open, but the run and the schedule have ended.
- **Close now** does not wait for that answer. Use it if a server does not reply. You can recover the answers before it at the next start. See [Interrupted, damaged and duplicate files](#interrupted-damaged-and-duplicate-files).

If the answers cannot be saved, the window stays open and tells you why.

**A review you have not saved.** The dialog says **Your judgment of an answer is not saved yet.** To save it, choose **Keep it open** and finish the [review](#review-an-answer).

**An unsaved benchmark.** The dialog names it, for example **Your benchmark “Capitals” is not saved yet.** This includes text on the page [Import from a spreadsheet](#import-from-a-spreadsheet) that you have not added. To save it, choose **Keep it open** and open **Benchmarks**, where your draft is still open.

**A publication you have not sent.** The dialog says **You have an unsent publication.** To send it, choose **Keep it open** and return to [Publish a benchmark](#publish-a-benchmark), where the form is as you left it. **Close** loses what you wrote there. The benchmark itself stays in your library.

**An unsent rating or report.** The dialog says **You have an unsent rating.** or **You have an unsent report.** The page of that benchmark in the marketplace keeps the text until the window closes. The same applies to a reason that a [moderator](#moderation-page) has not sent.

> If you close the window during a run with a cloud provider, a request that was already sent can still finish and cost money.

What stays and what goes:

- Your snapshots, saved benchmarks, settings, the size of the text and the pinned [baseline](#baseline) are there at the next start.
- What you typed into the form for a snapshot is lost, apart from the main choices if you kept them with [Save defaults](#save-defaults).
- Permissions to run always end. So does an API key that you did not store with [Remember a key](#remember-a-key).

If the computer or the app stops without a proper close during a run, the answers that had arrived from a provider or a local server are kept. See [Interrupted, damaged and duplicate files](#interrupted-damaged-and-duplicate-files).

In the terminal, Ctrl and C ends a run after the request in progress and saves the answers. Pressed twice, it quits at once, and the last line says what is kept.

### Glossary

Definitions of the terms used in the app and in this manual. Linked terms have their own section.

| Term | Definition |
| --- | --- |
| [Attempt](#attempts-per-task) | One of several answers to one question. |
| [Baseline](#baseline) | The snapshot that other snapshots are compared with. |
| [Benchmark](#benchmarks-page) | A set of questions with expected answers. |
| Category, skill | Labels that group questions in the results. |
| Checkpoint | The saved answers of an unfinished run. |
| [Coverage](#graded-coverage) | How many planned answers are graded. |
| Criterion | One rule of a grade, worth one point. |
| [Data folder](#data-folder) | The folder with everything Modelshot saves. |
| [Endpoint](#server-address) | The address that requests go to. |
| [Exact test, p](#interpreting-score-changes) | The probability of a split at least this uneven by chance. |
| [Expected answer](#evidence-for-one-answer) | The known answer, also called reference. |
| [Family](#question-versions) | One problem in one or more versions. |
| [Format-only](#right-answers-in-the-wrong-format) | Correct content in the wrong format. |
| [Fresh](#fresh-score) | New questions of the same kind. |
| Full credit | Every point earned. |
| Graded, ungraded | With a score, or without one. |
| [Grading](#grading) | Giving points to an answer. |
| [Index](#rebuild-index) | A rebuildable list of your snapshots. |
| [Interval](#interval) | The time between scheduled runs. |
| [Interval, 95%](#interpreting-score-changes) | An estimated range for a change. |
| [Judge](#ai-judge) | A model that grades written answers. |
| [Judgment](#review-an-answer) | A grade that you give to an answer. |
| Latest | The snapshot compared with the baseline. |
| [Level](#difficulty) | The planned difficulty, from 1 to 3. |
| [Library](#your-library) | The benchmarks saved on this computer. |
| Local server | A model program on this computer. |
| [Marketplace](#marketplace-page) | A place on the web for shared benchmarks. |
| Pin | To make a snapshot the baseline. |
| Point | A unit of length that grows with the text size. |
| [Preset](#benchmark-size) | A built-in size, such as **Quick**. |
| [Provider](#provider) | What runs the model. |
| [Reasoning effort](#reasoning-effort) | How long some models think before answering. |
| [Recheck](#recheck) | A repeat of an earlier snapshot. |
| [Recovered](#simulated-and-partial-tags) | Saved from a run that was interrupted. |
| [Regrade](#regrade-offline) | To grade saved answers again. |
| [Replay](#replay-score) | Questions repeated word for word. |
| [Review](#review-an-answer) | A grade from a person. |
| [Rubric](#grading-method) | The rules for grading an answer. |
| Run | One pass through the questions. |
| [Saved model](#saved-models) | A model kept in your own list. |
| [Schedule](#schedule) | Rechecks at a set interval. |
| Score | The average share of points earned. |
| [Seed](#seed) | The number that decides the generated questions. |
| [Settings profile](#settings-profiles) | A saved group of options. |
| [Simulated](#simulated-and-partial-tags) | Scripted answers, without a real model. |
| Snapshot | One saved run with its grades. |
| [Status](#response-statuses) | What happened to a request. |
| Task | A question with its grading rules. |
| Track | Either Replay or Fresh. |
| [Variant](#question-versions) | One version of a problem in a family. |

## Saved snapshots

### Snapshots page

Lists all snapshots saved on this computer, newest first, with their Replay and Fresh scores. Select a row to open the snapshot.

With no saved snapshots the page is a welcome page instead. See [Quickstart](#quickstart).

At the top of the page:

| Control | What it does |
| --- | --- |
| **3 saved on this computer** | Counts the list. Rest the pointer on it to see the folder. |
| **Search snapshots** | Looks for your text in the names of models, providers and benchmarks. If nothing fits, **Clear search** brings the list back. |
| The folder icon | Opens a file from any folder. See [Open a snapshot file](#open-a-snapshot-file). |
| **Compare** | Sets two snapshots side by side. See [Compare two snapshots](#compare-two-snapshots). |
| **New snapshot** | Opens the form for a snapshot. The button is here only while the sidebar shows icons. |

Notices about [unfinished or damaged files](#interrupted-damaged-and-duplicate-files) come next, then the list of [first steps](#first-steps), the [score history](#score-history) and the rows. The rows are grouped under **Last 24 hours**, **Last 7 days**, **Last 30 days** and **Older**. The [baseline](#baseline), the snapshot that others are compared with, has its own group at the top. It is called **Baseline, from another folder** when its file is not one of the saved ones, and **Baseline, its file is no longer here** when the file is gone.

Each row shows:

- A sign for the source of the answers. Two letters stand for a provider, such as **An** for Anthropic or **Ol** for Ollama. A computer stands for any other server on this computer, a flask for a simulation and a sheet for imported answers.
- The name of the model, with the tags **Simulated**, **Partial** or **Recovered** where they apply. See [Simulated and partial tags](#simulated-and-partial-tags).
- The benchmark, the provider and the age, or the date after 30 days. Rest the pointer on them for the exact time in UTC, which may differ from your local time.
- The **Replay** and **Fresh** scores. In a wide window a small bar shows the same score. The text **6/6 graded** counts the answers behind it. If answers are missing, the count comes first, such as **4/6 graded**, and the score of those stands below. A dash means that the snapshot has no such questions.

At the end of a row, the bookmark pins the snapshot as the baseline, and the filled one removes the pin. The two arrows, **Compare with the baseline**, are on the other rows once there is a baseline.

Nothing in the app deletes a snapshot. To remove one, open it, choose **Details** and read its path beside **File**. Delete that file yourself, and it leaves the list.

> Modelshot cannot bring back a file that you deleted. Keep a copy if you may need it again.

In the terminal, `modelshot history` lists the snapshots and `modelshot inspect SNAPSHOT` shows one.

### Open a snapshot file

Opens a snapshot file from any folder, such as a backup or a file from a colleague. The file is read and not modified.

Any of these opens a file:

- **Open snapshot…** under **Tools**, or Ctrl and O. On a Mac, press Command and O.
- The folder icon on the [Snapshots page](#snapshots-page), or **Open a snapshot file…** on the welcome page.
- Dropping the file on the window. If you drop several, only the first one opens. In a Wayland session on Linux, the window does not receive dropped files.
- Starting the app with the path of the file, as in this line for a terminal.

```sh
modelshot-desktop before.modelshot
```

The file dialog starts in your `snapshots` folder and shows files of every kind. Snapshot files usually end in `.modelshot`. A file that ends in `.modelshot-pack` is a benchmark, not a snapshot. You can choose or drop it in the same way, and it opens on the **Benchmarks** page. See [Import a benchmark](#import-a-benchmark).

Before anything is shown, Modelshot checks that the file is whole and works out the automatic scores again from the saved answers. Nothing is sent, and no program inside the file is run. If a check fails, a message above the page says why, and what you had open stays open. The largest size is 64 MiB. See [A file does not open](#a-file-does-not-open).

A passed check means that the file is whole and its scores fit its answers. It does not prove who made the file, or that a model really gave those answers.

The snapshot opens under **This snapshot**. If you use the dialog while a comparison is on the screen, the file becomes the later snapshot of that comparison instead.

The file stays where it is, and it is not added to the list in **Snapshots**. To keep it there, copy it into the `snapshots` folder of your [data folder](#data-folder), under a name that is not in use and ends in `.modelshot`.

You cannot drop a file while a run that you started is in progress, or while a [review](#review-an-answer) is open. A message then asks you to drop it again later. A scheduled run does not get in the way.

Files from the first version of Modelshot open in a simpler view. You can read and export them, but not recheck them.

In the terminal, `modelshot inspect FILE` shows a file. The first characters of an ID, `latest` and `baseline` name a snapshot too.

### Score history

Shows the scores of comparable snapshots over time. The chart appears on the Snapshots page when at least two complete snapshots can be compared.

The title gives the model and a count such as **2 comparable snapshots**. The solid line with filled points is **Replay**, the score on the repeated questions. The dashed line with open points is **Fresh**, the score on new questions. The latest value of each stands at the right. A benchmark that repeats all its questions has no Fresh line. Where both scores are nearly equal, the open point becomes a ring around the filled one.

The scale runs from 0% to 100%. The dates below are the first and the last run, in UTC.

Rest the pointer on a point to see the scores, how many answers are graded and the time. Choose the point to open that snapshot. A pale halo marks the snapshot that is open. The chart needs a pointer. With the keyboard, open the same snapshots from the list below.

Snapshots are comparable when they share the provider, the model, its settings, the benchmark, the Replay questions, the number of attempts and the grading rules. A change to any of them starts a new series, even a change to the timeout or to the request limit. A change to **Stop after reported USD** does not.

The chart leaves out:

- Partial and recovered snapshots, because missing answers could move the line.
- Snapshots made by a [review](#review-an-answer), a [judge](#ai-judge) or a [regrade](#regrade-offline).
- Files from the first version of Modelshot.

The chart follows your newest snapshot that is not left out. If that one is the first of its kind, no chart appears, although older ones may belong together. Take a [recheck](#recheck) with the same settings to continue a series.

Points are evenly spaced in the order of the runs. The distance between two points does not show how much time passed. A falling line does not prove that the model changed.

In the terminal, `modelshot trend` lists the comparable runs of the newest snapshot, with both scores and what changed from run to run. `modelshot trend SNAPSHOT` does it for another one.

### Baseline

The snapshot that other snapshots are compared with. Only one baseline is pinned at a time, and pinning does not modify the file.

Choose a complete snapshot, without the **Partial** tag, of the model you want to follow. Keep the same one for as long as you want to measure against the same point.

To make a snapshot the baseline is also called to pin it. Any of these does it:

- The bookmark on a row of the [Snapshots page](#snapshots-page), or at the top of an open snapshot.
- The list **Baseline** in the title of a comparison. See [Compare two snapshots](#compare-two-snapshots).
- The list **Snapshot to repeat** on the [Schedule](#schedule) page. It offers the 12 newest snapshots, and **Choose a file…** takes one from any folder. If a baseline is set already, **Choose another** shows this list, and **Keep the current one** leaves it.
- A [recheck](#recheck). The snapshot under **Questions to repeat** becomes the baseline once the new run is saved, also if you stopped that run early. If you leave the form without a run, your earlier baseline returns.

A filled bookmark marks the baseline. To remove it, choose the filled bookmark on its row in **Snapshots**. The same sign at the top of an open snapshot only shows the state.

What the baseline does:

- **Compare** shows the open snapshot against it, if both asked the same questions in the same way.
- A new schedule repeats its questions. An active schedule goes on with the snapshot it started with.
- The form for a new snapshot keeps its entries. A permission to run that you gave there is taken back.

**Run offline example** brings a baseline of its own. It goes when you open another snapshot or go to another page of the sidebar, and yours returns if you had one.

Messages about the baseline:

| Message | What it means |
| --- | --- |
| **Baseline pinned. Open another run to compare or start a recheck.** | It is saved and returns the next time you start. |
| **Pinned for this session. Only personal snapshot pins are restored on restart.** | The file is not in your saved list, so it is the baseline only until you close the app. The next start has none. |
| **PARTIAL baseline pinned. Missing answers may bias comparisons.** | Some answers have no grade. A complete snapshot is a better choice. |
| **The pinned snapshot is missing or changed, so nothing is pinned now. Choose a baseline in Snapshots.** | The file was moved, deleted or altered since the last start. Pin another one. |
| **The baseline was changed in the terminal or in another window.** | This window now has the same baseline, or none if it was unpinned there. A form for a new snapshot or a schedule keeps the earlier one until you leave it. |

A file from the first version of Modelshot can be pinned, but its questions cannot be asked again. Choose a newer snapshot for a recheck or a schedule.

In the terminal, `modelshot baseline SNAPSHOT` pins one, `modelshot baseline` shows it and `modelshot baseline --clear` unpins it. It is the same baseline as in the app, and an open window takes it over. If you pin another one there during a run in the window, the result is still compared with the snapshot that the run repeated.

### Simulated and partial tags

Simulated means that the answers are scripted and no model was queried. Partial means that some planned answers have no grade.

They stand beside the model name in lists, on forms and at the top of a result. In a comparison a tag appears when it is true for either snapshot. Rest the pointer on a tag to read what it means.

**Simulated**

The answers were scripted by the **Simulation** provider or by the offline example. They do not measure a real model. A simulated snapshot cannot be compared with a real one.

**Partial**

Some planned answers are missing or ungraded. The usual reasons are:

- Requests failed, timed out, were refused or were cut off. See [Response statuses](#response-statuses).
- The run was stopped, or it reached its request or spending limit.
- An imported answer was left empty.
- A written answer waits for a grade from you or from a judge. See [Review an answer](#review-an-answer).
- A program that the model wrote was saved without being run, or ran out of time. See [Code execution](#code-execution).

A missing answer never counts as wrong. It is left out of the score, so a partial score can look better or worse than a complete one would. Read the count beside it, such as **4/6 graded**, before you trust the number. See [Graded coverage](#graded-coverage).

To find the gaps, open the snapshot, choose **Answers** and then **Ungraded**. Modelshot cannot ask only the missing questions. If requests failed, solve the cause first. Then recheck your baseline again, or take a new snapshot if you have no baseline yet.

**Recovered**

The snapshot was put together from an interrupted run, and every answer has a grade. You can read and compare it like any other. If grades are missing, the tag is **Partial** instead.

Partial and recovered snapshots do not appear in the [score history](#score-history).

In the terminal, the lists and results carry the words `SIMULATED` and `PARTIAL` in the same places.

### Interrupted, damaged and duplicate files

Notices at the top of the Snapshots page list files that need attention. Modelshot does not delete any of them.

**A run was interrupted**

The app or the computer stopped during a run. The file named below, which ends in `.pending`, holds every answer that was saved before the stop. Only runs with a cloud provider or a server on this computer leave such a file.

Choose **Recover offline**. It sends no requests. The saved answers become a snapshot, which opens, usually with the tag **Partial**. The first unanswered question gets the status **Interrupted**, because that request may have been billed. The others are **Cancelled**, because they were never sent. The original file moves to the `recovered` folder of your [data folder](#data-folder), and a message shows where.

If it does not work, a message says why:

| Message | What it means |
| --- | --- |
| **This run is no longer waiting. It ended or was recovered in another window, and the list is up to date now.** | There is nothing left to do. |
| **This run is still going on. Wait until it ends, or stop it.** | It runs in another window or in a terminal. |
| **The answers in this file cannot be read.** | It is damaged, or a newer version of Modelshot made it. It stays in place. Update Modelshot, or move the file away. |

**Invalid snapshot**

The file could not be verified, so it is left out of the list and stays in place. It may be cut off, edited by hand, larger than 64 MiB or written by a newer version. Modelshot also refuses a file that contains a provider key set in the environment of this computer, which means a key stored in the settings of your system or terminal.

Rest the pointer on the file name to see the full path. [Open the file](#open-a-snapshot-file) to read the exact reason, and replace it from a backup if you have one.

**Duplicate files counted once**

Two or more files hold the same snapshot. The list shows it once. The number in brackets counts the extra copies. Open the line to see their paths. You can keep them or delete them.

**Index unavailable. Reading local files directly.**

The list still works, but it can take longer to load. Your snapshots are not affected. See [Rebuild index](#rebuild-index).

The notices are updated when you move, replace or delete one of these files.

In the terminal, `modelshot history` names these files, and `modelshot recover FILE` saves the answers of an interrupted run.

## Take a snapshot

### New snapshot

Runs a benchmark against a model and saves the questions, answers and scores as a snapshot. The form selects the model, the benchmark and the request settings.

Open the page with **New snapshot** in the sidebar, or with Ctrl and N. On a Mac, press Command instead of Ctrl. At the first start **Simulation**, **All correct** and **Quick** are already chosen, so you can take a snapshot without an account, a network or a cost.

The form has these parts:

- **Model** is who answers. See [Provider](#provider) and [Model identifier](#model-identifier).
- **Benchmark** is what gets asked. See [Benchmark size](#benchmark-size).
- **Advanced settings** holds everything else. For a first snapshot you can leave it closed. See [Advanced settings](#advanced-settings).
- **Review questions** shows every question before it is asked. For a cloud provider or a local server with a built-in benchmark, you find it on the next page instead. See [Questions in a run](#questions-in-a-run).

The panel beside the form, or below it in a narrow window, sums up your choices.

- The large number counts the questions. A filled cell is a question that will **repeat on every recheck**. An empty cell is one that will be **new on every recheck**. Answers to repeated questions can be compared one by one. The others show whether a result also holds on questions the model did not get before.
- Below the cells you see who receives the questions. See [Data sent to providers](#data-sent-to-providers).
- A box for programs written by the model appears here for some choices. See [Code execution](#code-execution).

The button at the end of the panel depends on the provider:

| Provider | Button | What it does |
| --- | --- | --- |
| Simulation | **Capture snapshot** | Runs at once, on this computer |
| Cloud, Ollama or Local server | **Review snapshot** | Opens the review. No question is sent yet. |
| Manual import | **Prepare answer sheet…** and **Import answers…** | See [Manual import](#manual-import) |

If the button is gray, a line near it says what is missing:

- **Enter a model identifier to continue.** The name of the model is empty.
- **Type the name of a model instead of an API key to continue.** Your key is in the field for the name.
- **Enter a model name to import answers.** Manual import needs a label for the answers.
- **Correct the problem above to continue.** The red box explains it.
- A sentence in red names a setting that cannot be used, for example a temperature above 2.

To get your first real answers from a cloud provider:

1. Choose the provider under **Cloud** and paste your key into **API key**. See [API key](#api-key).
2. Choose **Load models** and pick a model from the list. See [Model list](#model-list).
3. Keep **Quick** and choose **Review snapshot**.
4. Enter a small number such as 2 under [Max requests](#max-requests), give your consent and start. The snapshot is then **Partial**, but it shows for little money whether the key, the model and the connection work.
5. Take a snapshot without that limit, and use it for later rechecks.

With **Ollama** or **Local server** you start that program first. The rest is the same without a key.

A simulated snapshot cannot be compared with a real one, so your first real snapshot is the start of a separate line. If you try to schedule real rechecks of a simulated snapshot, the Schedule page offers **Take that snapshot**. It opens this form with the provider, the model and the server address you entered there. The other settings are not carried over.

The form keeps your entries while the app is open. A [recheck](#recheck) has its own form, and **Start new instead** leads from there back to this one as you left it. To start with your entries next time, use [Save defaults](#save-defaults).

When the run ends, the result opens. The file is in the `snapshots` folder of your [data folder](#data-folder). To measure the model again later, choose **Recheck** in the result. A second snapshot from this form normally gets other questions, and then the two cannot be compared.

In the terminal, `modelshot snapshot` takes one with your defaults. Each part of the form has an option there.

### Provider

The service or local program that runs the model. The provider determines where the questions are sent and whether requests may be billed.

**Cloud** providers are online services. The form marks them with **may charge your account**. You need an account there and an [API key](#api-key).

- **Anthropic**, known for Claude, **OpenAI**, known for ChatGPT, and **Google Gemini** each run the models of that company.
- **OpenRouter** passes your request on to one of many hosts. The snapshot records which host answered, if OpenRouter reports it. OpenRouter is the only provider that can report a charge for each request, so only here you can use [Stop after reported USD](#stop-after-reported-usd).

**On this computer** holds four choices that need no API key:

- **Simulation** produces scripted answers. No model is asked. See [Simulated responses](#simulated-responses).
- **Ollama** is a separate program that runs models on your own computer. Install it, download a model and start it first. The snapshot records the digest, a fingerprint of the model file, and the quantization, if Ollama reports the same model file before and after an answer. A long question and its answer need more context than Ollama usually gives a model. Modelshot then asks for a longer one, and the model takes more memory while it is loaded.
- **Local server** is any other program on this computer that offers an address in the format of OpenAI, called an OpenAI-compatible endpoint. Modelshot never sends a key to it, so a server that demands one cannot be used.
- **Manual import** is for answers that you collect yourself, for example from a chat window. See [Manual import](#manual-import).

Rest the pointer on a tile to read what it means. On a recheck, on a schedule and during a run, **Simulation** is called **Simulation (offline)**. Away from the tiles, **Local server** is called **Local OpenAI-compatible**.

A key at the end of a tile means that Modelshot has an [API key](#api-key) for that provider. A padlock means that the key is saved, but cannot be read yet, for example because the password store is locked. Neither means that the provider accepted the key.

Modelshot sends text only. It turns no tools on, so a model cannot search the web or run programs through it.

When you choose another provider, some entries go and others stay:

| Entry | What happens |
| --- | --- |
| Model identifier, server address, system prompt | They belong to the provider you typed them for. They leave the form with it and come back when you return to it, as long as the app is open. |
| API key | Each provider has its own. It is not sent to any other, and it is there again when you return. |
| Consent to send and pay, permission to run code | Removed. You give them again. |
| Benchmark, attempts, seed, limits, temperature and the other settings | They stay. |

A value that stays may not suit the other provider. A temperature of 1.5 is too high for **Anthropic**, for example, and a red sentence then says so. If you use a [settings profile](#settings-profiles), it also applies to the next provider, with its own system prompt if it has one.

The cloud connections were tested with prepared replies, not with paid requests. For the first cloud run, set a low [Max requests](#max-requests) value.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Simulation | One of the eight | Yes | Yes |

In the terminal, write `--provider NAME` after `modelshot snapshot` or `modelshot recheck`. The names are `ollama`, `compatible`, `openai`, `openrouter`, `anthropic`, `gemini` and `mock`.

### API key

Authenticates requests to a cloud provider. Modelshot sends the key only to that provider and never writes it to its own files.

You create a key on the website of the provider. **Get a key** above the field opens the right page in your browser. A chat subscription does not always include API access. Create a separate key for Modelshot, so that you can revoke it independently, and set a spending limit at the provider.

Paste it into the field **API key**, which appears as soon as you choose a cloud provider. It shows dots instead of the text. The field is also on the form for a recheck or a schedule, and on the review page. Each provider has its own key.

What happens to the key:

| Place | What Modelshot does with the key |
| --- | --- |
| Memory of the app | Holds it until you choose **Remove key** or close Modelshot, also after a run. |
| The provider it belongs to | Sends it over an encrypted connection with **Load models**, with Enter in the key field of the form, and with every request of a run you authorized. With **OpenRouter** also to ask for the charge of a request. |
| Any other provider, or a server on this computer | Never sends it there. |
| Snapshots, reports, preferences, saved models and profiles | Never writes it there. |
| Password store of your system | Only if you tick a box. See [Remember a key](#remember-a-key). |

Typing or pasting a key sends nothing. If you change or remove it, you give your consent to a run again. A schedule takes its own copy of the key when it starts and keeps it in memory until it ends, even if you remove the key from the field. Copies in the clipboard are outside the control of Modelshot.

You can also set an environment variable before you start Modelshot. The field then shows dots, and the line below it says, for example, **Using OPENAI_API_KEY from the environment**. **Change** lets you paste another key for this session. A value with a space inside, or one that begins like the key of another provider, is never used, and the line says so.

| Provider | Environment variable |
| --- | --- |
| Anthropic | `ANTHROPIC_API_KEY` |
| OpenAI | `OPENAI_API_KEY` |
| Google Gemini | `GEMINI_API_KEY` |
| OpenRouter | `OPENROUTER_API_KEY` |

A key in the field wins over the variable. If you change a variable, restart Modelshot. It does not read `.env` files.

The line below the field tells you how things stand:

- **No key yet.** A run with this provider needs a key.
- **Key ready**: a run would use this key. Modelshot has not loaded the list of models with it yet. The line can add where it comes from: an environment variable, the password store or this session.
- **Key accepted**: the provider sent its list of models. This does not prove that your account has credit.
- **The key is incomplete or contains spaces. Copy it again.** It is shorter than 8 characters or contains a space.
- **This looks like a key for Anthropic, not for OpenAI.** Choose the other provider or paste the other key.
- **OpenAI did not accept this key. Copy it again or create a new one.** The provider refused it.

A run stops at once if the provider refuses the key with the number `HTTP 401` or `HTTP 403`, and the rest of the questions are listed as **Not sent**. `401` usually means a wrong or revoked key, `403` a missing permission. Google says `HTTP 400 API_KEY_INVALID` instead, and the run stops as well. A provider can also refuse it with another number, and then the run stops after three failures.

> Paste a key only into this field. Do not type it as a model identifier or into a system prompt, because those are saved in the snapshot. Modelshot refuses to save a text that contains a key it knows, but it cannot recognize every key.

If a reply repeats your key, Modelshot throws the reply away and stops the run. See also [Requests fail](#requests-fail).

In the terminal, a run takes the key from the environment variable of the provider, or else the one you saved. `modelshot snapshot --key-from ask` asks for one and forgets it at the end.

### Remember a key

Stores an API key in the password store of the operating system. The key is not saved unless you select this option, and it is never written to a Modelshot file.

Paste a key first. Then tick **Save this key securely in GNOME Keyring** below the field. On Windows the box says **Save this key securely in Windows Credential Manager**. It is empty until you tick it, and each provider has its own. The review page shows the key without this box. At the next start Modelshot reads the key and puts it into the field, where it wins over an environment variable. While no box is ticked, Modelshot does not open the password store.

| System | Where the key is kept |
| --- | --- |
| Linux | In GNOME Keyring, if it is set up, running and has a password. Modelshot refuses every other store, such as KWallet or KeePassXC, because it cannot check how they write their files. |
| Windows | In Windows Credential Manager, for this computer only. It does not travel with a work account. |
| macOS | Nowhere. The box is missing. A Mac ties a saved key to the signature of the program. The signature of Modelshot changes with every version, so each update could ask for your password again. |

Without the box, paste the key once after each start or set an environment variable. See [API key](#api-key).

The store keeps the key encrypted. Someone who gets your disk, a backup or a copy of your files cannot read it without your password. It is only as safe as that password, which is usually the one you sign in with. On Windows, an account without a password does not protect the key, and Modelshot cannot notice that.

It does not protect the key from a program that runs under your own account, because such a program can ask the store for it as Modelshot does. It also does not protect the key from an administrator of the computer.

> Leave the box empty on an account that you share with others.

On Linux, Modelshot tests the store before each saving. It saves a made-up value first, looks at the files of the keyring and deletes the value again. The key follows only if an encrypted file was written and the value is not readable in it. In your list of passwords the entry is called `Modelshot: Anthropic API key`, or the same with another provider.

To delete a saved key:

- Untick the box. The saved copy is deleted, and the key in the field works until you close Modelshot.
- Choose **Remove and delete** beside the field. This empties the field too.

What you may see below the box:

- **Optional. An unsaved key is lost when Modelshot closes.** The box is empty, and nothing is saved.
- **Saved and encrypted. Clear the box to delete it.** The store has the key that is in the field.
- **An earlier key is still saved. Tick the box to replace it.** You typed another key. **Use it** brings the saved one back, and **Delete it** deletes it.
- **Your key is saved. The password store is locked.** Choose **Unlock**. Your system may ask for your password. Modelshot never opens a locked store on its own.
- **No password store is available on this computer, so the key was not saved.** Other sentences that end like this give another reason. The key works until you close Modelshot, and nothing was saved.
- **Your password store has no password, so it would keep the key as readable text. The key was not saved.** Give your keyring a password, then tick the box again.
- **Nothing shows that your password store would encrypt the key, so it was not saved. Modelshot can only check GNOME Keyring.** You probably use another store.
- **Your password store no longer has a password, so this key is readable in its file. Clear the box to delete it.** The password was removed later. Also consider replacing the key at your provider.
- **The saved copy could not be deleted.** The rest of the sentence says where to delete it by hand.
- **Another program saved a newer key, so nothing was deleted.** A terminal or another window of Modelshot replaced the key. To delete the newer one, choose **Delete it**.

The file `kept-keys.json` in your [data folder](#data-folder) lists the providers for which you ticked the box. It holds no key.

In the terminal, `modelshot key save PROVIDER` keeps a key in the same place, `modelshot key list` shows which ones are kept and `modelshot key forget PROVIDER` deletes one.

### Model identifier

The model name that the provider's API expects. Modelshot sends it with every request and records it in the snapshot.

Type it, or select it from the list that the provider sends. See [Model list](#model-list). The name in a chat window is often a different one.

- **OpenRouter** uses names of the form `VENDOR/MODEL`.
- **Google Gemini** needs the bare name, without `models/` in front.
- **Ollama** and **Local server** use the names of the models that you installed there.
- **Manual import** calls the field **Model name**. Any label will do.

On a recheck or schedule the name of the earlier snapshot is filled in. **Change model** opens the field.

Without the list, Modelshot does not check the name before a run. A wrong name usually leads to the status **Provider error**, and the run stops after three identical failures. With the list, a name that is missing from it shows **Not in the list of OpenAI. It is sent exactly as typed.** You can still use it.

Some names are aliases, which a provider can move to a newer model at any time. So Modelshot also records the name and version that an answer reports. See [Model and configuration](#model-and-configuration).

To use the same model again without typing, choose **Save this model** below the field. See [Saved models](#saved-models).

> Never type an API key here, because the name is sent and saved with the snapshot. A text that begins like a known key is refused with **This looks like an API key.** Modelshot cannot recognize every key.

A name that cannot be used shows **Not a model identifier. It is too long or has a hidden character.** or, for Google, **Not a model identifier of Google Gemini.** with the way to correct it.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Empty | 1 to 256 bytes, about as many letters | Yes | Yes |

In the terminal, write it after `--model`, as in `modelshot snapshot --provider ollama --model llama3.2`.

### Model list

Requests the list of available models from the provider. No benchmark questions are sent.

Choose **Load models** beside the model identifier. For a cloud provider you need an [API key](#api-key) first, and this request sends the key to that provider. Pressing Enter in the key field does the same. Modelshot never asks for the list on its own, neither while you type nor when you open a page. **Cancel** stops waiting, and **Refresh** asks again.

The list opens below or above the field. Type a part of the name to shorten it, move with the arrow keys and press Enter, or click a row. The arrow at the right of the field opens it again. Nothing is chosen for you.

What a row and the line below the field can tell you depends on the provider:

| Provider | Shown besides the identifier |
| --- | --- |
| Anthropic | Name, release day, input tokens, day of retirement |
| OpenAI | Release day, day of retirement |
| Google Gemini | Name, input tokens |
| OpenRouter | Name, release day, input tokens, day of retirement |
| Ollama and Local server | Only the identifier |

Each detail appears only if the provider reports it. Input tokens are the size of the context window. **Deprecated** or a day of retirement means that the provider plans to remove the model, and then a later recheck may fail. Where a row has no room for the day, only **Retires** stands there, and the day appears when you point at it. Choose another one if you want to follow it for a long time.

Where the provider gives dates, the newest models come first. Models that probably do not answer a single question in text stand at the end, under **Other uses, like images, sound or batches**. The list has at most 5,000 entries. If it is longer, you can still type the exact name of any other model.

The request does not count toward [Max requests](#max-requests). The providers do not say whether it is free. The list stays in memory only and is not part of a snapshot. If you edit the key or the server address, it is discarded.

If it does not work:

- **OpenAI did not accept this key. Copy it again or create a new one.** Correct the key.
- **OpenAI does not let this key list models. You can still type the exact ID.** The key may still be good for questions.
- **OpenAI is limiting requests. Wait a moment and try again.**
- **Could not reach OpenAI. Check the internet connection and try again.**
- **OpenAI did not answer in time. Try again.** Modelshot waits 20 seconds for a cloud provider and 5 seconds for a local server.
- **No server responded at** and an address means that your local server is not running or uses another address. See [Server address](#server-address).
- **Your local server asks for a key, and Modelshot sends none to local servers.** Turn that demand off in the server.

These lists were tested with simulated servers, not with real accounts.

In the terminal, `modelshot models --provider PROVIDER` prints the same list.

### Saved models

A local list of frequently used models. Selecting an entry fills in the provider, the model identifier and the server address.

Enter a model in the form, then choose **Save this model** below the identifier. The line then says **Saved on this computer**, and **Edit…** beside it opens the entry. You can save models of every provider except **Simulation** and **Manual import**. No key is saved.

Once you have one, a list stands above the providers. It names the saved model that is in the form, or says **Choose a saved model**. A choice there sends nothing. It changes the provider, the identifier and the server address, and it removes your consent, so you review the run again. The benchmark, the seed and the settings stay. A system prompt you typed for another provider does not come along.

**Manage…** beside the list opens the window **Saved models**. You also reach it from the [search](#search).

- **Use** puts the model into the form. The one that is there already is marked **In the form**.
- **Edit** opens the entry. **Alias (optional)** is a short name of your own with at most 80 characters. The list then shows it in front of the identifier. Finish with **Save changes**.
- The cross deletes the entry at once, without a question. **Undo** brings it back until you do something else or close the window.

You can keep up to 200 models. Editing or deleting one changes no snapshot.

- **This model is already saved.** The same provider, identifier and address are in the list.
- **Another model of this provider has the same alias.** Choose another alias.
- **This entry was changed in another program. Open the list again.** Another Modelshot process changed the entry.
- **This holds what looks like an API key, which is never kept here. Take it out.** You typed a key as the identifier or the alias. It was not saved. Write the name of the model there, and the key in its [own field](#api-key).
- **Could not save your models and profiles:** The rest of the line gives the reason, such as a full disk or a missing permission. Nothing changed.

The entries are in the file `saved.json` in your [data folder](#data-folder), as readable text. It also holds your [settings profiles](#settings-profiles). The command line uses the same file.

If the file is damaged, you see **The saved models and profiles cannot be read.** Everything else works, and nothing writes over the file. **Details** explains it. **Keep old file and start over** moves the file into a folder whose name starts with `saved-before-reset-` and begins an empty list.

In the terminal, `modelshot saved model list` shows them, and `modelshot snapshot --saved-model NAME` uses one.

### Simulated responses

Selects the scripted answers of the simulation. No model is queried, so the scores only illustrate how Modelshot works.

- **All correct** gives the expected answer to every question.
- **Some incorrect** gives a wrong answer to the first and third of every six questions. With **Quick**, 4 of 12 answers are wrong, and both scores are 66.7%.
- **Some unavailable** gives no answer to the first two of every six questions. They get the statuses **Timeout** and **Rate limited**. The score of the remaining answers is still 100%, but the snapshot is **Partial**. This shows why you should read the number of graded answers beside a score.

To see a complete comparison, capture **All correct**, choose **Recheck** in the result, and capture again with **Some incorrect**. You find the choice under **Change model**.

Two kinds of [extra tasks](#extra-tasks) get no grade at first, even with **All correct**. They need a person or a container.

Every such snapshot carries the tag **Simulated** and cannot be compared with a real one. Its details, its reports and the command line call the three choices `perfect`, `regressed` and `flaky`.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| All correct | One of the three | Yes | Yes |

In the terminal, use `modelshot snapshot --model mock:perfect`, `mock:regressed` or `mock:flaky`.

### Benchmark size

Sets the number of questions in the run. Larger benchmarks take longer, may cost more and can detect smaller changes.

| Choice | Questions | Input, about |
| --- | --- | --- |
| **Quick** | 6 Replay and 6 Fresh | 14,000 tokens |
| **Standard** | 25 Replay and 25 Fresh | 95,000 tokens |
| **Thorough** | 50 Replay and 50 Fresh | 240,000 tokens |

Replay questions repeat in every recheck, and Fresh ones are different each time. The estimate is for mixed difficulty and one attempt, without the answers. [Extra tasks](#extra-tasks) add to the number on the tile.

Use **Quick** to check that a connection works, and a larger size to follow a model over time. With enough questions, a comparison also shows a range of uncertainty. With **Mixed** difficulty, **Standard** can give it for the Replay questions and **Thorough** also for the Fresh ones. **Quick** gives none. See [Interpreting score changes](#interpreting-score-changes).

Choose before your first snapshot. A [recheck](#recheck) keeps the size and the Replay questions, so the two can be compared.

**Your own** asks your own questions instead. The tile opens a list:

- Every benchmark in [your library](#your-library), with its version and number of questions. If two would look the same, each one also says what only it has, such as its author or its terms. Choose one to use it.
- **Write a new benchmark** leads to the Benchmarks page. See [New benchmark](#new-benchmark).
- **Choose a file…** takes a benchmark file from any folder. Its name ends in `.modelshot-pack`. This does not add it to your library.

The tile then shows the name and the number of questions, and a line below says **Choose a built-in size to stop using it.** If its questions come in several versions, the line says that too. See [Question versions](#question-versions). [Extra tasks](#extra-tasks), [Difficulty](#difficulty) and [Save defaults](#save-defaults) are for built-in sizes only and disappear. **Review questions** in the form shows every question of the file, for every provider.

Modelshot reads the file when you choose it. If you change the file afterwards, choose it again.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Quick | A built-in size or your own benchmark | Only a built-in size | Yes |

In the terminal, use `modelshot snapshot --preset quick`, `standard` or `thorough`. `--pack NAME` uses a benchmark of your own.

### Advanced settings

Extra tasks, attempts, limits and generation settings. The default values are suitable for a first snapshot.

What you see depends on the provider and on the benchmark:

| Option | Shown for |
| --- | --- |
| [Extra tasks](#extra-tasks), [Difficulty](#difficulty) | A new snapshot with a built-in benchmark |
| [Attempts per task](#attempts-per-task) | A new snapshot |
| [Seed](#seed) | A new snapshot, or a recheck as **Fresh seed**, unless the questions of the benchmark are fixed |
| [Server address](#server-address) | Ollama and Local server |
| [Settings profile](#settings-profiles), [Output token cap](#output-token-cap), [Retries](#retries), [Timeout](#timeout), [Temperature](#temperature), [Top p](#top-p), [System prompt](#system-prompt) | Cloud providers, Ollama and Local server |
| [Reasoning effort](#reasoning-effort) | OpenAI, OpenRouter and Local server |
| [Save defaults](#save-defaults) | A new snapshot with a built-in benchmark |

A schedule repeats the questions of its baseline, so it offers only the settings of the requests. The line is missing when none of these options applies.

In a number field, use the minus and plus buttons, click it to type a value, or drag it. A text that is no whole number, such as `4k`, leaves the value as it was. A text field with a red outline holds a value that cannot be used.

A closed line can hide a wrong value. The button is then gray, and a red message near it says what is wrong, for example **Temperature must be between 0 and 2.** Open the line to correct it.

In the terminal, nothing is folded. `modelshot snapshot --help` shows every setting.

### Extra tasks

Adds longer tasks to a built-in benchmark. Each task adds two questions: one Replay question and one Fresh question.

- **Written rubric** asks for a short explanation under an invented company policy, worth 3 points. A person or a second model has to grade it. Until then it shows **Awaiting a human or AI rubric review.** See [Review an answer](#review-an-answer).
- **Rust submission** asks for a complete program in the language Rust, worth 31 points. Modelshot grades it only if you let the program run in a container. See [Code execution](#code-execution).
- **Multi-file repair** shows three small Rust files with two mistakes and asks for the repairs and the results, worth 6 points. Modelshot grades it at once and runs no code.

An answer without a grade makes the snapshot **Partial** and keeps it out of the [score history](#score-history), even if you review it later. Add the first two only if you plan to grade them.

A graded extra task also removes the range of uncertainty for the Fresh score, because it has no second question of its kind.

With **Mixed** difficulty all of them are level 1 in **Quick**, level 2 in **Standard** and level 3 in **Thorough**. A fixed [difficulty](#difficulty) applies to them too.

In the list of questions they are called **Grounded explanation**, **Rust stdin** and **Rust repository repair**. In the score each counts as one question, whatever its points.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| All off | On or off, each | Yes | Yes |

In the terminal, add `--code`, `--writing` or `--repository` to `modelshot snapshot`.

### Difficulty

Sets the difficulty of the questions in a built-in benchmark, from 1 to 3. Higher levels use longer lists, more rules and longer documents.

- **Mixed** takes the three levels in turn. **Quick** then has two questions of each level among the repeated ones and two among the others. Keep it if you have no reason for another.
- **1** is short. All questions of **Quick** together are about 2,500 tokens long.
- **2** is in between, with about 14,000 tokens.
- **3** contains long texts to search. All questions of **Quick** together are about 64,000 tokens long, and one alone can have 32,000. That takes more time, costs more with a paid provider, and has to fit into what your model can read at once.

Choose a fixed level if a model solves everything at **Mixed**, or almost nothing. A score that is always 100% or 0% cannot show a change.

The levels are steps in how the questions are built. Nobody has measured how hard they are for people or models. Level 3 is not three times as hard as level 1.

A [recheck](#recheck) keeps the difficulty. Snapshots with different ones cannot be compared.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Mixed | Mixed, 1, 2 or 3 | No | Yes |

In the terminal, use `modelshot snapshot --difficulty 2`.

### Attempts per task

The number of times each question is asked in one run. Several attempts show how much the answers vary under identical settings.

A model can answer the same question differently twice. With one attempt you cannot tell a stable mistake from an unlucky one. With several, the score of a question is the average of its graded attempts, and the results show the range within a task. See [Scores by skill](#scores-by-skill).

The number multiplies the requests, the time and the possible cost. **Quick** with 3 attempts sends 36 requests instead of 12. The panel then says **3 attempts per question, 36 in total.**

Each attempt is a separate request. The model does not see its earlier answers.

One attempt is enough for a first look. It is also the only setting with which a comparison shows the exact test. A recheck keeps the number, because snapshots with different numbers cannot be compared.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| 1 | 1 to 10 | Yes | Yes |

In the terminal, use `modelshot snapshot --repeats 3`.

### Seed

Determines which questions are generated. The same seed produces the same questions.

Leave the field empty. It then shows **Automatic**, and the current date and time become the seed.

Type a number if someone else should get your exact questions, or if you want to test two models on the same ones. For example, `42` always gives the same questions with the same size, extra tasks and difficulty, as long as the version of the question generator is the same.

The seed never reaches the model, and it does not make the answers repeat.

On a recheck the field is called **Fresh seed**. It chooses only the Fresh questions, because the Replay questions stay as they are. If your seed would repeat an earlier question, Modelshot uses another one. A message then names both seeds.

A benchmark of your own whose questions have only one version has no seed. The snapshot shows its seeds under [Model and configuration](#model-and-configuration).

If the text cannot be used, the field gets a red outline and the panel shows **Seed must be a whole number from 0 to 18446744073709551615.** Correct the number or empty the field.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Automatic | Empty, or a whole number from 0 to 18446744073709551615 | No | Yes |

In the terminal, use `modelshot snapshot --seed 42`.

### Settings profiles

A named set of request limits and generation settings. Apply a profile to use the same settings with different models.

A profile holds these values:

- [Output token cap](#output-token-cap), [Max requests](#max-requests), [Retries](#retries) and [Timeout](#timeout)
- [Temperature](#temperature), [Top p](#top-p) and [Reasoning effort](#reasoning-effort)
- a [system prompt](#system-prompt), if you include one

It does not hold the model, the server address, the benchmark, the attempts, the seed, the spending stop, a key or any permission.

To make one, set the values in the form and choose **Save as profile…** in **Advanced settings**. The window opens with the values of the form. Enter a **Profile name** of at most 80 characters, check the values and choose **Save profile**. A field you empty keeps the default that is shown in it. **Include a system prompt** is off at first. If you turn it on, the text is sent with every request that uses the profile and saved in each snapshot, so never put a key in it.

To use one, choose it in the list **Settings profile**. It sets every value of the profile, and what the profile leaves out returns to its default. There are two exceptions. A system prompt you typed stays unless the profile brings its own, and [Stop after reported USD](#stop-after-reported-usd) stays. Your consent is removed, and nothing is sent.

The list shows what is in the form:

- **Default settings** means that every value is at its default. Choose it to return there.
- **Your own settings** means that you changed values without a profile.
- A name means that profile. If you change a value afterwards, the name is followed by **changed**.

The lines below the list say what the choice does, for example **Partial: asks at most 5 of the 12 planned questions and attempts.** or **Anthropic takes no reasoning effort, so it is left out.** Read them, because a profile can also remove or raise a limit you set.

**Manage…** opens the window **Settings profiles**. You also reach it from the [search](#search). **New profile** starts one with empty fields. Select a profile to see its values. **Use this profile** puts them into the form, and **Edit**, **Duplicate** and **Delete** do what they say. **Undo** brings a deleted profile back until you do something else or close the window. If you edit a profile that is in use, the form follows.

You can keep up to 200 profiles. They are in the file `saved.json` in your [data folder](#data-folder), as readable text. The command line uses the same ones. [Save defaults](#save-defaults) does not remember which profile you used. **Simulation** and **Manual import** send no requests, so a profile changes nothing there.

In the terminal, `modelshot saved profile list` shows them, and `modelshot snapshot --saved-profile NAME` uses one.

### Server address

The address of a local model server. Required only if the server does not use its default address.

The field **Server address on this computer** appears for **Ollama** and **Local server**. Leave it empty if the gray address in it is right:

- `http://127.0.0.1:11434` for Ollama
- `http://127.0.0.1:8080` for Local server

The number at the end is the port. The server usually prints it when it starts. If yours says 1234, type `http://127.0.0.1:1234`. The server of llama.cpp uses 9931 since its version 0.7.0, LM Studio uses 1234 and vLLM uses 8000.

Three forms are allowed. Replace `PORT` with a number from 1 to 65535:

- `http://127.0.0.1:PORT`
- `http://localhost:PORT`
- `http://[::1]:PORT`

Leave out any path such as `/v1` and the slash at the end. Modelshot adds the rest. An address on another computer or on the internet is refused, and so is `https`. A message that starts with **The server address must be http://** then shows an example of a right one.

To check the address, choose **Load models**. If a list appears, the server answers. See [Model list](#model-list).

The address belongs to its provider. If you choose another provider, it leaves the form and comes back when you return.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| The usual address | An address on this computer | Yes | Only if you type one |

In the terminal, use `modelshot snapshot --endpoint URL`.

### Output token cap

The maximum number of output tokens per answer. An answer that reaches the cap is cut off.

A token is a word or a piece of one. In English it is about four letters, so 512 tokens are about 2,000 letters. Most answers here are far shorter.

An answer that reaches the cap gets the status **Truncated**. Modelshot keeps the text but gives it no grade.

Raise the cap if you see that status. This often happens with models that reason before they answer, because many providers count the hidden reasoning as output. Such a model can use up the whole cap and return no text at all. Try 4,096 in that case.

A higher cap also raises the most that a run can cost. The review page shows the cap multiplied by the number of requests as **output tokens at most**.

The buttons change the value in steps of 128.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| 512 | 1 to 32,768 | Yes | Yes |

In the terminal, use `modelshot snapshot --max-output-tokens 2048`.

### Retries

The maximum number of times a request is repeated after a temporary failure. A wrong answer is never retried.

A retry follows a lost connection, a timeout, a reply that says you sent too many requests, or an error inside the server. The first one waits half a second, the second one second and the third two seconds. If the provider asks for a longer pause, Modelshot waits that long. A pause of more than 30 seconds, or longer than your [timeout](#timeout), ends the run instead.

Use 1 or 2 for a connection or provider that fails now and then. Keep 0 if you prefer a missing answer to a second request. The result shows how many retries were used.

> A failed request can still be billed, and so can each retry.

Retries also count toward [Max requests](#max-requests).

After three identical failures in a row, across all questions, the run stops, and the rest are listed as **Not sent**. Retries count too. An invalid, refused or cut off reply does not count. Once an answer has arrived, a question that is too long for the model or for the memory of your computer does not count either. With 2 or 3 retries, one question that keeps failing in the same way ends the run.

A value in [Stop after reported USD](#stop-after-reported-usd) turns retries off.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| 0 | 0 to 3 | No | Yes |

In the terminal, use `modelshot snapshot --retries 2`.

### Timeout

The number of seconds to wait for each answer. An answer that times out is recorded as missing, not as wrong.

The field is called **Timeout (s)**. Modelshot asks for the whole answer in one piece, so a reply usually begins only when the answer is complete. If no reply has begun when the time is over, or if a reply begins and then pauses for that long, the status is **Timeout**. A provider can also report a timeout of its own.

Raise it for a slow local model, or for a model that reasons for a long time before it answers. If several answers have the status **Timeout**, try 300. A model on your own computer can also need extra time for the first question, while it loads.

A long timeout makes a run with a dead connection last longer. After three timeouts in a row the run stops.

A provider can finish and bill an answer that you no longer wait for.

The buttons change the value in steps of 10.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| 90 | 1 to 900 seconds | No | Yes |

In the terminal, use `modelshot snapshot --timeout-seconds 180`.

### Temperature

Controls the randomness of the model's output. Lower values produce more consistent answers, higher values more varied ones.

Leave the field empty. It then shows **Default**, Modelshot sends no temperature, and the provider decides. That is right if you want to see the model as most people use it.

Type `0` if you want the answers to vary as little as the model allows. It is not a guarantee. Many models can still answer differently at 0.

Some models refuse a temperature. Then the requests fail with **Provider error**. Modelshot never changes the value on its own to avoid this. Empty the field and run again.

Keep the same value for snapshots that you want to compare. A change in temperature can change the score without any change in the model.

Write decimals with a point or a comma, as in `0.7` or `0,7`. A value that cannot be used shows one of these messages:

- **Temperature must be a number from 0 to 2.**
- **Temperature must be between 0 and 2.**
- **Anthropic accepts a temperature between 0 and 1.**

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Default, not sent | 0 to 2, with Anthropic 0 to 1 | No | Yes |

In the terminal, use `modelshot snapshot --temperature 0`.

### Top p

Restricts sampling to the most probable tokens whose combined probability reaches this value. A value of 1 applies no restriction.

At each step a model has a list of possible next words, each with a probability. With `0.9`, it chooses only among the most likely words that together make up 90%.

Leave the field empty. It then shows **Default**, Modelshot sends no value, and the provider decides.

If you want to influence how varied the answers are, change [Temperature](#temperature) or this value, but not both. Otherwise you cannot tell which of them had an effect. Some models refuse one of them or the two together, and then the requests fail.

Keep the same value for snapshots that you want to compare.

Write decimals with a point or a comma. A value that cannot be used shows **Top p must be a number from 0 to 1.** or **Top p must be between 0 and 1.**

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Default, not sent | 0 to 1 | No | Yes |

In the terminal, use `modelshot snapshot --top-p 0.9`.

### Reasoning effort

Sets how much reasoning supported models perform before they answer. Higher values take longer and usually use more billed tokens.

The field appears only for **OpenAI**, **OpenRouter** and **Local server**. For the other providers Modelshot sends no effort, even if a value from before is still in the form or a [settings profile](#settings-profiles) holds one.

- **Default** sends nothing, and the provider decides.
- **minimal**, **low**, **medium**, **high** and **xhigh** ask for more and more thinking.

Not every model knows this setting, and not every model knows all five words. If yours does not, the provider may refuse the request or ignore the setting. Modelshot cannot tell whether it was ignored.

The hidden thinking can count toward the [output token cap](#output-token-cap). If you choose more effort and answers become **Truncated**, raise the cap. If they become **Timeout**, raise the [timeout](#timeout).

Two snapshots with different effort show the effect of the setting together with any change in the model. Keep it the same if you want to follow one model.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Default, not sent | Default or one of five levels | No | Yes |

In the terminal, use `modelshot snapshot --reasoning-effort low`.

### System prompt

An instruction sent to the model with every question, such as a role or a rule. Use it to test a model under the conditions of your own application.

Leave it empty for a plain test of the model. Fill it in if your app always sends the same instruction and you want to know how the model does with it.

An instruction can lower the scores without any fault of the model. The questions ask for exact forms, such as only a number. If your text says "always explain your answer", correct answers can miss the required form.

The text goes out with every question and adds to the input tokens each time. An instruction of 400 letters adds about 100 tokens to every request.

> The full text is stored in every snapshot, readable for anyone who gets the file. Do not put passwords, keys or private data in it.

The review page shows it again under **System prompt included**.

A system prompt goes only to the provider for which you typed it. If you choose another provider, the text leaves the form, and a line says, for example, **The system prompt was for Anthropic. OpenAI does not get it.** Choose **Send it here too** if the other provider may have it. If you return to the first provider, the text is there again.

To keep a system prompt for later runs, include it in a [settings profile](#settings-profiles).

A text that is too long shows **System prompt exceeds 16 KiB.** One that holds what looks like an API key is refused, because the prompt is sent and saved with the snapshot.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Empty | Up to 16 KiB, about 16,000 letters | No | Yes |

In the terminal, use `modelshot snapshot --system TEXT`, or `--system-file FILE` for a longer one.

### Save defaults

Saves the main choices of this form as defaults for new snapshots. API keys and permissions are never saved.

| Remembered | Not remembered |
| --- | --- |
| Provider and model identifier | Difficulty and seed |
| Benchmark size and extra tasks | Retries and timeout |
| Attempts per task | Temperature, top p and reasoning effort |
| Output token cap | System prompt and the chosen settings profile |
| Server address, for a local server | Max requests and the spending stop |

After you choose it, a message confirms: **Saved the model, server address, benchmark, extra tasks, attempts and token cap. Keys and permissions are never saved.**

The model identifier must not be empty. Otherwise you see **Enter a model name before saving these defaults.** and nothing is saved. **Could not save your defaults:** comes with the reason, such as a full disk or a missing permission.

To keep several models, or settings such as the temperature, use [Saved models](#saved-models) and [Settings profiles](#settings-profiles). An API key is kept only with its own box. See [Remember a key](#remember-a-key).

The choices go to the file `preferences.json` in your [data folder](#data-folder). The command line uses the same file.

The button is at the end of **Advanced settings**. It is missing when you use your own benchmark, on a recheck or schedule, and while the preferences file is damaged. See [Damaged preferences](#damaged-preferences).

In the terminal, `modelshot config --provider PROVIDER --model MODEL` saves them, and `modelshot config` shows them.

### Questions in a run

Built-in benchmarks test six skills, and every question has one known answer. Half of the questions repeat on every recheck and half are new.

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

Below it stands every question with its name, such as `replay-001`, its skill and its full text. **Show the whole text**, or a button that names the number of lines, opens a long one, and **Show less** closes it. What you see is exactly what will be asked. Changing the form can change the questions. The expected answers are not shown.

For a schedule the list is called **Benchmark details**. It says **Replay questions repeat. Fresh questions are selected at run time.** With a built-in benchmark it shows only the Replay questions. With your own benchmark it shows every version that a run may ask.

The questions of your own benchmark are the ones in its file. See [Question versions](#question-versions).

In the terminal, `modelshot snapshot --dry-run --show-questions` prints them and sends nothing.

### Data sent to providers

Shows the destination of the prompts before anything is sent. The destination depends only on the selected provider.

The form sorts the providers into two groups. Those under **Cloud** are online services and **may charge your account**. Those under **On this computer** need no API key. The panel beside the form then says it for your choice:

| What the panel says | Provider | Who receives the questions |
| --- | --- | --- |
| **Stays on this computer** | Simulation | Nobody. The answers are scripted. Nothing is sent and nothing is billed. |
| **You collect the answers** | Manual import | Whoever you give them to. Modelshot sends nothing. What you paste into a chat goes to the service behind it. |
| **Goes to a server on this computer** | Ollama, Local server | Only that server. It could pass the text on to the internet, for example if it offers cloud models. Modelshot cannot see that, so use a server you trust. |
| **Goes to Anthropic**, or the name of another cloud provider | Cloud | That company, over an encrypted connection to its fixed address. OpenRouter passes the questions on to another host. |

Each request to a model contains:

- the model identifier and the text of one question
- your [system prompt](#system-prompt), if you entered one
- the output token cap, and temperature, top p or reasoning effort if you set them
- your [API key](#api-key), for cloud providers only and only for the provider it belongs to

The expected answers, the grading rules, the hidden tests and the seeds are never sent to the model you test. If you start an [AI judge](#ai-judge) later, that second model receives one written answer with its question, expected answer and rules. No server of Modelshot receives the questions, answers or keys of a run.

Other requests hold no question:

- **Load models** asks a provider or local server for its list of models. It sends your key to a cloud provider. See [Model list](#model-list).
- For **OpenRouter**, Modelshot may ask a second time for the charge of a request.
- For **Ollama**, it asks for the list of installed models before and after a question. At the start of a run, and after a question or an answer that did not fit, it also asks which context the loaded model has.
- The [Marketplace](#marketplace-page) loads its public list, and a benchmark when you read or download it there. No key goes with it.
- With an [account in the marketplace](#marketplace-account), what you publish, rate, write or report goes there when you press the button that sends it. A published benchmark is public with all its questions and answers.

In the terminal, add `--dry-run` to `modelshot snapshot` and read the line that starts with `Goes to`. Nothing is sent.

### Code execution

Runs programs written by the model inside an isolated container to grade them. If code execution is off, the programs are saved without a grade.

Only the extra task **Rust submission** asks for such programs. See [Extra tasks](#extra-tasks). The box stands beside the form for **Simulation**, if the benchmark has that task, and always for **Manual import**, because an answer sheet can hold such programs. For the other providers, and for every schedule, it is on the review page if the benchmark has the task.

The box **Run Rust submissions only with verified Docker limits** is empty at every start. It empties again when you leave the page, change a limit or the key, or start a run. It is never saved.

A program written by a model can contain anything, so Modelshot never runs one directly on your computer. It needs Docker, a separate program that runs software in containers, which are closed off from your files. To prepare it:

1. Install Docker on this computer, with Linux containers. A Docker on another computer is refused.
2. Download the one image that Modelshot accepts. An image is the ready-made content of a container. Modelshot never downloads it by itself.
3. Check the result with `modelshot sandbox`. It names the image and then says `Docker is ready`, or `no Rust program can run here` with the reason.

```sh
digest=996ea1f6b13cbc7c6af06cca5e109a178aadc9717bfcd58ca64240f9bbc15e7c
docker pull rust@sha256:$digest
modelshot sandbox
```

These lines are for a terminal on Linux or macOS. On Windows, type the long number directly after `sha256:`.

Each program gets its own container without network and without access to your files. It may use one processor, 768 MiB of memory, 15 seconds to compile and 3 seconds to run.

- A program that does not compile, stops with an error or prints more than 16 KiB gets no points.
- A program that takes too long gets no grade. The answer shows **Sandbox deadline exceeded. No correctness score.**
- If the box was empty, the program is saved without a grade. The answer shows **Running code was not allowed for this run, so this program was saved and not run.**
- If Docker was not ready or failed, there is no grade either. The answer shows **The sandbox was not available or failed, so this program has no score. The diagnostics say why.**

**Tests and diagnostics** below the answer holds the details. If Docker was not ready, it lists what Modelshot needs. For a program that ran, it holds every test. Modelshot then runs the program once more with small inputs, to find a simple example of a mistake. That does not change the score. If the output or the messages are longer than 16 KiB, only their start is saved, and a line says so.

Decide before the run. A program that was saved without running cannot be run later. Only a person can still grade it. See [Review an answer](#review-an-answer).

> A container is not a perfect barrier. It shares the core of its system with other programs, and nobody has certified this protection independently. If you are in doubt, leave the box empty.

In the terminal, `modelshot sandbox` says whether programs can run here, and `modelshot snapshot --execute-code` runs them for one snapshot.

### Manual import

Grades answers collected outside Modelshot, for example from a chat interface. Modelshot exports the questions to a file and imports the completed file.

1. Choose **Manual import** and a benchmark. **Quick** means 12 answers to collect.
2. Choose **Prepare answer sheet…** and save the file. The dialog starts in the `exports` folder and suggests the name `answers.json`, or the next free one, such as `answers-2.json`. A second file, `answers.json.private.json`, appears beside it.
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

Write a line break as `\n`, a double quote as `\"` and a backslash as `\\`. Leave `null` where you have no answer. It gets the status **Missing** and no grade. Empty quotes count as an answer and are graded as wrong.

Change nothing else in the file, neither the order nor the questions. An answer can be up to 32 KiB long.

> The file that ends in `.private.json` holds the expected answers. Keep it beside the sheet, and never give it to the model or to anyone who answers.

The questions come from these two files, not from what the form shows at the time of the import. If the sheet has a program to grade, tick the box for it before the import. See [Code execution](#code-execution).

Messages you may see:

- **Answer sheet saved. Keep the .private.json companion local and share only individual prompts.** The sheet is ready.
- **already exists. Choose a new filename to preserve the original.** Nothing was written.
- **has a mismatched task, prompt or attempt, or an answer over 32 KiB.** The start of the sentence names the entry to repair.
- **invalid JSON or unexpected field type** and a line number point to a writing mistake, often a missing double quote or a line break that is not written as `\n`.
- **It needs the file** and a name that ends in `.private.json` mean that the second file is not beside the sheet.
- **the private file beside it do not belong together** means that the two files come from different sheets. Use the two that were saved together.
- **has 11 entries instead of 12** means that an entry was removed or added.

Modelshot cannot check who gave the answers. To repeat such a snapshot, choose **Recheck** and prepare a sheet there. A schedule cannot do it.

In the terminal, `modelshot prepare --out FILE` writes the sheet, and `modelshot import FILE --model NAME` reads it.

## Review and run

### Review requests

Shows the maximum number of requests and tokens before a run. No question is sent until you start the run.

You get here with **Review snapshot** or **Review schedule**. The page appears for cloud providers and local servers, and for every schedule. A single snapshot from a simulation starts without it, and so does [Manual import](#manual-import). The note **No question has been sent yet** stands at the top. **Back** returns to the form with everything you entered.

Below the model and its provider stand three amounts. This is what they say for **Quick**:

- **12 requests at most** is the number of questions times the attempts. Each retry you allow adds the same number again, so with 1 retry it is 24. [Max requests](#max-requests) can lower it.
- **6,144 output tokens at most** is that number multiplied by the [output token cap](#output-token-cap). Most answers are much shorter.
- **input tokens** is an estimate of what is sent, with your system prompt and all possible retries. It counts one token for each digit or sign, one for each six letters of a word, and one for each two letters of a code. The real number is often a little lower. It differs most for code and for languages other than English. A request limit does not lower this number.

A schedule shows the number of runs, the requests of all runs together, and the output tokens of one run. The estimated input of one run is under **Request details and questions**. A simulated schedule shows **0 requests**, because nothing is sent.

Modelshot shows no price, because it does not know the prices of a provider. For a rough estimate of the most it can cost, look up the prices for input and for output there. Multiply each token amount by its own price and add the two. For a schedule, multiply the sum by the number of runs.

The rest of the page:

- **Destination** is the address of a local server.
- **Limits** holds [Max requests](#max-requests) and, for OpenRouter, [Stop after reported USD](#stop-after-reported-usd). You can change both here.
- **System prompt included** shows your instruction in full. The line is there only if you wrote one.
- **Request details and questions** shows the settings and every question. See [Request details](#request-details).

The panel beside it depends on the provider:

- **Authorize** is for cloud providers. It asks for your key and your consent. See [Authorize a run](#authorize-a-run).
- **Ready** is for local servers and simulations. It says where the questions go. For a local server it also says **The local server reports no charge.** Modelshot cannot see whether that server passes the questions on to a paid service.
- **Code execution** appears if the benchmark contains programs. See [Code execution](#code-execution).

**Capture snapshot** starts the run, and **Start schedule** starts a schedule. If a red box explains a problem, the panel says **Fix the problem beside this panel to continue.** Correct the limit on this page, or choose **Back** and correct the form.

In the terminal, add `--dry-run` to `modelshot snapshot`, `modelshot recheck` or `modelshot watch`. It prints the review and sends nothing.

### Max requests

The maximum number of requests in one run, including retries. This is not a spending limit, because the cost of each request varies.

The field stands on the review page, under **Limits**. Leave it empty to ask every question. It then shows **Full plan**.

Type a small number for a first test. With `2`, Modelshot sends two requests, and you learn whether the key, the model and the settings work. The other questions are listed as **Over the limit**, and the snapshot gets the tag **Partial**.

If the number is too small for the whole plan, a red box says how far it reaches, for example **PARTIAL · At most 2/12 tasks (2 Replay + 0 Fresh), 2/12 attempts. Retries consume requests. A request cap does not cap cost.** You can still start. The Replay questions, which every recheck repeats, are asked first.

Every [retry](#retries) counts as a request, so a run can also reach the limit without that box. In a schedule the number applies to each run and not to all runs together.

A recheck and a schedule start with the number of the snapshot they repeat. So empty the field after a test. A [settings profile](#settings-profiles) can hold the number too. A change on the review page clears your consent.

A wrong entry shows **Maximum requests must be a positive whole number.** or **The request limit must be at least 1.**

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Empty, the full plan | A whole number from 1 | No | Yes |

In the terminal, use `modelshot snapshot --max-requests 20`.

### Stop after reported USD

Stops the run when the charges reported by OpenRouter reach this amount in US dollars. The last request can exceed it, so it is not a guaranteed limit.

The field stands on the review page, under **Limits**. It exists only for **OpenRouter**, because no other provider reports a charge for each request.

Modelshot adds up the charges after each answer. With `0.50` it stops before the next question once 0.50 USD or more was reported. The remaining questions are listed as **Over the limit**.

The run also stops if a charge is missing, or if OpenRouter says that another account of yours pays a part. Modelshot does not guess an amount. A request that failed has no charge, so a single failure ends the run. A higher amount does not help then.

An amount here turns [retries](#retries) off.

In a schedule the amount covers all runs together, and the page says **The USD threshold applies to the whole schedule.** Each run starts with what the runs before it left over.

A recheck starts with the amount of the snapshot it repeats. If that one came from a schedule, this is the balance that its run started with, which can be very small. The page then says **This amount comes from the baseline. In a schedule that is the balance left for its last run.** Check the amount before you start.

> For a firm limit, set one in your account at the provider as well.

Write cents with a point or a comma, as in `0.05`. An amount such as `1,500` is refused, because it could mean two things. A wrong entry shows **Stop threshold must be a positive USD amount, such as 0.05.** or **The stop-at amount must be greater than zero USD.** A change clears your consent.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Empty, no stop | More than 0, with up to 18 decimals | No | Yes, as **Budget** |

In the terminal, use `modelshot snapshot --stop-at 0.50`.

### Request details

Lists the request settings, the limits and every question of the run.

Open the line **Request details and questions** on the review page:

- **Input** is the estimated size of everything that can be sent, in tokens, with your system prompt and all possible retries. The estimate excludes the text that a provider adds around each question.
- **Limits** shows the [timeout](#timeout), the [retries](#retries) and the request limit.
- **Budget** shows the amount at which the run stops, if you set one. Post-call means that it is checked after each answer.
- **Temperature**, **Top p** and **Reasoning effort** appear if you set them.
- **Output limit** is the [output token cap](#output-token-cap).
- **Tools** says **Disabled**. The model cannot search the web or run programs through Modelshot.
- **Not set** lists the settings that are not sent. The provider decides them, and it can change its choice later.

To change a setting, choose **Back**. Only the values under **Limits** can be changed on this page.

**Review questions** shows each question in full. In a schedule it is called **Benchmark details** and shows only what can be known before the run. For a built-in benchmark these are the questions that repeat, because each run draws new ones for the rest. For your own benchmark you see every version of its problems. See [Questions in a run](#questions-in-a-run).

The same settings are saved with the answers. See [Model and configuration](#model-and-configuration).

In the terminal, `modelshot snapshot --dry-run --show-questions` prints them.

### Authorize a run

Your consent to send the questions to a cloud provider and to pay for the answers. It is required for every run or schedule and is never saved.

The panel **Authorize** on the review page needs two things:

1. A key under **API key**. If you already typed or saved one for this provider, or have it in the environment, it is used. The line below the field says which key that is. See [API key](#api-key).
2. A tick at **I authorize sending these prompts and paying for this run.** For a schedule it says **I authorize sending prompts and paying for all runs in this schedule.** One consent then covers every run in it.

The button stays gray until you have both. The line below it names what is missing: **Still needs an API key.**, **Still needs your authorization.** or **Still needs an API key and your authorization.**

The box empties when you change a limit or the key, or leave the page. So tick it last.

A note says what is known about the cost:

- For Anthropic, OpenAI and Google Gemini it begins with **Exact spending unavailable.** They do not report a charge for each request, so look at the billing page of your account.
- OpenRouter reports a charge for each request. Some charges can be missing, and linked accounts at other companies may bill separately.

> Modelshot cannot promise what a run will cost. Set a spending limit in your account at the provider before you start.

If a schedule with the same provider is active, the panel says **The running schedule uses its own copy of the key it started with, until you stop it.** A change of the key here does not reach that schedule.

Local servers and simulations need neither a key nor a consent.

In the terminal, `modelshot snapshot --allow-remote` gives the permission for that run only. After `modelshot watch` it is for the whole schedule.

### Run progress

Shows the progress of the current run. If you stop the run, the answers received so far are kept.

The page shows the provider, the model, one cell for each answer, **Answer 5 of 12** and the time so far. Questions go out one at a time. The sidebar and the shortcuts wait until the run ends, except **Manual** and F1, which open this manual beside the run, and the button and the keys that collapse the sidebar. You can minimize the window.

**Stop after request** ends the run. A request that is under way may still finish, and its answer is saved. With a cloud provider it can cost money. If Modelshot is waiting before another try, the wait ends at once and nothing more is sent. The questions that were not asked get the status **Cancelled**, and you read **Stopped. The answers that arrived are saved in this snapshot.** If none arrived, it says **Stopped before an answer arrived. The snapshot lists every question as unanswered.**

If you close the window, Modelshot asks first. **Close** then stops the run like this button, ends an active schedule as well, and closes the window once the answers are saved. See [Closing Modelshot](#closing-modelshot).

A run also ends early by itself:

- after three equal failures in a row, if they are **Timeout**, **Rate limited**, **Transport error** or **Provider error**. Each retry counts as well. Once an answer has arrived, a question that is too long does not count.
- when the provider rejects the key, or a reply contains it
- when the provider asks for a pause of more than 30 seconds, or longer than your timeout
- at the limit from [Max requests](#max-requests) or [Stop after reported USD](#stop-after-reported-usd)

In each case the snapshot is saved, and every question without an answer has a status that says why. See [Response statuses](#response-statuses).

When the run ends, its result opens. After a recheck, the comparison with the earlier snapshot opens. If no answer arrived in full, a red message says **No answer could be graded.** with the reason, for example **The provider did not accept the API key (HTTP 401).** It ends with **The evidence is saved in Snapshots.** If some answers arrived before the run stopped, it starts with the reason instead, such as **The run stopped after earlier failures**, and says how many requests were not sent. See [Requests fail](#requests-fail).

With a cloud provider or a local server, each answer is written to a file at once. If the computer loses power, or the snapshot cannot be saved at the end, you can recover the answers up to that point. See [Interrupted, damaged and duplicate files](#interrupted-damaged-and-duplicate-files).

A run of a schedule works in the background instead. See [Active schedule](#active-schedule).

In the terminal, each answer prints a line, and Ctrl and C ends the run after the request in progress.

## Repeat and schedule

### Recheck

Repeats the questions of a saved snapshot and compares the answers.

1. Open a snapshot and choose **Recheck** at the top.
2. Check **Model to ask**. Usually you leave it as it is.
3. Choose **Review snapshot** and go on as with a new snapshot. A cloud provider needs your key and your consent again. A simulation starts at once with **Capture snapshot**.
4. When the run ends, the comparison opens. See [Compare two snapshots](#compare-two-snapshots).

The [Replay questions](#glossary) are repeated word for word. The Fresh questions are new, and none of them was in the snapshot you repeat. A benchmark with fixed questions repeats all of them.

What the page **Recheck snapshot** shows:

- **Questions to repeat** names the snapshot, with its time and the tags **Partial** and **Simulated**.
- **Model to ask** says **The same model as the baseline.** or **Not the model of the baseline. The result will compare two models.** The baseline is the snapshot you repeat. The line also says if you left out its system prompt.
- **Change model** lets you ask another model the same questions. For a cloud provider, the field **API key** stands below it. If you choose another provider, the model name, the [server address](#server-address) and the [system prompt](#system-prompt) of the earlier snapshot do not go along. To use the prompt with the other provider as well, choose **Send it here too**.
- **Advanced settings** starts with the settings of the earlier snapshot, including its system prompt. Leave everything as it is if you want to see changes in the model and not in the settings. **Fresh seed** chooses the new questions. See [Seed](#seed).

The limits of the earlier snapshot return on the [review page](#review-requests), including a small [Max requests](#max-requests) from a test. You cannot change the benchmark, the extra tasks, the difficulty or the number of attempts. The two snapshots could not be compared then.

Your baseline changes when the run ends. The snapshot you repeated is then pinned as the [baseline](#baseline), also if you stopped the run early or no answer arrived in full. An example or a file from another folder takes that place only until you close Modelshot. If you leave this page before the run, with **Start new instead** or by opening another page, your earlier baseline comes back. Your own form for a new snapshot is as you left it.

If you choose **Recheck** in a comparison, it repeats the **Latest** snapshot. To measure against the same baseline each time, open that snapshot and recheck it there.

**A simulation cannot be compared with a real run.** appears if you mix the two. You can still run it, but you get no comparison.

A snapshot from [Manual import](#manual-import) gives you a new answer sheet instead of a run. Files from the first version of Modelshot have no **Recheck**.

One recheck with a lower score is not proof that the model changed. See [Caveats](#caveats).

In the terminal, `modelshot recheck SNAPSHOT` repeats one. `latest` and `baseline` are names too.

### Schedule

Repeats a snapshot at a fixed interval, for example once a day for a week. Modelshot must stay open while the schedule is active.

A schedule is useful for a model that you depend on, because a change shows up without you having to remember. Open **Schedule** in the sidebar, or press Ctrl and 3.

If no baseline is set, the page shows **Snapshot to repeat**. Choose one from the list. It holds your 12 newest snapshots, and your choice is pinned as the [baseline](#baseline). For an older one, pin it on the [Snapshots page](#snapshots-page) first. **Choose a file…** takes a snapshot from another folder, which stays the baseline until you close Modelshot. The same list appears if the pinned snapshot comes from the first version of Modelshot, because it cannot be repeated. Without any saved snapshot you read **Take a snapshot first**.

Then fill in **Schedule rechecks** from top to bottom:

- **Questions to repeat** shows the baseline. **Choose another** opens the list again, and **Keep the current one** closes it.
- **Model to ask** and **Change model** work as in a [recheck](#recheck).
- **Timing** has three options: [Interval](#interval), [Number of runs](#number-of-runs) and [First run](#first-run).
- **Advanced settings** holds the settings of the requests, for cloud providers and local servers. They start with those of the baseline.
- **Benchmark details** shows the questions for a simulation or your own benchmark. In other cases it is on the review page.

The panel counts the questions and shows the plan, for example **7 runs, one every day** and **First run in 1 day, last one in 7 days.** Choose **Review schedule**, check the amounts, and choose **Start schedule**. For a cloud provider, one consent and one key cover the whole schedule. The schedule keeps its own copy of the key in memory until it stops. If you open another page before the start, the model and the settings return to those of the baseline.

Each run repeats the Replay questions and draws Fresh ones that were not in the run before it. It is saved like any other snapshot. Your baseline stays the same, so you can compare every run with it.

A schedule cannot mix simulated and real answers. The page then says why:

- **The baseline is a simulation. Take one snapshot with OpenAI first, then schedule it.** The name is that of your provider. **Take that snapshot** opens the form for it, with the model you chose.
- **The baseline has real answers. A simulation cannot repeat it.** Choose a real model, or another snapshot to repeat.

**Manual imports cannot run on a schedule. Choose another provider.** appears for [Manual import](#manual-import).

> A schedule does not survive closing the app. Modelshot installs nothing that runs in the background, does not start by itself and does not keep the computer awake. Turn off automatic sleep if a run has to be on time.

If a schedule ended while you were on another page, this page tells you how, until you close the message or start another one. See [Active schedule](#active-schedule).

For repeats without the window, the command line has a similar command. See [Capture and repeat commands](#capture-and-repeat-commands).

In the terminal, `modelshot watch SNAPSHOT --every 6h` keeps the schedule as long as the command runs.

### Interval

The time between the start of one scheduled run and the start of the next. Shorter intervals send more requests.

The option is called **Every**. Choose **Hour**, **6 hours**, **Day** or **Week**, or type your own in the field beside them. Type a whole number and one letter, without a space:

- `s` for seconds
- `m` for minutes
- `h` for hours
- `d` for days
- `w` for weeks

For example, `30m` is every 30 minutes and `2d` is every other day. `1.5h` does not work, but `90m` does.

A day is a good start for a paid model. A run every hour sends 24 times as many requests.

If a run takes longer than the interval, the missed times are skipped and not made up for. The next run starts at the next regular time. Two runs never overlap.

While the computer sleeps, no run starts. If one was due in that time, it starts about half a minute after the computer wakes up. The others that were missed are skipped, and later runs keep their usual time. A run that was due while another one was under way is skipped, also when the computer slept in that time. The page [Schedule](#active-schedule) shows when the next one starts.

A wrong entry shows **Enter an interval between 1 second and 365 days, such as 30m.** The button stays gray, and the line below it says **Correct the interval to continue.**

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| `24h` | 1 second to 365 days | No | No |

In the terminal, use `modelshot watch SNAPSHOT --every 6h`, with `s`, `m`, `h`, `d` or `w` after the number.

### Number of runs

The number of snapshots the schedule takes before it ends. It determines the maximum number of requests that can be billed.

The option is called **Runs**. The first run counts, also with **Start now**. The panel draws a dot for each run, up to 12, and a number such as **+18** for the rest.

With **Every** on **Day** and 7 runs, the schedule lasts a week. With **Quick**, that is 7 times 12, so 84 requests at most without retries. The review page shows this total before you start.

Every schedule has an end. To go on after the last run, start another one.

A few runs show how much the score varies while nothing has changed. Without that, you cannot judge a later drop.

After the last run you read **The schedule is complete. Its 7 runs are saved in Snapshots.** This does not say that every answer was graded. Look for the tag **Partial** in the list there.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| 7 | 1 to 100,000 | No | No |

In the terminal, use `modelshot watch SNAPSHOT --every 6h --runs 7`.

### First run

Starts the first run immediately or after one interval. The first run counts toward the number of runs in both cases.

- With **Start now** ticked, the first run begins as soon as you choose **Start schedule**. Use it if the baseline is old, or to see at once whether the connection works.
- Without it, the first run begins after one interval. With **Every** on **Day**, that is the same time tomorrow. Use it if you took the baseline a moment ago.

The panel shows the effect. With 7 runs, one every day, it says **First run now, last one in 6 days.** or **First run in 1 day, last one in 7 days.**

You cannot type a time of day. To run every morning at nine, start the schedule at nine.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Off | On or off | No | No |

In the terminal, `modelshot watch SNAPSHOT --every 6h --start-now` begins at once.

### Active schedule

Shows the start time of the next run and the number of runs started. You can use the rest of the app while the schedule is active.

While a schedule is set, the page **Schedule** has the tag **Active** and shows:

- **Next run**, for example **in 5 h 59 min**, or **Running now** and **Answer 4 of 12** while a run is under way
- a row of dots for the first 12 runs, filled for those that have started
- the count, for example **2 of 7 runs started, one every 6 hours**
- **Model**, which is the provider and the model
- **Compared with**, which is the snapshot that the current or next run repeats: the baseline at first, later the run before
- **API key**, if the schedule keeps a copy of your key
- **Spending stop**, which is the amount left, if you set [Stop after reported USD](#stop-after-reported-usd)

In the sidebar, the word beside **Schedule** tells you the state from every page. **Active** means that the schedule waits for its next run. A count such as **3/12** means that a run is under way and 3 of 12 answers are done. **Stopping** means that you stopped the schedule and its last request is still under way. If the sidebar shows only signs, a dot takes the place of the word.

Results go to **Snapshots** and do not change the page you are on. To see what changed, open one and choose **Compare**. It is then compared with your baseline.

**Stop schedule** ends it at any time. A run under way ends after the current request, and its answers are saved in **Snapshots**. To change anything in a schedule, stop it and start a new one. There can be only one at a time.

You can take other snapshots between two runs. If one is still going when a scheduled run is due, the scheduled run waits. If you start one during a scheduled run, you only read **A run is already in progress.** Your own run can fail or be stopped without ending the schedule.

If you close Modelshot, it asks **Close Modelshot?** and says what ends, such as the number of runs that are left. **Keep it open** goes back, and **Close** ends the schedule. If a run is under way, the window stays open until the answers that arrived are saved, and then closes by itself. See [Closing Modelshot](#closing-modelshot). The window can be minimized.

The schedule also ends by itself. The message stands on the page **Schedule**. If you are on another page, it appears there as well.

- **The schedule is complete. Its 7 runs are saved in Snapshots.** All runs were made.
- **The schedule stopped.** Something went wrong, and the next words say what.

| After The schedule stopped | What it means |
| --- | --- |
| **Provider-reported spending reached the session stop threshold.** | The amount in US dollars is used up. |
| **The provider did not report the whole cost of the last run, so the spending stop cannot work.** | A charge was missing, or another account pays a part. Look at your account for the cost before you start again. |
| **Capture failed or stopped early. Check response statuses and the endpoint before restarting.** | No answer arrived complete, some questions were not sent, or a reply contained your API key and was discarded. |
| **No answer could be graded.** | The whole run failed. The reason follows, such as a rejected key. |

After the last two, open the newest snapshot and read its [statuses](#response-statuses). See also [Requests fail](#requests-fail). Questions left out because of [Max requests](#max-requests) do not end a schedule.

In the terminal, a line shows when the next run is due, and Ctrl and C ends the schedule.

## Results

### Results page

Shows the scores of one snapshot or the comparison of two, with access to every answer.

A [snapshot](#glossary) is the saved record of one run. This page opens when a run you started ends, or when you open a snapshot. If it says **No snapshot is open**, choose **Show snapshots** and pick one.

At the top of the page:

- The model name, the provider and the time. The time is in UTC, so it can differ from your clock. Rest the pointer on the name to see all of it.
- **Simulated** marks scripted answers. **Partial** marks a run with missing or ungraded answers. **Recovered** marks a run that was put together again after an interruption and has every grade. See [Simulated and partial tags](#simulated-and-partial-tags).
- **Recheck** opens the form to ask the same questions again. See [Recheck](#recheck).
- **Share** makes an image for a post. See [Share an image](#share-an-image).
- **Export report** saves the result as one file. See [Export a report](#export-a-report).
- The bookmark sign pins this snapshot as the [baseline](#baseline). On the baseline itself, choosing it changes nothing. You remove the pin on the [Snapshots page](#snapshots-page).
- **This snapshot** and **Compare** change between one and two snapshots. See [Compare two snapshots](#compare-two-snapshots).

Below that are three tabs. Press `1`, `2` or `3` to change between them while you are not typing.

- **Overview** holds the main finding, the scores and a map of all answers.
- **Answers** holds the evidence. The number beside it counts all answers, or the changed ones in a comparison. See [Answers](#answers).
- **Details** holds the recorded facts and settings. In a comparison it is called **Analysis** and holds the numbers of each task group.

The first line of **Overview** is the finding, for example **3 of 12 answers fell below full credit** or **All 12 answers earned full credit**. Full credit means every point. The line counts only answers that have a grade. **No answer has a score yet** means that nothing is graded. **2 answers wait for your judgment** means that written answers need a [review](#review-an-answer). The button beside the line, such as **View 3 answers**, **View 2 ungraded answers** or **Judge 2 answers**, opens those to read first.

Below stand the two scores, [Replay](#replay-score) and [Fresh](#fresh-score), then **This run** and the [answer map](#answer-map).

**This run** names the **Benchmark**, the number of **Questions** and the **Spending**. Simulated runs say **None, simulated**. Only OpenRouter reports what a request cost. With another cloud provider you read **Exact spending unavailable**. This does not mean that the run was free, so look at your account there. With a server on this computer you read **The local server reports no charge**.

In a comparison, [Exact test](#interpreting-score-changes) stands in place of **This run**, and the page adds [Caveats](#caveats). **Recheck** and the bookmark then use the latest snapshot.

A snapshot from the first version of Modelshot has no tabs. It shows its answers and its **Record** on one page. You can read and export it, but not recheck it.

In the terminal, `modelshot inspect SNAPSHOT` shows one snapshot and `modelshot compare BASELINE LATEST` two.

### Compare two snapshots

Compares two snapshots of the same benchmark. The baseline is the reference, and the latest snapshot is compared with it.

The surest way is a [recheck](#recheck). It repeats the Replay questions word for word and adds new Fresh ones. The comparison opens when the run ends. If no answer arrived in full, you see the new snapshot alone.

To compare snapshots you already have:

1. Choose **Compare** on the [Snapshots page](#snapshots-page), or the **Compare** switch on an open result.
2. Under **Baseline**, open the list and pick the earlier snapshot. This also pins it as the baseline.
3. Under **Latest**, pick the later one.

Each list starts with the newest snapshot. A row gives the model, the benchmark and the time, because only two runs of the same questions can be compared. Two snapshots of the same second also show the start of their ID. A field reads **Select a saved snapshot** while nothing is chosen, and an empty list says **No saved snapshots yet.** Once there is a baseline, the sign **Compare with the baseline** on any other row of the Snapshots page opens the pair at once.

To change either snapshot later, choose the title of the comparison, which has a small arrow beside the model name. Both lists open under it. They close after your choice, or when you click somewhere else.

The folder buttons, **Choose baseline file…** and **Choose latest file…**, open a file from another place. As a baseline it stays pinned only until you close the app.

The first line of the comparison counts the repeated questions, for example **2 of 6 Replay questions scored lower**. If any question scored lower, this line names those, even when others scored higher. The next line gives the rest. It also says how many answers are left out, because they wait for your [judgment](#review-an-answer), lost their grade or were graded in another way than before. The button opens the changed answers. **No comparable Replay scores** means that no repeated question was graded the same way in both. **The same answers, graded again** means that one snapshot is a regraded or reviewed copy of the other. The model answered only once then, so a different score says nothing about it.

An amber box warns you: **Both selections are the same snapshot.** or **Partial coverage. Scores and changes use only what both runs have graded. Missing answers may bias them.**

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

If there is no table, one of the files comes from the first version of Modelshot. It cannot be compared with a newer one, so take a new snapshot to start from. For two files of the first version, **Export report** compares them in a file.

In the terminal, use `modelshot compare BASELINE LATEST`, for example `modelshot compare baseline latest`.

### Replay score

The average score on the questions that repeat word for word on every recheck. Compare this score over time, because each answer is paired with an earlier answer to the same question.

The score is calculated as follows:

- An answer earns a share of its points. With 3 of 4 points it earns 75%.
- A question asked several times earns the average of its graded attempts.
- The score is the average of all questions that have a grade. Every question counts the same.

If a run is incomplete, the count comes first and the score second. You read **4/6 graded** in large type, and below it in amber **100.0% on the graded answers**. The bar then covers only the share of the answers with a grade, and a dashed line stands for the rest. **No score without a graded answer** means that there is nothing to average. See [Graded coverage](#graded-coverage).

In a comparison of two complete runs you also see:

- the change in percentage points, written **pp**, with a plus or a minus sign. From 100.0% to 64.0% it is minus 36.0 pp.
- a sign: an arrow down for lower, an arrow up for higher, an equals sign for no change
- the earlier score, such as **Was 100.0%**, and a bar from 0 to 100% with a mark at that score. The part that was lost is tinted red, and a gained part is green.

If one of the two runs has gaps, the change itself stands in large type. Below it you read the score before and after, and on how many questions both rest, such as **on the 5 questions graded the same way in both runs**. If each question was asked several times, the line counts attempts instead. Every answer that only one run has graded is left out. If each run alone has another score, **Every graded answer:** shows it. For the comparison, trust the first pair.

An answer that was graded by another method than before, for example by a person instead of the automatic check, is left out in the same way.

A small benchmark moves in big steps. With six Replay questions, one lost question is about 17 points. Read [Interpreting score changes](#interpreting-score-changes) before you trust a difference.

In the terminal, `modelshot inspect SNAPSHOT` and `modelshot compare BASELINE LATEST` print it, each time with the number of graded answers.

### Fresh score

The average score on questions generated or selected anew for each run. It shows whether a result also holds for questions that were not in the earlier snapshot.

Fresh questions follow the same patterns as the repeated ones, with other numbers and words. In a benchmark from a file they are other versions of its problems. The score is made and shown like the [Replay score](#replay-score), also when answers are missing.

Read the two scores together. If both fall, the drop is not limited to the repeated questions. If only one falls, the cause may lie in a few particular questions, so read those answers first.

The Fresh questions of two runs are normally different, so no answer has a partner to compare with. A comparison works with groups of the same category, skill and level instead, and gives larger groups more weight. It leaves out a group that has no graded answer on one side, or that was graded by different methods. If groups are left out, you read **on the skills graded the same way in both runs**. If none is left, a dash stands there with **No skill is graded the same way in both runs**.

What to expect:

- There is no exact test for Fresh, and the range of uncertainty is often missing. It needs at least 12 graded questions on each side and two in each group. **Quick** never has that many, and **Standard** only with one fixed [level](#difficulty). A graded [extra task](#extra-tasks) removes the range in every size, because it is a group of one.
- If the two snapshots happen to share some Fresh questions, the values describe the runs and nothing more.
- A benchmark with fixed questions has no Fresh questions, so this score is absent.

Without extra tasks, **Quick** has 6 Fresh questions, **Standard** has 25 and **Thorough** has 50. See [Benchmark size](#benchmark-size).

In the terminal, it stands below the Replay score. `modelshot compare BASELINE LATEST --fresh` also shows the new answers.

### Graded coverage

The proportion of planned answers that have a grade. Missing and ungraded answers are excluded from the score, so a high score with low coverage can be misleading.

The text beside each score reads like this:

| Text | Meaning |
| --- | --- |
| **25/25 graded** | Every planned answer has a grade. |
| **4/6 graded** in large type | Two of six have no grade. The score of the other four stands below. |
| **6/6 graded in each run** | In a comparison: both runs are complete. |
| **6/6 graded before, 4/6 after** | In a comparison: the latest snapshot lacks two grades. |

The numbers count answers. A question with three attempts counts three times. A warning sign and amber text mean that at least one grade is missing, and the snapshot has the tag **Partial**.

An example: 12 answers were planned, 8 are right and 4 never arrived. The score on the graded answers is 100%. With all 12 answers it could have been anything from 67% to 100%.

An answer has no grade for one of three reasons:

- It did not arrive, or not in full. See [Response statuses](#response-statuses).
- It is a written answer that nobody has judged yet. See [Review an answer](#review-an-answer).
- It is a program that was not run, or that ran too long. See [Code execution](#code-execution).

Missing answers are not asked again later. Fix the cause and take a new snapshot. Partial snapshots are left out of the [score history](#score-history).

In the terminal, every score stands beside its graded and planned answers. `modelshot inspect SNAPSHOT --only ungraded --list` names the answers without a grade.

### Right answers in the wrong format

The number of answers with the right content that lost points only for their format, for example a number in bold type where the question asks for the number alone. The score does not change.

Modelshot takes a second look at every answer that lost points under **Exact text** or **JSON fields**. It finds the final answer in bold type, in a code fence, after **The answer is** or in the last line of an explanation, without using the expected answer. Only then does it compare the two.

| Line below the score | Meaning |
| --- | --- |
| **Right answers in the wrong format: 3** | The final answer of three replies is the expected one. On the map and in the list they are **Format-only**. |
| **Unclear answers: 1** | One reply gives no final answer that can be told for sure, such as **42 or 43**, **not 42**, **42 milliseconds** or **I do not know**, or it ends with another value than it began with. It is never counted as right. In the list it is **Unclear**. |

A line appears only when there is something to count. A [short answer](#grading) gets no second look, because its form costs nothing.

In a comparison each line shows the numbers of both runs. If the score falls while the first number rises, the lost points may come from the format and not from the content. Read those answers before you draw a conclusion.

Unclear answers are counted only in the built-in benchmark and under **JSON fields**. There, all other replies that lost points gave a different answer. In a benchmark from a file, Modelshot does not know which format an exact text has, so a reply that is not counted can be wrong or unclear.

In the terminal, `modelshot inspect SNAPSHOT` prints both numbers beside the scores, for example **25/25 graded, 3 format-only misses, 1 unclear**, for the whole run and for each category. `--skills` prints them for each skill, and `modelshot compare BASELINE LATEST` for both runs.

### Interpreting score changes

Reports an exact test and a 95% interval for the Replay questions. A small p-value shows that the split is unlikely by chance, not that the model changed.

Models can answer differently under identical settings. The section **Exact test** appears beside the scores of a comparison and covers Replay only.

The exact test is McNemar's test. It counts the answers that moved between full credit and less, and calculates p: the probability of a split at least this uneven, in either direction, if gains and losses were equally likely. For nine lost and none gained, p is 0.0039, shown as **0.39% of the time (p = 0.0039).** For two lost and none gained, p is 0.5. The dot on the scale marks p.

| Verdict | Meaning |
| --- | --- |
| **Unlikely if nothing changed** | p is 5% or less, left of the dashed **5% threshold**. |
| **Inconclusive** | Random variation cannot be ruled out. |
| **Nothing to test** | No answer moved between full credit and less. |
| **No exact test** | The questions were asked several times each, none was graded the same way in both runs, or both snapshots hold the same answers. |

The smallest splits below the threshold are 6 to 0, 8 to 1 and 10 to 2. With six Replay questions, all six must move in the same direction. Use **Standard** or **Thorough** to detect smaller changes.

The **Exploratory 95% interval** estimates how much the average change depends on the selected questions. It is a bootstrap interval from 4,000 resamples of the compared questions. If the interval is entirely below zero, nearly all resamples show a drop. If it includes zero, the direction is uncertain. **No 95% interval** gives the reason: fewer than 12 compared questions, or too little variation in the changes.

**Unlikely if nothing changed** does not mean:

- That the model was changed. Settings, provider load and request routing can also affect answers.
- That p is the probability that nothing changed.
- That the change is large or permanent.

**Inconclusive** does not mean that nothing changed. The benchmark may be too small to detect the change.

Questions of the same kind can fail together, so the test can overstate the evidence. With repeated comparisons, up to one in 20 falls below the threshold even if nothing changed.

The test ignores changes between partial scores, such as 75% to 50%. The interval includes them, so the two can disagree.

In the terminal, `modelshot compare BASELINE LATEST` prints the same verdict with p and the underlying counts.

### Answer map

Shows every answer as a sign, grouped by category. Select a sign to open the answer.

The card is called **Every answer**. Each row is a category, and each column is **Replay** or **Fresh**. The score stands before the signs, in a comparison the earlier and the later one. There a solid sign differs from the baseline.

| Sign | Look | Meaning |
| --- | --- | --- |
| **Scored lower** | Solid red, arrow down | Fewer points than in the baseline. |
| **Scored higher** | Solid green, arrow up | More points than in the baseline. |
| **Lost its grade** | Solid amber, dash | Graded in the baseline, not graded now. |
| **Newly graded** | Solid gray, plus | Not graded in the baseline, graded now. |
| **Grading method changed** | Solid gray, two arrows | Graded in both runs, but by another method, such as a rule before and a person now. The two scores are not compared. |
| **Full credit** | Pale green, check mark | Every point. |
| **Below full credit** | Pale red, cross | At least one point lost. |
| **Format-only** | Red outline, lines of text | Right content in the wrong form. It still loses points. |
| **Ungraded** | Dashed amber outline, dash | No score. It does not count as wrong. A written answer that waits for your [judgment](#review-an-answer) looks like this too, also if the baseline had a grade. |
| **Unchanged score** | Gray, equals sign | Stands beside a score, never in the map. |

With many answers the signs shrink and lose their icons. Then a triangle pointing down scored lower, one pointing up scored higher, a filled circle lost its grade, a ring is newly graded and a diamond was graded by another method. A pale square has full credit, and one with an outline is below it. An outline with a line inside is format-only, and a dashed one is ungraded.

The line above the map explains the signs that occur and counts them, for example **2 scored lower** or **2 lost their grade**. Format-only is called **right content, wrong format** there, and another method **graded in another way**.

Rest the pointer on a sign to read the question ID, the skill and the score. Choose it to read the answer. With the keyboard, press Tab until a sign in the map is outlined, move with the arrow keys and press Enter.

In a comparison:

- A Replay answer with the same score as before has a pale or outlined sign, which shows that score.
- The Fresh column shows the **latest run** only. A Fresh sign opens under **This snapshot**, because it has no earlier answer.
- The map counts answers, while the first line of the page counts questions. The numbers differ when questions have several attempts, or when an answer was graded by another method than before.

In the terminal, `modelshot inspect SNAPSHOT --list` prints one line for each answer.

### Caveats

Lists the caveats of the current comparison. A lower score can have several causes and does not show that the model changed.

The list appears beside the answer map, or below it in a narrow window. It contains the conditions found in these two files, such as simulated data, excluded answers or Fresh questions that occur in both runs. [Limits of a comparison](#limits-of-a-comparison) explains each line.

One caveat always applies: **One comparison cannot establish a lasting change in a model. Recheck again to see whether it holds.**

If settings differ, the list includes a line such as **2 settings differ between the two runs.** Select **View settings** to open them in the **Analysis** tab under **Settings that differ**.

To investigate a lower score:

1. Check the [coverage](#graded-coverage). Missing answers can change a score.
2. Check the settings that differ. A lower output limit can cut answers off.
3. Review the changed answers. A format error is not the same as a wrong answer.
4. Check the [exact test](#interpreting-score-changes).
5. Check whether [Fresh](#fresh-score) moved in the same direction.
6. Recheck at another time.

Report the observation, not a cause. "Nine of 25 repeated questions scored lower on this date with these settings" is supported by the files. "The model got worse" is not.

In the terminal, `modelshot compare BASELINE LATEST` prints the same warnings.

### Answers

Lists the answers beside the selected one. Use the filters, the search and the arrow keys to move between answers.

The filters stand under the search field, each with its number of answers:

| Filter | Shows |
| --- | --- |
| **Changed** | Only in a comparison: another score, a grade gained or lost, or another grading method. |
| **Below full credit** | Answers that lost at least one point. |
| **Ungraded** | Answers without a score. |
| **All** | Every answer. |

**Below full credit** and **Ungraded** appear only when there are such answers. The list opens with the first filter in this table that has any. Another choice stays until you open another snapshot.

A comparison lists only Replay answers, because Fresh questions differ between runs. To read the Fresh answers, choose **This snapshot**.

**Search answers** looks at question IDs, categories and skills, not at the text of an answer. In your own benchmark it also finds the first words of a question, which are its name in the list. What you typed stays until you delete it, open another snapshot, or choose an answer on **Overview**. If an answer you expect is not in the list, look at this field first. When nothing fits, you read **No matching answers** and can choose **Clear search**. If only the filter hides what fits, you read **No matching answers here** and can choose **Search all answers**.

Each row shows the sign, the skill, the score or **No grade**, and the question ID. The ID is followed by the attempt, such as **attempt 2** or **2/3** in a narrow list, if questions were asked several times. A small note says what is special: the old score, such as **was 100.0%**, **Newly ungraded**, **Newly graded**, **Grading method changed**, **Format-only**, **Unclear**, **To judge**, **Ungraded** or a [response status](#response-statuses). **To judge** marks a written answer that waits for your [review](#review-an-answer).

To move through the list:

- Press the down arrow or J for the next answer, and the up arrow or K for the previous one. While you type in the search field, only the arrows do this.
- Or use the two arrow buttons above the evidence, **Next answer** and **Previous answer**. **3 of 12** beside them is your place in the list.

Drag the line between the list and the evidence to give one of them more room. Modelshot remembers the width. A double click on the line restores the first one. With the keyboard, press Tab until the line is marked, then the left or right arrow.

In the terminal, `modelshot inspect SNAPSHOT --list` lists them, with `--only below` or `--only ungraded` for a part. `modelshot compare BASELINE LATEST --only changed` shows the ones that changed.

### Evidence for one answer

Shows the question, the expected answer, the model's response and the reason for each lost point.

The first lines name the skill, the category, the question ID and, if there are several, the attempt. Below them:

- **Question** is the text that the model was asked.
- **Expected answer** is the known right answer. The model never received it. Gray text below explains it.
- **Model response** is what came back, exactly as recorded. Signs that the model used for bold text, headings or code are shown as plain signs and not turned into a layout. A long line continues on the next one if the window is too narrow. **Empty text** means that it had no characters.
- **Why this score** lists each rule with its points, such as **1/1 Exact answer**. For a lost point it also shows what was expected and what was found.

You can select any part of these texts, and a button on each copies all of it. A text of more than 24 lines or about 3,200 letters is shortened until you choose **Show all 40 lines** or **Show the whole text**. **Show less** folds it again.

Beside **Why this score** stands who graded: **Automatic check**, **Human review** or **AI judge**. See [Grading](#grading).

In a comparison, **Before** and **After** stand side by side with their scores, or one below the other if there is little room. Lines that differ are tinted and have a bar at the left, and the words that differ are tinted more strongly. The tint does not affect the score. If nothing differs, you read **Both responses are identical, character by character.** A change that you cannot see has its own line: **The words are identical. Only line breaks differ, such as one at the end.**

If nothing came back, you read **No response** and the [status](#response-statuses). An answer that was cut off or not confirmed is shown, but **No score** says that it is left out. For a complete answer, **No score** gives one of these reasons:

| Message | Meaning |
| --- | --- |
| **Awaiting a human or AI rubric review.** | A written answer needs a [review](#review-an-answer). |
| **Running code was not allowed for this run, so this program was saved and not run.** | The box for [code execution](#code-execution) was not ticked. |
| **The sandbox was not available or failed, so this program has no score. The diagnostics say why.** | The protected place for programs, which needs Docker, was not ready or failed. See [Code execution](#code-execution). |
| **Sandbox deadline exceeded. No correctness score.** | The program took too long. |

Some parts are folded. Choose a line to open it:

- **28 more criteria lost points** and **3 criteria earned full points** shorten a long list of rules.
- **Response metadata** has the status, the model name, version and request number that came back, the time in milliseconds, the tokens, earlier failed tries and any reported charge. Tokens are the pieces of text that providers count. **unknown** means that the provider did not say.
- **Tests and diagnostics** has the test cases of a program. Above it stands the simplest case that went wrong, as **Smallest observed failure, scored** or **Smallest observed failure, diagnostic**. Diagnostic cases are extra tests that never change the score.
- **Original and review history** has every earlier grade.
- **Unusable judge responses (grade unchanged)** has replies of an [AI judge](#ai-judge) that could not be used.

A complete answer that waits for a grade has the button **Judge this answer**. Under **This snapshot**, one with a grade has **Review answer**. See [Review an answer](#review-an-answer).

In the terminal, `modelshot inspect SNAPSHOT --task ID` shows it. `--text` prints the question and the answers as they were written, and `--field answer` only one of these texts.

### Response statuses

The outcome of each request and the reason why an answer may have no grade. Failed requests are never graded as wrong answers.

| Status | What happened | What you can do |
| --- | --- | --- |
| **Complete** | The answer arrived in full. | Nothing. If it has no grade, see [Evidence for one answer](#evidence-for-one-answer). |
| **Missing** | The answer sheet had no answer here. | Fill it in and import again. See [Manual import](#manual-import). |
| **Timeout** | The answer took too long. | Raise [Timeout](#timeout). |
| **Rate limited** | You asked more often than the provider allows. | Wait, or raise [Retries](#retries). |
| **Transport error** | The request failed on the way. | Check the network or your local server. |
| **Provider error** | The provider returned an error. | Read its code, such as `HTTP 500`, in **Response metadata**. |
| **Refused** | The provider reported a refusal or a filter. | Read the text, if there is any. |
| **Truncated** | Cut off at the output limit, or at the size the model can handle. | Raise [Output token cap](#output-token-cap). If fewer tokens than that came back, the model needs a longer context. |
| **Over the limit** | Not sent. The run reached a limit you set. | Raise [Max requests](#max-requests) or the [USD limit](#stop-after-reported-usd). |
| **Cancelled** | The run was stopped before this question. | Let the next run finish. |
| **Interrupted** | The run ended before the answer was saved. | Run it again. |
| **Not sent** | The run stopped after earlier failures. | Find the cause in the failed answers before it. |
| **Discarded** | The reply contained your API key and was not kept. | Check the server and the system prompt. Consider a new key. |
| **Unconfirmed** | A local server did not say that the answer was complete. | Read the text. It is kept, but not graded. |
| **Invalid response** | The reply had no usable text or was longer than 32 KiB, about 32,000 letters. Or a cloud provider ended it in a way that Modelshot does not know. | Read the text, if there is any. Check the [address](#server-address) of a local server. |

A USD limit also stops the run after a request whose cost was not reported, or was billed to a linked account. Then a higher limit does not help. The message at the end of the run says which of the two it was. A linked account is a key of your own that you entered on the page of OpenRouter.

The evidence, **Response metadata** and [Record](#record) use a longer name for four of them: **Skipped by request or spending limit**, **Not sent after earlier failures**, **Credential echo blocked (response discarded)** and **Unknown finish reason (completion unconfirmed)**.

The run stops after a rejected key, a discarded reply or three equal failures in a row. Only **Timeout**, **Rate limited**, **Transport error** and **Provider error** count as such failures. After **Invalid response**, **Truncated** or **Refused** it continues with the next question. Once an answer has arrived, it also continues after a question that does not fit in the context of the model, or for which the computer lacks the memory. It also stops when the provider asks for a wait of more than 30 seconds, or more than your timeout. The remaining questions become **Not sent**, also when the cause was a rate limit.

> A request that failed may still have been billed. This applies to **Timeout** and **Interrupted** above all.

A status in a saved file cannot be changed. Fix the cause, then recheck or take a new snapshot. [Requests fail](#requests-fail) goes through the causes in detail.

In the terminal, `modelshot inspect SNAPSHOT --only ungraded` shows the status of each answer without a grade and the reason that the provider gave.

### Grading

Fixed rules grade most answers, so the same answer always gets the same score. Written answers are graded by a person or a judge model.

Each question has one of these rules:

| Rule | Points | What earns them |
| --- | --- | --- |
| **Exact text** | 1 | The same characters as the expected answer. An extra space or word loses the point. |
| **JSON fields** | 1 for the form, 1 per field | Exactly the fields that were asked for, each with the right value. |
| **Short answer** | 1 | The final answer of the reply is right, as in “The answer is: 42”. Without such words, the answer has to stand alone on the first or the last line, or in a sentence that repeats the question. Capitals and the format of a number do not matter. A unit that the question names can be missing, and an option counts by its letter or its text. |
| **Written answer** | 1 per criterion | A person or a judge model says that it passed. |
| **Rust program** | 31 | The program runs, and each of 30 test cases is right. |

JSON is a strict way to write named values, such as `{"total": 7}`. Some benchmarks of the marketplace use **Short answer**, and so can [your own questions](#grading-method). Rust is a programming language. A program that cannot be built, or that stops with an error, earns nothing. A program that was not run has no grade.

**Short answer (BBEH v1)** is the first version of that rule. The [Public example](#public-example) and earlier versions of shared benchmarks keep it, so their scores stay comparable. It reads what follows `The answer is` or `The final answer is`, with or without a colon and written exactly like that, or else a first line that is only the answer. `Answer: 42` and `**The answer is:** 42` earn nothing there, and `1,000` is not the same as `1000`.

**No score** in place of the points means that there was nothing to grade, or that nobody has judged it yet. Such an answer is left out of the average. See [Graded coverage](#graded-coverage).

In the built-in benchmark, the JSON and policy questions use **JSON fields**, and the others use **Exact text**. The [extra tasks](#extra-tasks) add a repair of code with JSON fields, a written answer and a Rust program. The score of an answer is its points divided by the points available.

An answer can hold the right content and still lose points for its form, for example a right number between code marks. The points stay lost, because the question asked for that form. For **Exact text** and **JSON fields**, a line under **Why this score** keeps the two apart, such as **Content match · Format mismatch**, and gives the reason:

- **match** or **mismatch** after **Content** says whether the substance was right.
- After **Format** it says whether the form was right.
- **unclear** means that the reply gives no single final answer.
- **unverified** means that this check could not tell.

**Read as** quotes the final answer that was found, if the reply holds more than that. If the content is right, the answer is marked as **Format-only** and [counted beside the score](#right-answers-in-the-wrong-format).

A [review](#review-an-answer) takes the place of the automatic grade. The original stays in the file.

In the terminal, `modelshot inspect SNAPSHOT --task ID` shows each rule and its points.

### Review an answer

Records your own judgment of an answer. Use it for written answers, which have no automatic score, or to override an automatic grade.

1. Open the snapshot, choose **This snapshot**, then **Answers**, and pick the answer. In a comparison you can also judge an answer that waits. Saving then leaves the comparison and opens the new snapshot.
2. Choose **Judge this answer** if it waits for a grade, or **Review answer** if it already has one. Only answers with the status **Complete** have this button. In a wide window the form shows the response, the question and the expected answer beside it.
3. Type your name or initials under **Reviewer name**.
4. For each criterion choose **Did not pass** or **Passed**. Nothing is selected at first.
5. Write the reason in the field **Reason (required)** below it, for example the sentence that decided it.
6. Choose **Save review**.

A written question has its own criteria, worth one point each. Any other question has only one: **Does the answer fully satisfy the task, including its response format?** Your verdict then gives full credit or none.

Saving creates a new snapshot and opens it. You read **Review saved in a new snapshot. The earlier one stays as it was.** The original grade stays with the answer under **Original and review history**. The list keeps its filter and its search. Under **Ungraded** it goes on to the next answer that waits, so you can judge one after the other. Each review makes one more snapshot, and the newest one holds all your reviews.

What you wrote is not lost by accident. Escape closes the form only while it is empty. After that it stays open and says **Save this review, or choose Cancel to discard it.** **Cancel** closes it and discards what you wrote. If you close Modelshot, it asks first.

> Your name and your reasons are saved in the snapshot and appear in full reports.

If something is missing, a message names it: **Enter a reviewer name (up to 256 bytes).**, **Say whether the answer passed criterion 1.** or **Say why for criterion 1 (up to 2048 bytes).** A byte is about one letter. A name or a reason that looks like an API key is refused, because it would be saved in the snapshot.

A comparison pairs only answers that were graded by the same method. If you review an answer in one snapshot, review the same answer in the other. Snapshots with a review are left out of the [score history](#score-history).

In the terminal, `modelshot review SNAPSHOT` lists the answers that wait for you, and `modelshot review SNAPSHOT --task ID` shows one and how to grade it.

### Record

Metadata of the snapshot: model, date, number of requests and known cost.

| Line | Meaning |
| --- | --- |
| **Provider** | The service or program that was asked. |
| **Captured** | When the snapshot was made, in UTC. After a review or a regrade this is the time of that step. |
| **Responses** | How many answers have each [status](#response-statuses). |
| **Design** | The questions per track and level, and the planned answers. |
| **Spending** | The cost, as far as it was reported. |
| **Billing** | What this provider does and does not report. |
| **Kind** | How the snapshot came about. |
| **Integrity** | Whether the content matches its checksum. |
| **File** | Where the file is. |

**Design** shows the number of questions. In **6 Replay (2/2/2)**, the three numbers are the questions at level 1, 2 and 3. **Fresh N/A · fixed collection** means that the benchmark has no Fresh questions.

**Spending** says **Exact spending unavailable** if a cloud provider reported nothing, and **The local server reports no charge** for a server on this computer. Only OpenRouter reports what a request cost, for example **USD 0.0024 reported by OpenRouter for 2 responses**. The amount can be a partial sum. **total unavailable** means that some attempts had no reported charge, or that a linked account may bill separately. For a simulated run it says **None. Simulated answers are never billed.**

**Kind** is one of these:

- **First run**: a first snapshot, not a repeat of an earlier one.
- **Recheck**: a repeat of an earlier snapshot.
- **Review**: at least one answer was judged, by a person or by a judge model.
- **Regrade**: the saved answers were graded again.
- **Failed judgment**: an AI judge gave no usable verdict.
- **Recovery**: saved from an interrupted run.
- **Demo**: written by the first version of Modelshot.

**SHA-256 verified** means that the content fits the checksum stored with it, so the file was not damaged or changed by accident. It does not prove who wrote the file, or that the answers are real. Someone who alters a file on purpose can compute a new checksum.

The **Overview** tab shows a short form of this under **This run**, with the name of the **Benchmark** and the number of **Questions**. Below the list, **Regrade offline** checks the scores again. See [Regrade offline](#regrade-offline).

In the terminal, `modelshot inspect SNAPSHOT` starts with these facts. `modelshot verify SNAPSHOT` checks the content and the automatic grades.

### Regrade offline

Grades the saved answers again and compares the result with the saved scores. No requests are sent.

The button is in **Details**, under [Record](#record). Expect this message: **Offline regrade verified every recorded score. No changes to save.** It means that every automatic score follows from the saved answer and the rules.

A new snapshot is saved only if a score changes. This should not happen, because Modelshot makes the same check each time it opens a file and refuses a file with other scores.

Regrading does not:

- ask the model again
- run a saved program again. It uses the output that was recorded.
- change a [review](#review-an-answer) or ask an [AI judge](#ai-judge)

To get a grade for an answer that has none, see [Response statuses](#response-statuses) and [Review an answer](#review-an-answer). Regrading cannot supply it.

The command `modelshot regrade` does the same. It saves a new file if a grade changed, or always with `--out`. See [Grading and review commands](#grading-and-review-commands).

In the terminal, use `modelshot regrade SNAPSHOT`.

### AI judge

A second model that grades written answers. The app shows its verdicts and their cost, but a judge can only be started from the command line.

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

`FILE` is the snapshot, and `replay-007` is the question ID from the list in [Answers](#answers). The judge receives the question, the expected answer, the criteria and the answer. A cloud provider also needs `--allow-remote`. The result is a new snapshot. See [Grading and review commands](#grading-and-review-commands).

> A judge at a cloud provider receives your question and its expected answer, and the provider can bill you for each request.

The verdict is the opinion of another model. It can be wrong, and words in the answer can mislead it. Read some of its reasons yourself. They stand under **Why this score**, marked **AI judge**.

If the reply of the judge cannot be used, the old grade stays and the command ends with an error. The reply is still saved with the answer, under **Unusable judge responses (grade unchanged)**.

In the terminal, `modelshot judge SNAPSHOT --task ID --provider PROVIDER --model MODEL` asks a model. Only the terminal can start it.

### Scores by skill

The score of each skill in one snapshot. It shows whether the lost points are concentrated in one skill.

It is part of the **Details** tab. A comparison shows [Changes by task group](#changes-by-task-group) in its place.

| Column | Meaning |
| --- | --- |
| **Skill** | The category and the skill, such as Reasoning / Precedence. |
| **Track** | **Replay** or **Fresh**. |
| **Score** | The average of the graded questions. A dash means none. |
| **Graded** | Graded and planned answers. Amber if some are missing. |
| **Range within task** | Only with several attempts: how much the scores of one question differ. |

After the count you can read **1 format-only miss** or **1 unclear**. See [Right answers in the wrong format](#right-answers-in-the-wrong-format).

For the range, Modelshot takes the highest minus the lowest score of each question and averages these differences. At 0.0% every repeated question got the same score each time. A high range means that single answers of this model say little. A dash means that no question has two graded answers.

With **Quick**, every row holds a single question. A low or a full score there is one answer, not a skill. The note **Extreme scores may limit sensitivity.** below the table means that a score of 100% cannot show an improvement, and one of 0% no decline.

Two notes can appear under a skill with at least 12 questions in one track, all graded:

- **Possible ceiling · all perfect**: the questions may be too easy to show an improvement.
- **Possible floor · all zero**: the questions may be too hard to show a decline.

The built-in benchmark has fewer questions per skill, so you meet these notes only with a benchmark from a file. Harder or easier problems in that file can then show more. Simulated runs never get them.

In the terminal, `modelshot inspect SNAPSHOT --skills` prints this table.

### Model and configuration

The requested settings, and the model and version reported by the provider. Use it to find configuration differences between two runs.

It is part of the **Details** tab and has two groups.

**Requested** is what you chose:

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

A benchmark from a file adds **Benchmark**, and if the file has them **Author**, **License**, **Source**, **Selection** and **SHA-256**. The first four of these are statements of its author. **SHA-256** is a checksum of the file's content, which Modelshot checks.

**Returned** is what the provider said and what Modelshot measured:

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

If answers came from several versions or hosts, their lines repeat.

In **Latency**, half of the answers took at most the **median**, and 95 of 100 took at most **p95**. The time includes retries and the pauses between them.

The settings have sections of their own: [Temperature](#temperature), [Top p](#top-p), [Output token cap](#output-token-cap), [Reasoning effort](#reasoning-effort), [System prompt](#system-prompt) and [Seed](#seed).

In a comparison, the **Analysis** tab names the differences under **Settings that differ**. See [Limits of a comparison](#limits-of-a-comparison).

A provider can keep the name of a model and change what is behind it. An equal name, version or fingerprint does not prove that the same model answered.

In the terminal, `modelshot inspect SNAPSHOT` lists what was requested and what the provider reported.

### Changes by task group

The scores of each category before and after, with each change on a common scale. It shows which categories account for a difference.

It is the main part of the **Analysis** tab in a comparison. **Replay, all** and **Fresh, all** cover the whole benchmark, and the categories stand below each.

| Column | Meaning |
| --- | --- |
| **Before**, **After** | The two scores. Small numbers are graded and planned answers, amber if some are missing. |
| **Change** | The difference in percentage points. |
| The chart | A point at the change. A bar shows the 95% interval. In a very narrow window it is left out. |
| **Exact test** | p for Replay. A category also has **Holm** below it. |

**Before** and **After** use only what both runs have graded by the same method. So they can differ from the scores that each snapshot shows alone. A dash means that no question of this group was graded the same way in both.

A point is red for lower, green for higher and gray for no change. A hollow point has no interval. The usual reasons are too few questions, answers that hardly differ, or Fresh questions that were in both runs. Rest the pointer on a row to read the reason.

The exact test and the interval are explained in [Interpreting score changes](#interpreting-score-changes). In statistics the test is called McNemar's exact test. It counts answers that went from full credit to less, or back. A dash means that there is no test. This is so for all of Fresh, for questions that were asked several times and for two snapshots with the same answers.

With several categories, one of them can fall below the 5% threshold by chance. **Holm** is p after a correction for that, which has the name of its author. It is never smaller than p. For a category, read **Holm**. For **Replay, all**, read p.

An example from a simulated run with **Standard**: **Replay, all** fell by 36.0 pp with p = 0.0039. Programming lost all five of its questions, which gives p = 0.0625 and Holm 0.3125. So the overall drop would be rare by chance, but five questions are too few to be sure about programming alone.

Pick your question before you look. Selecting the largest change from many rows overstates its significance.

In the terminal, `modelshot compare BASELINE LATEST --skills` prints the scores of every skill in both snapshots.

### Limits of a comparison

Lists conditions in the two files that can bias the comparison. Check each one before you interpret a difference.

It is in the **Analysis** tab under **Interpretation**, beside the table or, in a window that is not wide, below it. First you read how many answers were paired, such as **25/25 Replay attempts paired.**, and why an interval is missing. The usual reasons are too few questions, or answers that hardly vary. A larger [size](#benchmark-size) such as **Thorough** can provide enough questions. It does not help with graded [extra tasks](#extra-tasks), because each is a Fresh group of one.

Then **Limits of this comparison** lists what applies:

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

The last line uses the word contamination. It means that a model has seen the questions before, for example in training. A growing gap alone does not show that.

If groups were left out, you can compare by one grading method with `modelshot compare` and its option `--method`. The app has no such choice.

One more line counts lower scores in which only the form was wrong, for example **3/9 lower-scoring replay attempts have matching content with a format violation. Strict scores are unchanged.** See [Right answers in the wrong format](#right-answers-in-the-wrong-format).

**Settings that differ** lists each setting with its value in both runs, such as a temperature that was not set and is now 0.2. A changed setting can explain a changed score. The list leaves out only [Stop after reported USD](#stop-after-reported-usd), which each snapshot shows as **Budget** if it was set. A different system prompt, app version or returned model name is only mentioned, without the values. If the provider reports nothing, Modelshot cannot see a change on its side.

**Fresh operations by design level** closes the list. See [Fresh operations](#fresh-operations).

An empty list does not make a comparison safe. The files do not show everything that can differ, such as how busy the service was.

In the terminal, `modelshot compare BASELINE LATEST --details` lists them.

### Fresh operations

Counts the Fresh questions of each type in both runs. A different mix can change the Fresh score without a change in the model.

An operation is a variety of one kind of question. The integer questions, for example, ask for an equation, a median or a number of pairs. The list stands at the end of the **Analysis** tab under **Fresh operations by design level**, and reads like this:

- **integer-reasoning L1 / median · 1 to 1**

This means: level 1, one such question in the baseline and one in the latest. **L1** to **L3** are the [levels](#difficulty).

What to do with it:

- Equal numbers are normal. A recheck plans the same varieties and changes only the numbers and words in them.
- Different numbers can occur in snapshots from an older version of Modelshot. Then **Fresh operation counts differ within design levels** also stands among the [limits](#limits-of-a-comparison). Trust the Replay score more in that case.

Equal numbers do not prove that both sets were equally hard. The list covers only the built-in questions that have varieties. It is absent for a benchmark from a file.

In the terminal, `modelshot compare BASELINE LATEST --details` prints these counts too.

### Export a report

Saves a snapshot or a comparison as a self-contained HTML file. You select how much private text it includes.

1. Open the result and choose **Export report**. The button is missing while two snapshots cannot be compared.
2. Choose **Full evidence** or **Aggregate only**.
3. Open **Selected snapshots** to check what goes in.
4. Choose **Export snapshot HTML…** or **Export comparison HTML…**, then a folder and a name. Both are filled in, so you can also save at once.

The folder is `exports` in your [data folder](#data-folder). The name is the time of the export in UTC, for example `modelshot-2026-12-22T14-05-09.123Z.html`. So every report gets a name of its own, and the names sort by time. You can type another one. `.html` is added if you leave it out.

A confirmation starts with **Saved report to** and names the file. An existing file is never replaced. Type another name in that case.

| Choice | What the file holds |
| --- | --- |
| **Full evidence** | Questions, expected answers, responses, settings, cost and reviews. |
| **Aggregate only** | Scores, coverage, number of answers per status, and for a comparison its cautions and what changed between the runs. |

**Full evidence** is selected at first.

> A full report contains private prompts, responses, settings and review evidence. Read the file yourself before you send it to anyone.

**Aggregate only** leaves out the model, the cost and all texts. Of a changed setting it gives the name and not the values, such as **Changed between the runs: the model, the system prompt.** For a benchmark from a file it gives only the totals, without the names of its categories. The scores remain, and someone who knows the benchmark may still recognize the run.

**Include history** is there with **Full evidence** and is off at first. It adds the scores and dates of earlier complete snapshots with the same benchmark, model and settings, but not their answers. The report draws a chart from them. The box is gray with **There is no history to add yet.** if there are fewer than two such snapshots. Reviewed, regraded, recovered and partial snapshots have no history.

The report is one page with **Overview**, **Metrics** and **Evidence**, and a **Print report** button. Under **Evidence** you can search and filter the answers. **Aggregate only** has no such part. The report loads nothing from the internet, but it needs JavaScript, the program part of a web page. Without it, for example in some previews, you see a line that asks you to enable it, and headings without results. Save the file and open it in a browser.

A report is for reading. Modelshot cannot open or recheck it, so keep the snapshot too. For a JSON file, use the command `modelshot export`. See [Export and history commands](#export-and-history-commands).

In the terminal, `modelshot export SNAPSHOT` writes it, and `--redact` leaves only the totals.

### Share an image

Creates an image of a result for a post. It shows the scores and how they were measured, never the questions or answers. Nothing is uploaded.

1. Open a snapshot or a comparison and choose **Share**. The preview is the exact image.
2. Choose **Light** or **Dark**. The image starts like your window.
3. Choose **Copy image** and paste it into your post, or choose **Save image…** to get a PNG file.

**Share** is missing while two snapshots cannot be compared, and for files of the first version. At least one answer needs a grade. A snapshot and its regraded or reviewed copy make no comparison to share, because the model answered only once. For a comparison, open **Compare** first. **This snapshot** shares the open one alone.

> On Linux, paste the image before you close Modelshot. Most systems forget it when the window closes.

Image posts on websites such as Reddit start from a file, so save the image there and upload it. The same helps wherever a pasted image is not accepted. If the system has no clipboard for images, a line says so, and **Save image…** still works. The file name is the time in UTC, and an existing file is never replaced.

**Copy text** copies the same result in words. Put it into the post or a comment as well, because some people cannot see images.

| Part of the image | What it tells |
| --- | --- |
| Sentence at the top | How many answers earned full credit, and below it how many more were [right in the wrong format](#right-answers-in-the-wrong-format) or have no grade. For a comparison, the result of the test. It says **No clear difference** when the [exact test](#interpreting-score-changes) finds none, **Same score** when no question gained or lost credit, and **not tested** when each question was asked several times. |
| Score | The average, with the number of graded answers. For one snapshot with ungraded answers it is a range, such as 64 to 100%, because those could be right or wrong. A comparison counts only the answers that both runs graded alike, and says how many, such as **16 of 25 questions graded alike in both runs**. |
| Scale | The change and its 95% interval, for a comparison with at least 12 compared questions whose changes vary. |
| Squares | One for each answer, with the signs of the [answer map](#answer-map). A comparison shows only the repeated questions, and a dashed square is an answer that was left out because the two runs did not grade it alike. |
| Lines at the bottom | The benchmark, for one snapshot the number of questions, the attempts, whether a rule, an AI judge or a person graded, the provider, the settings of the model, the model version that the server reported, the version of Modelshot, and the date and time in UTC. For a comparison, also the right answers in the wrong format in each run, counted apart for repeated and new questions, the scores of the new questions and what else changed between the runs, such as the system prompt or the AI judge. |

The number of questions and the interval cannot be hidden, because an image is often seen without the post. Simulated responses always carry the tag **SIMULATED, NO REAL MODEL**. After you review or regrade a snapshot, the date and time are those of the new grades, with **graded** before them.

**Reported model version** tells apart two models that have the same name. For Ollama it is the start of the digest, which `ollama list` shows as the ID, and the quantization. For other servers it is the name that came back with the answers. The line is missing if a server reports no version, or only the name that you requested. In a comparison, **not recorded** stands for a run without it.

The image never contains questions, answers, the text of a system prompt, server addresses, folders, seeds, costs or the name of a reviewer or AI judge. If a model is named by its file, only the name of the file is shown. Characters that the font of the image lacks, such as Chinese or Japanese ones, become **…**, and a model name made only of them reads **Model name not displayable**. The image is in English in every language of Modelshot, like the reports.

**Show the name of the benchmark** is there for a benchmark from a file. It is on for the [public example](#public-example) and for benchmarks of the [marketplace](#find-a-shared-benchmark), if you have opened its list on this computer. It is off for any other, such as one that you wrote or changed, and the image then says **A custom benchmark, name not shown**.

In the terminal, `modelshot share SNAPSHOT` saves the image, `--baseline BASELINE` shows the change, and `--copy` puts it on the clipboard. `--text` prints the words.

## Benchmarks

A benchmark is a set of questions with expected answers. This chapter covers the built-in benchmarks, your library, and importing and exporting files.

To write questions of your own, go to [New benchmark](#new-benchmark).

### Benchmarks page

Lists the built-in benchmarks, the benchmarks in your library and a public example. Browsing them sends no requests.

Choose **Benchmarks** in the sidebar, or press Ctrl and 2. Common tasks:

| You want to | Choose |
| --- | --- |
| Measure a model and write nothing | **Quick**, **Standard** or **Thorough** |
| Ask about your own subject or work | **New benchmark** |
| Use questions that are in a spreadsheet | **New benchmark**, then **Paste questions from a spreadsheet** |
| Open a file that somebody sent you | **Import benchmark…** |
| Find benchmarks that other people share | **Browse the marketplace** |
| Use or change a benchmark you saved | Its row under **Your library** |
| See what a finished benchmark looks like | **BIG-Bench Extra Hard** |

The page has three lists:

- **Built in** holds [questions that Modelshot makes itself](#built-in-benchmarks). Choosing a row opens a new snapshot with them.
- **Your library** holds [the benchmarks you saved on this computer](#your-library). Choosing a row [shows what is inside](#preview-a-benchmark).
- **Public example** holds [published questions that come with the app](#public-example).

You can visit other pages and come back. A benchmark that you are reading or writing is still there. To leave one that you are only reading, choose **Back**, or choose **Benchmarks** in the sidebar once more. While you are writing a benchmark, this page shows your draft in place of the lists. **Back** leads out of it, and asks first if something would be lost.

In the terminal, `modelshot benchmark list` shows them.

### Built-in benchmarks

Three question sets generated on your computer: Quick, Standard and Thorough. They differ only in the number of questions.

| Row | Questions | Repeated and new |
| --- | --- | --- |
| **Quick** | 12 | 6 and 6 |
| **Standard** | 50 | 25 and 25 |
| **Thorough** | 100 | 50 and 50 |

The questions are about programming, math, reasoning, instructions and context. The repeated ones are the same in every [recheck](#recheck). The new ones change each time, so a model cannot know them by heart. See [Replay score](#replay-score) and [Fresh score](#fresh-score).

Choosing a row opens [New snapshot](#new-snapshot) with that size selected. It starts nothing and sends nothing. If a benchmark of your own was selected there, the built-in one takes its place. [Extra tasks](#extra-tasks) that are switched on in that form add to the numbers above.

Start with **Quick** to see how everything works. More questions take longer, cost more with a paid provider, and make small changes easier to notice. [Benchmark size](#benchmark-size) helps you decide.

These questions are not a file. Modelshot generates them from a number called the [seed](#seed). So you cannot open, edit or export them on this page. You can still read each question before a run, in the form of a new snapshot or on the page that asks for your permission. See [Questions in a run](#questions-in-a-run) and [Request details](#request-details).

In the terminal, `modelshot benchmark show quick`, `standard` or `thorough` describes one.

### Your library

The benchmarks saved on this computer. Select one to view its questions, use it in a snapshot, edit it or share it.

A benchmark gets here in three ways:

- You write one and choose **Save benchmark**. See [Save a benchmark](#save-a-benchmark).
- You open a file or the public example and choose **Add to library**. The message is **Saved to your library.**
- You download one from the [marketplace](#marketplace-page).

Before the first one, the list says **No benchmarks of your own yet**.

A row shows the name, the version, the number of questions and how long ago the file was written. If two would look the same, each row also says what only that one has: its author, or else its terms, or else a mark of the file, which is the start of its SHA-256. The preview has all of it, under **Source and verification** or below the notice about a missing checksum. The newest benchmark stands first. Other versions with the same name follow it, so they stay together. Saving a change never replaces the earlier version. It adds another row.

| Control | What it does |
| --- | --- |
| A row | Reads the file again, checks it and [shows what is inside](#preview-a-benchmark). |
| **Refresh** | Reads the folder again at once. The list also follows every change in the folder by itself, such as a benchmark that you download in the terminal. |
| **Browse the marketplace** | Opens the [public list](#marketplace-page) of benchmarks that other people share. |

**This file cannot be read** stands in a row if the file is damaged or was changed by hand. Its name in the list is then the name of the file. Choose the row to see the reason, and look it up in [A benchmark is not accepted](#a-benchmark-is-not-accepted).

Each benchmark is one file in the folder `benchmarks` of your [data folder](#data-folder). The page has no button to delete one. Delete the file in that folder, and it leaves the list. A `.modelshot-pack` file that you copy into the folder appears in the list.

Every snapshot keeps its own copy of the questions and answers it used. So you can delete a benchmark here and still read, compare and recheck the snapshots made with it.

In the terminal, `modelshot benchmark list` shows it and `modelshot benchmark add FILE` adds a benchmark.

### Import a benchmark

Opens a benchmark file or a CSV file with questions. You see the contents before anything is saved, and no code is run.

1. On the **Benchmarks** page choose **Import benchmark…**. You can also type `import` in [Search](#search) and press Enter. Or drop the file on the window and go on with step 3, except in a Wayland session on Linux.
2. The window **Import benchmark** opens in your downloads folder, or in your personal folder if there is none. After the first time it opens in the folder you used last, until you close Modelshot. Select the file and choose **Open**.
3. Look at what opens, and decide there if you want to keep it.

What opens depends on the ending of the file:

| Ending | What happens |
| --- | --- |
| `.modelshot-pack` | The [preview](#preview-a-benchmark) opens. Choose **Add to library** to keep the benchmark, or **Use in new snapshot** to run it without keeping it. If you go back without either, nothing is kept. |
| `.csv`, `.tsv` or `.txt` | The page [Import from a spreadsheet](#import-from-a-spreadsheet) opens with the questions it found. If you are writing a benchmark, they are for that one. |
| `.xlsx`, `.xls`, `.ods` or `.numbers` | These cannot be opened. The message asks you to save the spreadsheet as CSV, or to copy its two columns and paste them. CSV is a plain text form that every spreadsheet program can write. |

The window lists only folders and files of the first two kinds. To see every file, open the list at its lower right and choose **All files**.

Modelshot reads a file as text and never runs anything from it. A benchmark file can have up to 4 MiB, about four million letters, and a text file up to 1 MiB. A file is refused if it breaks a rule, was changed after it was saved, or contains an API key that Modelshot knows in this session. [A benchmark is not accepted](#a-benchmark-is-not-accepted) explains the messages.

A benchmark file carries a checksum, a short code computed from its content. A matching checksum shows that the content did not change on the way. It does not prove who wrote it, that the answers are right, or that you may pass it on.

In the terminal, use `modelshot benchmark add FILE`.

### Public example

A benchmark of 30 published reasoning questions included with the app. It is more difficult than the built-in benchmarks.

The row is **BIG-Bench Extra Hard**. Choosing it opens the [preview](#preview-a-benchmark) and downloads nothing. Its name in the preview, in a new snapshot and in the results is `BBEH-Modelshot-30`.

BIG-Bench Extra Hard, or BBEH, is a public collection of difficult questions. This selection has 10 on arithmetic in several steps, 10 on positions in space and 10 on order in time. All have level 3 and are checked with the first version of the short-answer rule, [Short answer (BBEH v1)](#grading). Every snapshot asks the same 30, and each is worth 3.33 points of a score out of 100.

Know this before you run it with a real model:

- The questions are long. One run sends 32,000 to 36,000 [tokens](#glossary) of text, before any answer. The number depends on the model. A paid provider charges for them.
- A model can need a long answer to solve one. An answer that is cut off gets no grade. If that happens, raise the [output token cap](#output-token-cap).
- The questions do not ask for a line that says `The answer is:`, but the check looks for exactly these words, not in bold. Without them, only a reply whose first line is the answer and nothing else can be right. Put `End your reply with one line in this form: The answer is: X` in the [system prompt](#system-prompt), and keep it the same in every run.
- The questions are public. A model may have seen them in training, so a high score can be memory.
- The selection is small and unofficial. Do not compare its score with published results, and do not read it as a measure of general ability.

The questions belong to their authors and are shared under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). If you change or pass on a copy, keep the author, the license and the text about the source. The spatial reasoning questions contain text from [SpatialEvalLLM](https://github.com/runopti/SpatialEvalLLM), Copyright (c) 2024 Yutaro Yamada, under the [MIT License](https://github.com/runopti/SpatialEvalLLM/blob/main/LICENSE). The benchmark does not include that license, so add its text to a copy that you pass on. The text about the source asks to keep the questions out of training data.

In the terminal, `modelshot benchmark show example` describes it, and `modelshot snapshot --pack example` uses it.

### Preview a benchmark

Shows the author, every question, the expected answers and the grading methods of a benchmark before you use it. No requests are sent.

The page **Benchmark** opens when you choose a row of your library or the public example, open a benchmark file, or save one that you wrote. It also shows the questions of a benchmark from the marketplace.

| Button | What it does |
| --- | --- |
| **Use in new snapshot** | Opens [New snapshot](#new-snapshot) with this benchmark selected. Nothing starts and nothing is sent yet. |
| **Add to library** | Keeps a copy on this computer. The button is missing when this exact benchmark is already in [your library](#your-library). |
| **Edit** | Opens a copy in the [editor](#benchmark-editor), to change it or to take only some of its questions. This version stays as it is. |
| **Back** | Returns to the marketplace if you came from there. Otherwise it returns to your draft if you are writing one, and to the lists if not. |

From top to bottom you see:

- The name, the version and the number of questions.
- The author and the license.
- Whether each snapshot asks the same questions, or repeats one version of every question and asks another one that changes. See [Question versions](#question-versions).
- **Source and verification**, closed at first: where the questions come from, how they were selected, a number called **Sampling seed** and the checksum. The seed is a number that some authors use to pick questions. It is **unspecified** if there is none. **Verified SHA-256** means that the content matches its checksum. It does not prove who wrote it.
- **Share a copy**, closed at first: the button to [export](#export-a-benchmark) the benchmark, and the one to [publish](#publish-a-benchmark) it. The second one appears after a first visit to the **Marketplace** page.
- **Questions**: one row for each question, with its first line and how a reply is checked. Choose a row to open it.

An open row shows the topic, the skill, the level and the ID of the question. The skill is left out if it is the same as the topic. Then come the whole question as the model receives it, the correct answer and the explanation. The model receives only the question. A question that a person judges also lists **Criteria**. The two buttons at the right copy the question and the answer. Long text is cut, with a link to show all of it.

**This file has no checksum of its own. Check the author and the license.** appears for a file that another program wrote without credits. You can use it as it is. If you choose **Edit** and save, it gets credits and a checksum. Fill in the credits first, because the editor can only put `Unknown` and `Check original terms` there.

After **Use in new snapshot**, the name of the benchmark stands in the fourth tile under **Benchmark** in the form. [Extra tasks](#extra-tasks), [Difficulty](#difficulty) and [Save defaults](#save-defaults) belong to the built-in questions, so they are hidden. To stop using your benchmark, choose a built-in size. The form forgets the benchmark when you close Modelshot, so add it to your library.

To run only a part of a large benchmark, choose **Edit**, clear the boxes of the questions you do not want and choose **Save new version**.

> If you are writing another benchmark and have not saved it, **Edit** does not open. Your unsaved draft returns to the screen and asks **Discard unsaved changes?** Choose **Keep editing** and save the draft first if you need it.

In the terminal, use `modelshot benchmark show NAME --questions`.

### Export a benchmark

Saves a benchmark to a file that can be imported on another computer. The file is not uploaded.

1. Open the [preview](#preview-a-benchmark) of the benchmark. Your own draft has to be [saved](#save-a-benchmark) first.
2. Open **Share a copy** and choose **Export benchmark…**.
3. The window **Export benchmark** suggests the folder `exports` of your [data folder](#data-folder) and a name made from the name and the version of the benchmark, such as `Capitals-1.modelshot-pack`. You can type another one. If you leave out the ending `.modelshot-pack`, Modelshot adds it.
4. Choose **Save**. The message **Saved benchmark to** names the place of the file.

You decide how to deliver the file. The other person opens it with [Import benchmark…](#import-a-benchmark). To offer it to everybody instead, see [Share your own benchmark](#share-your-own-benchmark).

An existing file is never replaced. If the name is taken, **Save** stays gray, and **A file with this name already exists** appears when the pointer rests on it. Type another name then. The suggested name is always free in the folder `exports`. If you export the same version again, it gets a number, as in `Capitals-1-2.modelshot-pack`.

If you type a taken name without its ending, that window closes and a message above the page says **already exists. Choose a new filename to preserve the original.** Choose **Export benchmark…** again and type another name.

> The file includes every question, correct answer, explanation and point of judgment, and your credits, in readable text. Check it for private information. Check too that you are allowed to share what you copied from others.

The file does not contain your API keys, your settings, or any reply or result of a model. If the text of the benchmark contains an API key that Modelshot knows in this session, the export is refused.

Once a benchmark is public, its answers can end up in the training of a model. Keep a test to yourself if you want to trust it for a long time.

On the command line, `--pack` takes the same file. See [Capture and repeat commands](#capture-and-repeat-commands).

In the terminal, use `modelshot benchmark export NAME --out FILE`.

## Marketplace

### Marketplace page

A public list of community benchmarks. View their descriptions and download them to your library, free of charge and without an account.

A benchmark is a set of questions with expected answers. To open the list, choose **Marketplace** in the sidebar or press Ctrl and 4. **Browse the marketplace** on the [Benchmarks](#benchmarks-page) page leads here too.

Each row shows the title of a benchmark, the author, the date, the language and a short description. In a marketplace with accounts, the GitHub name of the publisher stands beside the author with an @, or alone if both names are the same. The tag **In your library** marks the ones you already have. The latest additions stand first. A benchmark with several versions has one row, for the newest version. It shows the day of the first version and the day of the update. In a narrow window it shows only the update, and pointing at it shows the other day. Choose a row to [look at it](#benchmark-details).

| Column | What it shows |
| --- | --- |
| **Questions** | How many questions the benchmark has, with one tile for each. An outline is an easy question, a soft fill a medium one and a strong fill a hard one. In a narrow window only the number is shown, beside the date. |
| **Downloads** | How often it was downloaded in the last 30 days, with one bar for each day. A day without a download shows only the line, and a day before the benchmark was published only a dot. All rows have the same scale, which stands above them. A bar that goes beyond it has a gap near its top, and the highest number stands beside or above it. Point at a bar to see its date and its number. |
| **Rating** | The average and the number of ratings. The average appears once there are 5 ratings. |

Only a marketplace with accounts knows downloads and ratings. The column **Rating** is missing until somebody has rated a benchmark. Downloads say how often a benchmark was downloaded, not how good it is.

| Button | What it does |
| --- | --- |
| **Refresh** | Reads the public list again at once. It says **Reading…** until the list has arrived. |
| **Try again** | Appears when the list could not be read, and asks for it once more. |
| **Show 60 more** | Appears below the rows if more than 60 benchmarks match. The number is smaller near the end. |
| **Publish a benchmark** | Opens the form to [publish one of yours](#publish-a-benchmark). |
| **Sign in** or **Your account** | Opens the page to [sign in](#sign-in-to-a-marketplace), or [your account](#marketplace-account). |

A [list of your own](#share-your-own-benchmark) has no accounts, so the last two are missing there.

Modelshot reads nothing from the marketplace before you open this page. Then it asks for the list if it has none, or if the last one is more than a day old. It keeps the last list in the folder `marketplace` of your [data folder](#data-folder), so you can also read the page without a connection. You can delete that folder at any time. If you are signed in to a marketplace, that signs you out on this computer.

> The list, the files and the ratings come from `api.modelshot.dev`, the server of the marketplace. It sees your network address and what you ask for, and it counts how often each benchmark is downloaded on each day, but not by whom. Looking around sends no key, snapshot or benchmark of yours.

| Message | What it means |
| --- | --- |
| **The marketplace is not available** | The list could not be read and there is no earlier copy. The text below it gives the reason. |
| **Check your internet connection and try again.** | The address did not answer. An earlier list stays on the page, with a sentence such as **Updated 1 day ago.** After 30 days it gives the date. |
| **This benchmark is not published or was removed.** | The address answered, but the file is not there. |
| **It received too many requests. Try again in a few minutes.** | Wait before you choose the button again. |
| **3 benchmarks need a newer version of Modelshot.** | These are left out. The others work as usual. |
| **Nothing here yet** | The list was read, but it has no benchmark that this version can show. |

A team can keep a list of its own. Set the variable `MODELSHOT_MARKETPLACE` to an `https` address or to a folder before you start the app. Instead of **api.modelshot.dev**, the last line of the page then names the website, or says that the list comes from a folder on this computer. [Share your own benchmark](#share-your-own-benchmark) explains how to make such a folder.

In the terminal, `modelshot marketplace list` shows the same list.

### Find a shared benchmark

Filters the marketplace by text, language and topic. Filtering happens on your computer and sends no requests.

| Control | What it does | At first |
| --- | --- | --- |
| **Search benchmarks** | Keeps the benchmarks that contain every word you type | Empty |
| **Any language** | Keeps one language of the questions | All languages |
| **Any topic** | Keeps one topic, such as **Planning** | All topics |
| **Newest first** | Changes the order to **Most downloaded, 30 days**, **Most downloaded, all time** or **Highest rated**. It appears only in a marketplace with accounts, and **Highest rated** only when there are ratings. | Newest first |

The search reads the title, the description, the author, the language in English, the topics, the skills and the short name of each benchmark. It does not read the questions. The order of the words, capital letters and accents do not matter, and a part of a word is enough. For example, `sql english` finds a benchmark about SQL in English, and `comprension` finds a title with the Spanish word “comprensión”.

The number after a language or topic says how many benchmarks of the whole list have it. The other filters do not change that number. The topics with the most benchmarks stand first, and at most 40 are offered. Each list appears only if there is more than one language or topic to choose from.

The three filters work together. A row stays only if it meets all of them. **Nothing matches** means that no benchmark does. Use fewer words, or choose **Clear the filters** to see everything again.

The filters stay as they are while you look at a benchmark and come back. They are empty again after the next start.

In the order **Most downloaded, all time**, the numbers of the column **Downloads** count all downloads. The bars still show the last 30 days.

In the terminal, use `modelshot marketplace list --search WORDS`, `--topic NAME`, `--language en` or `--sort recent-downloads`.

### Benchmark details

Shows the author, the number and difficulty of the questions, the downloads, the ratings, the license and a sample question of a benchmark before you download it.

| Part | What it says |
| --- | --- |
| **Author** | The name that the author gave. Nobody has checked it. |
| **Published by** | The person on GitHub who sent the benchmark. |
| **Published** | The day of the first version. |
| **Version** | The newest version. If there was an earlier one, the day of the update stands beside it. |
| **Questions** | How many there are, and how many the author calls easy, medium and hard. These are the [levels](#difficulty) 1, 2 and 3. |
| **Downloads** | How often the benchmark was downloaded in the last 30 days, and in total. Each bar is one day. Point at it to read its date and its number. |
| **Rating** | The average, if there are at least 5 ratings, and how many people gave each number of stars. |
| **Skills tested** | What the questions are about, in the words of the author. |
| **Sample question** | One question as a model gets it, without its answer. A long one is cut. The button beside the title copies it. |
| **Grading** | How the answers get their points. A benchmark can use more than one way. |

**Details** lists the rest:

| Line | What it says |
| --- | --- |
| **Author** | The complete text, if it is too long for the place under the title. |
| **Language** | The language of the questions. |
| **Topics** | Up to five words that the author chose. The list can be [filtered](#find-a-shared-benchmark) by them. |
| **Questions** | One of two sentences. **The same ones in every snapshot.** means that a recheck repeats all questions and adds no new ones. **Each has variants, so a recheck can ask new ones.** means that every question exists in several versions, so you also get a [Fresh score](#fresh-score). |
| **License** | What you may do with the text. See [Share your own benchmark](#share-your-own-benchmark). Terms that the questions had before still apply and stand here too. |
| **Earlier author** | Who wrote the questions before, if the file says it. |
| **Size** | The size of the file. |

The ways of grading are the ones that you can choose when you [write a benchmark](#grading-method):

| Under Grading | What counts |
| --- | --- |
| **Exact text** | The whole reply has to be the expected answer, letter by letter. |
| **JSON fields** | The answer is a list of named values, and every value counts. |
| **Short answer** | Only the final answer counts, so a model can reason first. |
| **Written answer** | You or a judge model grade each answer by its criteria. |

What people wrote about the benchmark stands under **Ratings**. With an account you can also [rate](#rate-a-shared-benchmark) it there. A [list of your own](#share-your-own-benchmark) has no accounts, so **Published by**, **Downloads**, **Rating** and **Ratings** are missing.

- **View all questions** opens every question with its expected answer in the [preview](#preview-a-benchmark). If the benchmark is not in your library, Modelshot downloads the file for this and does not keep it. **Back** returns to this page.
- **Download** adds the benchmark to your library. See [Download a shared benchmark](#download-a-shared-benchmark).
- **Report a problem** tells the moderators about a wrong answer, copied text or private data. See [Report a shared benchmark](#report-a-shared-benchmark). The button is missing in a list of your own.
- **Back** returns to the list.

Modelshot checks that the file is intact. It cannot check that every answer is right, that a question is fair or that the author owns the text. Read the questions before you rely on a score.

In the terminal, use `modelshot marketplace show NAME`, and `modelshot marketplace ratings NAME` for the stars and the comments.

### Download a shared benchmark

Verifies the file against the marketplace listing and adds the benchmark to your library. Downloading does not start a run.

1. Open the benchmark in the marketplace and choose **Download**. The button says **Downloading…** until the file has arrived. You can leave the page in the meantime. If the download then fails, the message names the benchmark: **Not saved to your library: Reading SQL queries.**
2. Read the message **is in your library**, which starts with the title of the benchmark.
3. Choose **Use in new snapshot**, which takes the place of **Download**. It opens [New snapshot](#new-snapshot) with this benchmark selected. It does not choose a model, give a permission or send a question.

The benchmark then works without a connection. You also find it under [Your library](#your-library).

Before Modelshot saves anything, it compares the checksum of the file with the one in the list. A checksum is a code that reveals a changed file. The file may have at most 4 MiB, has to match its description and has to pass the same checks as an [imported benchmark](#import-a-benchmark). It holds questions, answers and grading rules, never a program.

**Terminal command** on the same page is the command that downloads this benchmark in a terminal. The button beside it copies it. Open **Name and verification** below it to see three details:

- The short name, such as `read-sql`. The [command line](#marketplace-commands) uses it, and your library and your snapshots show it instead of the title.
- The version.
- **SHA-256**, the checksum from the list.

The checksum finds a damaged or exchanged file. It does not prove who wrote the benchmark.

If the author publishes a new version, the page offers **Download** again. The new version becomes a second entry in your library, and the old one stays. Two snapshots can be compared only if both used the same version, so keep the old one as long as you want to repeat it.

| Message | What to do |
| --- | --- |
| **it differs from the one in the list. Refresh the list and try again.** | Go back, choose **Refresh** and download again. If the message comes back, the file is not the one that the list describes. Do not use it. |
| **its content differs from its description.** | Do not use it, and [report it](#report-a-shared-benchmark). |
| **the file is larger than expected.** | The same. Nothing was saved. |
| **it needs a newer version of Modelshot.** | Install a newer version. |
| **Check your internet connection and try again.** | Nothing was saved. Choose **Download** again later. |

> A run with a cloud provider sends the questions of the benchmark to that provider and can cost money. The download itself does neither.

In the terminal, use `modelshot marketplace get NAME`.

### Share your own benchmark

Give a benchmark of your own to other people as a file, or put it in a list that a team reads. Modelshot never publishes it for you, so nothing becomes public without your own step.

There are three ways:

- **The marketplace.** Everyone who uses it can find your benchmark, and you publish it from the app. See [Publish a benchmark](#publish-a-benchmark).
- **A file for people you know.** Open the benchmark in [Your library](#your-library), then choose **Share a copy** and **Export benchmark…**. Send the file as you like. The others open it with **Import benchmark…**. See [Export a benchmark](#export-a-benchmark).
- **A list of your own.** A folder on a shared disk or on a web server works as a marketplace. The steps are below.

To make a list of your own you need the [command line](#command-line-basics):

1. Export the benchmark. Read all of its questions, answers, explanations and criteria once more.
2. Create an empty folder for the list, for example `my-marketplace`.
3. Describe the benchmark with `modelshot marketplace prepare`. You give it a title, a summary, topics, your name as author and a license.
4. Add the described file with `modelshot marketplace accept`. The benchmark is then in the list.
5. Tell the others to set `MODELSHOT_MARKETPLACE` to the folder or to its `https` address. They find the benchmark under **Marketplace**.

[Marketplace commands](#marketplace-commands) has an example and every option.

The license tells others what they may do with your text. Choose one of these five:

| License | What it allows |
| --- | --- |
| `CC-BY-4.0` | Anyone may use and change it if they credit the author. This is the default. |
| `CC0-1.0` | Anyone may use and change it without conditions. |
| `CC-BY-SA-4.0` | As the first, and shared changes need the same license. |
| `MIT` | Made for software. The copyright notice has to stay. |
| `Apache-2.0` | Made for software, with permission to use patents. |

License only text that you wrote or that you are allowed to pass on. If the file already names an author or a license, Modelshot keeps them beside yours. **Private** and **Check original terms** are not licenses, so yours takes their place.

> Everybody who can read the list can read every question, expected answer, explanation and criterion, and also your author name, the source and the terms. Copies that people have downloaded stay with them when you remove the benchmark.

Your snapshots, results, keys and other benchmarks are not part of the file. `prepare` refuses text that looks like an API key and points out email addresses and folders of a personal computer. It cannot find everything private, so read the text yourself.

Two things to know before you share:

- The answers of a public benchmark can end up in the training of a model. The benchmark then measures memory. Do not publish a test that you want to trust for a long time.
- A different author name or other terms make the shared copy a benchmark of its own. Its snapshots cannot be compared with snapshots of your first file. Download the shared copy and use that one from then on.

In the terminal, `modelshot marketplace prepare BENCHMARK` describes a benchmark and writes the file that a list publishes. `modelshot marketplace accept` adds it to a folder. `modelshot marketplace publish` sends it to a marketplace with accounts, as the next chapter explains.

## Publish and rate benchmarks

With an account in the marketplace you publish your own benchmarks, rate those of others and see your reports. This chapter follows that from the first sign-in to the work of a moderator. Finding, reading and downloading a benchmark never needs an account.

A [list of your own](#share-your-own-benchmark) has no accounts, so the buttons of this chapter are missing there. You can still find and download its benchmarks.

### Sign in to a marketplace

You sign in with your GitHub account, on the page of GitHub and with a short code. Modelshot never sees your password.

1. On the **Marketplace** page choose **Sign in**, and then **Continue with GitHub**. A code appears.
2. Choose **Copy the code and open GitHub**. Your browser opens `https://github.com/login/device`. Paste the code there.
3. GitHub shows which app asks. Go on only if it says **Modelshot Marketplace** and you started this yourself a moment ago. It asks for your public data alone.
4. Return to Modelshot. The page goes on by itself.

> Never enter a code that somebody sent you. With it, that person would be signed in as you.

The marketplace receives your GitHub name, your account ID and the date you joined GitHub. Others see your name beside what you publish and rate. If GitHub refuses the code or it has expired, choose **Continue with GitHub** again for a new one.

You stay signed in for 90 days, also in the terminal on the same computer. The sign-in is a private file in the `marketplace` folder of your [data folder](#data-folder), and it is sent only to the marketplace that gave it. After a sign-in in the terminal, choose **Sign in** or **Refresh** in an open window to use the same one.

**Sign out** in **Your account** ends it on this computer, even without a connection. It discards unsent publications, ratings and reports, and asks for confirmation if there are any. If you are signed in on several computers, the page says so and offers **Sign out everywhere**. Use that when a computer is lost or shared. If the answer does not arrive, the page says that it may have been done, and reads your account again to show how it is now.

In the terminal: `modelshot marketplace login`, `modelshot marketplace logout` and `modelshot marketplace logout --everywhere`.

### Marketplace account

Your account page shows the benchmarks, ratings and reports that carry your name in the marketplace, and lets you take them back.

Choose **Your account** on the **Marketplace** page. It has up to three lists:

- **Your benchmarks** has every version you sent, with its state. **Waiting for approval** means that a person still has to read it. **Hidden by a moderator** comes with the reason.
- **Your ratings** has your stars and comments.
- **Your reports** has the reports you sent with your name, and whether a moderator has closed them.

**Delete…** beside a rating or a report asks once more before it deletes it. For a rating that a moderator has hidden, **Delete comment…** takes its place and leaves the hidden stars.

**Withdraw…** takes back a version. Nobody can download it any longer, but copies that people have stay with them. A version that was public stays in your list and cannot be used again, so a correction needs a higher version number, such as 1.1 after 1.0. A rating that a moderator hid also stays in the list after you delete it.

**Delete your account** removes your name, your ratings and every benchmark you published there, at once and for good. The names of benchmarks that were public stay taken, also for you, so that nobody can pass for you. Nothing on this computer changes. **What is kept** opens the page of the marketplace that lists the rest. If no answer arrives, Modelshot looks at your account again. If it is gone, the page **Sign in** opens and warns that signing in would make a new account.

If a moderator has closed your account, you can still see it and delete what it has. You cannot publish or rate any longer. The page with the terms says how to object.

In the terminal: `modelshot marketplace account`, `modelshot marketplace withdraw NAME VERSION` and `modelshot marketplace delete-account`.

### Publish a benchmark

Publishing puts one of your benchmarks in the marketplace, where everyone can read every question and answer, download it and rate it.

Nothing leaves this computer until you choose **Publish** at the end.

> Copies that others have downloaded stay with them. Read your questions once more before you publish, and look for names, addresses and text that belongs to your employer or clients.

1. Save the benchmark to [your library](#your-library).
2. On the **Marketplace** page choose **Publish a benchmark**, and pick it from the list. **Publish to the marketplace…** under **Share a copy** of a benchmark leads to the same form.
3. Describe it. People search in the title, in the sentence about what it tests and in the topics.
4. Choose what others may do with it, tick both boxes and choose **Publish**.

| Field | What it takes |
| --- | --- |
| **Title** | 3 to 80 characters, without spaces at the ends. No other benchmark may have the same one. |
| **Description** | 20 to 280 characters |
| **Topics, separated by commas** | 1 to 5, such as `math, everyday life` |
| **Language of the questions** | The language they are written in. It starts as English, and people filter by it. |
| **Author, shown to everyone** | A name of your choice. Your GitHub name appears as the publisher in any case. |
| **License** | What others may do with the text. See [the five you can choose](#share-your-own-benchmark). |
| **Name** and **Version** | Letters without accents, digits, hyphens, underscores and dots. The name belongs to you once it is published. |

**Check the following.** lists email addresses, personal paths and text that looks like a key. A key stops the publication. So does an API key that you entered since you started Modelshot, whatever it looks like. The rest is for you to judge. No check finds everything.

If the benchmark names another author or other terms, those credits stay in the file, and the form says so. Tick **This is my own work** only if the earlier name is yours too.

Until a person has approved one of your benchmarks, everything you send waits, at most three versions at a time. You find the answer in **Your account**. After that, new ones appear at once, unless a moderator had to hide something of yours or the same questions before.

A published version never changes. To correct it, publish it again under the same name with a higher version number, such as 1.1 after 1.0. One account can publish 10 versions in a day and have 10 MB in all, and a single file can have 1 MB.

In the terminal: `modelshot marketplace prepare` writes the file and `modelshot marketplace publish` sends it. See [Marketplace account commands](#marketplace-account-commands).

### Rate a shared benchmark

Give a benchmark one to five stars, and say in a few words what was good or wrong. Your rating helps others to choose, and it is public with your GitHub name.

Open a benchmark on the **Marketplace** page and scroll to **Ratings**. Choose the stars, write a comment of up to 500 characters if you like, and choose **Publish my rating**. You can change it at any time. **Delete…** asks once more before it deletes it.

- Rate only benchmarks that you have used. The stars are about the questions, not about the model that answered them.
- You cannot rate your own benchmark.
- Your GitHub account must be at least 30 days old.
- A moderator can hide a comment that breaks the terms. You see the reason in its place, and in **Your account**.

The list of benchmarks shows a new rating within about ten minutes. An average needs at least 5 ratings, because a single one says little. **Highest rated** puts benchmarks with fewer than 5 last. Among the others it also counts how many ratings there are, so a few very good ones weigh less than many good ones.

Ratings are opinions. Read the questions yourself before you rely on a score.

In the terminal: `modelshot marketplace rate`, `modelshot marketplace unrate` and `modelshot marketplace ratings`.

### Report a shared benchmark

Tell the moderators about a wrong answer, copied work, private data or something harmful. You can do it without an account, and the publisher does not learn who reported it.

Open the benchmark on the **Marketplace** page, choose **Report a problem** at the end, pick the reason and write what is wrong. Name the question, so that it can be found. **Send the report** is ready after 10 characters.

If you are signed in, your report carries your GitHub name, which only moderators see. Clear **Send it with my GitHub name** to leave it out. You can delete a report with your name in **Your account**. One without it cannot be deleted, because nobody can tell that it is yours.

A person reads every report. A report that has been answered is deleted 90 days later.

A list of your own has no such button, so tell the person who keeps it.

In the terminal: `modelshot marketplace report` and `modelshot marketplace unreport`.

### Moderation page

Moderators read new benchmarks before they appear, and answer the reports of others. Nobody else sees this page.

Choose **Moderation** in **Your account**. The page has two lists.

**Waiting for approval** has everything from accounts without an approved benchmark. Later ones of an account wait here only if a moderator had to hide something of it, or the same questions before. **View all questions** opens it, and only then can you choose **Approve**. That publishes exactly the file you have read. If its publisher has changed it in the meantime, the page says so and you read it again. You cannot approve one whose title or questions another public benchmark already has. **Reject…** asks for the reason, and Modelshot cannot undo it.

**Reports** has the open reports, those about the same version together. **Hide it…** takes the benchmark out of the marketplace and closes the open reports about what it hides. Choose **Hide every version** if the problem is in all of them. **Close the reports** answers them and changes nothing else.

Modelshot cannot undo that. A hidden benchmark comes back only if its publisher sends a corrected version and you approve it.

**Hide…** beside a rating in the marketplace hides that one. Modelshot cannot undo that either.

A reason has at least 10 characters, and the person it concerns reads it. Say what is wrong and what would make it right.

**Close the account…** hides everything that an account has published and rated and closes the open reports about it. That person can no longer take part. Modelshot cannot undo this. Use it for repeated or serious abuse. You cannot close your own account here.

In the terminal: `modelshot marketplace moderate`, with `list`, `read`, `approve`, `hide`, `ratings`, `hide-rating`, `close-reports` and `close-account`.

## Create a benchmark

Create a benchmark from your own questions and expected answers. Modelshot runs it, grades the answers and repeats it on every recheck.

A question and its answer are enough. Everything else has a value that works, and you can change it later. [Benchmark editor](#benchmark-editor) takes you through a first benchmark step by step.

### New benchmark

Select the grading method that suits most of your questions, import questions from a spreadsheet, or start from an example.

You reach it with **New benchmark** on the [Benchmarks](#benchmarks-page) page. Three other ways lead here too: **Write a new benchmark** under **Your own** in a new snapshot, **Write your own questions** on an empty **Snapshots** page or among the open [First steps](#first-steps), and **New benchmark** in [Search](#search).

Under **Grading method** there are three choices:

| Choice | Take it when | How replies are checked |
| --- | --- | --- |
| **Short answers** | The answer is a word, a number or a letter, such as `Paris`, `85` or `B` | **Short answer** |
| **Written answers** | You ask for an essay, a summary, a translation or an email | **Written answer** |
| **JSON answers** | Another program will read the answer, or you want several values at once | **JSON fields** |

The first option suits most questions. It needs the least work, because Modelshot checks every reply for you.

The choice only sets how the first question is checked. You can change the method for each question with [Grading method](#grading-method), which also offers **Exact text**.

Under **Import or example** there are two more:

| Choice | What opens |
| --- | --- |
| **Paste questions from a spreadsheet** | A page for two columns, the question and its answer, or for a CSV file. See [Import from a spreadsheet](#import-from-a-spreadsheet). The questions are checked as a short answer. |
| **Edit an example** | A benchmark with the name **Everyday questions** and three questions with their answers. Read them, replace them with your own, or save them as they are to see how it works. |

To paste questions that you want to judge yourself, choose **Written answers** first, and then **Paste from a spreadsheet** in the form that opens. The second column is then what a good answer must do.

**Back** leads to the list of benchmarks. If you have a draft that is not saved yet, that draft appears in place of this page. Save it or leave it before you begin another.

In the terminal, `modelshot benchmark new --out quiz.json` writes a sheet that you fill in with your own editor.

### Benchmark editor

Edits the name, the questions, the expected answers and the grading methods of a benchmark. Nothing is sent to a model.

Follow these steps once with the example. They cost nothing.

1. On the **Benchmarks** page choose **New benchmark**, then **Short answers**.
2. Type a **Name**, for example `Delivery desk`.
3. In **Question**, paste the first text below. In **Correct answer**, type `Wednesday`.
4. In **Test an answer**, type `The answer is: wednesday.` You read **Correct. Full credit.**
5. Choose **Add question**. Paste the second text below, and type `135` as the correct answer.
6. Choose **Save benchmark**. If something is missing, the page [says what and takes you there](#save-a-benchmark).
7. Choose **Use in new snapshot**. Take **Simulation** as the provider and **All correct** under **Simulated responses**. Then choose **Capture snapshot**. This is free and sends nothing. Every answer is right, because the simulation copies yours. It proves that the benchmark works, not that your answers are right.
8. To measure a real model, take another snapshot with a different [provider](#provider). You see the questions before anything is sent.

The first question:

```
A parcel leaves on Friday and arrives 3 working days later.
The day it leaves does not count.
Saturday and Sunday are not working days.
On which weekday does it arrive?
```

The second question:

```
Ana orders 3 chairs at 40 euros each. Delivery costs 15 euros.
What does she pay in euros? Give the number without the unit.
```

The page is called **New benchmark** while you write a new one, and **Edit benchmark** when you change one you have. It has these parts:

| Part | What it does |
| --- | --- |
| **Name** | Names the benchmark in your library, in a new snapshot and in the results. |
| **Questions** | One row for each question. Choose a row to open or close it. Its name is the first line of the question. |
| **Move up** | The arrow on a row moves the question one place up. A snapshot asks the questions in this order. |
| **Remove** | The cross on a row takes the question out. **Undo** below the list brings it back to its place. You can undo several, the last one first. |
| **Add question** | Adds an empty question at the end and opens it. It is checked like the question before it. |
| **Paste from a spreadsheet** | Adds [many questions at once](#import-from-a-spreadsheet). |
| **More options** | Holds [Version and credits](#version-and-credits) and [question versions](#question-versions). |

A name in the file can have letters from A to Z, digits, hyphens, underscores and dots, up to 64 in all. You can type any name. If it has to be written in another way, the line below shows how, such as **It will be shown as “Historia-de-Espana”.** for `Historia de España`.

When you edit a benchmark with two or more questions, each row has a box. Only questions with a mark go into the new version. **Select all** and **Clear selection** set every box, and the count beside them, such as **3 of 3 selected**, shows the result. A question without a mark stays in the draft and is not checked for mistakes. A message says how many the new version leaves out. The earlier version keeps every question.

A benchmark holds up to 50 questions. At 50 the buttons that add more disappear.

How many do you need? Every question weighs the same, so with 2 questions one failure costs half of the score, and with 20 it costs 5 points of 100. When you [compare two snapshots](#interpreting-score-changes), fewer than 6 questions can never show that a change is unlikely to be chance. A range for the change needs at least 12. So plan 12 or more.

> A draft is not saved until you save the benchmark. It stays while you visit other pages. If you choose **Back** with unsaved changes, you read **Discard unsaved changes?** Choose **Keep editing** to go on, or **Discard draft** to give it up. If you close the window, Modelshot asks as well. See [Closing Modelshot](#closing-modelshot).

In the terminal, `modelshot benchmark edit NAME --out quiz.json` writes the questions into a sheet to change in your own editor, and `modelshot benchmark save quiz.json` saves it.

### Question and answer

Each question has a prompt, an expected answer and an optional explanation. Only the prompt is sent to the model.

**Question** is everything the model gets, together with a [system prompt](#system-prompt) if you set one. The model knows nothing about you, your other questions or earlier runs. So a good question:

- Gives every fact that is needed, with its units.
- Has one right answer, which you have checked yourself.
- Says how to round, what to do with a tie, and in which form to write the answer.
- Looks like the work you want the model to do.
- Is hard enough that some models fail. If every answer is right, a better model cannot show it.

For example, `When does the parcel arrive?` is weak, because the model does not know when it left. `A parcel leaves on Friday and arrives 3 working days later. On which weekday does it arrive?` can be answered.

The name of the second field depends on [how the reply is checked](#grading-method):

| Field | Used with | What to type |
| --- | --- | --- |
| **Correct answer** | **Short answer** | Only the answer, on one line, such as `Wednesday` or `135` |
| **Exact reply** | **Exact text** | The whole reply, letter by letter |
| **Correct answer, as JSON** | **JSON fields** | One JSON object, such as `{"city": "Paris"}` |
| **Reference answer (optional)** | **Written answer** | An example that helps the person who judges |

Modelshot compares every reply with this text, except in the last case, where a person decides. If the text is wrong, right replies look wrong, and Modelshot cannot notice that. Work it out twice, or ask a second person.

**Explanation (optional)** is a note, such as `Monday is day 1, Tuesday is day 2, Wednesday is day 3.` The results show it below the expected answer, so months later you see why a reply failed without solving the question again. If you leave it empty, **The author gave no explanation.** stands there.

A question can have up to 96 KiB, an answer up to 8 KiB and a note up to 4 KiB. One KiB is 1,024 bytes. A plain letter takes one byte and an accented one two, so 96 KiB is about 98,000 plain letters. No two questions of a benchmark can be the same.

> When you run the benchmark, each question goes to the provider you choose. The answer and the note stay on your computer, but anyone who gets the benchmark file, a snapshot made with it or a full report of that snapshot can read them. Leave out names, passwords and other private data.

There is one exception. The [AI judge](#ai-judge), which you start yourself from the command line, sends the question, the reply, your answer and the points of judgment to the model that judges.

In the terminal, the sheet has the fields `question`, `answer` and `explanation`. See [Benchmark commands](#benchmark-commands).

### Grading method

Sets how the answer is graded: short answer, exact text, JSON fields or written answer. Each question can use a different method.

| Choice | Good for | Points |
| --- | --- | --- |
| **Short answer** | A word, a number or a letter, also after a long explanation | 1 or none |
| **Exact text** | A code or a fixed phrase, when the form itself is the test | 1 or none |
| **JSON fields** | Several values at once | 1 for the form and 1 for each right value |
| **Written answer** | Essays, summaries, translations and other free text | 1 for each point you list |

The points of a question are divided by the points it can have, so every question weighs the same. A new benchmark begins with the method you chose under [New benchmark](#new-benchmark), and a new question with the method of the one before it. Test your choice with [Test an answer](#test-an-answer).

**Short answer** reads the final answer of the reply. The model can announce it, as in `The answer is: 42`, `Answer: 42`, `<answer>42</answer>` or `\boxed{42}`. The same words in Spanish, French, German, Portuguese and Italian count too, such as `Respuesta: 42`. If the model announces no answer, the answer has to stand alone on the first or the last line, or in a sentence that says nothing else or only repeats the question, as in `So it is 42.` or `The capital of France is Paris.` What the reply says after its answer counts too. A new answer, such as `Corrected answer: 43`, takes the place of the earlier one. If the reply only takes its answer back, or gives two and does not say which one is final, nothing counts. An answer under a condition, as in `If you count both days, the answer is 43`, counts only if there is no other.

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

Capital letters, a final dot, bold marks, the signs of LaTeX, the format of a number and `about` before it do not matter. Numbers count by their value, so `1/4` and `25%` are right for `0.25`. A rounded value is another one, so `0.33` is not right for `1/3`. Numbers in words count up to twenty: `seven` is right for `7`, but `forty-two` is not right for `42`. Dates and times count in any usual form, so `8:30 PM` is right for `20:30`. If your question asks for one, as in `Use the form YYYY-MM-DD.`, only that form counts. `5/4/2024` can be in April or in May, so it has to be written the same way. Accents and extra words do matter, and `1:25` is not `85 minutes`. Say in your question which form and which language you expect. `1,234` and `1.234` are more than a thousand in some countries and a decimal number in others, so a reply with either is right for `1234` and for `1.234`. In your own answer, write thousands without a separator and decimals with a point. If your answer is a number like `1.234`, a message says that it is read as a decimal number.

For units, options and whole sentences, your question counts too:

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

So name the unit in your question, as in `How many minutes?` or `Give the price in euros.` If the question leaves the unit open, write it in your answer, because otherwise only the number is checked. Write options as a list, each with its letter or number, such as `A) Shark`.

**Ask the model to end with “The answer is: …”** adds a line after your question: `End your reply with one line in this form: The answer is: X`. The model then knows where to put its answer, and can explain itself before. Leave the mark in place unless your question already asks for this. The line is part of the question, so it is sent, saved and shown in the preview. It is in English, also when your question is not. The box has a mark in a new question, also in one that you change from another way to **Short answer**.

**Exact text** wants the same characters and nothing else, with the same capitals, spaces and line breaks. For `Wednesday`, the reply `Wednesday` is right. `wednesday`, `Wednesday.`, `"Wednesday"` and `It is Wednesday` get nothing. End your question with a sentence such as `Reply with the weekday and nothing else.` If your text begins or ends with a space or an empty line, a message says so, because the reply must have it too.

**JSON fields** is for data. JSON is a way to write named values in braces, and each named value is a field. If the answer is `{"chairs": 3, "total": 135}`, a reply can earn 3 points:

| Reply | Points | Why |
| --- | --- | --- |
| `{"total": 135, "chairs": 3}` | 3 of 3 | The order does not matter |
| `{"chairs": 3, "total": 120}` | 2 of 3 | One value is wrong |
| `{"chairs": 3, "total": "135"}` | 2 of 3 | A number in quotes is text, not a number |
| `{"chairs": 3, "total": 135.0}` | 2 of 3 | `135` and `135.0` count as different |
| `{"chairs": 3, "total": 135, "currency": "EUR"}` | 2 of 3 | The form has a field too many |
| `{"chairs": 3}` | 1 of 3 | The form and one value are lost |
| `The order is {"chairs": 3, "total": 135}` | 0 of 3 | There is text around the object |

Three backticks around the object, which many models add, also cost every point. So name the fields in your question and end it with `Return only the JSON object, without a code block.` Text in a value must match letter by letter, capitals included, and the order inside a list counts. Your answer needs 1 to 12 fields. Their names can have up to 64 letters from A to Z, digits, hyphens, underscores and dots.

**Written answer** gives no score by itself. Modelshot collects the replies, and you score each one afterwards with [Review an answer](#review-an-answer), or with the [AI judge](#ai-judge) from the command line. Until then the reply has no grade and is left out of the average. Under **Criteria**, write one point in each field, such as `Names the two causes` or `Has fewer than 100 words`. **Add criterion** adds a field, up to 12, and the cross removes one. Each point can have up to 1 KiB. Write points that a person can answer with yes or no, so that two people come to the same result.

In the terminal, the field `rule` of the sheet says it, with `short`, `exact`, `json` or `written`. `modelshot benchmark new --rule exact --out quiz.json` writes a sheet with this rule. With `--from FILE` it sets the rule for all questions of the file.

### Test an answer

Grades a sample answer with the same rules as a run. The sample is not sent or saved.

The field is there for every question that Modelshot checks itself. It is missing with **Written answer**. The result appears when both your own answer and the reply you try are filled in.

| Message | What it means |
| --- | --- |
| **Correct. Full credit.** | This reply earns every point. |
| **No credit. The final answer differs.** | Modelshot read an answer that is not yours. Look for an extra word or a missing accent. |
| **No credit. Only the unit differs.** and what to do | The number is yours, but only one of the two answers has a unit. Name the unit in your question. |
| **No credit. The reply gives more than one final answer.** | The reply corrects itself, as in `42. Actually, 41.`, and Modelshot cannot tell which answer counts. |
| **No credit. The reply has to be only the answer, or end with “The answer is: …”.** | The reply is a sentence, and Modelshot cannot tell which part is the answer. |
| **No credit. The text differs, spaces and signs included.** | With **Exact text**, every character counts. |
| **No credit. It must be one JSON object with exactly these fields.** | With **JSON fields**, there is other text, or a field is missing or too many. |
| **2 of 3 points. total should be 135.** | With **JSON fields**, this value differs. The others earn their points. |

See [Grading method](#grading-method) for the points of each way.

Test more than the perfect reply. For example:

- Your own answer with a full sentence around it.
- The answer with its unit, or without its accent.
- A wrong answer that looks similar. It must fail.

If a good reply gets no credit, change the question so that it asks for a clearer form, or take another way to check it.

The field takes a reply of several lines, so you can paste one as the model wrote it. In a benchmark with [several versions](#question-versions), your reply is compared with the answer of **Version 1**.

In the terminal, use `modelshot benchmark try FILE --question 3 --answer TEXT`.

### Topic, level and ID

Labels that group questions in the results. They are not sent to the model and do not affect grading.

Open **Topic, level and ID** at the end of a question. You can leave everything as it is. It becomes useful when a benchmark has questions of different kinds.

| Field | What it is for | At first |
| --- | --- | --- |
| **Topic** | The subject, such as `history`. The results show the score and the changes of each topic. | `general` |
| **Skill** | What the question asks the model to do, such as `dates`. [Scores by skill](#scores-by-skill) shows a line for each topic and skill together. | `general` |
| **ID** | A name for this one question in the benchmark file and in the preview. No two questions can have the same. | `question-1`, `question-2` and so on |
| **Level** | How hard you think it is: 1 for easy, 2 for medium, 3 for hard. | 2 |

Give the same topic to questions that belong together, spelled the same way each time. Two or three topics with several questions each say more than ten topics with one.

Nobody checks the level. A question of level 3 is worth the same as one of level 1. In a benchmark with [several versions of each question](#question-versions), the changing questions with the same topic, skill and level are compared as one group.

You rarely need to change an ID. A question keeps its ID when you edit the benchmark. If you remove a question, a later version can give its ID to another one. The list of answers shows the first line of a question and not its ID.

Topic, skill and ID can have up to 64 letters from A to Z, digits, hyphens, underscores and dots. You can type anything. A label that has to be written in another way shows how below the field, such as **Saved as Historia-de-Espana.**

In the terminal, the sheet has the fields `topic`, `skill`, `level` and `id`.

### Import from a spreadsheet

Imports questions and answers from two columns of a spreadsheet or from a CSV file. You see the result before the questions are added.

1. In your spreadsheet, select two columns: the question, and its correct answer. A third column can say why the answer is right.
2. Copy them, and paste them into the box on this page.
3. Look at the list below **3 questions found**, or whatever the number is. It shows the first five.
4. Choose **Add 3 questions**. The button shows how many will be added.

The page opens with **Paste questions from a spreadsheet** when you begin a benchmark, or with **Paste from a spreadsheet** below your questions. That button is missing in a benchmark with [question versions](#question-versions), and a CSV file that you open then is refused, because it has one version of each question.

**Choose a CSV file…** reads a file in place of pasting. CSV is a plain text form that every spreadsheet program can save. Files that end in `.csv`, `.tsv` or `.txt` work, up to 1 MiB. If your program offers CSV in UTF-8, take that one, so that every accent arrives as you wrote it. An Excel, Numbers or OpenDocument file cannot be read itself. Save it as CSV first. The text of the file appears in the box, where you can correct it. If you typed or pasted something else there, add it or clear it first. Until then no file is opened, because it would replace your text.

How the lines are read:

- One line of the spreadsheet is one question. Empty lines are skipped, and so is a first line such as `sep=;`, which some programs write for Excel.
- Columns are separated by tabs, commas or semicolons, with or without a space after them. If there is a tab, tabs count, unless a comma or a semicolon clearly fits better, for example because it splits the headings, or in a `.csv` file because it splits every line and the tab does not. Without a tab, Modelshot takes the sign that splits the largest part of the lines into two or three columns.
- A cell that holds the separating sign or a line break has to stand in double quotes. Spreadsheet programs do this for you.
- The first line is left out if its first two cells are headings, such as `Question` and `Answer`, `Prompt` and `Expected`, or `Pregunta` and `Respuesta`. If the headings put the answer first, such as `Answer` and `Question`, the two columns change places. Any other heading is taken for a question, so remove it. Up to five lines above the headings with a single cell, such as a title, are left out and counted. A comma or semicolon that makes more cells than there are headings belongs to a sentence, so that line is left out and counted.
- A first column that only numbers the questions is left out. Its heading is `No`, `Nr`, `#`, `ID` or a similar word, or every cell below another heading is empty or a number such as `1` or `q-1`. Without headings it has to count the lines, such as 1, 2 and 3. You then read **The first column, “No”, is left out. If the questions need it, write it into them.**
- A third column is the reason why the answer is right, whatever its heading. With another heading, such as `Options` or `Topic`, you read **The column “Options” is read as the reason and not sent to the model. If the questions need it, write it into them.**
- Two columns can be the answer, such as `Solution` and `Answer`. Then the solution becomes the reason. With `Answer` and `Correct answer` nobody can tell, so no line is taken.
- If a column with another heading stands before the question or between the question and its answer, such as `Topic` or `Options`, and holds texts, no line is taken either. Modelshot cannot tell whether the question needs them. The same happens with `Input`, `Question` and `Answer`. Write that text into the questions and copy the columns again.

New questions are checked like the last question of your draft, and as a **Short answer** if there is none. With **JSON fields**, the second column has to hold JSON objects. With **Written answer**, the second column is what a good answer must do.

For short answers, **Ask the model to end with “The answer is: …”** adds a line to each question, so Modelshot finds the answer in a long reply. It is on at first. Leave it out if your questions already ask for it. See [Grading method](#grading-method).

| Message | What it means |
| --- | --- |
| **Every line needs a question and its answer. Copy both columns at once.** | No question was found. Often only one column was copied. |
| **1 line without a question or an answer is left out: “Capital?”.** | One of the two cells is empty, or the line is a title above the headings. The message quotes the first such line. |
| **1 line with too many columns left out. Copy only the question, the answer and the reason.** | Modelshot does not guess which column holds the answer, or whether the question needs another one. A cell that holds the separating sign has to stand in double quotes. |
| **A benchmark holds up to 50 questions. The first 50 are added.** | The rest is left out. The number is lower if your draft already has questions. |

Adding saves nothing yet. The questions stand closed in your list, where you can open and change each one. If the benchmark has no name, it gets the name of the file. A question that occurs twice is added twice, and [saving](#save-a-benchmark) then tells you which ones are the same. **Back** returns without adding anything and keeps your text. The form then says **3 pasted questions are not added yet.** or, for a file, **3 questions of the file are not added yet.** Choose **Show** to return to them or **Discard** to forget them. The benchmark is not saved before you decide. If you began with this page, **Back** asks before your text is lost.

In the terminal, `modelshot benchmark new --from FILE` reads a CSV file, and `modelshot benchmark new --from - --name NAME` the lines you paste. Both save the questions to your library. With `--out SHEET` they write a sheet that you can still change.

### Question versions

Defines three or more versions of each question with different facts. Every snapshot repeats one version and adds another that changes.

You find the box **Write several versions of each question** under **More options**. It is off at first and applies to the whole benchmark.

| What changes | Off | On |
| --- | --- | --- |
| You write for each question | 1 version | 3 to 128 versions |
| A snapshot asks for each question | 1 version | 2 versions |
| The same in every recheck | Every question | One version of every question |
| Different in every recheck | Nothing | Another version of every question |

Leave it off for your first benchmark. It is less to write, a run is shorter, and you always compare replies to the same questions.

Turn it on if you measure the same model many times, and want to know if a good score also holds for questions it has not just seen. The results then show two scores. [Replay score](#replay-score) is for the version that repeats, and [Fresh score](#fresh-score) for the one that changes. The price is more writing and twice as many requests: 10 questions ask 20 in each snapshot.

When you turn it on, your text becomes **Version 1**, and each question gets two more empty versions. **Add version** adds one. **Remove version** takes one out at once, without a way to bring it back, and is missing while a question has only 3. Each version has its own question, answer and note. The way to check the reply, the points for a judge, the topic, the skill, the level and the ID are shared. With **JSON fields**, every version needs the same field names.

Change the facts and keep the task. For example, with the question about the parcel that arrives 3 working days later:

| Version | The parcel leaves on | Correct answer |
| --- | --- | --- |
| **Version 1** | Friday | `Wednesday` |
| **Version 2** | Monday | `Thursday` |
| **Version 3** | Thursday | `Tuesday` |

Keep the versions equally hard. If one is harder, the score moves although the model did not change, and Modelshot cannot notice that.

The [seed](#seed) of the first snapshot decides which version repeats. It is not always **Version 1**. A [recheck](#recheck) asks it again, and picks a changing version that the snapshot before did not ask. With 3 versions, the changing one goes back and forth between the other two. Write more for a long series.

If you turn the box off again, only **Version 1** of each question is saved. The other versions stay in the draft until you save or leave, in case you change your mind.

In the terminal, `modelshot benchmark new --rotating --out quiz.json` writes a sheet with versions.

### Version and credits

The version number and the author, source, selection and license of a benchmark. The credits are optional until you share it.

Open **More options** below the questions to see them.

**Version** matters after a change. A score only means something together with the questions behind it, so every saved change gets a version of its own. A new benchmark starts with `1`. When you [edit](#preview-a-benchmark) one, Modelshot fills in the next that is free in your library: `2` after `1`, `1.10` after `1.9`, and `beta-2` after `beta`. You can type another. It can have up to 64 letters from A to Z, digits, hyphens, underscores and dots. If it has to be written in another way, the line below says **Written as** and shows how.

The four notes stay with the benchmark, also when you share it:

| Field | What to write | At first |
| --- | --- | --- |
| **Author** | Who wrote the questions. Name the first author too if you copied something. | `Local author` |
| **Question source** | A book, an exam or a web address, or that you wrote them yourself | `Original` |
| **License** | What others may do with them, such as `Private` or the name of a license like `CC BY 4.0` | `Private` |
| **Selection method** | Why these questions and not others, such as `The ten we get most often` | `Manual` |

They change nothing in how a model is tested. Fill them in before you share the benchmark, and best before the first snapshot. They help you too when you open the file a year later.

**License** is a note and not a lock. It stops nobody who has the file. Modelshot cannot tell if you have the right to share a text, so check that yourself.

When you edit a benchmark, the first three notes stay. **Selection method** changes to `Manual selection or edit from SHA-256` and a long code. The code is the checksum of the version you started from, so a reader can see where yours comes from. You can add to it or write something else.

None of the four can be empty, and each can have up to 4,096 bytes, about as many letters. They hold no line breaks. A break that you paste becomes a space. The [preview](#preview-a-benchmark) shows the author and the terms below the name, and the other two under **Source and verification**.

This part also holds the box for [question versions](#question-versions). Question versions are variants of one question within the same benchmark. They are not related to the version number.

In the terminal, the sheet has the fields `version`, `author`, `source`, `license` and `selection`.

### Save a benchmark

Validates the benchmark and saves it in your library. If something is missing, Modelshot lists the problem and links to the field.

The button at the top of the page is **Save benchmark** for a new one and **Save new version** when you edit one. If everything is there, the [preview](#preview-a-benchmark) of the finished benchmark opens with the message **Saved to your library.** From there you can use it in a new snapshot.

If something is missing, a line at the top says how much, and names the first thing. For example: **3 problems to fix before saving. Name: Give the benchmark a name.** Each field that needs you has a red outline with a message below it, and its question has a warning sign in the list. The first of them is ready for you to type. When it is right, its message disappears, and **Go to problem** leads to the next one. When you read **Nothing is missing now.**, choose the button again.

| Message | What to do |
| --- | --- |
| **Give the benchmark a name.** | Type a name. |
| **Use at least one letter from A to Z or one digit.** | A name, topic, skill or ID has only signs or letters that the file cannot hold. Add a plain letter or a digit. |
| **Write the question.** | A question is empty. Fill it in, or remove it. |
| **This asks the same as question 1.** | Two questions are equal. Change or remove one. |
| **This repeats another version of the same question.** | Change the facts in one of the versions. |
| **Add the correct answer.** | Only a question that you judge yourself can do without one. |
| **This cannot be checked as a short answer.** and what to do | The answer has a line break, or only signs that the check does not compare. Write it on one line, or use another [way to check the reply](#grading-method). |
| **A short answer has up to 500 characters. Choose Exact text for a longer one.** | Shorten the answer, or use [Exact text](#grading-method). |
| **The comma can mean thousands or decimals. Write the number without it, or with a point for decimals.** | `1,234` can be read in two ways. Write `1234` or `1.234`. |
| **Write only the answer, without “The answer is”.** | Those words mark the answer in a reply, so they cannot be part of it. |
| **2 pasted questions are not added yet.** | You left the page [Import from a spreadsheet](#import-from-a-spreadsheet) without adding them. **Show** returns to them. **Discard** forgets them. |
| **Write the answer as JSON, such as {"city": "Paris"}.** | Check the braces, the quotes and the commas. |
| **The same field stands there twice. Keep one.** | Two fields have one name, so only one of them could count. |
| **Use 1 to 12 fields.** | Remove some, or ask for them in a second question. |
| **Rename the field** and more | A field name has a space, an accent or another sign, or is too long. |
| **The number in** a field **is too long to be compared exactly. Put it in quotes.** | Write it as text, and ask the model for text too. |
| **Use the same field names in every version.** | Compare them with **Version 1**. |
| **Write 3 to 128 versions of this question.** | The question has too few or too many [versions](#question-versions). Choose **Add version**, or remove some. |
| **Add a criterion.** | A point is empty. Fill it in, or remove it with its cross. |
| **Question 1 has the same ID.** | Change one of the two under [Topic, level and ID](#topic-level-and-id). |
| **Select at least one question.** | Every box is empty. Set a mark. |
| **Add a question.** | The list is empty. Choose **Add question**. |
| **A benchmark holds up to 50 questions. Remove some.** | Write the rest as a second benchmark. |
| **Give it a version, such as 1.** | The version is empty, or it has no plain letter and no digit. |
| **Your library already has this version. Write another one.** | A benchmark with this name and version exists. Change one of the two. |
| **Fill in the four credits, each on one line.** | One of the [four notes](#version-and-credits) is empty or longer than 4,096 bytes. |
| **Shorten** and a size | A text is too long. The sizes are 96 KiB for a question, 8 KiB for an answer, 4 KiB for a note and 1 KiB for a point. |

Two more messages can stand in red above the page. **pack exceeds 4 MiB** means that the whole benchmark has too much text, about four million letters, so split it into two. **data containing a provider credential** means that one of your API keys is somewhere in the text. Remove it.

Saving writes one file into the folder `benchmarks` of your [data folder](#data-folder). It holds the questions, the answers, the notes, the points of judgment, the labels and the credits as readable text. What you typed in [Test an answer](#test-an-answer) is not in it, and neither are questions without a mark.

A saved version never changes. **Save new version** writes a second file beside the first, even if you changed nothing. If the earlier version used [Short answer (BBEH v1)](#grading), the new one uses the present rule for short answers, and a line above the questions says so. If the form of a new snapshot was using the earlier version, it takes the new one, and the message is **Saved to your library. New snapshot uses this version now.** Your snapshots keep the questions they were made with.

Snapshots made with two versions cannot be compared, however small the change is, even a credit. So correct your questions before you begin a long series. See [Two snapshots cannot be compared](#two-snapshots-cannot-be-compared).

Modelshot checks the form of what you wrote. It cannot tell that an answer is wrong or a question unclear. Read each question in the preview as if you were the model. Can you answer from the text alone, and is your answer the one below it?

In the terminal, `modelshot benchmark check FILE` names everything that is missing, and `modelshot benchmark save FILE` saves it.

## Settings and tools

### Settings page

Sets the appearance and startup behavior of the app. These settings do not affect snapshots or requests.

To open it, choose **Settings** near the bottom of the sidebar, or press Ctrl and `,`. On a Mac, press Command instead of Ctrl.

Every change works at once and is saved for the next start. There is no button to save, and the note beside the title says so: **Saved as you change them**.

| Setting | What it changes |
| --- | --- |
| **Language** | The language of the menus, the explanations and the results. See [Language](#language). |
| **Text size** | How large text and controls are. See [Text size](#text-size). |
| **Theme** | Light or dark colors. See [Theme](#theme). |
| **Sidebar** | Names or only icons at the left edge. See [Sidebar](#sidebar). |
| **Reduce motion** | Whether controls fade and slide. See [Reduce motion](#reduce-motion). |
| **Startup page** | The page you see after a start. See [Startup page](#startup-page). |
| **Restore window size** | Whether the window opens with its last size. See [Restore window size](#restore-window-size). |
| **Tour** | **Take the tour** shows the app on a simulated example. See [Guided tour](#guided-tour). |
| **First steps** | Shows or hides the introductory checklist on the Snapshots page. See [First steps](#first-steps). |
| **Data folder** | Shows where your files are. **Copy path** copies that place, so that you can paste it into a file manager or a terminal. See [Data folder](#data-folder). |

**Restore defaults** at the top right returns the look and the start of the app to their first state. See [Restore defaults](#restore-defaults).

The provider, the model and the options of a run are not on this page. You choose them in the form for a [new snapshot](#new-snapshot), and **Save defaults** there keeps some of them. See [Save defaults](#save-defaults). Commands in a terminal do not use the settings of this page.

While a run you started is in progress, **Settings** and **Tools** wait until it ends. You can still change the size of the text with the keys. A scheduled run does not block the page.

If a red box says **These settings last until you close Modelshot. They could not be saved**, the rest of the line gives the reason, such as a full disk or a missing permission. Correct it and change any setting again.

In the terminal, `modelshot config` shows and changes the defaults of a run. The other settings only change how the window looks.

### Language

The language that the app speaks: English, Spanish, French, German, Portuguese or Italian. Modelshot starts in English on every computer, whatever language your system uses.

To choose another one, open **Settings** and take it from the list beside **Language**, under **Appearance**. Before you have a snapshot, the six languages also stand at the bottom of the **Snapshots** page. Each one has the name that its speakers give it, so you find your own even if you cannot read the rest of the page. The change works at once.

It changes the menus, the buttons, the explanations, the messages, and the way dates and numbers are written. In a field for a number, such as **Temperature**, you can type a comma or a period before the decimals. These stay as they are:

- What a model receives. A question in other words is another question, and you could no longer compare its answers with the earlier ones.
- Questions, answers, reviews and names, which stay in the language in which somebody wrote them.
- Snapshots and exported files, which hold their notes in English. So a file means the same on every computer.

To ask a model in your own language, [write a benchmark](#new-benchmark) in it.

In the terminal, everything is in English, so that a script reads the same words on every computer. There is no command to change it.

### Text size

Scales text and controls from 80% to 200%. The default is 110%.

Make the letters bigger if you have to lean forward to read them. Everything else grows with them.

Choose it under **Appearance** in **Settings**:

- **Automatic** selects a size based on the height of the display. It is off by default. If you clear the box, the size stays at the number that is shown.
- The minus and plus buttons change the size to the next step of 10%. They also turn **Automatic** off.

You can change the size on every page, also during a run:

| To do this | Use |
| --- | --- |
| Change the size step by step | Hold Ctrl and turn the mouse wheel, or pinch on a touchpad |
| Make text larger | Ctrl and `+` |
| Make text smaller | Ctrl and `-` |
| Return to 110% | Ctrl and `0` |

On a Mac, press Command instead of Ctrl. After each of these changes the new size stands at the top of the window for a moment.

With **Automatic**, the size depends on the height of the display in the units that your system uses. On a display that your system enlarges, this number is smaller than the number of pixels.

| Height of the display | Size |
| --- | --- |
| Under 800 | 110% |
| 800 to 1299 | 120% |
| 1300 to 1899 | 140% |
| 1900 or more | 160% |

The display on which the window opened counts. If you move the window to another display and the text does not suit it, choose a size yourself. If the system does not report the display, **Automatic** means 120%.

Large text needs more room. In a small window the sidebar changes to icons, and if there is still too little room, scroll bars let you reach the rest of the page. If you prefer a large text and the names in the sidebar, make the window wider.

In the terminal, the letters are those of your terminal, so there is no command for it.

### Theme

Sets light mode, dark mode or the mode of the operating system.

| Choice | What you see |
| --- | --- |
| **System** | The light or dark setting of Windows or macOS, also when it changes. This is the default. |
| **Light** | Dark text on a light page. |
| **Dark** | Light text on a dark page. |

On Linux the app does not receive the setting of the system, so **System** always means light colors there. Choose **Dark** yourself if you want it.

The change is visible at once and stays for the next start. There are three places to make it:

- **Settings**, under **Appearance**.
- **Tools**, also under **Appearance**.
- The [search](#search), where the three are called **System theme**, **Light theme** and **Dark theme**.

In the terminal, the colors are those of your terminal, so there is no command for it.

### Sidebar

Shows the sidebar with names and icons, or with icons only to leave more room for the page.

| Choice | What you see |
| --- | --- |
| **Automatic** | Names and icons while the window has room for both, and only icons in a narrow window. This is the default. |
| **Icons only** | Always only the icons. |

**Collapse sidebar**, the button beside the name Modelshot, chooses **Icons only**. **Expand sidebar**, above the icons, returns to **Automatic**. Ctrl and B do the same. On a Mac, press Command instead of Ctrl. The choice is kept after a restart.

With **Automatic**, a larger [text size](#text-size) and this manual beside the page also take room. So the names can disappear although you did not change the window. Make the window wider, choose a smaller text or close the manual to see them again. Until then there is no button, and Ctrl and B choose **Automatic** and show what is needed.

While you see only icons:

- Rest the pointer on an icon to read its name.
- The arrows for [back and forward](#back-and-forward) are hidden. The keys and the mouse buttons still work.
- The list **Recent** of your latest snapshots is reduced to the snapshot that is open. The [Snapshots page](#snapshots-page) still has all of them.
- A [schedule](#active-schedule) that is active shows as a dot on its icon.

Choose **Icons only** if you want a wide page for long answers, and know the icons already.

In the terminal, there is no sidebar and no command for it.

### Reduce motion

Turns off transitions, such as sliding switches and fading panels. Off by default.

Turn it on if movement on the screen tires or disturbs you. Controls then change at once, and the squares that show the progress of a run no longer pulse.

Nothing else changes. Modelshot does not read the similar setting of your operating system, so turn this one on yourself even if you use that one.

In the terminal, nothing moves, so there is no command for it.

### Startup page

The page that Modelshot opens at startup.

| Choice | Good if you mostly |
| --- | --- |
| **Snapshots** | Read and compare earlier results. This is the default. |
| **New snapshot** | Ask a model right away. It only opens the form. Nothing is sent before you start a run yourself. |
| **Benchmarks** | Write or edit your own questions. |

The choice counts from the next start. The page you are on stays open.

If you start Modelshot by opening a file, that file is shown instead of the first page.

In the terminal, each command goes straight to its result, so there is no first page.

### Restore window size

Opens the window at the size it had when Modelshot was closed. On by default.

Modelshot keeps the width, the height and whether the window filled the whole screen. It does not keep the position, because your system decides where a window appears. If the last size does not fit the display, the window opens smaller.

If you turn it off, the kept size is deleted. From then on each start uses the usual first size, which is roomy and fits your display.

Turn it off, for example, if you share a computer or often change between a large display and a small one.

In the terminal, your terminal keeps its own window, so there is no command for it.

### Restore defaults

Resets the appearance and startup settings. Snapshots, benchmarks and API keys are not affected.

The button stands at the top right of **Settings**. It works at once, without a question. The message **The interface is back to its defaults.** confirms it. There is no button to undo it, but you can choose each setting again.

| Returns to its first state | Value |
| --- | --- |
| [Language](#language) | English |
| [Text size](#text-size) | 110% |
| [Theme](#theme) | **System** |
| [Sidebar](#sidebar) | **Automatic** |
| [Reduce motion](#reduce-motion) | Off |
| [Startup page](#startup-page) | **Snapshots** |
| [Restore window size](#restore-window-size) | On |
| [First steps](#first-steps) | Shown up to the fifth snapshot or until every step is done |
| Width of the list of answers | The first width |

The button does not touch your snapshots and benchmarks, the pinned [baseline](#baseline), your [saved models](#saved-models), your [settings profiles](#settings-profiles), a remembered key, or what [Save defaults](#save-defaults) kept.

To return the form for a new snapshot to its first values, change them there and choose **Save defaults** again.

In the terminal, `modelshot config --reset` restores the defaults of a run. How the window looks has no command.

### Tools menu

Actions that do not belong to a single page: open a file, start the tour, create the offline example, rebuild the index and change the theme.

Choose **Tools** at the bottom of the sidebar.

| Item | What it does |
| --- | --- |
| **Open snapshot…** | Opens a snapshot from any folder. Ctrl and O does the same. You can also choose a benchmark file here. See [Open a snapshot file](#open-a-snapshot-file). |
| **Take the tour** | Shows the main parts of the app in about one minute, on a simulated example. See [Guided tour](#guided-tour). |
| **Run offline example** | Makes two simulated snapshots and opens them as a comparison. |
| **Rebuild index** | Reads every saved snapshot again and makes a fresh list. See [Rebuild index](#rebuild-index). |
| **System**, **Light**, **Dark** | Choose the colors. See [Theme](#theme). |
| **Keyboard shortcuts** | Shows the list of keys. See [Keyboard shortcuts](#keyboard-shortcuts). |
| **About Modelshot** | Shows the version, the copyright and the license of Modelshot. **License and source code** opens its page on GitHub in your browser. **Typeface license** opens the license of the letters on the screen. |

**Run offline example** requires no account, API key or network connection. Its two snapshots have 12 questions each. The first has only correct answers, the second has some wrong ones, so you can see what a loss looks like. The questions are the same each time.

Each example is saved in a folder of its own inside `examples`, in your [data folder](#data-folder). It is not added to your saved snapshots. To see one of its files later, choose **Open snapshot…**. You can delete these folders at any time.

The example brings its own [baseline](#baseline). It goes when you go to another page of the sidebar or open another snapshot. If you had pinned one of your own, it returns then.

While a run you started is in progress, the menu waits until it ends. A scheduled run does not block it.

In the terminal, each entry is a command of its own, such as `modelshot manual`, `modelshot paths` or `modelshot --version`.

### Keyboard shortcuts

Shortcuts for opening pages, moving through results and changing the text size. No shortcut starts a run or gives a permission.

To see the list in the app, choose **Tools** and **Keyboard shortcuts**, or press Ctrl and `/`. On a Mac, press Command instead of Ctrl.

| Anywhere | Keys |
| --- | --- |
| New snapshot | Ctrl and N |
| Search everything | Ctrl and F, or Ctrl and K |
| Snapshots | Ctrl and 1 |
| Benchmarks | Ctrl and 2 |
| Schedule | Ctrl and 3 |
| Marketplace | Ctrl and 4 |
| Open a snapshot file | Ctrl and O |
| Go back, go forward | Alt and Left, Alt and Right |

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
| Scroll a page | Page Up, Page Down, Home or End |
| Text larger, smaller or default | Ctrl and `+`, `-` or `0` |
| Text larger or smaller | Ctrl and the mouse wheel |
| Collapse or expand the sidebar | Ctrl and B |
| Settings | Ctrl and `,` |
| Close a panel | Esc |
| Show the list of shortcuts | Ctrl and `/` |

| Help | Keys |
| --- | --- |
| Help for the control in use, or for the page | F1 |
| Help for a control | Ctrl and a click on it |

An outline marks the control that the keyboard is on. If you hold Ctrl for a moment, everything that has an explanation gets an outline. See [Contextual help](#contextual-help).

What else to know:

- The keys 1, 2, 3, J and K do nothing while you type in a field. The up and down arrows still move the list of answers while you search in it.
- The line between the list of answers and the answer is a control too. Move to it with Tab, then press left or right to change the width of the list. You can also drag it. A double click returns it to its first width.
- To go [back and forward](#back-and-forward) on a Mac, press Command and an arrow key. In a field these keys move the cursor.
- On a Mac, Command and W closes the window, and Command and M minimizes it.
- The keys of the first table, and those for **Settings** and for the list of shortcuts, wait while a run you started is in progress. They also wait while the **Review answer** form, a file dialog, the search or another dialog is open, and while this manual lies over the page as a panel. Ctrl and B wait in the same cases, except during a run.
- A shortcut follows the character that a key types, whatever the keyboard layout. On a Spanish keyboard, Ctrl and `/` is Ctrl, Shift and 7. With another alphabet, such as Greek or Russian, the key at the same place as on a US keyboard counts.
- The keys 1 to 4 and 0 count as digits even where they need Shift for it, as in France. Where one of them types `+`, `-` or `/`, as in Czechia, use the numeric keypad for that sign.
- During [guided tour](#guided-tour), left and right change the step and Esc ends it.

In the terminal, the only keys are Ctrl and C, which end a run in order.

### Rebuild index

Reads every snapshot file again and recreates the index used by the snapshot list. The snapshots are not modified.

The list follows the `snapshots` folder while the app is open, including snapshots that a command in a terminal saves. Rebuild the index in two cases:

- The list still does not match the files on the disk.
- The Snapshots page shows **Index unavailable. Reading local files directly.** The index is damaged or cannot be opened. The list still works, but can take longer to load.

Choose **Tools**, then **Rebuild index**. With many or large files this can take a while. At the end one of two messages appears:

- **Re-read snapshot files and rebuilt history.** The list is up to date.
- **Re-read snapshot files. The index could not be written, so they are read every time.** The list is right, but the [data folder](#data-folder) cannot be written. Check the permissions of that folder and the free space on the disk.

Modelshot also reads the folder at each start and after each change, so you rarely need this. Only files directly in `snapshots` whose names end in `.modelshot` are listed.

Every file is checked on the way. A file that fails is shown as **Invalid snapshot** and stays where it is. The same snapshot under two names counts once. See [Interrupted, damaged and duplicate files](#interrupted-damaged-and-duplicate-files).

The index is the file `history.sqlite3` in the data folder. It holds file names, times, providers, model names, benchmark names and scores, but no questions or answers. A damaged one is not deleted. It gets a new name that starts with `history-damaged`.

Rebuilding cannot bring back a snapshot whose file is gone. For that you need a [backup](#back-up-or-move-your-data).

In the terminal, `modelshot history --rebuild` does the same and prints the list.

## Files and privacy

### Data folder

The folder that contains your snapshots, benchmarks, reports and settings. Uninstalling the app does not delete it.

To see where it is, open **Settings** and look at **Data folder** under **Your files**. The path stands there, and **Copy path** copies it. Paste it into the address line of a file manager or into a terminal.

| System | Usual place |
| --- | --- |
| Windows | `%LOCALAPPDATA%\Modelshot\data` |
| macOS | `~/Library/Application Support/io.github.occarjlg6.Modelshot` |
| Linux | `~/.local/share/modelshot` |

On Linux the variable `XDG_DATA_HOME` can move it. On Windows and macOS the folder of an early preview stays in use if you have one.

| In the folder | What it holds |
| --- | --- |
| `snapshots` | Your snapshots, one file each. A file that ends in `.pending` belongs to a run in progress or to an interrupted one. |
| `benchmarks` | The benchmarks in [your library](#your-library), also the ones you downloaded. |
| `exports` | The suggested place for reports and other files that you save. |
| `examples` | Pairs of simulated snapshots from the tour and from **Run offline example**. You can delete them. |
| `recovered` | Files of interrupted runs, kept after **Recover offline**. |
| `marketplace` | The last list of the [Marketplace](#marketplace-page) and your [sign-in](#sign-in-to-a-marketplace). Deleting it signs you out on this computer. |
| `preferences.json` | What [Save defaults](#save-defaults) kept for the form of a new snapshot. |
| `saved.json` | Your [saved models](#saved-models) and [settings profiles](#settings-profiles). |
| `interface.json` | The choices of the [Settings page](#settings-page) and the size of the window. |
| `kept-keys.json` | The names of the providers whose key your system remembers. It never holds a key. |
| `baseline.id` | Which snapshot is the pinned [baseline](#baseline). |
| `unsaved-benchmark.json` | The benchmark that you were writing when Modelshot ended without a question. It opens the next time you start Modelshot without another file, and then this one goes away. |
| `history.sqlite3` | The [index](#rebuild-index), a list that can be made again. |
| `.lock` | An empty file. With it the app and the terminal take turns when both change something. |

Folders and files appear when they are first needed, so yours may have fewer.

Names that start with `preferences-before-reset`, `saved-before-reset`, `interface-damaged`, `history-damaged` or `unreadable-benchmark` are old files that could not be read. Modelshot keeps them instead of deleting them. The same is true of a file in `benchmarks` that ends in `.damaged`. You can delete them when you do not need what is inside.

On Linux and macOS, Modelshot creates its folders and files so that only your user account can read them. On Windows, the permissions of the parent folder apply.

To use another folder, set the variable `MODELSHOT_HOME` to a full path before you start the app or a command. Both use it. This keeps separate projects apart:

```sh
export MODELSHOT_HOME="$HOME/modelshot-work"
modelshot-desktop
```

In PowerShell on Windows:

```powershell
$env:MODELSHOT_HOME = "$HOME\modelshot-work"
modelshot-desktop
```

In the terminal, `modelshot paths` prints the places of your files, and `modelshot paths --only data` only this folder.

### Back up or move your data

Copy the data folder to back up your snapshots or to move them to another computer. Modelshot does not create backups.

To make a backup:

1. Let every run end, then close the app.
2. Find the [data folder](#data-folder). **Copy path** in **Settings** gives you its place.
3. Copy the whole folder to a private place, such as a disk that only you use.

Files that you saved in other folders are not part of it. Copy them too.

If you want less than everything, choose from this list:

| Copy | To keep |
| --- | --- |
| `snapshots` and `baseline.id` | Your results and the pinned [baseline](#baseline) |
| `benchmarks` | Your own and downloaded questions |
| `exports` | Reports and other files that you saved there |
| `preferences.json` and `saved.json` | Saved defaults, models and settings profiles |
| `interface.json` | Text size, theme and the other choices in **Settings** |

You never need `history.sqlite3` or `marketplace`. Modelshot makes the first one and the list again, and you can sign in again. Leave `marketplace` out of a copy that others can open, because it holds your [sign-in](#sign-in-to-a-marketplace) for up to 90 days.

API keys are not in the folder. If you [saved a key](#remember-a-key), the password store of your system holds the key, and a copy of the folder does not include it. Enter your keys again on the other computer.

To move to another computer or to restore a backup:

1. Install Modelshot there and start it once, so that the data folder exists. Then close it.
2. Copy your files into the same places inside that folder. Do not replace a file you still need.
3. Start the app. The snapshots appear in the list.

The same snapshot under two names counts once. To check one file, give its path to this command:

```sh
modelshot verify before.modelshot
```

An older version of Modelshot may refuse files from a newer one, so install the same version or a newer one.

Keep the data folder itself on a disk of this computer. A run with a real model needs to lock a file there, and some network disks cannot do that. A folder that is copied to a cloud service sends your questions and answers there.

> A backup is not encrypted. Whoever can open it can read every question and answer in it.

### Private information

Describes which data stays on this computer, which data is sent to others and what your files can reveal. Modelshot collects no usage data.

Something leaves this computer only in these cases:

| When | What is sent, and to whom |
| --- | --- |
| A run with a cloud provider | The questions, your system prompt, the settings and your API key, to that provider. OpenRouter is also asked what an answer cost. |
| A run with a server on this computer | The questions, your system prompt and the settings, to that server. The server may pass them on, and Modelshot cannot see that. |
| **Load models**, or Enter in the field **API key** | A request for the list of models, to the provider or server you chose. A cloud provider also gets your key. No question is sent. |
| An AI judge, started in a terminal | The question, the expected answer, the criteria and the answer, to the judge you name |
| **Marketplace** | A request for the list, or for the file and the ratings of the benchmark you choose, to `api.modelshot.dev` or to the list you use instead. It sees your network address. |
| An account in the marketplace | Your sign-in, and what you publish, rate, write or report when you press the button that sends it, to the same server |
| A link such as **Get a key** | Your web browser opens the page. |

No question goes to a cloud provider before you allow it. See [Data sent to providers](#data-sent-to-providers), [AI judge](#ai-judge) and [Marketplace page](#marketplace-page). A saved report loads nothing from the network when you open it.

The files are not encrypted. Anyone who can open them can read them, also in a backup.

| File | What it can reveal |
| --- | --- |
| Snapshot, or a file ending in `.pending` | Questions, expected answers, answers, system prompt, settings and reported costs |
| Benchmark | Questions, expected answers and explanations |
| `saved.json` | Names of your models, server addresses and the system prompts of your profiles |
| `preferences.json` and the index | File names, times, scores, model names and the server address |
| Sign-in file in `marketplace` | Your GitHub name. Whoever has the file can use your marketplace account until you sign out, for up to 90 days. |
| Answer sheet | The questions and the answers you typed |
| File ending in `.private.json` | The expected answers of an answer sheet |
| Full report | Nearly everything in the snapshot |

A report with **Aggregate only** leaves out questions, answers, names and settings. Small totals can still reveal something, so read it before you share it. See [Export a report](#export-a-report).

An [API key](#api-key) is never written to a file of Modelshot. It stays in memory until you close the app. If you tick the box to [remember the key](#remember-a-key), the password store of your system keeps it. That protects the key if someone copies your disk, but not from another program that runs with your account. See [Remember a key](#remember-a-key).

Modelshot also looks for the keys it knows in your texts and files:

- If an answer repeats your key, the answer is discarded.
- A run whose questions or system prompt contain the key does not start.
- A benchmark, a saved model, a settings profile or saved defaults that contain the key are refused.
- A report that contains a key is not saved, whether you typed the key, Modelshot remembers it, or an [environment variable](#api-key) holds it.
- A snapshot that contains the key of an environment variable is not opened. A key that you typed or that Modelshot remembers is not looked for there.

This finds only a complete key of at least 8 characters, not a part of it or a changed form. A remembered key is not found while the password store is locked. So never type a key into a question, a model identifier, a system prompt or a command. If others may have seen a key, revoke it on the website of the provider.

Before you remove Modelshot from a computer, untick **Save this key securely in …** for each provider. The password store would keep the [saved keys](#remember-a-key) otherwise.

A checksum in a snapshot shows that the file was not altered by accident. It does not prove who wrote it.

If you find a security problem, do not describe it in the public list of problems. Report it through the [security page](https://github.com/occarjlg6/modelshot/security).

### Damaged preferences

The preferences file cannot be read, and Modelshot is using offline defaults. Snapshots are not affected, and the damaged file is kept.

This message then stands above every page: **Could not read preferences.json. Started with offline defaults.** The usual cause is a change by hand, a value outside its limits, a damaged disk or a file from a newer version.

You can work as usual. The form for a new snapshot starts with a simulation, so nothing is sent by mistake. Until you solve the problem, the form does not show **Save defaults**, and commands that use the defaults, such as `modelshot snapshot`, stop with **cannot read preferences.json safely.**

To solve it:

1. Stop a run or a schedule, if one is active. The button waits for that.
2. Choose **Keep old file and reset defaults** in the message.
3. Read the note that appears. **Restored offline defaults. Previous settings saved at** is followed by the place of the old file.
4. Fill in the form for a [new snapshot](#new-snapshot) again and choose **Save defaults**. The button is under **Advanced settings**.

The old file moves to a folder whose name starts with `preferences-before-reset`, inside the [data folder](#data-folder). You can open it with a text editor to look up your earlier values. The form also returns to its first state, so finish a snapshot you are preparing before you choose the button.

The offline defaults are:

| Setting | Value |
| --- | --- |
| Provider and model | Simulation, all correct |
| Benchmark size | Quick |
| Attempts per task | 1 |
| Output token cap | 512 |
| Extra tasks and server address | None |

Two other files can be damaged in the same way:

- `saved.json`: the form says **The saved models and profiles cannot be read.** Choose **Details** and then **Keep old file and start over**. The old file moves to a folder whose name starts with `saved-before-reset`, and your lists of saved models and profiles are empty again. You can type a model identifier without them.
- `interface.json`: the choices in **Settings** return to their defaults without a message. Choose them again. The old file is kept under a name that starts with `interface-damaged`.

In the terminal, `modelshot config --reset` does the same for the preferences, and `modelshot saved reset` for the saved models and profiles. If the app is open, start it again afterwards.

## Command line

### Command line basics

The command-line tool provides the functions of the app in a terminal. It uses the same files and runs on systems without a graphical desktop.

The command is part of the package with the app. In that folder, type `./modelshot` on Linux and macOS or `.\modelshot.exe` in PowerShell instead of `modelshot`. From the source code, run `cargo fetch --locked` and then `cargo install --path crates/modelshot-cli --frozen`.

To begin, type these commands. They need no key and send nothing:

```sh
modelshot demo
modelshot snapshot --model mock:perfect --seed 42
modelshot history
```

| Command | What it does |
| --- | --- |
| `init`, `config`, `paths` | [Set up the data folder and your defaults](#setup-commands) |
| `demo` | Saves a simulated pair of snapshots and compares them |
| `manual` | Shows this manual |
| `snapshot`, `recheck`, `watch` | [Capture and repeat commands](#capture-and-repeat-commands) |
| `prepare`, `import` | [Manual answer commands](#manual-answer-commands) |
| `inspect`, `compare`, `find`, `verify` | [Reading commands](#reading-commands) |
| `regrade`, `review`, `judge` | [Grading and review commands](#grading-and-review-commands) |
| `export`, `share`, `history`, `baseline`, `trend`, `recover` | [Export and history commands](#export-and-history-commands) |
| `benchmark` | [Benchmark commands](#benchmark-commands) |
| `marketplace` | [Marketplace commands](#marketplace-commands) |
| `key`, `models`, `saved` | [Key and model commands](#key-and-model-commands) |
| `calibrate`, `power`, `sandbox` | [Study design commands](#study-design-commands) |

`modelshot help` and `modelshot --help` list all commands in groups, and the variables and exit codes below. `modelshot snapshot --help` explains the options of one, and `modelshot --version` shows the version and the license.

Words in capital letters are placeholders for values. Write decimals as `0.7` or `0,7`, and whole numbers as `1000` or `1,000`. A `\` at the end of a line means that the command continues on the next line. In PowerShell, leave it out and write the whole command on one line.

**The app and the terminal**

What you can do in the window, you can do here. Most sections of this manual have a line that begins with "In the terminal" and names the command. Snapshots, benchmarks, defaults, saved models, settings profiles, remembered keys and the pinned baseline are shared, so a change in one place shows up in the other. An open window takes over defaults and remembered keys at its next start.

**Permission and keys**

- A run starts as soon as you press Enter. No command asks "are you sure", so all of them work in a script.
- A cloud provider is used only with `--allow-remote`. A server on this computer needs no such option.
- Do not type a key into a command, because terminals keep a list of what you typed. If you do, the command is refused or finds nothing, and it does not repeat the key. Create a new one at the provider then. Only a name for `--out` is not checked. A key comes from an environment variable or from the ones you [saved](#key-and-model-commands).

**Files**

- A result never replaces a file. For a name that is taken you read **already exists. Choose a new filename to preserve the original**.
- The folder for a result has to exist. Only `demo` creates its folder.
- A name with the ending of another kind of file is refused, such as `answers.csv` for a snapshot or `quiz.modelshot` for a sheet. The ending `.json` works for all of them except a copy from `benchmark export` and the PDF of `manual`. A name without an ending stays as it is, or gets the usual one where this chapter says so.
- `export` and `benchmark export` take a folder too and choose the name. Any other command that saves a snapshot, a sheet or a benchmark says that it **is a folder** and shows a full name.
- Without `--out`, a new snapshot goes to your `snapshots` folder. If the file cannot be written when the run ends, for example because another one took its name, the answers stay in a file beside it that ends in `.pending`, and the message names the command that saves them. If that file is gone too, the snapshot goes to your `snapshots` folder, and the message names the place.

**Output and exit codes**

Results go to standard output, the text that a script can save in a file with `>`. The reason of a failure and the progress of a real run go to standard error, which stays on the screen.

| Exit code | Meaning |
| --- | --- |
| 0 | The command did its work. This includes a run in which some answers are missing, as long as one arrived complete. |
| 1 | The command failed, or a check that you asked for did not pass. The reason starts with `modelshot:`. |
| 2 | The command was not understood, for example because of a wrong option. The reason starts with `error:`, or with `modelshot:` if you may have typed a key. |
| 130 | You stopped a run with Ctrl and C, or the program that read its output closed. |

A code of 1 does not always mean that nothing was saved. If no answer of a real model arrived complete, or if a judge gave no usable grade, the result is saved first and its file is named.

**Stop a run**

Ctrl and C ends a run after the request in progress and saves the answers that arrived. Press it a second time to quit at once. The last line then says what is left:

- **The answers so far are kept.** The command behind it, `modelshot recover` with a file, saves them.
- **No answer had arrived.** You can delete the file that it names. The last request can still have cost money.
- **Nothing was saved.** A judge was asked, and that request can still have cost money.
- **The snapshot is saved in** and a file. The run was over already.

If you pass the output to another program, such as `head`, and that program closes, the run ends as after the first Ctrl and C. On Windows a run notices this only before its first request.

On Windows, closing the window of the terminal ends a run at once. `modelshot recover` then saves the answers that had arrived.

To let a long `watch` go on after you close the terminal, start it with `nohup` on Linux and macOS. On Linux, the command `kill` with the number of the process then stops it and saves. On macOS it ends at once, and `modelshot recover` saves the answers.

**Variables for the folders**

| Variable | What it changes |
| --- | --- |
| `MODELSHOT_HOME` | The [data folder](#data-folder). It needs a full path. Without it, the usual folder of your system is used. |
| `MODELSHOT_MARKETPLACE` | The place of the [marketplace](#marketplace-page), an `https` address or a folder. Without it, Modelshot uses its own at `https://api.modelshot.dev/v1/`. |

The app reads both variables too. Set them before you start it. For example, this command creates a second data folder, apart from your own, on Linux and macOS:

```sh
MODELSHOT_HOME="$HOME/trial" modelshot init
```

### Name a snapshot

Commands that read a snapshot accept a file, the first characters of its ID, the newest snapshot or the pinned baseline.

| What you type | Which snapshot |
| --- | --- |
| `before.modelshot` | That file, wherever it is |
| `63152ef1` | The one in your `snapshots` folder whose ID starts like this. Four characters are enough if no other ID starts with them. |
| `latest` | The newest one in your `snapshots` folder |
| `baseline` | The one you [pinned](#baseline) |

`modelshot history` shows the ID of each snapshot. Write `./` in front of a file whose name starts with a hyphen. A file with one of these names in the folder where your terminal is wins over a saved snapshot. In this chapter and in the help, `SNAPSHOT` stands for any of these names.

```sh
modelshot baseline latest
modelshot compare baseline latest
```

`modelshot baseline SNAPSHOT` pins a snapshot of your `snapshots` folder, as the bookmark beside each snapshot does in the app. Copy a file from another place there first. Without a name it shows the pinned one, and `--clear` unpins it.

### Setup commands

Create the data folder, change the defaults for new snapshots and read this manual. These commands work offline.

`init` creates the [data folder](#data-folder) and shows where it is. Every other command creates it too when it needs it. `paths` only shows the places of your files. For a script, `modelshot paths --only snapshots` prints one path and nothing else. The other names are `data`, `preferences`, `index`, `benchmarks`, `saved` and `exports`.

`config` shows your defaults. With an option it changes them, for the app too:

```sh
modelshot config --provider ollama --model llama3.2
modelshot config --preset standard --writing true
```

| Option of `config` | At first | What it does |
| --- | --- | --- |
| `--provider NAME` | `mock` | [Provider](#provider). Give `--model` too when it changes. |
| `--model NAME` | `perfect` | [Model identifier](#model-identifier) |
| `--saved-model NAME` | None | A model that you [saved](#saved-models), instead of the two options above. Its short name works only here and not behind `--model`. |
| `--endpoint URL` | `usual` | [Server address](#server-address) of Ollama or another server on this computer. `usual` goes back to the usual one. |
| `--preset NAME` | `quick` | [Benchmark size](#benchmark-size): `quick`, `standard` or `thorough` |
| `--repeats N` | 1 | [Attempts per task](#attempts-per-task), 1 to 10 |
| `--max-output-tokens N` | 512 | [Output token cap](#output-token-cap), 1 to 32768 |
| `--code`, `--writing`, `--repository` | `false` | Whether new snapshots have these [extra tasks](#extra-tasks). Write `true` or `false` after the option. |
| `--reset` | Off | Sets the old file aside and restores the offline defaults. Use it alone. |

`mock` is the name of the [simulation](#simulated-responses).

| Option of `demo` | Default | What it does |
| --- | --- | --- |
| `--out FOLDER` | New folder below `modelshot-runs` | The folder for the pair, which must not exist yet. The pair is not added to your saved snapshots. The usual place is inside the folder where your terminal is. |
| `--seed N` | 42 | Which questions to use |
| `--legacy` | Off | Makes the three-question example of the first version |

`manual` alone lists the sections of this manual. `modelshot manual seed` prints one section, and other words are searched for.

| Option of `manual` | What it does |
| --- | --- |
| `--search` | Lists the sections with these words, even if one has them as its name |
| `--all` | Prints the whole manual |
| `--out FILE` | Saves the whole manual as a PDF file. The name has to end in `.pdf`. |

### Capture and repeat commands

Run a benchmark, repeat a saved snapshot once, or repeat it at an interval.

```sh
modelshot snapshot --model mock:perfect --seed 42
modelshot recheck latest --model mock:regressed
modelshot watch latest --every 1s --runs 2
```

These are simulations. Before a real run, add `--dry-run`. It shows whom the run would ask, the settings, the largest number of requests and whether there is a key. It sends nothing. With the name of your model:

```sh
modelshot snapshot --provider openai --model MODEL_ID --dry-run
```

> With a cloud provider, `--allow-remote` instead of `--dry-run` sends the questions and can cost money.

**Questions for a snapshot**

Your defaults are the values that `modelshot config` shows. A Replay question comes back unchanged in every recheck, and a Fresh one is replaced by another of the same kind.

| Option | Default | What it does |
| --- | --- | --- |
| `--preset NAME` | Yours | [Size](#benchmark-size): `quick`, `standard` or `thorough` |
| `--seed N` | From the clock | [Seed](#seed), a whole number that chooses the questions |
| `--repeats N` | Yours | [Attempts](#attempts-per-task) for each question, 1 to 10 |
| `--difficulty N` | Mixed | [Level](#difficulty) 1, 2 or 3 for all questions |
| `--code` | Yours | Adds two [Rust programs](#extra-tasks) to write, one Replay and one Fresh. `--no-code` leaves them out when your defaults add them. |
| `--writing` | Yours | Adds two [written answers](#extra-tasks), which a person or a judge has to grade. The opposite is `--no-writing`. |
| `--repository` | Yours | Adds two [repository tasks](#extra-tasks). The opposite is `--no-repository`. |
| `--pack NAME` | None | Uses a [benchmark](#benchmark-commands) of your library, a file or `example` instead of the built-in questions. Of the options above, only `--seed` and `--repeats` go with it. `--benchmark` is the same option. |

**Model, for all three commands**

`recheck` and `watch` take the values of the snapshot you name instead of your defaults. If you change the provider, give `--model` too. The settings and limits move to the new provider. The system prompt, the amount of `--stop-at` and a setting that the new provider does not know stay behind, and the program names them.

| Option | Default | What it does |
| --- | --- | --- |
| `--provider NAME` | Yours | `mock`, `ollama`, `compatible`, `openai`, `openrouter`, `anthropic` or `gemini` |
| `--model NAME` | Yours | [Model identifier](#model-identifier). A simulation is `mock:perfect`, `mock:regressed` or `mock:flaky`. |
| `--saved-model NAME` | None | A model that you [saved](#saved-models), instead of the two options above. Its short name works only here and not behind `--model`. |
| `--endpoint URL` | Yours | [Server address](#server-address) for `ollama` and `compatible`. A recheck asks you to repeat an address that is neither the usual one nor your default. |
| `--saved-profile NAME` | None | Takes the settings of a [profile](#settings-profiles). An option that you type wins over it. |
| `--default-settings` | Off | Takes the usual settings instead of those of the snapshot or your defaults. The system prompt and the amount of `--stop-at` stay. |
| `--system TEXT` | None | [System prompt](#system-prompt). An empty text sends none. |
| `--system-file FILE` | None | The same from a text file, up to 16 KiB |
| `--temperature N` | Not sent | [Temperature](#temperature), 0 to 2, or 0 to 1 for `anthropic` |
| `--top-p N` | Not sent | [Top p](#top-p), 0 to 1 |
| `--reasoning-effort WORD` | Not sent | [Reasoning effort](#reasoning-effort): `minimal`, `low`, `medium`, `high` or `xhigh`. Only for `openai`, `openrouter` and `compatible`. |
| `--max-output-tokens N` | Yours | [Output token cap](#output-token-cap), 1 to 32768 |
| `--timeout-seconds N` | 90 | [Timeout](#timeout) for each request, 1 to 900 seconds |
| `--retries N` | 0 | [Retries](#retries) after a failed request, 0 to 3 |
| `--max-requests N` | No limit | [Max requests](#max-requests) for each snapshot, retries included |
| `--stop-at USD` | None | [Stop after reported USD](#stop-after-reported-usd), only for `openrouter`. For `watch` it counts all runs together. |
| `--budget USD` | None | Always refused, because no provider guarantees a fixed limit. Nothing is sent. |
| `--allow-remote` | Off | Permits a cloud provider |
| `--key-from WHERE` | `auto` | [Which key to use](#key-and-model-commands): `auto`, `env`, `saved`, `ask` or `stdin`. Only for a cloud provider. |

A simulation accepts none of the options from `--endpoint` to `--stop-at`, except `--default-settings`.

**Only for recheck and watch**

| Option | Default | What it does |
| --- | --- | --- |
| `--keep-system-prompt` | Off | Sends the system prompt of the snapshot to another provider too |
| `--unset NAME` | None | Does without a setting of the snapshot: `system`, `temperature`, `top-p`, `reasoning-effort`, `max-output-tokens`, `max-requests` or `stop-at`. Repeat it for several. It also wins over a profile, and it cannot stand beside the option that sets the same. |
| `--fresh-seed N` | From the clock | Seed of the new questions, for `recheck`. If it repeats earlier questions, another one is used and shown. |
| `--every TIME` | Required | [Interval](#interval) of `watch`: a whole number with `s`, `m`, `h`, `d` or `w`, such as `30m`. From `1s` to `365d`. |
| `--runs N` | No limit | [Number of runs](#number-of-runs) of `watch`. Required for a cloud provider. |
| `--start-now` | Off | Starts the first run of `watch` at once and not after the first interval |

**Running and saving**

| Option | Default | What it does |
| --- | --- | --- |
| `--dry-run` | Off | Shows the plan and stops |
| `--show-questions` | Off | With `--dry-run`, prints the system prompt and every question as the model would get them. For `watch` these are the repeated questions, because the Fresh ones are chosen when each run starts. |
| `--execute-code` | Off | [Runs submitted Rust programs](#code-execution) in a closed container |
| `--out FILE` | `snapshots` folder | Where to save. Not for `watch`, which always uses that folder. |

`recheck` also prints a comparison after it saves, unless only one of the two is a simulation. `watch` prints one line of comparison after each run.

`watch` works as long as its terminal is open. It skips a run that would start while the one before is still busy. It ends after the last run, when the amount of `--stop-at` is reached, or when a run fails or stops early.

### Manual answer commands

Create an answer sheet for a model that Modelshot cannot access, and import the completed sheet for grading.

1. Write the sheet. A second file, `sheet.json.private.json`, holds the expected answers. Keep both together and do not show the second one to the model.
2. Ask each `prompt` in a new conversation and put the reply in its `answer`, between quotation marks. Inside it, write a line break as `\n`, a quotation mark as `\"` and a backslash as `\\`. Leave `null` where you have no answer.
3. Import the sheet.

```sh
modelshot prepare --seed 42 --out sheet.json
modelshot import sheet.json --model "my chat" --subject consumer
```

`prepare` accepts the question options of [snapshot](#capture-and-repeat-commands), such as `--preset`, `--writing` and `--pack`, and these:

| Option | Default | What it does |
| --- | --- | --- |
| `--out FILE` | Required | Name of the new sheet |
| `--baseline SNAPSHOT` | None | Repeats the questions of a snapshot and adds new ones |

With `--baseline`, the option `--seed` chooses only the new questions. The other question options are refused.

| Option of `import` | Default | What it does |
| --- | --- | --- |
| `--model NAME` | Required | The name to record for the model. `--saved-model NAME` takes it from a saved one. |
| `--subject NAME` | `unknown` | Where the answers came from: `consumer` for a chat app, `local` for a model on your computer, `agent` for a program that works in several steps, `api` for a direct connection, or `unknown`. It is a note and does not change the grades. |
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

An answer may have at most 32 KiB. An answer left as `null` becomes **Missing**, not wrong. Do not change the order of the entries. A sheet made with `--baseline` is imported as a recheck, so you can compare it with that snapshot, unless that one is a simulation. The app does the same work under [Manual import](#manual-import).

Neither command sends anything. What you type into the page of a model goes to its provider.

### Reading commands

Show a snapshot, verify its integrity and compare two snapshots. These commands send no requests and modify no files.

- `inspect` shows the settings, the scores and every question with its answer and grade.
- `compare` says what changed between two snapshots and how sure that is. The older one comes first. It shows the answers that changed, and `--details` shows the rest.
- `find` looks for words in the questions and answers.
- `verify` checks the checksum, the questions and the automatic scores.

```sh
modelshot inspect latest --list
modelshot inspect latest --task replay-001 --text
modelshot compare baseline latest --only changed
modelshot find latest "train" --limit 5
modelshot verify latest
```

| Option of `inspect` and `compare` | What it does |
| --- | --- |
| `--list` | Shows one line for each answer, like the [answer map](#answer-map) |
| `--task ID` | Shows one question by its ID in the list, such as `replay-001`, or by its ID or number in your own benchmark. An ID goes before a number. `--attempt N` shows one attempt of it. `--question` is the same option. |
| `--only KIND` | Shows one kind of answer: `below` full credit, `ungraded`, `waiting` for a person, `all`, or `changed` in a comparison |
| `--failures` | Leaves out the answers with full credit. In a comparison it shows the Replay answers below full credit and those that lost their grade. |
| `--search WORDS` | Shows the questions with these words in their ID, category, skill or title. Category and skill also work together, such as `programming/rust-iterators`. |
| `--text` | Shows question, expected answer and answer as they were written, with their line breaks |
| `--field PART` | With `--task`, prints one text and nothing else, for a file or another program: `question`, `expected`, `answer`, or in a comparison `before` |
| `--skills` | Shows the score of every skill instead of the answers |
| `--method NAME` | Counts only `deterministic`, `ai` or `human` grades |

`deterministic` means the automatic rules, `ai` a judge and `human` a person. See [Grading](#grading). An answer that has no such grade counts as ungraded then.

If the questions of your own benchmark change, each one has a Replay version and a Fresh version. Its number names both then, so the program asks you for one, such as `replay-001` or `fresh-001`.

| Option of `compare` | Default | What it does |
| --- | --- | --- |
| `--details` | Off | Shows everything: the scores and [tests](#changes-by-task-group) of every category, how each run went, the settings that differ and the answers that stayed the same |
| `--diff` | Off | Shows line by line how the two answers to a question differ |
| `--fresh` | Off | Shows the Fresh answers of the newer snapshot too. They have no earlier answer. |
| `--threshold N` | 0.05 | The smallest change that you would care about, 0 to 1. The value 0.05 is 5 percentage points. |
| `--fail-on-regression` | Off | Ends with exit code 1 if any Replay question scored lower, if none can be compared, or if both snapshots hold the same answers |

`--fail-on-regression` is for scripts. It reacts to one lost answer, which chance alone can cause. It is not proof that the model changed. See [Interpreting score changes](#interpreting-score-changes). A bad result without this option still ends with 0.

`find` shows the answers that hold all the words, in upper or lower case and with or without accents. It also looks in the question and its name, and a part of a longer word is enough. With `--baseline SNAPSHOT` it looks in the answers of an earlier snapshot too, and `--limit N` changes how many it shows, which is 50.

`verify` takes one or more snapshots. It prints a line with **Verified** for each, or it says what is wrong. It cannot tell who wrote the file.

`inspect` and `compare` also read the examples of the first version, the files of `modelshot demo --legacy`. For those, leave out all options except `--failures` and `--fail-on-regression` of `compare`.

If you read **incompatible runs**, see [Two snapshots cannot be compared](#two-snapshots-cannot-be-compared).

### Grading and review commands

Grade answers or repeat a grading. The result is saved as a new snapshot, and the original is not modified.

- `regrade` runs the automatic rules again on the saved answers. It saves a new file if a grade changed, or always with `--out`. See [Regrade offline](#regrade-offline).
- `review` adds a grade from a person. See [Review an answer](#review-an-answer).
- `judge` sends one written answer to a second model for a grade. See [AI judge](#ai-judge).

`review` works in three steps. It lists the answers that wait for a person, shows one with its criteria, and saves your marks:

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

A mark is `pass` or `fail`, a colon and the reason, which can have up to 2048 bytes, about 2,000 letters. A written answer needs one for each criterion, in the same order. Any other answer needs one mark in total, which goes before the automatic grade. The answer must be complete.

| Option | Default | What it does |
| --- | --- | --- |
| `--task ID` | Required for `judge` | The question to read or to grade, for `review` and `judge`. It takes the same names as `inspect`. |
| `--attempt N` | 1 | Which attempt, for `review` and `judge` |
| `--reviewer NAME` | Required for a grade | Who gives the grade, for `review`. The name is saved in the snapshot. |
| `--mark MARK` | None | One mark, for `review`. Repeat it for each criterion. |
| `--verdict FILE` | None | The marks in a file instead, up to 64 KiB, or `-` for standard input |
| `--offline` | Always on | For `regrade`. It has no effect, because `regrade` never sends anything. |
| `--out FILE` | `snapshots` folder | Where to save the new snapshot |

A file for `--verdict` looks like this:

```json
{
  "marks": [
    { "pass": true, "evidence": "Explains R1 correctly." },
    { "pass": true, "evidence": "Explains the hold under R2." },
    { "pass": false, "evidence": "Leaves out the limit in R3." }
  ]
}
```

`judge` accepts only a complete written answer. It also takes the [model options](#capture-and-repeat-commands), from `--provider` to `--key-from`. Name the judge with `--provider` and `--model`, or with `--saved-model`. A simulation cannot be a judge. A cloud provider needs `--allow-remote` and its key. With `--dry-run` it shows what would be sent and what is still missing, and it sends nothing.

> A judge receives the question, the grading rules, the expected answer and the answer. Each request to a cloud provider can cost money.

If the reply of the judge is not a usable grade, the new snapshot keeps the reply and the earlier grade, and the command ends with exit code 1.

### Export and history commands

Export reports, make an image for a post, list the saved snapshots and recover the answers of an interrupted run.

```sh
modelshot history --last 5
modelshot trend
modelshot export latest --baseline baseline --out report.html
modelshot share latest --baseline baseline --copy
```

| Option of `export` | Default | What it does |
| --- | --- | --- |
| `--baseline SNAPSHOT` | None | Adds a comparison with this earlier snapshot |
| `--format NAME` | From the name of the file, or `html` | `html` for reading in a browser, `json` for other programs |
| `--redact` | Off | Leaves out questions, answers, names and settings |
| `--with-history` | Off | Adds the scores of earlier comparable snapshots from your list. Not together with `--redact` or `--method`. |
| `--method NAME` | Newest valid grade | Uses only `deterministic`, `ai` or `human` grades. With `ai` and `human` the report leaves out the answers that have no such grade. A comparison still lists an answer that has one in only one of the two runs. |
| `--out FILE` | See below | The new report, or a folder for it. A name without `.html` or `.json` gets the ending. |

Without `--out`, the report of a snapshot that you named by its file goes beside it. Any other goes to the `exports` folder of your data folder.

> A full report holds all questions and answers. Read [Private information](#private-information) before you share one.

`--with-history` needs at least two complete runs of the same model and questions in your `snapshots` folder, this one included. Otherwise the report is saved without the history chart, and a message says so.

`share` makes [an image of a result](#share-an-image) for a post. It holds no question and no answer.

| Option of `share` | Default | What it does |
| --- | --- | --- |
| `--baseline SNAPSHOT` | None | Shows the change from this earlier snapshot |
| `--copy` | Off | Copies the image, ready to paste |
| `--text` | Off | Prints the same result in words |
| `--dark` | Off | Draws the image on a dark page |
| `--benchmark-name WHEN` | `show` for the example and for benchmarks of the marketplace, otherwise `hide` | `show` puts the name of a benchmark from a file into the image, `hide` leaves it out |
| `--out FILE` | See below | The new PNG file, or a folder for it |

Without `--out`, `--copy` and `--text`, the image is saved in the same place as a report. On Linux, a copied image stays ready until you copy something else, also after the command has ended. Without a desktop there is no clipboard, and a message says so. Save the image to a file there.

| Option of `history` | Default | What it does |
| --- | --- | --- |
| `--search WORDS` | All | Lists the snapshots whose model, provider, benchmark, kind and date hold all these words |
| `--model NAME` | All models | Lists one model. Write the exact name. |
| `--since TIME` | All | Lists what was saved since then: an age such as `7d`, or a date such as `2026-12-01` |
| `--last N` | All | Lists only the newest ones, this many |
| `--json` | Off | Prints the list for other programs, with the whole ID and path of each snapshot |
| `--threshold N` | 0.05 | How far the Replay score must move to be called a change, 0 to 1 |
| `--rebuild` | Off | [Rebuilds the index](#rebuild-index) first |

The list shows the snapshots in your `snapshots` folder, the oldest first. Each has one line with the start of its ID, the time, the scores and the model. `inspect` and `--json` show the path of a file. A snapshot that you saved elsewhere with `--out` is missing there. Files that cannot be read, copies and interrupted runs have lines of their own.

`trend` follows the runs of the same model, settings and questions and shows how the score moved from one to the next. Without a name it takes the newest complete run. It has the options `--threshold` and `--json`. It does not explain why a score moved. From three runs on, three numbers in percentage points stand below the list:

- **change per run** is how much the score moves from one run to the next on average, if all runs are seen as one straight line.
- **largest step** is the biggest move between two runs in a row.
- **largest fall from an earlier high** is the most that a score lay below the best one before it.

The last words compare these numbers with `--threshold`, in this order. **abrupt change** means that the largest step reaches it. **gradual change** means that no single step does, but the change per run, added up from the first run to the last, does. **fall from an earlier high** means that only the largest fall does. Otherwise you read **below threshold**.

`recover` saves the answers of an interrupted run. If the program or the computer stops during a run with a real model, a file that ends in `.pending` stays in the `snapshots` folder, or beside the file you named with `--out`. `modelshot recover` lists the ones in your folder. With the name of a file, or with the name that you gave to `--out`, it makes a snapshot of it:

```sh
modelshot recover capture-1700000000000-4242.pending
```

Nothing is sent again. The new snapshot is partial. The first question without an answer is **Interrupted**, the rest are **Cancelled**. A `.pending` file of your `snapshots` folder moves to the folder `recovered`. With `--keep` or `--out` it stays where it is, and `modelshot recover` goes on listing it. One beside a file of `--out` stays there. Delete it after you saved its answers, because no run can use that name before. `--out FILE` chooses where to save the snapshot. The request that was open at the end may still be charged. A damaged file stands in the list with the reason and without a command. See [Interrupted, damaged and duplicate files](#interrupted-damaged-and-duplicate-files).

### Benchmark commands

Create benchmarks in a text editor, test answers, and manage the benchmarks in your library. These commands send no requests.

```sh
modelshot benchmark new --example --out quiz.json
modelshot benchmark check quiz.json
modelshot benchmark try quiz.json --question 1 --answer 85
modelshot benchmark save quiz.json
modelshot snapshot --model mock:perfect --pack Everyday-questions
```

`new` writes a sheet, a `.json` file with your questions. Open it in any text editor, change it and save it. `check` names everything that is missing. `try` says whether an answer would count as right, and why. `save` turns the sheet into a finished benchmark in your library.

| Command | What it does |
| --- | --- |
| `list` | Shows the built-in sizes, the public example and [your library](#your-library) |
| `show NAME` | Describes one benchmark. `--questions` prints all its questions. |
| `new` | Starts a benchmark, empty, from the example or from a spreadsheet |
| `edit NAME` | Makes a new version of a benchmark. The earlier one stays. |
| `check FILE` | Lists everything that is missing or wrong in a sheet, a benchmark or a table |
| `try FILE` | Tries an answer on one question |
| `save SHEET` | Saves a sheet to your library |
| `add FILE` | [Adds a finished benchmark](#import-a-benchmark) that somebody sent you |
| `export NAME --out FILE` | [Writes a copy to share](#export-a-benchmark) |

`NAME` is the name in your library, a name with its version such as `Quiz@2`, the word `example`, or a file. Without a version it means the newest one. If two different benchmarks have the same name and version, the name means neither of them. Give the path of the file then, which `list` shows.

**Read a benchmark**

`list` has `--search WORDS` and `--json`. These are the options of `show`:

| Option of `show` | What it does |
| --- | --- |
| `--questions` | Prints every question with its answer |
| `--question N` | Prints one question, by its ID or its number |
| `--version-of-question N` | Only this version of a question that has several |
| `--field PART` | Prints one text of the question and nothing else: `question`, `answer` or `explanation` |
| `--hide-answers` | Leaves out answers, explanations and criteria |
| `--seed N` | Which questions of a built-in size to show |

**Write a benchmark**

`new` can read the questions from a table that a spreadsheet saved as CSV or TSV. The first column is the question, the second the answer, and a third one can say why:

```sh
modelshot benchmark new --from questions.csv --out my-quiz.json
```

| Option of `new` and `edit` | What it does |
| --- | --- |
| `--out SHEET` | Writes a sheet to change. Without it, the benchmark goes to your library at once, which needs questions. |
| `--from FILE` | Takes questions from a table. `-` reads them from standard input. |
| `--name TEXT` | The name of the benchmark |
| `--rotating` | Gives each question [several versions](#question-versions) |
| `--no-finish` | Does not add the line that asks the model to end with "The answer is: X". In `edit` it goes with `--from` and counts for those questions. For the others, change `ask_to_finish` in the sheet. |
| `--example` | For `new`. Starts from three finished questions. |
| `--rule RULE` | For `new`. [How replies are checked](#grading-method): `short`, `exact`, `json` or `written` |
| `--dry-run` | For `new`. Shows what would be made and writes nothing. |
| `--only LIST` | For `edit`. Keeps some questions, such as `1-10,15`. IDs work too. |
| `--fixed` | For `edit`. Keeps only the first version of each question. |

In `new` and `save`, `--next-version` takes the next free version when your library already has this one. If nothing changed since the newest version, nothing is saved. For `add`, `--keep-both` adds a benchmark although another one has the same name and version. From then on only the path of the file says which of the two you mean, and the command names both paths. If you add a higher version, the name alone leads to that one, and the command names the way to the earlier one.

A benchmark that is called `quick`, `standard` or `thorough` like a built-in size needs its version too, such as `quick@1`.

`try` needs `--question N` and the answer: `--answer TEXT`, or `--answer-file FILE` for a long one. A question with several versions takes `--version-of-question N` too.

A sheet explains itself in its first lines. It has the fields `name`, `version`, `author`, `source` and `license` for the whole benchmark, and a list of questions. Each question needs `question` and `answer`. The fields `rule`, `ask_to_finish`, `explanation`, `topic`, `skill`, `level` and `id` can be left out.

### Marketplace commands

Find and download benchmarks that people share, or make a shared list of your own. Three commands read a list, and three work only with files on your computer.

```sh
modelshot marketplace list --search sql
modelshot marketplace show read-sql
modelshot marketplace get read-sql
```

- `list` shows the benchmarks on offer, each with its short name, version, title, summary, author, date, number of questions, language and terms. In a marketplace with accounts it also shows the GitHub name of the publisher, the rating and the downloads, and draws the last 30 days as a row of blocks. All rows have the same scale, which stands below the list.
- `show NAME` describes one benchmark, with its author, its versions, the skills it tests and its first question. It draws the downloads of the last 30 days as a row of blocks with a scale of its own. A dash is a day without a download, and a dot is a day before the benchmark was published. It names an earlier author or earlier terms when the file has them.
- `get NAME` downloads one benchmark, checks it and adds it to [your library](#your-library), where the app finds it too. Doing it twice changes nothing.

`NAME` can have a version, such as `read-sql@1`. Without one you get the newest.

> These three read the list from `api.modelshot.dev` each time, unless you add `--offline` to `list` or `show`. The server sees your network address like any website. They send no key, snapshot or benchmark, and they cost nothing.

| Option | Default | What it does |
| --- | --- | --- |
| `--search WORDS` | All | For `list`. Keeps the benchmarks whose description contains every word. |
| `--language NAME` | All | For `list`. Keeps one language, by its code or its English name, such as `es` or `Spanish`. |
| `--topic NAME` | All | For `list`. Keeps one topic. Repeat it for several at once. |
| `--topics` | Off | For `list`. Shows the languages and topics with the number of benchmarks. |
| `--sort ORDER` | `newest` | For `list`. The order: `newest`, `recent-downloads` (most downloaded in the last 30 days), `downloads` (most downloaded of all time) or `rating` (highest rated, with those under 5 ratings last). All except `newest` need a marketplace with accounts. |
| `--json` | Off | For `list`. Prints the list for other programs. |
| `--version V` | The newest | For `show` and `get`. Chooses an earlier version, like `NAME@V`. |
| `--questions` | Off | For `show`. Downloads the benchmark, prints the credits of the file and every question with its expected answer, and saves nothing. |
| `--offline` | Off | For `list` and `show`. Reads the copy of the last list and contacts nobody. |
| `--out FILE` | Your library | For `get`. Writes a new file instead of adding it to the library. |
| `--keep-both` | Off | For `get`. Adds it although your library has another benchmark with this name and version. Only the path of the file then says which one you mean. |
| `--from PLACE` | The marketplace of Modelshot | For all three. Reads another marketplace, an `https` address or a folder. It goes before the variable `MODELSHOT_MARKETPLACE`. |

Try a benchmark with a simulation before you ask a real model:

```sh
modelshot snapshot --model mock:perfect --pack read-sql
```

**A list of your own**

A marketplace is a folder that holds the file `index.json` and a folder `listings` with one file for each benchmark. It can stay on a shared disk or on a web server with an `https` address. These commands fill it and send nothing. Here `my-quiz` is a benchmark of your library:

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

`prepare` takes a benchmark, adds the description and writes a new file. The benchmark stays as it is.

| Option of `prepare` | Default | What it is |
| --- | --- | --- |
| `--title TEXT` | Required | The title in the list, 3 to 80 characters |
| `--summary TEXT` | Required | What it tests, 20 to 280 characters |
| `--author NAME` | From the benchmark | The name that everybody sees, 2 to 200 characters |
| `--topics LIST` | Required | One to five topics with commas between them, each of 2 to 24 letters, digits or hyphens. Capital letters and accents are changed to plain letters, and spaces to hyphens. |
| `--language CODE` | `en` | The language of the questions, a code of two or three small letters. `mul` means several languages. |
| `--name NAME` | The one in the benchmark | Another short name |
| `--version V` | The one in the benchmark | Another version |
| `--own-work` | Off | Leaves out an earlier author that the benchmark names, because it was you |
| `--terms NAME` | From the benchmark, or `CC-BY-4.0` | The [license](#share-your-own-benchmark): `CC-BY-4.0`, `CC0-1.0`, `CC-BY-SA-4.0`, `MIT` or `Apache-2.0`. If the benchmark has others, they stay in the file and in the list, except `Private` and `Check original terms`. |
| `--out FILE` | Required without `--dry-run` | Name of the new file |
| `--dry-run` | Off | Checks everything and writes nothing |

`prepare` refuses text that looks like an API key. A line that starts with **Check before you share it** points out an email address or a folder of a personal computer, with the number of the question. It also points out an author and terms that the benchmark already had. Earlier terms still apply, so share it only if they allow that. The file is saved all the same. If something is wrong, correct the benchmark and prepare it again under a new name.

`accept FILE` checks the prepared file again, copies it into the folder and updates the list. `index` writes the list again from the files, for example after you deleted one of them.

| Option | Default | What it does |
| --- | --- | --- |
| `--catalog FOLDER` | Required | The marketplace folder, for `accept` and `index`. It has to exist. |
| `--check` | Off | For `index`. Changes nothing and ends with exit code 1 if a file or the list is not in order. |

Both commands keep these rules:

- A published version never changes. Give a corrected benchmark a new version in the [editor](#version-and-credits).
- A short name belongs to its first author.
- Two benchmarks with different short names cannot have the same title, or the same questions and answers in the same order.

> A published file holds every question and expected answer. Removing it from the folder does not reach the copies that people already have.

### Marketplace account commands

These commands do in the terminal what the marketplace pages do with an account. They share the sign-in with the app, so it is enough to sign in once.

```sh
modelshot marketplace login
modelshot marketplace prepare my-quiz \
    --title "Dates and calendars" \
    --summary "Counts days, finds weekdays and compares time zones." \
    --author "Your name" --topics "dates, planning" --out dates.json
modelshot marketplace publish dates.json
```

The last command publishes nothing yet. It says where to read the terms and which date they have. Repeat it with that date, as in `--accept-terms 2026-12-22`, to accept them and to confirm that you may share the file.

| Command | What it does |
| --- | --- |
| `login` | Shows a code to [sign in](#sign-in-to-a-marketplace) and waits |
| `logout` | Signs out here, or on all your computers with `--everywhere` |
| `account` | Shows your benchmarks, ratings and reports in [your account](#marketplace-account) |
| `publish FILE` | [Publishes](#publish-a-benchmark) a file that `prepare` has written |
| `withdraw NAME VERSION` | Takes back a version, with `--yes` |
| `ratings NAME` | Shows how many people gave each number of stars, and the latest ratings with their comments |
| `rate NAME` | [Rates](#rate-a-shared-benchmark) it with `--stars N`, and a comment in `--text`. Without `--text` an earlier comment stays, and `--text ""` deletes it. |
| `unrate NAME` | Deletes your rating. Only the text goes if a moderator has hidden it. |
| `report NAME` | [Reports](#report-a-shared-benchmark) a problem with `--reason` and `--detail` |
| `unreport NUMBER` | Deletes your report. `account` shows its number. |
| `delete-account` | Deletes the account and what it published, with `--yes` |
| `moderate` | The work of [moderators](#moderation-page) |

| Option | What it does |
| --- | --- |
| `--accept-terms DATE` | Accepts the terms of this date in `publish` |
| `--accept-remarks` | Publishes with the email addresses or personal paths that were found. A key always stops it. |
| `--version VERSION` | Reports or hides this version. A report is about the newest one without it. |
| `--reason NAME` | `wrong`, `copied`, `private`, `harmful` or `other` |
| `--detail TEXT` | What the moderators should know, at least 10 characters |
| `--nameless` | Leaves your GitHub name out of the report |
| `--yes` | Confirms `withdraw`, `delete-account` and `moderate close-account`. Without it they only say what would happen. |
| `--from ADDRESS` | Uses another marketplace, by its `https` address. The commands that a message suggests then have it too. |

Moderators first use `moderate list`. `moderate read NAME VERSION` prints the credits of the file and every question, and at the end the command that approves exactly that file, with its `--sha256`. `moderate hide NAME` needs `--version` or `--every-version`, and the reason in `--note`. It also closes the open reports about what it hides. `moderate ratings NAME` shows the number of each account, which `moderate hide-rating NAME` takes in `--account`. Modelshot cannot undo hiding, and neither command asks again. `moderate close-reports NAME VERSION` closes the reports up to the number in `--report`. `moderate close-account NUMBER` needs `--yes`.

> If you read **The answer did not arrive, so this may have been done.**, the connection broke after your request had left. Look with `account` before you repeat it. After `delete-account` do not sign in to look, because that would make a new account.

### Key and model commands

Store API keys, list the models of a provider, and save models and profiles under a name.

**Which key a run uses**

Without an option, a run takes the key from the environment variable of the provider. If there is none, it takes the key that you saved here or in the app. The variables are `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `GEMINI_API_KEY` and `OPENROUTER_API_KEY`.

> A saved key gives no permission. A run with a cloud provider needs `--allow-remote` every time.

| Value of `--key-from` | Where the key comes from |
| --- | --- |
| `auto` | The variable, or else the saved key |
| `env` | Only the variable |
| `saved` | Only the saved key |
| `ask` | You type it. It is not shown or saved. |
| `stdin` | One line of standard input |

**Save a key**

`key` keeps a key in the password store of your system, the same place that the app [uses](#remember-a-key). That works on Windows, and on Linux with GNOME Keyring. On macOS nothing is saved, so use the variable or `--key-from ask`.

| Command | What it does |
| --- | --- |
| `key list` | Says which key a run would use for each provider. It opens and contacts nothing. |
| `key save PROVIDER` | Asks for the key, does not show it and saves it. `--stdin` reads it from standard input, and `--from-env` takes the one of the variable. |
| `key check PROVIDER` | Asks the provider whether it accepts the key. No question of a benchmark is sent. |
| `key unlock` | Opens the password store, if your system had it locked |
| `key forget PROVIDER` | Deletes the saved key. The store has one for each provider, so this also counts for your other data folders. The key itself still works until you delete it at the provider. |

**Models of a provider**

```sh
modelshot models --provider ollama
```

`models` prints the [list](#model-list) that the provider gives. `--search WORDS` keeps some of them, `--model ID` says whether one is in the list, and `--json` prints it for other programs. `key check` and `models` contact a cloud provider only with `--allow-remote`. They send the key and no question.

**Saved models**

```sh
modelshot saved model add ollama llama3.2 --name home
modelshot snapshot --saved-model home
```

`saved model` has `list`, `add`, `edit` and `delete`. They change the [saved models](#saved-models) of the app too.

| Option | What it does |
| --- | --- |
| `--name NAME` | For `add` and `edit`. A short name of your own. |
| `--endpoint URL` | For `add` and `edit`. The address of a server on this computer. |
| `--from SNAPSHOT` | For `add`. Saves the model of a snapshot. |
| `--id ID` | For `edit`. Another model ID. |
| `--unset WORD` | For `edit`. Takes away the `name` or the `endpoint`. |
| `--provider NAME` | For `list`. Only the models of this provider. |
| `--json` | For `list`. Prints it for other programs. |

**Settings profiles**

```sh
modelshot saved profile add careful --temperature 0 --retries 2
modelshot snapshot --saved-profile careful --dry-run \
    --provider ollama --model llama3.2
```

`saved profile` has `list`, `show`, `add`, `edit`, `copy` and `delete`. `add` and `edit` take the setting options of a [snapshot](#capture-and-repeat-commands), from `--system` to `--max-requests`. `edit` also takes `--name` for a new name and `--unset` for a setting that goes back to its default. `add` can start from a snapshot with `--from SNAPSHOT`, and `--with-system-prompt` takes its system prompt too. `show` with `--provider` and `--model`, or with `--saved-model`, says what a run would ask of that model.

If you read that `saved.json` cannot be read, `modelshot saved reset` sets the file aside and starts an empty list.

### Study design commands

Check whether the difficulty levels behave as intended, estimate the required number of questions and test the code execution sandbox.

`calibrate` helps you see whether level 3 is really harder than level 1. It groups the scores of the Fresh questions by skill and level. Give it several snapshots of the same model with the same settings and the same number of attempts. A question that appears twice counts once.

```sh
modelshot calibrate latest
```

| Option of `calibrate` | Default | What it does |
| --- | --- | --- |
| `--method NAME` | `deterministic` | Which grades to use: `deterministic`, `ai` or `human` |
| `--json` | Off | Prints the score of every question for other programs, without its text |

A 95% range appears only for a group with at least 12 graded questions whose scores are not all equal. Otherwise you read **95% interval unavailable**. A few snapshots say little about the levels in general. A benchmark with fixed questions has no Fresh questions, so there is nothing to group.

`power` helps you decide how many questions you need. It estimates how often a comparison would notice a real change. You state what you expect:

| Option of `power` | Default | What it does |
| --- | --- | --- |
| `--pairs N` | Required | Number of Replay questions, 1 to 256 |
| `--discordance N` | Required | Share of questions that change in either direction, above 0 and up to 1 |
| `--effect N` | Required | Lost share minus gained share, or the reverse. It cannot be larger than the discordance. |

```sh
modelshot power --pairs 50 --discordance 0.30 --effect 0.15
```

Here 30% of 50 answers change, and one direction leads by 15 percentage points. The result is 40.67%. A study of this size would miss such a change more often than find it. A negative effect gives the same result as a positive one. The estimate assumes one attempt per question, right or wrong, and independent questions.

`sandbox` has no options. It checks whether this computer can run Rust programs written by a model in an isolated container, which needs Docker with Linux containers. It prints the name of the required image, which is the prepared system inside the container. Modelshot never downloads it by itself. If something is missing, the command names it and ends with exit code 1. Runs without `--execute-code` do not need it. See [Code execution](#code-execution).

## Troubleshooting

### The app does not start

Causes and solutions if no window appears or the app closes immediately. Saved snapshots are not affected.

Start the app from a terminal and read the last line. It names what is missing.

```sh
modelshot-desktop
```

If the app came as a package, open the terminal in its folder. On Linux type `./modelshot-desktop`, on a Mac `./Modelshot.app/Contents/MacOS/modelshot-desktop`. The line starts with `Modelshot desktop`. On Windows, type `.\modelshot-desktop.exe 2>&1 | ForEach-Object { "$_" }` in PowerShell. Without the last part the app prints nothing there.

| The line contains | What to do |
| --- | --- |
| **A graphical session is required.** | The terminal has no screen, for example on a remote computer. Start the app from the desktop, or use the [command line](#command-line-basics). |
| **Missing Linux keyboard libraries.** | Install the packages below. |
| **MODELSHOT_HOME must be an absolute path** | The variable holds a short path such as `work`. Write it in full, such as `/home/ana/work`, or remove the variable. |
| **could not find a user data folder. Set MODELSHOT_HOME** | The system does not report a home folder. Set the variable. See [Data folder](#data-folder). |
| **cannot save a file in the folder** | The data folder cannot be created or read. The rest of the line gives the reason, such as a missing permission or a full disk. |
| **Failed to open connection to X server** | The variable `DISPLAY` names a screen that does not answer. Start the app from a terminal inside your desktop. |
| Another text with **winit** or **glutin** | The graphics driver or the desktop session has a problem. Update the driver. On Linux, also install the packages below. |

On Debian or Ubuntu:

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

On Windows the app needs Direct3D 12. If no window appears there, update Windows and the graphics driver. Without a graphics card, as in many virtual machines, the processor draws the window and a change can take a second or more to appear.

If the system says that the program cannot run, the package may be for another processor or system. Take the one for yours. The packages are not signed by a verified publisher, so your system may warn you. Keep its protection on, and never dismiss a warning that the app is damaged or harmful. Compare the package with its checksum on the [Releases page](https://github.com/occarjlg6/modelshot/releases), or build the app from the source code.

If the text is too large or too small, hold Ctrl and press `-` or `+`. Ctrl and `0` returns to the default size. See [Text size](#text-size). To return the whole look to its first state, use [Restore defaults](#restore-defaults).

If the window opens with a message, the app works:

- **The pinned snapshot is missing or changed, so nothing is pinned now. Choose a baseline in Snapshots.** The file was moved, deleted or edited. Pin another [baseline](#baseline).
- **Could not read preferences.json. Started with offline defaults.** See [Damaged preferences](#damaged-preferences).
- **Modelshot closed before you saved this benchmark. Here it is again.** The draft is open under **Benchmarks**. Save it or discard it. Text that you had pasted from a spreadsheet and not added yet comes back too. If it may hold an API key, Modelshot leaves it out and says so.
- **Could not open**, then the name of a file that you opened together with the app. See [A file does not open](#a-file-does-not-open).

### A run does not start

Causes and solutions if the run button is disabled or a message appears instead of a run. No question was sent and nothing was billed.

If the main button is gray, the line below it says what is missing:

| Line below the button | What to do |
| --- | --- |
| **Enter a model identifier to continue.** | Type the exact [name](#model-identifier) that the provider uses, or choose it with **Load models**. |
| **Enter a model name to import answers.** | Type the name of the model that gave the answers. |
| **Correct the problem above to continue.** | The reason stands in red in the form. |
| **Fix the problem beside this panel to continue.** | The reason stands in red beside the panel. |
| **Still needs an API key and your authorization.** | Enter the [API key](#api-key) and tick the box to [authorize the run](#authorize-a-run). The line names only what is missing. |
| **Correct the interval to continue.** | Write the [interval](#interval) as a number and a unit, such as `30m`. |
| **The baseline and the model must both be real or both simulated.** | A schedule compares each run with the baseline. Choose a model of the same kind as the [baseline](#baseline), or another baseline. |
| **Manual imports cannot run on a schedule. Choose another provider.** | This text replaces the button. A schedule needs a model that answers by itself. |

If a text in red names a value, that value is outside its limits, such as **Temperature must be between 0 and 2.** Write decimals with a point or a comma, as in `0.7` or `0,7`. Optional fields can stay empty. The values are under **Advanced settings** or on the page before the run. Other texts in red:

- A text that starts with **The server address must be http://** means that the [server address](#server-address) has a path such as `/v1`, or names another computer. Write it like `http://127.0.0.1:8080`.
- **System prompt exceeds 16 KiB.** Shorten the [system prompt](#system-prompt). 16 KiB are about 16,000 plain letters.
- **Seed must be a whole number from 0 to 18446744073709551615.** You can also leave the [seed](#seed) empty.
- **Not a model identifier of Google Gemini. Write it without "models/" in front.** Type only the bare name.
- **Refusing to use or save data containing a provider credential** means that your API key stands in a question, a name or a system prompt. Remove it there.
- **Cannot generate a distinct challenge** means that no other question could be made from this number. Use another [seed](#seed).

If the message is about the API key:

| Message | What to do |
| --- | --- |
| **This looks like a key for OpenRouter, not for OpenAI.** | Choose the provider that the key belongs to. |
| **The key is incomplete or contains spaces. Copy it again.** | Part of the key is missing, or something else was copied with it. |
| **OpenAI did not accept this key. Copy it again or create a new one.** | The provider refused the key. Look in your account whether it still exists. |

If the list of models does not appear, you can still start the run. **Load models** only helps you to choose a name, and you can type the exact name instead.

| Message | What to do |
| --- | --- |
| **No server responded at http://127.0.0.1:8080. Start it, or change the address in Advanced settings.** | The [server](#server-address) on this computer does not run, or uses another port. |
| **Could not reach OpenAI. Check the internet connection and try again.** | Check your connection, and a firewall or proxy if you have one. Modelshot uses the proxy named in `HTTPS_PROXY`, or else the one that was entered by hand in Windows or macOS. It does not read a setup script. With one, set the variable yourself, for example to `http://proxy.example:8080`. |
| **OpenAI is limiting requests. Wait a moment and try again.** | Wait, or type the name. |
| **OpenAI does not let this key list models. You can still type the exact ID.** | The key has limited rights. It may still work for a run. |
| **Your local server asks for a key, and Modelshot sends none to local servers.** | Turn off the key in the settings of that server. |
| **The list of Ollama is empty. You can still type an exact ID.** | No model is installed there. Install one first. |

If the key cannot be remembered, it stays usable until you close the app. So you can start the run and look at this later. See [Remember a key](#remember-a-key).

| Message | What to do |
| --- | --- |
| **Your key is saved. The password store is locked.** | Choose **Unlock** and enter the password that your system asks for, or type the key for this session. |
| **The password store stayed locked, so the key was not saved.** | Tick the box again and enter the password in the window of your system. |
| **No password store is available on this computer, so the key was not saved.** | On Linux, Modelshot needs GNOME Keyring in your desktop session. Without it, enter the key after each start. |
| **Your password store has no password, so it would keep the key as readable text. The key was not saved.** | Set a password for the store in the settings of your system, then tick the box again. |
| **Your saved key could not be read.** | Enter the key again. |

These messages can appear after you choose the button:

- **Could not initialize a verified HTTPS client.** The certificates of your system cannot be used, so no safe connection is possible. Update your system.
- **Files on this disk cannot be locked, so two programs could change one at the same time.** Use a [data folder](#data-folder) on a disk of this computer, not on a network disk.
- **A run is already in progress.** Wait for its end, or stop it.

These messages appear only in a terminal:

- **remote access requires explicit --allow-remote** asks for your permission to send the questions and to pay.
- **there is no key for OpenAI** and **OPENAI_API_KEY is set, but its text is too short to be a key** come with the ways to give one. See [Key and model commands](#key-and-model-commands).
- **the key in OPENAI_API_KEY cannot be used** and the reason mean that the variable holds something else. No other key is used then. Correct the variable or remove it.
- **select --provider explicitly for this model** means that your default is a simulation. Name the provider too.
- **specify --model when switching providers** names the option that you have to add. **this snapshot was taken at** and an address ask you to say with `--endpoint` whether the same server should answer again.
- **a simulation sends no requests** and an option mean that your model is a simulation, which takes no settings. Choose a real model, or leave that option out. **reasoning effort is unsupported by this provider** also asks you to leave it out.
- **is the short name of a model you saved** asks for `--saved-model` in place of `--model`. If you mean another model with exactly this ID, add `--provider` as well. The message then names the command that saves it.
- **this name is taken by** and a file that ends in `.pending` mean that an earlier run with this name was interrupted, or is still going on. [Recover it](#export-and-history-commands) and delete that file, or choose another name.
- **cannot save a file in the folder** and the reason often come before the first request, and then **Nothing was sent**. Make room, or choose another folder. After a request, the message says what is kept and what is lost.
- **The judge answered, but its verdict could not be kept.** No file took it, and the request can have cost money. **The last answer is lost** says the same of the last answer of a run, and the command behind it saves the answers before that one. **no answer of this run is kept** means that nothing is left to save.
- **the output could not be written** and a reason, such as a full disk, mean that the text for the screen or for your file was cut off. If the message names a snapshot, that one is saved. If it names none, no snapshot was made.
- **the snapshot could not be saved in the file you named, so it is in your history** means that no answer is lost. The message names the file.
- **the run ended early, because the file for its answers took no more** often means a full disk. The answers that had arrived are saved. Make room and take a new snapshot. If the message says that a snapshot holds up to 64 MiB, use fewer questions or attempts, because the answers are too long for one file.
- **the snapshot is saved in** a file, **but the file with the answers of its run could not be moved away** means that nothing is missing. Delete the file that ends in `.pending`.
- **the schedule ended after 1 of 3 runs** and a reason appear when `watch` ends early. The message then names the command that goes on with the runs that are left. Add the other options you gave. If the amount of `--stop-at` is used up, there is no such command.

### Requests fail

Errors returned by a provider or a local server. A failed request leaves the answer without a grade and is never graded as wrong.

If not one answer arrived in full, the message starts with **No answer could be graded.** and gives the reason of the first failure:

| Reason | What to do |
| --- | --- |
| **The provider did not accept the API key (HTTP 401).** | The key is wrong or revoked, or may not use this model. HTTP 403 and HTTP 400 API_KEY_INVALID mean the same. Enter another [API key](#api-key). |
| **The local server asks for a password or a key (HTTP 401).** | Turn that off in the server. Modelshot sends no key to a server on this computer. |
| **The provider’s rate limit rejected the request.** | This is HTTP 429. You sent too many requests in a short time, or the quota or credit of your account is used up. Wait, or check your account. |
| **The model or the address was not found (HTTP 404).** | Check the [model identifier](#model-identifier) letter by letter. |
| **The provider returned an error (HTTP 500).** | Numbers from 500 mean a problem at the provider. Try again later. If it is a server on this computer, look at what the server itself says. 400 means that the model does not exist under this name, or that it does not take an option, such as [temperature](#temperature) or [reasoning effort](#reasoning-effort). Correct the [identifier](#model-identifier), or leave the option empty. |
| **The question and its answer do not fit in the context of the model.** | The context is what a model can take in at once. Choose a model with a longer one. Modelshot asks Ollama for enough context itself. Start any other server on this computer with a longer one. With **Mixed** difficulty, a question and its answer need up to 8,000 tokens in **Quick** and 35,000 in **Standard** and **Thorough**. At level 3 all sizes need 35,000. An output token cap above 512 adds to that. |
| **The provider could not be reached.** | Check your internet connection. |
| **The local server did not answer.** | Start the server on this computer, and compare its port with the [server address](#server-address). |
| **The model did not answer in time.** | Raise [Timeout](#timeout), or check that the server is not overloaded. |
| **The answers were cut off at the output token cap.** | Raise the [output token cap](#output-token-cap). A model that thinks before it answers needs more room. |
| **The answers were cut off because the context of the model was full.** | The question left too little room for the answer. Choose a model with a longer context, or start the local server with one. A higher output token cap does not help. |
| **The provider reported a refusal instead of an answer.** | The model or a filter declined. Another model may answer. |
| **The reply could not be read as an answer, or it was longer than 32 KiB.** | Check that you chose the right provider for this server. If the answer was too long, set a lower [output token cap](#output-token-cap). |
| **The provider did not confirm that its answer was complete.** | Read the replies in **Answers**. The server ends them in an unusual way. |
| **The reply repeated a credential, so it was discarded.** | The answer contained your key. Create a new key and revoke the old one. |

If only some requests failed, open the snapshot, choose **Answers** and then **Ungraded**. Beside each answer stands a status, such as **Timeout** or **Rate limited**. [Response statuses](#response-statuses) explains each one. **Ungraded** also lists complete answers that wait for a [review](#review-an-answer).

The HTTP number is a code in the reply of the server. You find it under **Response metadata** below an answer, after the word `finish`, as in `HTTP 429`.

The run stops early when more requests would only add cost. The remaining questions are then listed as **Not sent**. If some answers had arrived, a message starts with **The run stopped after earlier failures**, with the number of requests that were not sent and the reason. With a [limit in USD](#stop-after-reported-usd), a run also ends when the cost of its last request is not known. The message then starts with **The last request failed and its cost is not known** or **The provider did not report the whole cost of the last request**. The run stops:

- after HTTP 401, 403 or 400 API_KEY_INVALID
- after a reply that repeats your key
- after the same failure three times in a row, if it is **Timeout**, **Rate limited**, **Transport error** or **Provider error** (a question that is too long does not count once another was answered)
- if the provider asks for a wait that is longer than 30 seconds or than your timeout

What arrived before the failure stays in the snapshot. Solve the problem and take a new snapshot, or [recheck](#recheck) the same baseline again. [Retries](#retries) repeats a request after a short failure by itself, but each attempt can be charged.

> A request that timed out or was stopped may still be charged. Check the usage page of your provider before you repeat a run.

If a run ended without a snapshot:

- **The run was not saved as a snapshot. Solve the problem and choose Recover offline in Snapshots to save the answers that are kept.** The first part of the message names the problem, such as a full disk, and says if the last answer is lost.
- **A run was interrupted** on the Snapshots page means that the app closed during a run. **Recover offline** saves the answers that arrived and sends nothing. See [Interrupted, damaged and duplicate files](#interrupted-damaged-and-duplicate-files).

If a schedule ends early, the message starts with **The schedule stopped.** The runs before it are saved.

| Reason | What it means |
| --- | --- |
| **No answer could be graded.** | In the last run no answer arrived in full. The reason stands behind it and is explained in the table above. Solve the problem, then start the [schedule](#schedule) again. |
| **The run stopped after earlier failures** or **Capture failed or stopped early.** | Some answers arrived in the last run, but the run stopped before the end. Open its snapshot, solve the problem, then start the schedule again. |
| **Provider-reported spending reached the session stop threshold.** | The amount in [Stop after reported USD](#stop-after-reported-usd) was reached. |
| **The provider did not report the whole cost of the last run, so the spending stop cannot work.** | A charge was missing, or another account pays a part of it. Look at your account for the cost before you start again. |

If you read **The marketplace is not available**, the list of benchmarks could not be read. It comes from `api.modelshot.dev` and needs an internet connection. The page gives the reason, such as **Check your internet connection and try again.** or **It received too many requests. Try again in a few minutes.** Choose **Try again** when the cause is gone. Benchmarks that you downloaded before work without a connection. See [Marketplace page](#marketplace-page).

### A file does not open

Messages shown when a file cannot be verified or read. The file is not modified.

No tool repairs a damaged snapshot, so keep a [backup](#back-up-or-move-your-data).

The message starts with **Could not open** and the name of the file. In a terminal it starts with **cannot read** and gives the reason in shorter words, such as **The file was changed or damaged after it was saved.** For a snapshot, the app adds one of these:

| Message | What it means and what to do |
| --- | --- |
| **There is no such file.** | It was moved, renamed or deleted. If the list still shows it, choose **Rebuild index** in **Tools**. |
| **Snapshot SHA-256 mismatch.** | The content changed after it was saved, by an edit or by a damaged copy. Copy the file again from its source. |
| **The file is not a snapshot, or it is damaged.** | It is another kind of file, or a part of it is missing. |
| **Invalid snapshot JSON** | Parts of the file are missing or unknown, so it was changed or damaged. Copy it again from its source. |
| **A newer version of Modelshot wrote this file. Update Modelshot.** | Install the newest version. The file is not damaged. |
| **Inconsistent evidence, execution cases, configuration or scoring.** | The parts of the file do not fit together. Do not trust its scores. |
| **The saved tasks differ from the generator output.** | The questions are not the ones that this seed gives. Do not trust its scores. |
| **Snapshot exceeds the 64 MiB limit.** | The file is too large to be opened. |
| **Snapshot I/O failed** | The disk or the system refused to read it. The rest of the line gives the reason, such as a missing permission. |
| **Refusing to use or save data containing a provider credential** | The file holds an API key that you use on this computer. Others may have seen it, so revoke that key at its provider. |

A file in your `snapshots` folder that fails is listed as **Invalid snapshot** on the Snapshots page. See [Interrupted, damaged and duplicate files](#interrupted-damaged-and-duplicate-files).

If you drop a file on the window, one of these can appear:

- **Wait for the end of this run, then drop the file again.** A run is in progress.
- **Save or cancel the review of the answer, then drop the file again.** The form **Review answer** is open.

For a file of an interrupted run:

- **This run is still going on. Wait until it ends, or stop it.** It runs in another window or in a terminal.
- **The answers in this file cannot be read.** It is damaged, or a newer version of Modelshot made it. Update Modelshot, or move the file away.
- **This is a finished snapshot, so there is nothing to recover.** Open it as any other. In a terminal, `modelshot inspect` with its name reads it.
- **This run is no longer waiting.** It ended, or another window recovered it already.

Another kind of file is the answer sheet. It is the file that you fill in for a [manual import](#manual-import). Beside it stands a second file with the same name and the ending `.private.json`, called the companion.

| Message | What to do |
| --- | --- |
| **It needs the file**, then a name that ends in `.private.json` | The companion is missing. Put it beside the sheet, with the full name of the sheet in front, such as `sheet.json.private.json`. |
| **the private file beside it do not belong together** | The two files come from different sheets. Use the pair that was saved together. |
| **has 11 entries instead of 12** | An entry was removed or added. Put the original entries back. |
| **manual sheet entry 2 (replay-002) has a mismatched task, prompt or attempt, or an answer over 32 KiB** | Put back the question of this entry and its place, or shorten the answer. |
| **unknown field** or another text with a line and a column | There is a typing mistake at that place, often a missing quote or comma. |

If you cannot repair the sheet, prepare another one. The same [seed](#seed) and settings give the same questions, so you can copy your answers into it.

When you save a file, **already exists. Choose a new filename to preserve the original** or **Report already exists. Choose a different filename.** means that the name is taken. Modelshot never replaces an existing file with a result. **Could not save report** is followed by the reason. On Windows, **Windows cannot give a file the name** means that the name contains a character such as `:` or `?`, or is a reserved one such as `CON`. Choose another name.

### Two snapshots cannot be compared

Snapshots can only be compared if they asked the same questions under the same grading rules. Otherwise Modelshot lists the differences.

The page then says **These snapshots cannot be paired, because they did not ask the same questions in the same way.** The table below it marks each line with **Same** or **Differs**:

| Line | What has to match |
| --- | --- |
| **Answers** | Both **Simulated** or both **Real** |
| **Benchmark** | The same benchmark and version, size, level and extra tasks |
| **Replay seed** | The same number. It decides which questions are asked. |
| **Attempts** | The same number of attempts for each question |
| **Grader** | The same version of the rules that give the points, and the same [grading methods](#grading-method) |

What to do:

- If **Answers** differs, choose two snapshots of the same kind. A simulation does not measure a real model.
- If another line differs, open the older snapshot and choose [Recheck](#recheck). It asks the same questions again, and the snapshot that you get fits.

The model and its settings may differ. A comparison lists those differences in its **Analysis** tab, under **Settings that differ**. See [Limits of a comparison](#limits-of-a-comparison).

If there is no table, one of the files comes from the first version of Modelshot. Such a file has no **Recheck**. Take a new snapshot and use it as the baseline. If both files come from the first version, the page says **Open Export report to compare both legacy examples offline.** The report compares the two. See [Export a report](#export-a-report). In a terminal, `modelshot compare` compares them too.

On a form, before a run, you can read:

- **A simulation cannot be compared with a real run.** You can still take this snapshot and read it, but not compare it with the pinned [baseline](#baseline).
- **The baseline has real answers. A simulation cannot repeat it.** Choose a real model for this schedule.
- **The baseline is a simulation. Take one snapshot with OpenAI first, then schedule it.** The message names the provider you chose. **Take that snapshot** opens the form with your model.

These messages appear only in a terminal:

- **incompatible runs: simulation and real results cannot be combined** means that one of the two is a simulation.
- **incompatible runs: use recheck to preserve replay seed, suite, repetitions and grader** has the same cause and remedy as the table above.
- **cannot compare different snapshot schemas** means that one of the two comes from the first version.
- **no comparable replay answers. Regression check is inconclusive.** The questions match, but no pair has two grades.
- **both snapshots hold the same answers, and only the grades can differ. Regression check is inconclusive.** One is a regraded or reviewed copy of the other. Compare with a snapshot of another run.
- **observed a lower replay task score.** This is the result you asked for with `--fail-on-regression`, not a defect.

### A benchmark is not accepted

Validation errors shown when you save, import or download a benchmark.

While you write a benchmark, the [benchmark editor](#benchmark-editor) names the problem beside the field or the question:

| Message | What to do |
| --- | --- |
| **Give the benchmark a name.** | Fill in the name. It needs at least one letter from A to Z or one digit. |
| **Select at least one question.** or **Add a question.** | Tick a question in the list, or write one. |
| **A benchmark holds up to 50 questions. Remove some.** | Divide the questions between two benchmarks. |
| **This asks the same as question 3.** | Change or remove one of the two. |
| **Add the correct answer.** | The [check of the reply](#grading-method) needs something to compare with. |
| **This cannot be checked as a short answer.** and what to do | The chosen check reads only one line and does not compare most signs, so it cannot use an answer made only of signs. Shorten the answer, or choose another check. |
| **The comma can mean thousands or decimals. Write the number without it, or with a point for decimals.** | `1,234` is more than a thousand in some countries and a decimal number in others. |
| **Shorten the question to 96 KiB.** | The text is too long. The limits are 8 KiB for the answer, 4 KiB for the explanation and 1 KiB for each criterion. |
| **Write 3 to 128 versions of this question.** | See [Question versions](#question-versions). |
| **Add a criterion.** | A question that a person or an AI judges needs 1 to 12 criteria. |
| **Write the answer as JSON, such as {"city": "Paris"}.** | Use 1 to 12 named fields inside curly brackets. |
| **Your library already has this version. Write another one.** | Raise the number. See [Version and credits](#version-and-credits). |
| **Fill in the four credits, each on one line.** | Author, source, selection and license. |

One KiB is 1024 plain letters. Accented letters and other scripts take more room.

For questions from a spreadsheet:

- **Save the spreadsheet as CSV and choose that file, or copy its two columns and paste them in a new benchmark.** Modelshot does not read the file of a spreadsheet program directly. CSV is a simple text form that spreadsheet programs can save.
- **Every line needs a question and its answer. Copy both columns at once.** No line that you pasted has both.
- **This file is larger than 1 MiB. A benchmark holds up to 50 questions, so keep only their rows.**

See [Import from a spreadsheet](#import-from-a-spreadsheet).

For a benchmark file, the message names the file, then **invalid benchmark:** and the reason. These words mean only that the benchmark breaks a rule. Ask its author for a corrected file, or correct it yourself:

| Message | What it means |
| --- | --- |
| **supply a name, version and 1 to 50 families** | The name or version is missing, is longer than 64 signs or has other signs than letters, digits, `-`, `_` and `.`, or the number of questions is wrong. A family is one question with its versions. |
| **expected schema 1 and one unique identifier per problem** | Two questions have the same ID. |
| **this benchmark needs a newer version of Modelshot.** | The file has a later form that this version does not know. Install the newest version. |
| **provide author, license, source and selection as single lines** | A credit is empty or has a line break. |
| **duplicate prompt, empty or oversized field** | Two questions are equal, a field is empty, or a text is too long. |
| **the difficulty must be 1, 2 or 3** and similar messages about the category, the skill or the variants | A label is missing or not allowed. Use 1 to 64 letters, digits, hyphens, underscores or dots. Every question has one version, or every question has 3 to 128. |
| **BBEH requires a versioned manifest** | The file has a question with the rule [Short answer (BBEH v1)](#grading), but no credits. |
| **a short answer has one line**, **a short answer has up to 500 characters**, **a comma before three digits can mean thousands or decimals** or **no reply could match this short answer** | The expected answer of a question does not fit the [check of a short answer](#grading-method). |
| **written tasks need 1 to 12 explicit criteria** | A question for a judge has no criteria or too many. |
| **json_fields expects an object with 1 to 12 named fields** | The expected answer is not a list of named values. |
| **json_fields variants in a family must use the same field names** | The versions of one question have different field names in their expected answers. |
| **executable pack content is unsupported** | A benchmark may hold only text, never a program. |
| **community pack SHA-256 mismatch** | The file was changed after it was saved. Get the original again. |
| **It is larger than the limit of 4 MiB** | The file is too large. Divide it into two benchmarks. |

A text such as **unknown field**, **missing field** or **invalid JSON or unexpected field type** comes with a line and a column. It points at a typing mistake in the file. **Unknown value** can also mean that a newer version of Modelshot wrote the file, with a grading rule that yours does not know. A file that contains your API key is refused too.

In your library and in the marketplace:

- **This file cannot be read** marks a benchmark in [your library](#your-library) that was damaged or changed. Import or download it again.
- **This benchmark cannot be used: it differs from the one in the list. Refresh the list and try again.** The file was changed after the list was read. Choose **Refresh** on the [Marketplace page](#marketplace-page).
- **3 benchmarks need a newer version of Modelshot.** They are left out of the list. The others work as usual.

An accepted benchmark has the right form. That does not mean that its expected answers are right, so [test an answer](#test-an-answer) and look at a [preview](#preview-a-benchmark) before you use it.
