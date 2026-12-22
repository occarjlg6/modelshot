# Modelshot manual

Every screen, option and setting of Modelshot, and what each of them does with your data and your money. Every option in the application opens its section here. Hold Ctrl and click it, or choose the "?" that stands beside most of them.

## Start here

### What Modelshot does

Modelshot asks an AI model a set of questions and saves every answer on this computer. Ask again later, and it shows which answers changed and why each one lost or gained points.

A model is the program behind an AI chat or a similar service. You send it text and it answers with text. The company that offers it can change it at any time, and one model can also answer the same question differently twice. An impression from a chat cannot tell these two apart. A record of the same questions, asked twice, gives you something to check.

The work has three steps:

1. **Take a snapshot**: pick a model and a benchmark, which is a set of questions with known answers. Modelshot asks the questions, grades the answers and saves everything in one file. See [New snapshot](#new-snapshot).
2. **Recheck later**: Modelshot asks the same questions again, and with most benchmarks also new ones of the same kind. See [Recheck](#recheck).
3. **Read what changed**: each changed answer stands beside the earlier one, with the reason for its score. See [Results page](#results-page).

There are two scores, and they stay apart. **Replay** covers the questions that are repeated word for word, so each answer can be compared with the earlier one. **Fresh** covers new questions of the same kind. A benchmark that repeats all its questions has only the first.

What the results cannot tell you:

- A lower score does not prove that the model itself changed. Chance, settings, missing answers and changes on the side of the provider can all move a score. See [How sure a comparison is](#how-sure-a-comparison-is).
- A score covers the questions in that benchmark. It does not rate the model in general.

You can use the benchmarks that come with the application, [write your own questions](#new-benchmark), or download a benchmark that somebody else shared on the [Marketplace](#marketplace-page).

Your files stay on this computer. Modelshot sends questions only to a cloud provider that you authorized for that run, or to a server on this computer, which could pass them on. It needs no account. Only what you choose to [publish](#publish-a-benchmark) in the marketplace leaves it otherwise. See [Where prompts go](#where-prompts-go) and [Private information](#private-information).

This manual describes the desktop application. Everything it does also works as a typed command. A line that begins with "In the terminal" names the command. See [Command line basics](#command-line-basics).

### Your first five minutes

A first walk through the application with simulated answers. It needs no account, key or network, and it costs nothing.

While nothing is saved yet, the **Snapshots** page is a welcome page with the line **See when a model changes**. It offers four ways to begin:

| Choice | What happens |
| --- | --- |
| **Take the tour** | Shows the main screens on an example in about a minute. The button says **Take the tour again** once you have finished it. See [The tour](#the-tour). |
| **New snapshot** | Opens the form for a snapshot. Nothing starts yet. |
| **Open a snapshot file…** | Opens a file that you already have. See [Open a snapshot file](#open-a-snapshot-file). |
| **Write your own questions** | Opens a page to start a benchmark. See [New benchmark](#new-benchmark). |

The welcome page goes away once your first snapshot is saved. These steps show you the whole work:

1. Choose **New snapshot**. On a new installation **Simulation**, **All correct** and **Quick** are already selected.
2. Choose **Capture snapshot**. The result opens with **All 12 answers earned full credit**.
3. Choose **Recheck**, open **Change model**, choose **Some incorrect** and then **Capture snapshot**. Modelshot repeats the questions, saves a second snapshot and opens both as a comparison.
4. Read the first line: **2 of 6 Replay questions scored lower**. Below it, **Replay** is 66.7% and was 100.0% on the same questions. **Fresh** shows the same two scores on different questions. The text **6/6 graded in each run** means that no answer is missing.
5. Look at **How sure is this?** It says **Inconclusive**. Two lost answers are too few to rule out chance.
6. Choose **Read 2 changed answers**. The list is on the left. Beside it are the question, the expected answer, the responses **Before** and **After**, and **Why this score**. Press the down arrow key for the next answer.
7. Choose **Analysis** to see the numbers of each group of questions.

The numbers in these steps are simulated. They say nothing about a real model.

**Run offline example**, under **Tools** at the bottom of the sidebar, opens a comparison like this one without taking snapshots of your own. Each time, it saves two small files in the `examples` folder of your [data folder](#data-folder). They are not listed in **Snapshots**.

To ask a real model, start with [Provider](#provider). Before anything is sent, a review page shows the largest number of requests. For a cloud provider you also have to authorize the run there, because it can cost money. See [Review before sending](#review-before-sending).

In the terminal, begin with `modelshot demo`. It makes the example and prints the comparison.

### The tour

The tour shows the main parts of Modelshot in eight short steps, on a simulated example. It takes about a minute, sends nothing and costs nothing.

Any of these starts it:

- **Take the tour** on the welcome page, under **Tools**, or in [Settings](#settings-page).
- The same name in the list of [first steps](#first-steps).
- The same name in the [search](#find-anything).

Each step outlines one part of the window and dims the rest. A card beside it explains what you see. The card has these controls:

| Control | Key | What it does |
| --- | --- | --- |
| **Next** | Right arrow or Enter | Goes to the next step. |
| **Previous** | Left arrow | Goes back one step. The first step has no such button. |
| **Finish** | Right arrow or Enter | Ends the tour at the last step. |
| The cross, **End the tour** | Escape | Ends the tour early. |

A number such as **1 of 8** shows how far you are. Clicks outside the card do nothing during the tour, so you cannot start or change anything by accident. The question mark on the card, or F1, opens this manual.

Steps 1 to 4 explain a comparison: the result in one sentence, the two scores, the role of chance and the sign for each answer. Step 5 reads one answer. Step 6 shows **Recheck**. Steps 7 and 8 show the form for a new snapshot and what it says before anything is sent.

After **Finish** the form for a new snapshot stays open, with the entries you made before. The example closes, and the snapshot and the [baseline](#baseline) you had are back. If you end the tour early, you return to the page where you were. If you had nothing open and nothing saved, the example stays open so that you can look around.

The tour takes no snapshot of your own and gives no permission to ask a model. It saves two small files in the `examples` folder of your [data folder](#data-folder) each time it starts.

If you end the tour early and had a form for a recheck open, you return to the snapshot instead of the form. The tour cannot start while a run that you started is in progress. A file that you drop on the window ends the tour and opens.

In the terminal, there is no tour. `modelshot demo` makes the same simulated example and says what to run next.

### First steps

A short list for beginners at the top of the Snapshots page. It names four things worth trying once, and ticks each one when you have done it.

| Step | What it does | It is done when |
| --- | --- | --- |
| **Take the tour** | Starts [the tour](#the-tour). | You reached the end and chose **Finish**. |
| **Take a snapshot** | Nothing more to do. The list appears only after your first snapshot. | A snapshot is saved. |
| **Recheck it** | Opens the form that repeats the newest snapshot. No question is sent until you start the run there. | A saved snapshot is a [recheck](#recheck), also one from a schedule or a terminal. |
| **Write your own questions** | Opens the page for a [new benchmark](#new-benchmark). | You saved a benchmark that you wrote or changed in the application. |

A text such as **2 of 4 done** counts the ticks. A step that is done stays in the list, but you cannot choose it. A benchmark that you only imported or downloaded does not count as your own questions.

The list is there while you have one to five saved snapshots. It goes away by itself when all four steps are done, or with the sixth snapshot.

To put it away earlier, choose **Hide**. To see it again, open [Settings](#settings-page) and turn on **First steps** under **Getting started**. [Restore defaults](#restore-defaults) also brings it back. Hiding the list changes nothing else.

In the terminal, the same steps are `modelshot snapshot`, `modelshot recheck latest` and `modelshot benchmark new --out quiz.json`.

### The window

The sidebar on the left moves between the pages. The large sheet beside it shows one page, with its title and its buttons at the top.

The sidebar holds, from top to bottom:

| Item | What it opens |
| --- | --- |
| **New snapshot** | The form for a [new snapshot](#new-snapshot). |
| **Search…** | One search for pages, options, snapshots and answers. See [Find anything](#find-anything). |
| **Snapshots** | Your saved results. See [Snapshots page](#snapshots-page). |
| **Benchmarks** | The sets of questions. See [Benchmarks page](#benchmarks-page). |
| **Schedule** | Repeats at a set interval. **Active** beside it means that a [schedule](#active-schedule) is set. A count such as **3/12** shows the answers of a run it is making. |
| **Marketplace** | Benchmarks that other people shared. See [Marketplace page](#marketplace-page). |
| **Recent** | Up to seven of your newest snapshots, fewer in a low window. |
| **Manual** | This manual. Choose it again to close it. See [Help beside every option](#help-beside-every-option). |
| **Settings** | Text size, colors and more. See [Settings page](#settings-page). |
| **Tools** | A small menu for files, the tour and other actions. See [Tools menu](#tools-menu). |

Under **Recent**, choose a snapshot to open it. The open one stands first when it is older or its file is in another folder. A bookmark marks the [baseline](#baseline). The note at the right is the age, such as **now**, **5m** for minutes, **3h** for hours, **2d** for days or **1y** for years. Rest the pointer on a line to see its benchmark, its provider and the exact time in UTC, the world time.

In a narrow window the sidebar becomes a strip of icons. That happens when less than 940 points are left for the window, not counting this manual beside the page. A point is a unit that grows with the text size, so larger text needs a wider window. Rest the pointer on an icon to read its name and its keys. A dot marks an active schedule, and of the recent snapshots only the open one is shown. You can also choose the strip for every window. See [Sidebar](#sidebar).

To make everything larger or smaller, hold Ctrl and press `+` or `-`. See [Text size](#text-size). On a Mac, press Command wherever this manual says Ctrl. For more keys, see [Keyboard shortcuts](#keyboard-shortcuts).

Messages have fixed places:

- Problems and warnings stand above the page. Confirmations stand in the lower right corner. Both stay until you choose the cross, **Dismiss**, or do something else.
- If your saved choices cannot be read at the start, a notice offers **Keep old file and reset defaults**. See [Damaged preferences](#damaged-preferences).

A run that you start takes the place of the page. Until it ends, only **Manual** works in the sidebar, and most shortcuts wait too. See [A run in progress](#a-run-in-progress). A scheduled run works in the background and leaves your page as it is.

In the terminal, type `modelshot --help` to list the commands. They read and write the same files as the window.

### Find anything

One search for the whole application: pages, settings, snapshots, models, benchmarks and answers. Type a few letters and press Enter to go there.

Choose **Search…** in the sidebar, or press Ctrl and K, or Ctrl and F. On a Mac, press Command instead of Ctrl. A list opens over the page, with a field to type in. With an empty field it shows the pages, all saved snapshots, the common actions and the color themes. As you type, it shows only what fits, and a name with your words comes first.

| Group | What it holds |
| --- | --- |
| **Go to** | Every page, a comparison and this manual. |
| **Settings** | The options of a snapshot, of a schedule and of the settings page. With a snapshot open also **Recheck**, **Share**, **Export report** and the parts of its result. |
| **Saved snapshots** | Every snapshot listed in **Snapshots**, newest first, with its benchmark, its provider and its age. |
| **Saved models** | The models you keep in a list. See [Saved models](#saved-models). |
| **Settings profiles** | Your saved groups of options. See [Settings profiles](#settings-profiles). |
| **Benchmarks** | The built-in ones and your library. |
| **Actions** | Things to do, such as **New benchmark**, **Open snapshot…** and **Rebuild index**. |
| **Appearance** | **Light theme**, **Dark theme** and **System theme**, which change the colors at once. |
| **In the manual** | Up to five sections of this manual that hold what you typed. A whole question works too. Type at least three letters. |
| **Answers in the open snapshot** | Up to 50 answers that contain your words. Type at least two letters. |

Type part of a name. With several words, every word has to match the name or the gray text beside it. Settings also answer to related words: "money" finds **Stop after reported USD**. **Nothing matches.** means that no line holds all your words.

What a line does when you choose it:

- A page or a snapshot opens. An action happens, as if you had chosen it in its menu.
- A setting is shown where it belongs. Its page opens, scrolls to it and marks it for a moment. Its value stays as it is.
- A setting that does not apply says why in gray, such as **Simulation (offline) sends no requests.** Choosing it leads to the option that you would have to change first.
- An answer opens with your words marked in it.

The search for answers reads the questions, the expected answers and the responses of the snapshot you opened last. In a comparison it also reads what the earlier run answered to the questions that both runs asked. It does not read the answers of other saved snapshots.

The up and down arrow keys move, and Enter chooses the marked line. Escape, or a click beside the list, closes it without doing anything.

The search works on this computer only. It never sends a question to a model and never authorizes a run. It does not open while a run that you started is in progress, or while another dialog is open. To search only this manual, use the field **Search the manual** inside it.

In the terminal, `modelshot find SNAPSHOT WORDS` looks in the answers of a snapshot, `modelshot history --search WORDS` in the snapshots, `modelshot benchmark list --search WORDS` in the benchmarks and `modelshot manual WORDS` in this manual.

### Help beside every option

Every option that this manual explains can open its own section. You can read about a control before you use it.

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

The manual is part of the application, so it works without a network. A link to a website is not opened. Modelshot copies its address, and you paste it into your browser.

If you do not know a word, look in [Words used in the app](#words-used-in-the-app). If something failed, look in [When something goes wrong](#when-something-goes-wrong).

In the terminal, `--help` after a command explains its options, and `modelshot manual WORDS` prints a section of this manual.

### Closing Modelshot

When you close the window, Modelshot asks first if that would end a run or a schedule, or if a benchmark, a review or a publication you wrote is not saved or sent. Otherwise it closes at once.

The dialog **Close Modelshot?** lists everything that would end or be lost.

- **Keep it open** returns to the page you were on, with everything as it was. Escape does the same.
- **Close** gives up what the dialog lists and closes the window. Closing the window a second time does the same, once the question has been there for two and a half seconds. A double click on the cross is not an answer, and neither is a key held down.

**An active schedule.** A schedule runs only while Modelshot is open. The dialog says how much would end, for example **This ends the schedule. 7 runs are left.** The snapshots it already took stay saved. To go on another day, set the [schedule](#schedule) again.

**A run in progress.** The dialog says **This stops the run. The answers that have arrived are saved.** For a run of a schedule it says **This ends the schedule and the run it is making.** After **Close**, the dialog changes to **Closing Modelshot**, and the window closes by itself when the request in progress has ended and its answer is saved. In the meantime:

- **Keep it open** leaves the window open, but the run and the schedule have ended.
- **Close now** does not wait for that answer. Use it if a server does not reply. You can recover the answers before it at the next start. See [Interrupted, damaged and duplicate files](#interrupted-damaged-and-duplicate-files).

If the answers cannot be saved, the window stays open and tells you why.

**A review you have not saved.** The dialog says **Your judgment of an answer is not saved yet.** To save it, choose **Keep it open** and finish the [review](#review-an-answer).

**A benchmark you have not saved.** The dialog names it, for example **Your benchmark “Capitals” is not saved yet.** This includes text on the page [Questions from a spreadsheet](#questions-from-a-spreadsheet) that you have not added. To save it, choose **Keep it open** and open **Benchmarks**, where your draft is still open.

**A publication you have not sent.** The dialog says **A publication you began is not sent yet.** To send it, choose **Keep it open** and return to [Publish a benchmark](#publish-a-benchmark), where the form is as you left it. **Close** loses what you wrote there. The benchmark itself stays in your library.

> If you close the window during a run with a cloud provider, a request that was already sent can still finish and cost money.

What stays and what goes:

- Your snapshots, saved benchmarks, settings, the size of the text and the pinned [baseline](#baseline) are there at the next start.
- What you typed into the form for a snapshot is lost, apart from the main choices if you kept them with [Save defaults](#save-defaults).
- Permissions to run always end. So does an API key that you did not store with [Remember a key](#remember-a-key).

If the computer or the application stops without a proper close during a run, the answers that had arrived from a provider or a local server are kept. See [Interrupted, damaged and duplicate files](#interrupted-damaged-and-duplicate-files).

In the terminal, Ctrl and C ends a run after the request in progress and saves the answers. Pressed twice, it quits at once, and the last line says what is kept.

### Words used in the app

The terms on the screens and in this manual, each in one short sentence. A term with a link has a section of its own.

| Word | Meaning |
| --- | --- |
| [API key](#api-key) | The secret code for your provider account. |
| [Attempt](#attempts-per-task) | One of several answers to one question. |
| [Baseline](#baseline) | The snapshot that others are compared with. |
| [Benchmark](#benchmarks-page) | A set of questions with expected answers. |
| Category, skill | Two labels for the kind of question. |
| Checkpoint | The saved answers of an unfinished run. |
| Checksum | A code that reveals a changed file. |
| [Coverage](#graded-coverage) | How many planned answers are graded. |
| Criterion | One rule of a grade, worth one point. |
| [Data folder](#data-folder) | The folder with everything Modelshot saves. |
| [Docker](#code-execution) | A program that runs code in isolation. |
| [Endpoint](#server-address) | The address that requests go to. |
| [Exact test, p](#how-sure-a-comparison-is) | How often chance alone looks this uneven. |
| [Expected answer](#evidence-for-one-answer) | The known answer, also called reference. |
| [Family](#several-versions-of-a-question) | One problem in one or more versions. |
| Format-only | Right content in the wrong form. |
| [Fresh](#fresh-score) | New questions of the same kind. |
| Full credit | Every point earned. |
| Graded, ungraded | With a score, or without one. |
| [Grading](#how-answers-are-graded) | Giving points to an answer. |
| [Index](#rebuild-index) | A rebuildable list of your snapshots. |
| [Interval](#interval) | The time between scheduled runs. |
| [Interval, 95%](#how-sure-a-comparison-is) | An estimated range for a change. |
| [Judge](#ai-judge) | A model that grades written answers. |
| [Judgment](#review-an-answer) | A grade that you give to an answer. |
| Latency | How long an answer took. |
| Latest | The snapshot compared with the baseline. |
| [Level](#difficulty) | The planned difficulty, from 1 to 3. |
| [Library](#your-library) | The benchmarks saved on this computer. |
| Local server | A model program on this computer. |
| [Marketplace](#marketplace-page) | A place on the web for shared benchmarks. |
| Model | The program that answers. |
| Pin | To make a snapshot the baseline. |
| Point | A unit of length that grows with the text size. |
| pp | Percentage points. 80% to 75% is 5 pp lower. |
| [Preset](#benchmark-size) | A built-in size, such as **Quick**. |
| Prompt | The text sent to a model. |
| [Provider](#provider) | What runs the model. |
| [Reasoning effort](#reasoning-effort) | How long some models think before answering. |
| [Recheck](#recheck) | A repeat of an earlier snapshot. |
| [Recovered](#simulated-and-partial-tags) | Saved from a run that was interrupted. |
| [Regrade](#regrade-offline) | To grade saved answers again. |
| [Replay](#replay-score) | Questions repeated word for word. |
| [Retry](#retries) | A request repeated after a failure. |
| [Review](#review-an-answer) | A grade from a person. |
| [Rubric](#how-to-check-the-reply) | The rules for grading an answer. |
| Run | One pass through the questions. |
| [Saved model](#saved-models) | A model kept in your own list. |
| [Schedule](#schedule) | Rechecks at a set interval. |
| Score | The average share of points earned. |
| [Seed](#seed) | The number that decides the generated questions. |
| [Settings profile](#settings-profiles) | A saved group of options. |
| [Simulated](#simulated-and-partial-tags) | Scripted answers, without a real model. |
| Snapshot | One saved run with its grades. |
| [Status](#response-statuses) | What happened to a request. |
| [System prompt](#system-prompt) | An instruction sent with every question. |
| Task | A question with its grading rules. |
| [Temperature](#temperature) | How much a model varies its words. |
| [Timeout](#timeout) | How long to wait for an answer. |
| Token | A piece of text that providers count. |
| [Top p](#top-p) | A limit on unusual words. |
| Track | Either Replay or Fresh. |
| UTC | World time. Your clock may show another hour. |
| [Variant](#several-versions-of-a-question) | One version of a problem in a family. |

## Saved snapshots

### Snapshots page

This page lists every snapshot saved on this computer, newest first, with its two scores. Choose a row to open that snapshot.

With no saved snapshots the page is a welcome page instead. See [Your first five minutes](#your-first-five-minutes).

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

Nothing in the application deletes a snapshot. To remove one, open it, choose **Details** and read its path beside **File**. Delete that file yourself, then choose **Rebuild index** under **Tools**.

> Modelshot cannot bring back a file that you deleted. Keep a copy if you may need it again.

In the terminal, `modelshot history` lists the snapshots and `modelshot inspect SNAPSHOT` shows one.

### Open a snapshot file

A snapshot is one file, so you can open one from any folder, such as a backup or a file a colleague sent you. Opening it only reads the file.

Any of these opens a file:

- **Open snapshot…** under **Tools**, or Ctrl and O. On a Mac, press Command and O.
- The folder icon on the [Snapshots page](#snapshots-page), or **Open a snapshot file…** on the welcome page.
- Dropping the file on the window. If you drop several, only the first one opens.
- Starting the application with the path of the file, as in this line for a terminal.

```sh
modelshot-desktop before.modelshot
```

The file dialog starts in your `snapshots` folder and shows files of every kind. Snapshot files usually end in `.modelshot`. A file that ends in `.modelshot-pack` is a benchmark, not a snapshot. You can choose or drop it in the same way, and it opens on the **Benchmarks** page. See [Import a benchmark](#import-a-benchmark).

Before anything is shown, Modelshot checks that the file is whole and works out the automatic scores again from the saved answers. Nothing is sent, and no program inside the file is run. If a check fails, a message above the page says why, and what you had open stays open. The largest size is 64 MiB. See [A file does not open](#a-file-does-not-open).

A passed check means that the file is whole and its scores fit its answers. It does not prove who made the file, or that a model really gave those answers.

The snapshot opens under **This snapshot**. If you use the dialog while a comparison is on the screen, the file becomes the later snapshot of that comparison instead.

The file stays where it is, and it is not added to the list in **Snapshots**. To keep it there, copy it into the `snapshots` folder of your [data folder](#data-folder), under a name that is not in use and ends in `.modelshot`. Then choose **Rebuild index** under **Tools**.

You cannot drop a file while a run that you started is in progress, or while a [review](#review-an-answer) is open. A message then asks you to drop it again later. A scheduled run does not get in the way.

Files from the first version of Modelshot open in a simpler view. You can read and export them, but not recheck them.

In the terminal, `modelshot inspect FILE` shows a file. The first characters of an ID, `latest` and `baseline` name a snapshot too.

### Score history

This chart shows how the scores of comparable snapshots moved over time. It appears on the Snapshots page once you have two complete snapshots that can be compared.

The title gives the model and a count such as **2 comparable snapshots**. The solid line with filled points is **Replay**, the score on the repeated questions. The dashed line with open points is **Fresh**, the score on new questions. The latest value of each stands at the right. A benchmark that repeats all its questions has no Fresh line. Where both scores are nearly equal, the open point becomes a ring around the filled one.

The scale runs from 0% to 100%. The dates below are the first and the last run, in UTC.

Rest the pointer on a point to see the scores, how many answers are graded and the time. Choose the point to open that snapshot. A pale halo marks the snapshot that is open. The chart needs a pointer. With the keyboard, open the same snapshots from the list below.

Snapshots are comparable when they share the provider, the model, its settings, the benchmark, the Replay questions, the number of attempts and the grading rules. A change to any of them starts a new series, even a change to the timeout or to the request limit. A change to **Stop after reported USD** does not.

The chart leaves out:

- Partial and recovered snapshots, because missing answers could move the line.
- Snapshots made by a [review](#review-an-answer), a [judge](#ai-judge) or a [regrade](#regrade-offline).
- Files from the first version of Modelshot.

The chart follows your newest snapshot that is not left out. If that one is the first of its kind, no chart appears, although older ones may belong together. Take a [recheck](#recheck) with the same settings to continue a series.

Points are evenly spaced in the order of the runs. The distance between two points does not show how much time passed. A falling line is a reason to look closer. It is not proof that the model changed.

In the terminal, `modelshot trend` lists the comparable runs of the newest snapshot, with both scores and what changed from run to run. `modelshot trend SNAPSHOT` does it for another one.

### Baseline

The baseline is the snapshot that others are compared with. You have one at a time, and choosing it does not change its file.

Choose a complete snapshot, without the **Partial** tag, of the model you want to follow. Keep the same one for as long as you want to measure against the same point.

To make a snapshot the baseline is also called to pin it. Any of these does it:

- The bookmark on a row of the [Snapshots page](#snapshots-page), or at the top of an open snapshot.
- The list **Baseline** in the title of a comparison. See [Compare two snapshots](#compare-two-snapshots).
- The question **Which snapshot should it repeat?** on the [Schedule](#schedule) page. It offers the 12 newest snapshots, and **Choose a file…** takes one from any folder. If a baseline is set already, **Choose another** shows this list, and **Keep the current one** leaves it.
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
| **Pinned for this session. Only personal snapshot pins are restored on restart.** | The file is not in your saved list, so it is the baseline only until you close the application. The next start has none. |
| **PARTIAL baseline pinned. Missing answers may bias comparisons.** | Some answers have no grade. A complete snapshot is a better choice. |
| **The pinned snapshot is missing or changed, so nothing is pinned now. Choose a baseline in Snapshots.** | The file was moved, deleted or altered since the last start. Pin another one. |

A file from the first version of Modelshot can be pinned, but its questions cannot be asked again. Choose a newer snapshot for a recheck or a schedule.

In the terminal, `modelshot baseline SNAPSHOT` pins one, `modelshot baseline` shows it and `modelshot baseline --clear` unpins it. It is the same baseline as in the application.

### Simulated and partial tags

These tags warn you before you read a score. Simulated means that no real model answered. Partial means that some answers have no grade.

They stand beside the model name in lists, on forms and at the top of a result. In a comparison a tag appears when it is true for either snapshot. Rest the pointer on a tag to read what it means.

**Simulated**

The answers were scripted by the **Simulation** provider or by the offline example. They show how the application works and say nothing about a real model. A simulated snapshot cannot be compared with a real one.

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

Notices at the top of the Snapshots page tell you about files that need attention. Modelshot never deletes any of them.

**A run was interrupted**

The application or the computer stopped during a run. The file named below, which ends in `.pending`, holds every answer that was saved before the stop. Only runs with a cloud provider or a server on this computer leave such a file.

Choose **Recover offline**. It sends no request and costs nothing. The saved answers become a snapshot, which opens, usually with the tag **Partial**. The first unanswered question gets the status **Interrupted**, because that request may have been billed. The others are **Cancelled**, because they were never sent. The original file moves to the `recovered` folder of your [data folder](#data-folder), and a message shows where.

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

If you moved or replaced files yourself, choose **Rebuild index** under **Tools** to update these notices.

In the terminal, `modelshot history` names these files, and `modelshot recover FILE` saves the answers of an interrupted run.

## Take a snapshot

### New snapshot

A snapshot is one saved set of questions, answers and scores for one model. On this page you choose the model and the questions, and you see at once how many there are and where they go.

Open the page with **New snapshot** in the sidebar, or with Ctrl and N. On a Mac, press Command instead of Ctrl. At the first start **Simulation**, **All correct** and **Quick** are already chosen, so you can take a snapshot without an account, a network or a cost.

The form has these parts:

- **Model** is who answers. See [Provider](#provider) and [Model identifier](#model-identifier).
- **Benchmark** is what gets asked. See [Benchmark size](#benchmark-size).
- **Advanced settings** holds everything else. For a first snapshot you can leave it closed. See [Advanced settings](#advanced-settings).
- **Review questions** shows every question before it is asked. For a cloud provider or a local server with a built-in benchmark, you find it on the next page instead. See [Questions in a run](#questions-in-a-run).

The panel beside the form, or below it in a narrow window, sums up your choices.

- The large number counts the questions. A filled cell is a question that will **repeat on every recheck**. An empty cell is one that will be **new on every recheck**. Answers to repeated questions can be compared one by one. The others show whether a result also holds on questions the model did not get before.
- Below the cells you see who receives the questions. See [Where prompts go](#where-prompts-go).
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
2. Choose **Load models** and pick a model from the list. See [Models of a provider](#models-of-a-provider).
3. Keep **Quick** and choose **Review snapshot**.
4. Enter a small number such as 2 under [Max requests](#max-requests), give your consent and start. The snapshot is then **Partial**, but it shows for little money whether the key, the model and the connection work.
5. Take a snapshot without that limit, and use it for later rechecks.

With **Ollama** or **Local server** you start that program first. The rest is the same without a key.

A simulated snapshot cannot be compared with a real one, so your first real snapshot is the start of a separate line. If you try to schedule real rechecks of a simulated snapshot, the Schedule page offers **Take that snapshot**. It opens this form with the provider, the model and the server address you entered there. The other settings are not carried over.

The form keeps your entries while the application is open. A [recheck](#recheck) has its own form, and **Start new instead** leads from there back to this one as you left it. To start with your entries next time, use [Save defaults](#save-defaults).

When the run ends, the result opens. The file is in the `snapshots` folder of your [data folder](#data-folder). To measure the model again later, choose **Recheck** in the result. A second snapshot from this form normally gets other questions, and then the two cannot be compared.

In the terminal, `modelshot snapshot` takes one with your defaults. Each part of the form has an option there.

### Provider

The provider is the service or program that runs the model you want to ask. It decides where your questions go and whether they can cost money.

If you are not sure, start with **Simulation**. It shows how everything works and costs nothing.

**Cloud** providers are online services. The form marks them with **may charge your account**. You need an account there and an [API key](#api-key).

- **Anthropic**, known for Claude, **OpenAI**, known for ChatGPT, and **Google Gemini** each run the models of that company.
- **OpenRouter** passes your request on to one of many hosts. The snapshot records which host answered, if OpenRouter reports it. OpenRouter is the only provider that can report a charge for each request, so only here you can use [Stop after reported USD](#stop-after-reported-usd).

**On this computer** holds four choices that need no API key:

- **Simulation** produces scripted answers. No model is asked. See [Simulated responses](#simulated-responses).
- **Ollama** is a separate program that runs models on your own computer. Install it, download a model and start it first. The snapshot records the digest, a fingerprint of the model file, if Ollama reports the same one before and after an answer.
- **Local server** is any other program on this computer that offers an address in the format of OpenAI, called an OpenAI-compatible endpoint. Modelshot never sends a key to it, so a server that demands one cannot be used.
- **Manual import** is for answers that you collect yourself, for example from a chat window. See [Manual import](#manual-import).

Rest the pointer on a tile to read what it means. On a recheck, on a schedule and during a run, **Simulation** is called **Simulation (offline)**. Away from the tiles, **Local server** is called **Local OpenAI-compatible**.

Modelshot sends text only. It turns no tools on, so a model cannot search the web or run programs through it.

When you choose another provider, some entries go and others stay:

| Entry | What happens |
| --- | --- |
| Model identifier, server address, system prompt | They belong to the provider you typed them for. They leave the form with it and come back when you return to it, as long as the application is open. |
| API key | Each provider has its own. It is not sent to any other, and it is there again when you return. |
| Consent to send and pay, permission to run code | Removed. You give them again. |
| Benchmark, attempts, seed, limits, temperature and the other settings | They stay. |

A value that stays may not suit the other provider. A temperature of 1.5 is too high for **Anthropic**, for example, and a red sentence then says so. If you use a [settings profile](#settings-profiles), it also applies to the next provider, with its own system prompt if it has one.

The cloud connections were tested with prepared replies, not with paid requests. For your first cloud run, a small number under [Max requests](#max-requests) keeps a surprise small.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Simulation | One of the eight | Yes | Yes |

In the terminal, write `--provider NAME` after `modelshot snapshot` or `modelshot recheck`. The names are `ollama`, `compatible`, `openai`, `openrouter`, `anthropic`, `gemini` and `mock`.

### API key

The secret text that lets Modelshot use your account at a cloud provider. Whoever has it can spend your money, so Modelshot sends it only to that provider and never writes it into a file of its own.

You create a key on the website of the provider. **Get a key** above the field opens the right page in your browser. A key is not your password, and a subscription to a chat service does not always include one. Create one only for Modelshot, so that you can revoke it alone, and set a spending limit at the provider.

Paste it into the field **API key**, which appears as soon as you choose a cloud provider. It shows dots instead of the text. The field is also on the form for a recheck or a schedule, and on the review page. Each provider has its own key.

What happens to the key:

| Place | What Modelshot does with the key |
| --- | --- |
| Memory of the application | Holds it until you choose **Remove key** or close Modelshot, also after a run. |
| The provider it belongs to | Sends it over an encrypted connection with **Load models**, with Enter in the key field of the form, and with every request of a run you authorized. With **OpenRouter** also to ask for the charge of a request. |
| Any other provider, or a server on this computer | Never sends it there. |
| Snapshots, reports, preferences, saved models and profiles | Never writes it there. |
| Password store of your system | Only if you tick a box. See [Remember a key](#remember-a-key). |

Typing or pasting a key sends nothing. If you change or remove it, you give your consent to a run again. A schedule takes its own copy of the key when it starts and keeps it in memory until it ends, even if you remove the key from the field. Copies in the clipboard are outside the control of Modelshot.

You can also set an environment variable before you start Modelshot. That is a named value your system hands to programs. The field then says, for example, **Using OPENAI_API_KEY from the environment**. A value with a space inside, or one that begins like the key of another provider, is never used, and the line below the field says so.

| Provider | Environment variable |
| --- | --- |
| Anthropic | `ANTHROPIC_API_KEY` |
| OpenAI | `OPENAI_API_KEY` |
| Google Gemini | `GEMINI_API_KEY` |
| OpenRouter | `OPENROUTER_API_KEY` |

A key in the field wins over the variable. If you change a variable, restart Modelshot. It does not read `.env` files.

The line below the field tells you how things stand:

- **Kept in memory until you close Modelshot.** The key has not been tested yet. The line is also there while the field is empty.
- **Anthropic accepted this key.** The provider sent its list of models. This does not prove that your account has credit.
- **Your saved key. It is sent to this provider only.** The key comes from the password store of your system.
- **This is not a whole key. Copy it again, without spaces.** It is shorter than 8 characters or contains a space.
- **This looks like a key for Anthropic, not for OpenAI.** Choose the other provider or paste the other key.
- **OpenAI did not accept this key. Copy it again or create a new one.** The provider refused it.

A run stops at once if the provider refuses the key with the number `HTTP 401` or `HTTP 403`, and the rest of the questions are listed as **Not sent**. The first number usually means a wrong or revoked key, the second a missing right. Google says `HTTP 400 API_KEY_INVALID` instead, and the run stops as well. A provider can also refuse it with another number, and then the run stops after three failures.

> Paste a key only into this field. Do not type it as a model identifier or into a system prompt, because those are saved in the snapshot. Modelshot refuses to save a text that contains a key it knows, but it cannot recognize every key.

If a reply repeats your key, Modelshot throws the reply away and stops the run. See also [Requests fail](#requests-fail).

In the terminal, a run takes the key from the environment variable of the provider, or else the one you saved. `modelshot snapshot --key-from ask` asks for one and forgets it at the end.

### Remember a key

Keeps an API key after you close Modelshot, so that you need not paste it again. It goes into the password store of your system, never into a file of Modelshot, and only if you ask for it.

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

- **Optional. Without it, Modelshot forgets the key when it closes.** The box is empty, and nothing is saved.
- **Saved and encrypted. Untick it to delete it.** The store has the key that is in the field.
- **An earlier key is still saved. Tick the box to replace it.** You typed another key. **Use it** brings the saved one back, and **Delete it** deletes it.
- **Your key is saved. The password store is locked.** Choose **Unlock**. Your system may ask for your password. Modelshot never opens a locked store on its own.
- **No password store answers on this computer, so the key was not saved.** Other sentences that end like this give another reason. The key works until you close Modelshot, and nothing was saved.
- **Your password store has no password, so it would keep the key as readable text. The key was not saved.** Give your keyring a password, then tick the box again.
- **Nothing shows that your password store would encrypt the key, so it was not saved. Modelshot can only check GNOME Keyring.** You probably use another store.
- **Your password store has no password any more, so its file shows this key. Untick it to delete it.** The password was removed later. Also consider replacing the key at your provider.
- **The saved copy could not be deleted.** The rest of the sentence says where to delete it by hand.

The file `kept-keys.json` in your [data folder](#data-folder) lists the providers for which you ticked the box. It holds no key.

In the terminal, `modelshot key save PROVIDER` keeps a key in the same place, `modelshot key list` shows which ones are kept and `modelshot key forget PROVIDER` deletes one.

### Model identifier

The exact name by which your provider knows the model. Modelshot sends it with every question and saves it with the answers.

You can type it, or choose it from the list that the provider sends. See [Models of a provider](#models-of-a-provider). The name in a chat window is often a different one.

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

### Models of a provider

Asks your provider which models you can use and lets you pick one, so that you need not know its exact name. No question of a benchmark is sent for it.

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

Each detail appears only if the provider reports it. Input tokens are the most text the model can read at once. **Deprecated** or a day of retirement means that the provider plans to remove the model, and then a later recheck may fail. Where a row has no room for the day, only **Retires** stands there, and the day appears when you point at it. Choose another one if you want to follow it for a long time.

Where the provider gives dates, the newest models come first. Models that probably do not answer a single question in text stand at the end, under **Other uses, like images, sound or batches**. The list has at most 5,000 entries. If it is longer, you can still type the exact name of any other model.

The request does not count toward [Max requests](#max-requests). The providers do not say whether it is free. The list stays in memory only and is not part of a snapshot. If you edit the key or the server address, it is discarded.

If it does not work:

- **OpenAI did not accept this key. Copy it again or create a new one.** Correct the key.
- **OpenAI does not let this key list models. You can still type the exact ID.** The key may still be good for questions.
- **OpenAI is limiting requests. Wait a moment and try again.**
- **Could not reach OpenAI. Check the internet connection and try again.**
- **OpenAI did not answer in time. Try again.** Modelshot waits 20 seconds for a cloud provider and 5 seconds for a local server.
- **Nothing answers at** and an address means that your local server is not running or uses another address. See [Server address](#server-address).
- **Your local server asks for a key, and Modelshot sends none to local servers.** Turn that demand off in the server.

These lists were tested with simulated servers, not with real accounts.

In the terminal, `modelshot models --provider PROVIDER` prints the same list.

### Saved models

A list of models you use often, kept on this computer. Choosing one fills in the provider, the exact identifier and the server address, so you do not type them again.

Enter a model in the form, then choose **Save this model** below the identifier. The line then says **Saved on this computer**, and **Edit…** beside it opens the entry. You can save models of every provider except **Simulation**. No key is saved.

Once you have one, a list stands above the providers. It names the saved model that is in the form, or says **Choose a saved model**. A choice there sends nothing. It changes the provider, the identifier and the server address, and it removes your consent, so you review the run again. The benchmark, the seed and the settings stay. A system prompt you typed for another provider does not come along.

**Manage…** beside the list opens the window **Saved models**. You also reach it from the [search](#find-anything).

- **Use** puts the model into the form. The one that is there already is marked **In the form**.
- **Edit** opens the entry. **Alias (optional)** is a short name of your own with at most 80 characters. The list then shows it in front of the identifier. Finish with **Save changes**.
- The cross deletes the entry at once, without a question. **Undo** brings it back until you do something else or close the window.

You can keep up to 200 models. Editing or deleting one changes no snapshot.

- **This model is already saved.** The same provider, identifier and address are in the list.
- **Another model of this provider has the same alias.** Choose another alias.
- **This entry was changed in another window. Open the list again.** A second Modelshot changed it first.
- **This looks like an API key, and names are saved as plain text.** You typed a key as the identifier or the alias. It was not saved. Write the name of the model there, and the key in its [own field](#api-key).
- **Could not save your models and profiles:** The rest of the line gives the reason, such as a full disk or a missing permission. Nothing changed.

The entries are in the file `saved.json` in your [data folder](#data-folder), as readable text. It also holds your [settings profiles](#settings-profiles). The command line uses the same file.

If the file is damaged, you see **The saved models and profiles cannot be read.** Everything else works, and nothing writes over the file. **Details** explains it. **Keep old file and start over** moves the file into a folder whose name starts with `saved-before-reset-` and begins an empty list.

In the terminal, `modelshot saved model list` shows them, and `modelshot snapshot --saved-model NAME` uses one.

### Simulated responses

Chooses which scripted answers the simulation gives. No model is asked, so the scores show how the application works and nothing else.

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

Decides how many questions the model gets. More questions take longer and cost more with a paid provider, and they make a small change easier to tell from chance.

| Choice | Questions | Input, about |
| --- | --- | --- |
| **Quick** | 6 Replay and 6 Fresh | 6,000 tokens |
| **Standard** | 25 Replay and 25 Fresh | 39,000 tokens |
| **Thorough** | 50 Replay and 50 Fresh | 98,000 tokens |

Replay questions repeat in every recheck, and Fresh ones are different each time. A token is a piece of a word, the unit providers count. The estimate assumes four letters for each. It is for mixed difficulty and one attempt, without the answers. [Extra tasks](#extra-tasks) add to the number on the tile.

Use **Quick** to check that a connection works, and a larger size to follow a model over time. With enough questions, a comparison also shows a range of uncertainty. With **Mixed** difficulty, **Standard** can give it for the Replay questions and **Thorough** also for the Fresh ones. **Quick** gives none. See [How sure a comparison is](#how-sure-a-comparison-is).

Choose before your first snapshot. A [recheck](#recheck) keeps the size and the Replay questions, so the two can be compared.

**Your own** asks your own questions instead. The tile opens a list:

- Every benchmark in [your library](#your-library), with its version and number of questions. If two would look the same, each one also says what only it has, such as its author or its terms. Choose one to use it.
- **Write a new benchmark** leads to the Benchmarks page. See [New benchmark](#new-benchmark).
- **Choose a file…** takes a benchmark file from any folder. Its name ends in `.modelshot-pack`. This does not add it to your library.

The tile then shows the name and the number of questions, and a line below says **Choose a built-in size to stop using it.** If its questions come in several versions, the line says that too. See [Several versions of a question](#several-versions-of-a-question). [Extra tasks](#extra-tasks), [Difficulty](#difficulty) and [Save defaults](#save-defaults) are for built-in sizes only and disappear. **Review questions** in the form shows every question of the file, for every provider.

Modelshot reads the file when you choose it. If you change the file afterwards, choose it again.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Quick | A built-in size or your own benchmark | Only a built-in size | Yes |

In the terminal, use `modelshot snapshot --preset quick`, `standard` or `thorough`. `--pack NAME` uses a benchmark of your own.

### Advanced settings

The settings behind this line have good defaults, so a first snapshot needs none of them. Open it to add longer tasks, ask each question more than once, or change what is sent with every question.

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

Adds longer tasks to a built-in benchmark. Each one adds two questions, one that repeats in every recheck and one that is different each time.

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

Sets how hard the questions of a built-in benchmark are, from 1 to 3. Higher levels use longer lists, more rules and longer documents.

- **Mixed** takes the three levels in turn. **Quick** then has two questions of each level among the repeated ones and two among the others. Keep it if you have no reason for another.
- **1** is short. All questions of **Quick** together are about 1,400 tokens long.
- **2** is in between, with about 5,900 tokens.
- **3** contains long texts to search. All questions of **Quick** together are about 26,000 tokens long, and one alone can have 12,000. That takes more time, costs more with a paid provider, and has to fit into what your model can read at once.

Choose a fixed level if a model solves everything at **Mixed**, or almost nothing. A score that is always 100% or 0% cannot show a change.

The levels are steps in how the questions are built. Nobody has measured how hard they are for people or models. Level 3 is not three times as hard as level 1.

A [recheck](#recheck) keeps the difficulty. Snapshots with different ones cannot be compared.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Mixed | Mixed, 1, 2 or 3 | No | Yes |

In the terminal, use `modelshot snapshot --difficulty 2`.

### Attempts per task

How many times the model answers each question in one run. Several attempts show whether it gives the same answer every time.

A model can answer the same question differently twice. With one attempt you cannot tell a stable mistake from an unlucky one. With several, the score of a question is the average of its graded attempts, and the results show the range within a task. See [Scores by skill](#scores-by-skill).

The number multiplies the requests, the time and the possible cost. **Quick** with 3 attempts sends 36 requests instead of 12. The panel then says **3 attempts per question, 36 in total.**

Each attempt is a separate request. The model does not see its earlier answers.

One attempt is enough for a first look. It is also the only setting with which a comparison shows the exact test. A recheck keeps the number, because snapshots with different numbers cannot be compared.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| 1 | 1 to 10 | Yes | Yes |

In the terminal, use `modelshot snapshot --repeats 3`.

### Seed

A number that decides which questions are generated. The same number gives the same questions again, and another number gives different ones.

Leave the field empty. It then shows **Automatic**, and the current date and time become the seed.

Type a number if someone else should get your exact questions, or if you want to test two models on the same ones. For example, `42` always gives the same questions with the same size, extra tasks and difficulty, as long as the version of the question generator is the same.

The seed never reaches the model, and it does not make the answers repeat.

On a recheck the field is called **Fresh seed**. It chooses only the Fresh questions, because the Replay questions stay as they are. If your number would repeat an earlier question, Modelshot takes another one. A message that starts with **Fresh seed** names your number and the one that was used.

A benchmark of your own whose questions have only one version has no seed. The snapshot shows its seeds under [Model and configuration](#model-and-configuration).

If the text cannot be used, the field gets a red outline and the panel shows **Seed must be a whole number from 0 to 18446744073709551615.** Correct the number or empty the field.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Automatic | Empty, or a whole number from 0 to 18446744073709551615 | No | Yes |

In the terminal, use `modelshot snapshot --seed 42`.

### Settings profiles

A profile keeps a set of limits and generation settings under a name. With one choice you ask any model with the same settings again, without entering each value by hand.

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

**Manage…** opens the window **Settings profiles**. You also reach it from the [search](#find-anything). **New profile** starts one with empty fields. Select a profile to see its values. **Use this profile** puts them into the form, and **Edit**, **Duplicate** and **Delete** do what they say. **Undo** brings a deleted profile back until you do something else or close the window. If you edit a profile that is in use, the form follows.

You can keep up to 200 profiles. They are in the file `saved.json` in your [data folder](#data-folder), as readable text. The command line uses the same ones. [Save defaults](#save-defaults) does not remember which profile you used. **Simulation** and **Manual import** send no requests, so a profile changes nothing there.

In the terminal, `modelshot saved profile list` shows them, and `modelshot snapshot --saved-profile NAME` uses one.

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

Leave out any path such as `/v1` and the slash at the end. Modelshot adds the rest. An address on another computer or on the internet is refused, and so is `https`. A message that starts with **The server address must be http://** then shows an example of a right one.

To check the address, choose **Load models**. If a list appears, the server answers. See [Models of a provider](#models-of-a-provider).

The address belongs to its provider. If you choose another provider, it leaves the form and comes back when you return.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| The usual address | An address on this computer | Yes | Only if you type one |

In the terminal, use `modelshot snapshot --endpoint URL`.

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

In the terminal, use `modelshot snapshot --max-output-tokens 2048`.

### Retries

How many times Modelshot may ask the same question again after a temporary failure. It never repeats a question because the answer was wrong.

A retry follows a lost connection, a timeout, a reply that says you sent too many requests, or an error inside the server. The first one waits half a second, the second one second and the third two seconds. If the provider asks for a longer pause, Modelshot waits that long. A pause of more than 30 seconds, or longer than your [timeout](#timeout), ends the run instead.

Use 1 or 2 for a connection or provider that fails now and then. Keep 0 if you prefer a missing answer to a second request. The result shows how many retries were used.

> A failed request can still be billed, and so can each retry.

Retries also count toward [Max requests](#max-requests).

After three identical failures in a row, across all questions, the run stops, and the rest are listed as **Not sent**. Retries count too. An invalid, refused or cut off reply does not count. With 2 or 3 retries, one question that keeps failing in the same way ends the run.

A value in [Stop after reported USD](#stop-after-reported-usd) turns retries off.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| 0 | 0 to 3 | No | Yes |

In the terminal, use `modelshot snapshot --retries 2`.

### Timeout

How many seconds Modelshot waits for one answer. An answer that takes longer is lost and counts as missing, not as wrong.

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

Controls how much a model varies its words. Low values make the answers to the same question more alike, and high values make them more varied.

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

Limits a model to its more likely words. A low value removes unusual words, and 1 allows all of them.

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

Tells some models how long to think before they answer. More effort can solve harder questions, but it takes longer and usually uses more paid tokens.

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

An instruction that the model receives before every question, such as a role or a rule. It lets you test a model the way you use it in your own work.

Leave it empty for a plain test of the model. Fill it in if your application always sends the same instruction and you want to know how the model does with it.

An instruction can lower the scores without any fault of the model. The questions ask for exact forms, such as only a number. If your text says "always explain your answer", correct answers can miss the required form.

The text goes out with every question and adds to the input tokens each time. An instruction of 400 letters adds about 100 tokens to every request.

> The full text is stored in every snapshot, readable for anyone who gets the file. Do not put passwords, keys or private data in it.

The review page shows it again under **System prompt included**.

A system prompt goes only to the provider for which you typed it. If you choose another provider, the text leaves the form, and a line says, for example, **The system prompt was for Anthropic. OpenAI does not get it.** Choose **Send it here too** if the other provider may have it. If you return to the first provider, the text is there again.

To keep a system prompt for later runs, include it in a [settings profile](#settings-profiles).

A text that is too long shows **System prompt exceeds 16 KiB.**

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Empty | Up to 16 KiB, about 16,000 letters | No | Yes |

In the terminal, use `modelshot snapshot --system TEXT`, or `--system-file FILE` for a longer one.

### Save defaults

Remembers the main choices of this form, so that a new snapshot starts with them the next time you open Modelshot. It never saves keys or permissions.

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

Below it stands every question with its name, such as `replay-001`, its skill and its full text. **Show the whole text**, or a button that names the number of lines, opens a long one, and **Show less** closes it. What you see is exactly what will be asked. Changing the form can change the questions. The expected answers are not shown.

For a schedule the list is called **Benchmark details**. It says **Replay questions repeat. Fresh questions are selected at run time.** With a built-in benchmark it shows only the Replay questions. With your own benchmark it shows every version that a run may ask.

The questions of your own benchmark are the ones in its file. See [Several versions of a question](#several-versions-of-a-question).

In the terminal, `modelshot snapshot --dry-run --show-questions` prints them and sends nothing.

### Where prompts go

Shows who receives your questions, before anything is sent. A prompt is the text sent to a model. The answer depends only on the provider you choose.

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

- **Load models** asks a provider or local server for its list of models. It sends your key to a cloud provider. See [Models of a provider](#models-of-a-provider).
- For **OpenRouter**, Modelshot may ask a second time for the charge of a request.
- For **Ollama**, it asks for the list of installed models before and after a question.
- The [Marketplace](#marketplace-page) loads its public list, and a benchmark when you read or download it there. No key goes with it.
- With an [account in the marketplace](#marketplace-account), what you publish, rate, write or report goes there when you press the button that sends it. A published benchmark is public with all its questions and answers.

In the terminal, add `--dry-run` to `modelshot snapshot` and read the line that starts with `Goes to`. Nothing is sent.

### Code execution

Lets Modelshot run programs that the model wrote, inside a closed container, so that they can be graded. Without it, the programs are saved without a grade.

Only the extra task **Rust submission** asks for such programs. See [Extra tasks](#extra-tasks). The box stands beside the form for **Simulation**, if the benchmark has that task, and always for **Manual import**, because an answer sheet can hold such programs. For the other providers, and for every schedule, it is on the review page if the benchmark has the task.

The box **Run Rust submissions only with verified Docker limits** is empty at every start. It empties again when you leave the page, change a limit or the key, or start a run. It is never saved.

A program written by a model can contain anything, so Modelshot never runs one directly on your computer. It needs Docker, a separate program that runs software in containers, which are closed off from your files. To prepare it:

1. Install Docker on this computer, with Linux containers. A Docker on another computer is refused.
2. Download the one image that Modelshot accepts. An image is the ready-made content of a container. Modelshot never downloads it by itself.
3. Check the result with `modelshot sandbox`. It names the image and then says `Docker prerequisites available`, or `sandbox unavailable` with a list of what it needs.

```sh
digest=996ea1f6b13cbc7c6af06cca5e109a178aadc9717bfcd58ca64240f9bbc15e7c
docker pull rust@sha256:$digest
modelshot sandbox
```

These lines are for a terminal on Linux or macOS. On Windows, type the long number directly after `sha256:`.

Each program gets its own container without network and without access to your files. It may use one processor, 768 MiB of memory, 15 seconds to compile and 3 seconds to run.

- A program that does not compile, or that stops with an error, gets no points.
- A program that takes too long gets no grade. The answer shows **Sandbox deadline exceeded. No correctness score.**
- If the box was empty, the program is saved without a grade. The answer shows **Running code was not allowed for this run, so this program was saved and not run.**
- If Docker was not ready, there is no grade either. The answer shows **No safe sandbox was available, so this program was not run. The diagnostics say what it needs.**

**Tests and diagnostics** below the answer holds the details. If Docker was not ready, it lists what Modelshot needs. For a program that ran, it holds every test. Modelshot then runs the program once more with small inputs, to find a simple example of a mistake. That does not change the score.

Decide before the run. A program that was saved without running cannot be run later. Only a person can still grade it. See [Review an answer](#review-an-answer).

> A container is not a perfect barrier. It shares the core of its system with other programs, and nobody has certified this protection independently. If you are in doubt, leave the box empty.

In the terminal, `modelshot sandbox` says whether programs can run here, and `modelshot snapshot --execute-code` runs them for one snapshot.

### Manual import

For answers you collect yourself, for example from a chat or a program that Modelshot cannot reach. Modelshot writes the questions to a file, you fill in the answers, and it grades them.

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

### Review before sending

The last page before a run. It shows how many requests and tokens the run can use at most. No question leaves this computer until you choose the button on it.

You get here with **Review snapshot** or **Review schedule**. The page appears for cloud providers and local servers, and for every schedule. A single snapshot from a simulation starts without it, and so does [Manual import](#manual-import). The note **No question has been sent yet** stands at the top. **Back** returns to the form with everything you entered.

Below the model and its provider stand three amounts. This is what they say for **Quick**:

- **12 requests at most** is the number of questions times the attempts. Each retry you allow adds the same number again, so with 1 retry it is 24. [Max requests](#max-requests) can lower it.
- **6,144 output tokens at most** is that number multiplied by the [output token cap](#output-token-cap). Most answers are much shorter.
- **input tokens** is an estimate of what is sent, with your system prompt and all possible retries. It counts four bytes of text, about four English letters, as one token. The real number can differ, above all for code and for other languages. A request limit does not lower this number.

A schedule shows the number of runs, the requests of all runs together, and the output tokens of one run. The estimated input of one run is under **Request details and questions**. A simulated schedule shows **0 requests**, because nothing is sent.

Modelshot shows no price, because it does not know the prices of a provider. For a rough estimate of the most it can cost, look up the prices for input and for output there. Multiply each token amount by its own price and add the two. For a schedule, multiply the sum by the number of runs.

The rest of the page:

- **Destination** is the address of a local server.
- **Limits** holds [Max requests](#max-requests) and, for OpenRouter, [Stop after reported USD](#stop-after-reported-usd). You can change both here.
- **System prompt included** shows your instruction in full. The line is there only if you wrote one.
- **Request details and questions** shows the settings and every question. See [Request details](#request-details).

The panel beside it depends on the provider:

- **Authorize** is for cloud providers. It asks for your key and your consent. See [Authorize a run](#authorize-a-run).
- **Ready** is for local servers and simulations. It says where the questions go. For a local server it also says **Exact spending unavailable.** Modelshot cannot see whether that server passes the questions on to a paid service.
- **Code execution** appears if the benchmark contains programs. See [Code execution](#code-execution).

**Capture snapshot** starts the run, and **Start schedule** starts a schedule. If a red box explains a problem, the panel says **Fix the problem beside this panel to continue.** Correct the limit on this page, or choose **Back** and correct the form.

In the terminal, add `--dry-run` to `modelshot snapshot`, `modelshot recheck` or `modelshot watch`. It prints the review and sends nothing.

### Max requests

The largest number of requests that one run may send. The run ends when it is reached. It does not limit money, because each request can cost a different amount.

The field stands on the review page, under **Limits**. Leave it empty to ask every question. It then shows **Full plan**.

Type a small number for a first test. With `2`, Modelshot sends two requests, and you learn whether the key, the model and the settings work. The other questions are listed as **Over the limit**, and the snapshot gets the tag **Partial**.

If the number is too small for the whole plan, a red box says how far it reaches, for example **PARTIAL · At most 2/12 tasks (2 Replay + 0 Fresh), 2/12 attempts. Retries consume requests. A request cap does not cap cost.** You can still start. The Replay questions, which every recheck repeats, are asked first.

Every [retry](#retries) counts as a request, so a run can also reach the limit without that box. In a schedule the number applies to each run and not to all runs together.

A recheck and a schedule start with the number of the snapshot they repeat. So empty the field after a test. A [settings profile](#settings-profiles) can hold the number too. A change on the review page clears your consent.

A wrong entry shows **Maximum requests must be a positive whole number.** or **Max requests must be at least 1.**

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Empty, the full plan | A whole number from 1 | No | Yes |

In the terminal, use `modelshot snapshot --max-requests 20`.

### Stop after reported USD

Ends a run once the charges that OpenRouter reports reach this amount in US dollars. The last request can go above it, so it is a stop and not a guaranteed limit.

The field stands on the review page, under **Limits**. It exists only for **OpenRouter**, because no other provider reports a charge for each request.

Modelshot adds up the charges after each answer. With `0.50` it stops before the next question once 0.50 USD or more was reported. The remaining questions are listed as **Over the limit**.

The run also stops if a charge is missing, or if OpenRouter says that another account of yours pays a part. Modelshot does not guess an amount. A request that failed has no charge, so a single failure ends the run. A higher amount does not help then.

An amount here turns [retries](#retries) off.

In a schedule the amount covers all runs together, and the page says **The USD threshold applies to the whole schedule.** Each run starts with what the runs before it left over.

A recheck starts with the amount of the snapshot it repeats. If that one came from a schedule, this is the balance that its run started with, which can be very small. The page then says **This amount comes from the baseline. In a schedule that is the balance left for its last run.** Check the amount before you start.

> For a firm limit, set one in your account at the provider as well.

Write cents with a point or a comma, as in `0.05`. An amount such as `1,500` is refused, because it could mean two things. A wrong entry shows **Stop threshold must be a positive USD amount, such as 0.05.** or **Stop-at must be greater than zero USD.** A change clears your consent.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Empty, no stop | More than 0, with up to 18 decimals | No | Yes, as **Budget** |

In the terminal, use `modelshot snapshot --stop-at 0.50`.

### Request details

Lists the settings and limits that go with the requests, and every question. Read it to be sure that the run uses what you meant.

Open the line **Request details and questions** on the review page:

- **Input** is the estimated size of everything that can be sent, in tokens, with your system prompt and all possible retries. Before wrappers means that the small additions of a provider around each question are not counted.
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

Your consent to send the questions to a cloud provider and to pay for the answers. Modelshot asks for it before every run or schedule and never remembers it.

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

### A run in progress

Shows how far a run is while the model answers. You can stop it at any time and keep every answer that has already arrived.

The page shows the provider, the model, one cell for each answer, **Answer 5 of 12** and the time so far. Questions go out one at a time. The sidebar and the shortcuts wait until the run ends, except **Manual** and F1, which open this manual beside the run. You can minimize the window.

**Stop after request** ends the run. A request that is under way may still finish, and its answer is saved. With a cloud provider it can cost money. If Modelshot is waiting before another try, the wait ends at once and nothing more is sent. The questions that were not asked get the status **Cancelled**, and you read **Stopped. The answers that arrived are saved in this snapshot.** If none arrived, it says **Stopped before an answer arrived. The snapshot lists every question as unanswered.**

If you close the window, Modelshot asks first. **Close** then stops the run like this button, ends an active schedule as well, and closes the window once the answers are saved. See [Closing Modelshot](#closing-modelshot).

A run also ends early by itself:

- after three equal failures in a row, if they are **Timeout**, **Rate limited**, **Transport error** or **Provider error**. Each retry counts as well.
- when the provider rejects the key, or a reply contains it
- when the provider asks for a pause of more than 30 seconds, or longer than your timeout
- at the limit from [Max requests](#max-requests) or [Stop after reported USD](#stop-after-reported-usd)

In each case the snapshot is saved, and every question without an answer has a status that says why. See [Response statuses](#response-statuses).

When the run ends, its result opens. After a recheck, the comparison with the earlier snapshot opens. If no answer arrived in full, a red message says **No answer could be graded.** with the reason, for example **The provider did not accept the API key (HTTP 401).** It ends with **The evidence is saved in Snapshots.** If some answers arrived before Modelshot gave up, it starts with **The run ended early.** instead and says how many questions were not sent. See [Requests fail](#requests-fail).

With a cloud provider or a local server, each answer is written to a file at once. If the computer loses power, or the snapshot cannot be saved at the end, you can recover the answers up to that point. See [Interrupted, damaged and duplicate files](#interrupted-damaged-and-duplicate-files).

A run of a schedule works in the background instead. See [Active schedule](#active-schedule).

In the terminal, each answer prints a line, and Ctrl and C ends the run after the request in progress.

## Repeat and schedule

### Recheck

Asks the questions of an earlier snapshot again and compares the answers. This is how you find out whether a model still answers as it did before.

1. Open a snapshot and choose **Recheck** at the top.
2. Check **Model to ask**. Usually you leave it as it is.
3. Choose **Review snapshot** and go on as with a new snapshot. A cloud provider needs your key and your consent again. A simulation starts at once with **Capture snapshot**.
4. When the run ends, the comparison opens. See [Compare two snapshots](#compare-two-snapshots).

The [Replay questions](#words-used-in-the-app) are repeated word for word. The Fresh questions are new, and none of them was in the snapshot you repeat. A benchmark with fixed questions repeats all of them.

What the page **Recheck snapshot** shows:

- **Questions to repeat** names the snapshot, with its time and the tags **Partial** and **Simulated**.
- **Model to ask** says **The same model as the baseline.** or **Not the model of the baseline. The result will compare two models.** The baseline is the snapshot you repeat. The line also says if you left out its system prompt.
- **Change model** lets you ask another model the same questions. For a cloud provider, the field **API key** stands below it. If you choose another provider, the model name, the [server address](#server-address) and the [system prompt](#system-prompt) of the earlier snapshot do not go along. To use the prompt with the other provider as well, choose **Send it here too**.
- **Advanced settings** starts with the settings of the earlier snapshot, including its system prompt. Leave everything as it is if you want to see changes in the model and not in the settings. **Fresh seed** chooses the new questions. See [Seed](#seed).

The limits of the earlier snapshot return on the [review page](#review-before-sending), including a small [Max requests](#max-requests) from a test. You cannot change the benchmark, the extra tasks, the difficulty or the number of attempts. The two snapshots could not be compared then.

Your baseline changes when the run ends. The snapshot you repeated is then pinned as the [baseline](#baseline), also if you stopped the run early or no answer arrived in full. An example or a file from another folder takes that place only until you close Modelshot. If you leave this page before the run, with **Start new instead** or by opening another page, your earlier baseline comes back. Your own form for a new snapshot is as you left it.

If you choose **Recheck** in a comparison, it repeats the **Latest** snapshot. To measure against the same baseline each time, open that snapshot and recheck it there.

**A simulation cannot be compared with a real run.** appears if you mix the two. You can still run it, but you get no comparison.

A snapshot from [Manual import](#manual-import) gives you a new answer sheet instead of a run. Files from the first version of Modelshot have no **Recheck**.

One recheck with a lower score is not proof that the model changed. See [Before you conclude](#before-you-conclude).

In the terminal, `modelshot recheck SNAPSHOT` repeats one. `latest` and `baseline` are names too.

### Schedule

Repeats one snapshot at fixed intervals, for example once a day for a week. It works only while Modelshot stays open.

A schedule is useful for a model that you depend on, because a change shows up without you having to remember. Open **Schedule** in the sidebar, or press Ctrl and 3.

If no baseline is set, the page asks **Which snapshot should it repeat?** Choose one from the list. It holds your 12 newest snapshots, and your choice is pinned as the [baseline](#baseline). For an older one, pin it on the [Snapshots page](#snapshots-page) first. **Choose a file…** takes a snapshot from another folder, which stays the baseline until you close Modelshot. The same question appears if the pinned snapshot comes from the first version of Modelshot, because it cannot be repeated. Without any saved snapshot you read **Take a snapshot first**.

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

> A schedule does not survive closing the application. Modelshot installs nothing that runs in the background, does not start by itself and does not keep the computer awake. Turn off automatic sleep if a run has to be on time.

If a schedule ended while you were on another page, this page tells you how, until you close the message or start another one. See [Active schedule](#active-schedule).

For repeats without the window, the command line has a similar command. See [Capture and repeat commands](#capture-and-repeat-commands).

In the terminal, `modelshot watch SNAPSHOT --every 6h` keeps the schedule as long as the command runs.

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

If a run takes longer than the interval, the missed times are skipped and not made up for. The next run starts at the next regular time. Two runs never overlap.

While the computer sleeps, no run starts. If one was due in that time, it starts about half a minute after the computer wakes up. The others that were missed are skipped, and later runs keep their usual time. A run that was due while another one was under way is skipped, also when the computer slept in that time. The page [Schedule](#active-schedule) shows when the next one starts.

A wrong entry shows **Enter an interval between 1 second and 365 days, such as 30m.** The button stays gray, and the line below it says **Correct the interval to continue.**

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| `24h` | 1 second to 365 days | No | No |

In the terminal, use `modelshot watch SNAPSHOT --every 6h`, with `s`, `m`, `h`, `d` or `w` after the number.

### Number of runs

How many times the schedule takes a snapshot before it ends. All of them together decide the largest number of requests you can be charged for.

The option is called **Runs**. The first run counts, also with **Start now**. The panel draws a dot for each run, up to 12, and a number such as **+18** for the rest.

With **Every** on **Day** and 7 runs, the schedule lasts a week. With **Quick**, that is 7 times 12, so 84 requests at most without retries. The review page shows this total before you start.

Every schedule has an end. To go on after the last run, start another one.

A few runs already help you. They show how much the score moves while nothing has changed. Without that, you cannot judge a later drop.

After the last run you read **The schedule is complete. Its 7 runs are saved in Snapshots.** This does not say that every answer was graded. Look for the tag **Partial** in the list there.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| 7 | 1 to 100,000 | No | No |

In the terminal, use `modelshot watch SNAPSHOT --every 6h --runs 7`.

### First run

Decides whether the schedule begins at once or waits for one interval. The first run counts toward the number of runs either way.

- With **Start now** ticked, the first run begins as soon as you choose **Start schedule**. Use it if the baseline is old, or to see at once whether the connection works.
- Without it, the first run begins after one interval. With **Every** on **Day**, that is the same time tomorrow. Use it if you took the baseline a moment ago.

The panel shows the effect. With 7 runs, one every day, it says **First run now, last one in 6 days.** or **First run in 1 day, last one in 7 days.**

You cannot type a time of day. To run every morning at nine, start the schedule at nine.

| Default | Allowed | Kept by Save defaults | Recorded in the snapshot |
| --- | --- | --- | --- |
| Off | On or off | No | No |

In the terminal, `modelshot watch SNAPSHOT --every 6h --start-now` begins at once.

### Active schedule

Shows when the next scheduled run starts and how many have started. You can work on any other page in the meantime, as long as Modelshot stays open.

While a schedule is set, the page **Schedule** has the tag **Running** and shows:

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

If you close Modelshot, it asks **Close Modelshot?** and says what ends, such as the number of runs that are left. **Keep it open** goes back, and **Close** ends the schedule. If a run is under way, the window stays open until the answers that arrived are saved, and then closes by itself. See [Closing Modelshot](#closing-modelshot). A minimized window does no harm.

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

## Read the results

### Results page

Shows the scores of one snapshot, or of two side by side, and leads to every single answer. Start here to see what a run found.

A [snapshot](#words-used-in-the-app) is the saved record of one run. This page opens when a run you started ends, or when you open a snapshot. If it says **No snapshot is open**, choose **Show snapshots** and pick one.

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

The first line of **Overview** is the finding, for example **3 of 12 answers fell below full credit** or **All 12 answers earned full credit**. Full credit means every point. The line counts only answers that have a grade. **No answer has a score yet** means that nothing is graded. **2 answers wait for your judgment** means that written answers need a [review](#review-an-answer). The button beside the line, such as **Read 3 answers**, **See 2 ungraded answers** or **Judge 2 answers**, opens those to read first.

Below stand the two scores, [Replay](#replay-score) and [Fresh](#fresh-score), then **This run** and the [answer map](#answer-map).

**This run** names the **Benchmark**, the number of **Questions** and the **Spending**. Simulated runs say **None, simulated**. Only OpenRouter reports what a request cost. With any other provider you read **Exact spending unavailable**. For a cloud provider this does not mean that the run was free, so look at your account there.

In a comparison, [How sure is this?](#how-sure-a-comparison-is) stands in place of **This run**, and the page adds [Before you conclude](#before-you-conclude). **Recheck** and the bookmark then use the latest snapshot.

A snapshot from the first version of Modelshot has no tabs. It shows its answers and its **Record** on one page. You can read and export it, but not recheck it.

In the terminal, `modelshot inspect SNAPSHOT` shows one snapshot and `modelshot compare BASELINE LATEST` two.

### Compare two snapshots

Shows which answers changed between two snapshots of the same benchmark. One is the baseline, which is the earlier reference, and the other is the latest.

The surest way is a [recheck](#recheck). It repeats the Replay questions word for word and adds new Fresh ones. The comparison opens when the run ends. If no answer arrived in full, you see the new snapshot alone.

To compare snapshots you already have:

1. Choose **Compare** on the [Snapshots page](#snapshots-page), or the **Compare** switch on an open result.
2. Under **Baseline**, open the list and pick the earlier snapshot. This also pins it as the baseline.
3. Under **Latest**, pick the later one.

Each list starts with the newest snapshot. A row gives the model, the benchmark and the time, because only two runs of the same questions can be compared. A field reads **Select a saved snapshot** while nothing is chosen, and an empty list says **No saved snapshots yet.** Once there is a baseline, the sign **Compare with the baseline** on any other row of the Snapshots page opens the pair at once.

To change either snapshot later, choose the title of the comparison, which has a small arrow beside the model name. Both lists open under it. They close after your choice, or when you click somewhere else.

The folder buttons, **Choose baseline file…** and **Choose latest file…**, open a file from another place. As a baseline it stays pinned only until you close the application.

The first line of the comparison counts the repeated questions, for example **2 of 6 Replay questions scored lower**. If any question scored lower, this line names those, even when others scored higher. The next line gives the rest. It also says how many answers are left out, because they wait for your [judgment](#review-an-answer), lost their grade or were graded in another way than before. The button opens the changed answers. **No comparable Replay scores** means that no repeated question was graded the same way in both.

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

The average score on the questions that every recheck repeats word for word. It is the score to compare over time, because each answer has an earlier answer to the identical question.

The score is made like this:

- An answer earns a share of its points. With 3 of 4 points it earns 75%.
- A question asked several times earns the average of its graded attempts.
- The score is the average of all questions that have a grade. Every question counts the same.

If a run is incomplete, the count comes first and the score second. You read **4/6 graded** in large type, and below it in amber **100.0% on the graded answers**. The bar then covers only the share of the answers with a grade, and a dashed line stands for the rest. So nobody takes a score on four answers for the score of six. **No score without a graded answer** means that there is nothing to average. See [Graded coverage](#graded-coverage).

In a comparison of two complete runs you also see:

- the change in percentage points, written **pp**, with a plus or a minus sign. From 100.0% to 64.0% it is minus 36.0 pp.
- a sign: an arrow down for lower, an arrow up for higher, an equals sign for no change
- the earlier score, such as **Was 100.0%**, and a bar from 0 to 100% with a mark at that score. The part that was lost is tinted red, and a gained part is green.

If one of the two runs has gaps, the change itself stands in large type. Below it you read the score before and after, and on how many questions both rest, such as **on the 5 questions graded in both runs**. Every question that only one run has graded is left out. If each run alone has another score, **Every graded answer:** shows it. For the comparison, trust the first pair.

An answer that was graded by another method than before, for example by a person instead of the automatic check, is left out in the same way. If nothing else is missing, the line then ends with **graded the same way in both runs**.

A small benchmark moves in big steps. With six Replay questions, one lost question is about 17 points. Read [How sure a comparison is](#how-sure-a-comparison-is) before you trust a difference.

In the terminal, `modelshot inspect SNAPSHOT` and `modelshot compare BASELINE LATEST` print it, each time with the number of graded answers.

### Fresh score

The average score on new questions of the same kind, chosen anew for each run. It shows whether a result also holds on questions that were not in the earlier snapshot.

Fresh questions follow the same patterns as the repeated ones, with other numbers and words. In a benchmark from a file they are other versions of its problems. The score is made and shown like the [Replay score](#replay-score), also when answers are missing.

Read the two scores together. If both fall, the drop is not limited to the repeated questions. If only one falls, the cause may lie in a few particular questions, so read those answers first.

The Fresh questions of two runs are normally different, so no answer has a partner to compare with. A comparison works with groups of the same category, skill and level instead, and gives larger groups more weight. It leaves out a group that has no graded answer on one side, or that was graded by different methods. If groups are left out, you read **on the skills graded in both runs**. If none is left, a dash stands there with **No skill is graded in both runs**.

What to expect:

- There is no exact test for Fresh, and the range of uncertainty is often missing. It needs at least 12 graded questions on each side and two in each group. **Quick** never has that many, and **Standard** only with one fixed [level](#difficulty). A graded [extra task](#extra-tasks) removes the range in every size, because it is a group of one.
- If the two snapshots happen to share some Fresh questions, the values describe the runs and nothing more.
- A benchmark with fixed questions has no Fresh questions, so this score is absent.

Without extra tasks, **Quick** has 6 Fresh questions, **Standard** has 25 and **Thorough** has 50. See [Benchmark size](#benchmark-size).

In the terminal, it stands below the Replay score. `modelshot compare BASELINE LATEST --fresh` also shows the new answers.

### Graded coverage

How many of the planned answers have a grade. Answers without one are left out of the score and never count as wrong, so a high score with low coverage can mislead you.

The text beside each score reads like this:

| Text | Meaning |
| --- | --- |
| **25/25 graded** | Every planned answer has a grade. |
| **25/25 graded, 1 format-only miss** | One of them has the right content in the wrong form. |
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

### How sure a comparison is

Shows how often chance alone would split the repeated questions this unevenly between lost and gained. Even a very small number does not prove that the model changed.

Answers vary by chance, even when nothing changed. **How sure is this?** stands with the scores of a comparison and covers Replay only.

The exact test works like coin tosses, and its result is called p or p-value. It takes every answer that moved between full credit and less, and tosses a fair coin for each one: lost or gained. How often is the split at least this uneven, in either direction? For nine lost and none gained you read **0.39% of the time (p = 0.0039).** For two lost and none gained it is 50%. The dot on the scale is p.

| Verdict | Meaning |
| --- | --- |
| **Unlikely if nothing changed** | p is 5% or less, left of the dashed **5% threshold**. |
| **Inconclusive** | Chance alone does this too often to rule it out. |
| **Nothing to test** | No answer moved between full credit and less. |
| **No exact test** | The questions were asked several times each, or none was graded the same way in both runs. |

The smallest splits that pass are 6 to 0, 8 to 1 and 10 to 2. With six Replay questions, all six would have to move the same way. Take **Standard** or **Thorough** if smaller changes matter to you.

The **Exploratory 95% interval** shows how far the average change depends on which questions were asked. Modelshot picks the same number of questions at random 4,000 times, so some occur twice and some not at all. The interval holds the middle 95% of the changes it finds. If all of it lies below zero, nearly all picks show a drop. If it includes zero, the direction is open. **No 95% interval** gives the reason: fewer than 12 compared questions, or changes that hardly vary.

After **Unlikely if nothing changed** you may say that chance alone would rarely give this split. You may not conclude:

- That the model was changed. Settings, a busy service or the route of a request can move answers too.
- That p is the chance that nothing changed.
- That the change is large, or that it will last.

**Inconclusive** does not mean that nothing changed. The benchmark may be too small to show it.

Questions of one kind can fail together, so the result can look more certain than it is. And if you compare often, up to one in 20 comparisons passes the line although nothing changed.

The test ignores moves between partial scores, such as 75% to 50%. The interval counts them, so the two can disagree.

In the terminal, `modelshot compare BASELINE LATEST` prints the same verdict with p and the counts behind it.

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
| **Ungraded** | Dashed amber outline, dash | No score. It does not count as wrong. A written answer that waits for your [judgment](#review-an-answer) looks like this too, also if the baseline had a grade. |
| **Unchanged score** | Gray, equals sign | Stands beside a score, never in the map. |

With many answers the signs shrink and lose their icons. Then a triangle pointing down scored lower, one pointing up scored higher, a filled circle lost its grade and a ring is newly graded. A pale square has full credit, and one with an outline is below it. An outline with a line inside is format-only, and a dashed one is ungraded.

The line above the map explains the signs that occur and counts them, for example **2 scored lower** or **2 lost their grade**. Format-only is called **right content, wrong format** there.

Rest the pointer on a sign to read the question ID, the skill and the score. Choose it to read the answer. With the keyboard, press Tab until a sign in the map is outlined, move with the arrow keys and press Enter.

In a comparison:

- A Replay answer with the same score as before has a pale or outlined sign, which shows that score. It still counts as changed if the grading method is another one.
- The Fresh column shows the **latest run** only. A Fresh sign opens under **This snapshot**, because it has no earlier answer.
- The map counts answers, while the first line of the page counts questions. The numbers differ when questions have several attempts, or when an answer was graded by another method than before.

In the terminal, `modelshot inspect SNAPSHOT --list` prints one line for each answer.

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

In the terminal, `modelshot compare BASELINE LATEST` prints the same warnings.

### Answers

The list of answers at the left, with the one you are reading at the right. Filters and a search shorten the list, and the arrow keys take you from answer to answer.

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

Each row shows the sign, the skill, the score or **No grade**, and the question ID. The ID is followed by the attempt, such as **attempt 2** or **2/3** in a narrow list, if questions were asked several times. A small note says what is special: the old score, such as **was 100.0%**, **Newly ungraded**, **Newly graded**, **Grading method changed**, **Format-only**, **To judge**, **Ungraded** or a [response status](#response-statuses). **To judge** marks a written answer that waits for your [review](#review-an-answer).

To move through the list:

- Press the down arrow or J for the next answer, and the up arrow or K for the previous one. While you type in the search field, only the arrows do this.
- Or use the two arrow buttons above the evidence, **Next answer** and **Previous answer**. **3 of 12** beside them is your place in the list.

Drag the line between the list and the evidence to give one of them more room. Modelshot remembers the width. A double click on the line restores the first one. With the keyboard, press Tab until the line is marked, then the left or right arrow.

In the terminal, `modelshot inspect SNAPSHOT --list` lists them, with `--only below` or `--only ungraded` for a part. `modelshot compare BASELINE LATEST --only changed` shows the ones that changed.

### Evidence for one answer

The question, the expected answer, what the model wrote and the reason for every lost point. Read this before you trust a score, because it shows what the number is made of.

The first lines name the skill, the category, the question ID and, if there are several, the attempt. Below them:

- **Question** is the text that the model was asked.
- **Expected answer** is the known right answer. The model never received it. Gray text below explains it.
- **Model response** is what came back, exactly as recorded. Signs that the model used for bold text, headings or code are shown as plain signs and not turned into a layout. A long line continues on the next one if the window is too narrow. **Empty text** means that it had no characters.
- **Why this score** lists each rule with its points, such as **1/1 Exact answer**. For a lost point it also shows what was expected and what was found.

You can select any part of these texts, and a button on each copies all of it. A text of more than 24 lines or about 3,200 letters is shortened until you choose **Show all 40 lines** or **Show the whole text**. **Show less** folds it again.

Beside **Why this score** stands who graded: **Automatic check**, **Human review** or **AI judge**. See [How answers are graded](#how-answers-are-graded).

In a comparison, **Before** and **After** stand side by side with their scores, or one below the other if there is little room. Lines that differ are tinted and have a bar at the left, and the words that differ are tinted more strongly. The tint does not affect the score. If nothing differs, you read **Both responses are identical, character by character.** A change that you cannot see has its own line: **The words are identical. Only line breaks differ, such as one at the end.**

If nothing came back, you read **No response** and the [status](#response-statuses). An answer that was cut off or not confirmed is shown, but **No score** says that it is left out. For a complete answer, **No score** gives one of these reasons:

| Message | Meaning |
| --- | --- |
| **Awaiting a human or AI rubric review.** | A written answer needs a [review](#review-an-answer). |
| **Running code was not allowed for this run, so this program was saved and not run.** | The box for [code execution](#code-execution) was not ticked. |
| **No safe sandbox was available, so this program was not run. The diagnostics say what it needs.** | The protected place for programs, which needs Docker, was not ready. See [Code execution](#code-execution). |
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
| **Invalid response** | The reply had no usable text or was longer than 32 KiB, about 32,000 letters. Or a cloud provider ended it in a way that Modelshot does not know. | Read the text, if there is any. Check the [address](#server-address) of a local server. |

A USD limit also stops the run after a request whose cost was not reported, or was billed to a linked account. Then a higher limit does not help. The message **The run ended early.** says which of the two it was. A linked account is a key of your own that you entered on the page of OpenRouter.

The evidence, **Response metadata** and [Record](#record) use a longer name for four of them: **Skipped by request or spending limit**, **Not sent after earlier failures**, **Credential echo blocked (response discarded)** and **Unknown finish reason (completion unconfirmed)**.

Modelshot gives up after a rejected key, a discarded reply or three equal failures in a row. Only **Timeout**, **Rate limited**, **Transport error** and **Provider error** count as such failures. After **Invalid response**, **Truncated** or **Refused** it goes on with the next question. It also gives up when the provider asks for a wait of more than 30 seconds, or more than your timeout. The remaining questions become **Not sent**, also when the cause was a rate limit.

> A request that failed may still have been billed. This applies to **Timeout** and **Interrupted** above all.

A status in a saved file cannot be changed. Fix the cause, then recheck or take a new snapshot. [Requests fail](#requests-fail) goes through the causes in detail.

In the terminal, `modelshot inspect SNAPSHOT --only ungraded` shows the status of each answer without a grade and the reason that the provider gave.

### How answers are graded

Fixed rules check most answers, so the same answer always gets the same score. Only written answers need a person or another model to judge them.

Each question has one of these rules:

| Rule | Points | What earns them |
| --- | --- | --- |
| **Exact text** | 1 | The same characters as the expected answer. An extra space or word loses the point. |
| **JSON fields** | 1 for the form, 1 per field | Exactly the fields that were asked for, each with the right value. |
| **Short answer** | 1 | The text after “The answer is:” is right. Without these words, the first line has to be the answer. Capitals and some formatting do not matter. |
| **Judged by a person** | 1 per criterion | A person or a judge says that it passed. |
| **Rust program** | 31 | The program runs, and each of 30 test cases is right. |

JSON is a strict way to write named values, such as `{"total": 7}`. The [Public example](#public-example) and some benchmarks of the marketplace use **Short answer**, and so can [your own questions](#how-to-check-the-reply). Rust is a programming language. A program that cannot be built, or that stops with an error, earns nothing. A program that was not run has no grade.

**No score** in place of the points means that there was nothing to grade, or that nobody has judged it yet. Such an answer is left out of the average. See [Graded coverage](#graded-coverage).

In the built-in benchmark, the JSON and policy questions use **JSON fields**, and the others use **Exact text**. The [extra tasks](#extra-tasks) add a repair of code with JSON fields, a written answer and a Rust program. The score of an answer is its points divided by the points available.

An answer can hold the right content and still lose points for its form, for example a right number between code marks. The points stay lost, because the question asked for that form. For **Exact text** and **JSON fields**, a line under **Why this score** keeps the two apart, such as **Content match · Format mismatch**, and gives the reason:

- **match** or **mismatch** after **Content** says whether the substance was right.
- After **Format** it says whether the form was right.
- **unverified** means that this check could not tell.

Modelshot marks an answer as **Format-only** when it can tell that the content is right. It recognizes only simple cases. If the model wrapped a right answer in sentences, the line can say **unverified**, and only you can see it.

A [review](#review-an-answer) takes the place of the automatic grade. The original stays in the file.

In the terminal, `modelshot inspect SNAPSHOT --task ID` shows each rule and its points.

### Review an answer

Judge one answer yourself and record why. Use it for written answers, which have no automatic score, or when you disagree with an automatic grade.

1. Open the snapshot, choose **This snapshot**, then **Answers**, and pick the answer. In a comparison you can also judge an answer that waits. Saving then leaves the comparison and opens the new snapshot.
2. Choose **Judge this answer** if it waits for a grade, or **Review answer** if it already has one. Only answers with the status **Complete** have this button. In a wide window the form shows the response, the question and the expected answer beside it.
3. Type your name or initials under **Reviewer name**.
4. For each criterion choose **Did not pass** or **Passed**. Nothing is selected at first.
5. Write your reason in the field below it, for example the sentence that decided it. It is required, so the field says **Why? Required**.
6. Choose **Save review**.

A written question has its own criteria, worth one point each. Any other question has only one: **Does the answer fully satisfy the task, including its response format?** Your verdict then gives full credit or none.

Saving creates a new snapshot and opens it. You read **Review saved in a new snapshot. The earlier one stays as it was.** The original grade stays with the answer under **Original and review history**. The list keeps its filter and its search. Under **Ungraded** it goes on to the next answer that waits, so you can judge one after the other. Each review makes one more snapshot, and the newest one holds all your reviews.

What you wrote is not lost by accident. Escape closes the form only while it is empty. After that it stays open and says **Save this review, or choose Cancel to discard it.** **Cancel** closes it and discards what you wrote. If you close Modelshot, it asks first.

> Your name and your reasons are saved in the snapshot and appear in full reports.

If something is missing, a message names it: **Enter a reviewer name (up to 256 bytes).**, **Say whether the answer passed criterion 1.** or **Say why for criterion 1 (up to 2048 bytes).** A byte is about one letter.

A comparison pairs only answers that were graded by the same method. If you review an answer in one snapshot, review the same answer in the other. Snapshots with a review are left out of the [score history](#score-history).

In the terminal, `modelshot review SNAPSHOT` lists the answers that wait for you, and `modelshot review SNAPSHOT --task ID` shows one and how to grade it.

### Record

The basic facts of one snapshot: who answered, when, how much was asked and what is known about the cost. It is the first part of the Details tab.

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

**Design** calls questions tasks. In **6 Replay (2/2/2)**, the three numbers are the questions at level 1, 2 and 3. **Fresh N/A · fixed collection** means that the benchmark has no Fresh questions.

**Spending** says **Exact spending unavailable** if nothing was reported. Only OpenRouter reports what a request cost, for example **USD 0.0024 reported by OpenRouter for 2 responses**. The amount can be a partial sum. **total unavailable** means that some attempts had no reported charge, or that a linked account may bill separately. For a simulated run it says **None. Simulated answers are never billed.**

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

In the terminal, `modelshot inspect SNAPSHOT` starts with these facts. `modelshot verify SNAPSHOT` checks the content and the automatic grades.

### Regrade offline

Grades the saved answers again on this computer and compares the result with the saved scores. It sends nothing and costs nothing.

The button is in **Details**, under [Record](#record). Expect this message: **Offline regrade verified every recorded score. No changes to save.** It means that every automatic score follows from the saved answer and the rules.

A new snapshot is saved only if a score changes. This should not happen, because Modelshot makes the same check each time it opens a file and refuses a file with other scores.

Regrading does not:

- ask the model again
- run a saved program again. It uses the output that was recorded.
- change a [review](#review-an-answer) or ask an [AI judge](#ai-judge)

To get a grade for an answer that has none, see [Response statuses](#response-statuses) and [Review an answer](#review-an-answer). Regrading cannot supply it.

The command `modelshot regrade` does the same, but always writes a new file. See [Grading and review commands](#grading-and-review-commands).

In the terminal, use `modelshot regrade SNAPSHOT`.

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

`FILE` is the snapshot, and `replay-007` is the question ID from the list in [Answers](#answers). The judge receives the question, the expected answer, the criteria and the answer. A cloud provider also needs `--allow-remote`. The result is a new snapshot. See [Grading and review commands](#grading-and-review-commands).

> A judge at a cloud provider receives your question and its expected answer, and the provider can bill you for each request.

The verdict is the opinion of another model. It can be wrong, and words in the answer can mislead it. Read some of its reasons yourself. They stand under **Why this score**, marked **AI judge**.

If the reply of the judge cannot be used, the old grade stays and the command ends with an error. The reply is still saved with the answer, under **Unusable judge responses (grade unchanged)**.

In the terminal, `modelshot judge SNAPSHOT --task ID --provider PROVIDER --model MODEL` asks a model. Only the terminal can start it.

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

In the terminal, `modelshot inspect SNAPSHOT --skills` prints this table.

### Model and configuration

What you asked for, what the provider says answered, and the settings sent with every request. Look here when two runs differ and you want to know why.

It is part of the **Details** tab and has two groups.

**What was requested** is what you chose:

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

**What came back** is what the provider said and what Modelshot measured:

| Line | Meaning |
| --- | --- |
| **Model**, **Version**, **Host** | The model that answered, its version and the service that ran it, in the words of the provider. |
| **Fingerprint** | A code some providers send for their current setup. |
| **Local digest** | The checksum of a model file in Ollama. |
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

The scores before and after for every category, with each change drawn on one scale. It shows which kinds of questions a difference comes from.

It is the main part of the **Analysis** tab in a comparison. **Replay, all** and **Fresh, all** cover the whole benchmark, and the categories stand below each.

| Column | Meaning |
| --- | --- |
| **Before**, **After** | The two scores. Small numbers are graded and planned answers, amber if some are missing. |
| **Change** | The difference in percentage points. |
| The chart | A point at the change. A bar shows the 95% interval. In a very narrow window it is left out. |
| **Exact test** | p for Replay. A category also has **Holm** below it. |

**Before** and **After** use only what both runs have graded by the same method. So they can differ from the scores that each snapshot shows alone. A dash means that no question of this group was graded the same way in both.

A point is red for lower, green for higher and gray for no change. A hollow point has no interval. The usual reasons are too few questions, answers that hardly differ, or Fresh questions that were in both runs. Rest the pointer on a row to read the reason.

The exact test and the interval are explained in [How sure a comparison is](#how-sure-a-comparison-is). In statistics the test is called McNemar's exact test. It counts answers that went from full credit to less, or back. A dash means that there is no test. This is so for all of Fresh, and for questions that were asked several times.

With several categories, one of them can pass the 5% line by luck. **Holm** is p after a correction for that, which has the name of its author. It is never smaller than p. For a category, read **Holm**. For **Replay, all**, read p.

An example from a simulated run with **Standard**: **Replay, all** fell by 36.0 pp with p = 0.0039. Programming lost all five of its questions, which gives p = 0.0625 and Holm 0.3125. So the overall drop would be rare by chance, but five questions are too few to be sure about programming alone.

Pick your question before you look. If you search many rows for the largest change, luck alone will often show you one.

In the terminal, `modelshot compare BASELINE LATEST --skills` prints the scores of every skill in both snapshots.

### Limits of a comparison

Lists what can make this comparison misleading, as found in the two files. Each line names something to check before you trust the difference.

It is in the **Analysis** tab under **How to read this**, beside the table or, in a window that is not wide, below it. First you read how many answers were paired, such as **25/25 Replay attempts paired.**, and why an interval is missing. The usual reasons are too few questions, or answers that hardly vary. The advice **Try the thorough preset** means the size **Thorough**. It does not help with graded [extra tasks](#extra-tasks), because each is a Fresh group of one.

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

**Settings that differ** lists each setting with its value in both runs, such as `temperature from unset to 0.2`. A changed setting can explain a changed score. The list leaves out only [Stop after reported USD](#stop-after-reported-usd), which each snapshot shows as **Budget** if it was set. A different system prompt, application version or returned model name is only mentioned, without the values. If the provider reports nothing, Modelshot cannot see a change on its side.

**Fresh operations by design level** closes the list. See [Fresh operations](#fresh-operations).

An empty list does not make a comparison safe. The files do not show everything that can differ, such as how busy the service was.

In the terminal, `modelshot compare BASELINE LATEST --details` lists them.

### Fresh operations

Counts how many new questions of each variety the two runs contained. If the mix differs, the Fresh score can move without any change in the model.

An operation is a variety of one kind of question. The integer questions, for example, ask for an equation, a median or a number of pairs. The list stands at the end of the **Analysis** tab under **Fresh operations by design level**, and reads like this:

- **integer-reasoning L1 / median · 1 to 1**

This means: level 1, one such question in the baseline and one in the latest. **L1** to **L3** are the [levels](#difficulty).

What to do with it:

- Equal numbers are normal. A recheck plans the same varieties and changes only the numbers and words in them.
- Different numbers can occur in snapshots from an older version of Modelshot. Then **Fresh operation counts differ within design levels** also stands among the [limits](#limits-of-a-comparison). Trust the Replay score more in that case.

Equal numbers do not prove that both sets were equally hard. The list covers only the built-in questions that have varieties. It is absent for a benchmark from a file.

In the terminal, `modelshot compare BASELINE LATEST --details` prints these counts too.

### Export a report

Saves a snapshot or a comparison as one web page file that anyone can open in a browser without a network. You choose how much private text goes into it.

1. Open the result and choose **Export report**. The button is missing while two snapshots cannot be compared.
2. Choose **Full evidence** or **Aggregate only**.
3. Open **Selected snapshots** to check what goes in.
4. Choose **Export snapshot HTML…** or **Export comparison HTML…**, then a folder and a name. Both are filled in, so you can also save at once.

The folder is `exports` in your [data folder](#data-folder). The name is the time of the export in UTC, for example `modelshot-2026-12-22T14-05-09.123Z.html`. So every report gets a name of its own, and the names sort by time. You can type another one. `.html` is added if you leave it out.

A confirmation starts with **Saved report to** and names the file. An existing file is never replaced. Type another name in that case.

| Choice | What the file holds |
| --- | --- |
| **Full evidence** | Questions, expected answers, responses, settings, cost and reviews. |
| **Aggregate only** | Scores, coverage, number of answers per status, and the cautions of a comparison. |

**Full evidence** is selected at first.

> A full report contains private prompts, responses, settings and review evidence. Read the file yourself before you send it to anyone.

**Aggregate only** leaves out the model, the cost and all texts. For a benchmark from a file it gives only the totals, without the names of its categories. The scores remain, and someone who knows the benchmark may still recognize the run.

**Include history** is there with **Full evidence** and is off at first. It adds the scores and dates of earlier complete snapshots with the same benchmark, model and settings, but not their answers. The report draws a chart from them. The box is gray with **There is no history to add yet.** if there are fewer than two such snapshots. Reviewed, regraded, recovered and partial snapshots have no history.

The report is one page with **Overview**, **Metrics** and **Evidence**, and a **Print report** button. Under **Evidence** you can search and filter the answers. **Aggregate only** has no such part. The report loads nothing from the internet, but it needs JavaScript, the program part of a web page. Without it, for example in some previews, you see a line that asks you to enable it, and headings without results. Save the file and open it in a browser.

A report is for reading. Modelshot cannot open or recheck it, so keep the snapshot too. For a JSON file, use the command `modelshot export`. See [Export and history commands](#export-and-history-commands).

In the terminal, `modelshot export SNAPSHOT` writes it, and `--redact` leaves only the totals.

### Share an image

Makes an image of a result that you can paste into a post. It shows the scores and how they were measured, and never a question or an answer. Modelshot makes it on your computer and uploads nothing.

1. Open a snapshot or a comparison and choose **Share**. You see the image exactly as others will.
2. Choose **Light** or **Dark**. The image starts like your window.
3. Choose **Copy image** and paste it into your post, or choose **Save image…** to get a PNG file.

**Share** is missing while two snapshots cannot be compared, and for files of the first version. At least one answer needs a grade. A snapshot and its regraded or reviewed copy make no comparison to share, because the model answered only once. For a comparison, open **Compare** first. **This snapshot** shares the open one alone.

> On Linux, paste the image before you close Modelshot. Most systems forget it when the window closes.

Image posts on websites such as Reddit start from a file, so save the image there and upload it. The same helps wherever a pasted image is not accepted. If the system has no clipboard for images, a line says so, and **Save image…** still works. The file name is the time in UTC, and an existing file is never replaced.

**Copy text** copies the same result in words. Put it into the post or a comment as well, because some people cannot see images.

| Part of the image | What it tells |
| --- | --- |
| Sentence at the top | How many answers earned full credit. For a comparison, whether the score changed clearly. It says **No clear difference** when the [exact test](#how-sure-a-comparison-is) finds none, **Same score** when no question gained or lost credit, and **not tested** when each question was asked several times. |
| Score | The average, with the number of graded answers. For one snapshot with ungraded answers it is a range, such as 64 to 100%, because those could be right or wrong. A comparison counts only the answers that both runs graded alike, and says how many, such as **16 of 25 questions graded alike in both runs**. |
| Scale | The change and its 95% interval, for a comparison with at least 12 compared questions whose changes vary. |
| Squares | One for each answer, with the signs of the [answer map](#answer-map). A comparison shows only the repeated questions, and a dashed square is an answer that was left out because the two runs did not grade it alike. |
| Lines at the bottom | The benchmark, for one snapshot the number of questions, the attempts, whether a rule, an AI judge or a person graded, the provider, the settings of the model, the version of Modelshot and the date in UTC. For a comparison, also the scores of the new questions and what else changed between the runs, such as the system prompt or the AI judge. |

Nobody can switch off the number of questions or the certainty, because an image travels without the text around it. Simulated responses always carry the tag **SIMULATED, NO REAL MODEL**. After you review or regrade a snapshot, the date is the one of the new grades and reads **graded** before it.

What stays out: questions, answers, the text of a system prompt, server addresses, folders, seeds and costs. The name of a reviewer or an AI judge stays out too. If a model is named by its file, only the name of the file is shown. The image is in English in every language of Modelshot, like the reports.

**Show the name of the benchmark** is there for a benchmark from a file. It is on for the [public example](#public-example) and for benchmarks of the [marketplace](#find-a-shared-benchmark), if you have opened its list on this computer. It is off for any other, such as one that you wrote or changed, and the image then says **A custom benchmark, name not shown**.

In the terminal, `modelshot share SNAPSHOT` saves the image, `--baseline BASELINE` shows the change, and `--copy` puts it on the clipboard. `--text` prints the words.

## Benchmarks

A benchmark is a list of questions with their right answers. Every snapshot asks one, and asks it again later to show what changed. This chapter shows which benchmarks you have, how to look inside one, and how to bring one in or pass one on.

To write questions of your own, go to [New benchmark](#new-benchmark).

### Benchmarks page

The page that holds every benchmark on this computer: the ones that come with Modelshot, the ones you wrote or saved, and a public example. Nothing here contacts a model or costs money.

Choose **Benchmarks** in the sidebar, or press Ctrl and 2. If you do not know where to begin, find your case here:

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
- **Public example** holds [published questions that come with the application](#public-example).

You can visit other pages and come back. A benchmark that you are reading or writing is still there. To leave one that you are only reading, choose **Back**, or choose **Benchmarks** in the sidebar once more. While you are writing a benchmark, this page shows your draft in place of the lists. **Back** leads out of it, and asks first if something would be lost.

In the terminal, `modelshot benchmark list` shows them.

### Built-in benchmarks

Three ready sets of questions that Modelshot makes on your computer. They let you measure a model without writing anything, and differ only in how many questions they ask.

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

The list of benchmarks you saved on this computer. Choose one to read its questions, use it in a snapshot, change it or share it.

A benchmark gets here in three ways:

- You write one and choose **Save benchmark**. See [Save a benchmark](#save-a-benchmark).
- You open a file or the public example and choose **Add to library**. The message is **Saved to your library.**
- You download one from the [marketplace](#marketplace-page).

Before the first one, the list says **No benchmarks of your own yet**.

A row shows the name, the version, the number of questions and how long ago the file was written. If two would look the same, each row also says what only that one has: its author, or else its terms, or else a mark of the file, which is the start of its SHA-256. The preview has all of it, under **Source and verification** or below the notice about a missing checksum. The newest benchmark stands first. Other versions with the same name follow it, so they stay together. Saving a change never replaces the earlier version. It adds another row.

| Control | What it does |
| --- | --- |
| A row | Reads the file again, checks it and [shows what is inside](#preview-a-benchmark). |
| **Refresh** | Reads the folder again. Use it after you add or remove a file outside the application. |
| **Browse the marketplace** | Opens the [public list](#marketplace-page) of benchmarks that other people share. |

**This file cannot be read** stands in a row if the file is damaged or was changed by hand. Its name in the list is then the name of the file. Choose the row to see the reason, and look it up in [A benchmark is not accepted](#a-benchmark-is-not-accepted).

Each benchmark is one file in the folder `benchmarks` of your [data folder](#data-folder). The page has no button to delete one. Delete the file in that folder, then choose **Refresh**. A `.modelshot-pack` file that you copy into the folder appears in the list the same way.

Every snapshot keeps its own copy of the questions and answers it used. So you can delete a benchmark here and still read, compare and recheck the snapshots made with it.

In the terminal, `modelshot benchmark list` shows it and `modelshot benchmark add FILE` adds a benchmark.

### Import a benchmark

Opens a benchmark file from another person or computer, or a text file with questions from a spreadsheet. You see everything first. Nothing is saved, sent or run.

1. On the **Benchmarks** page choose **Import benchmark…**. You can also type `import` in [Find anything](#find-anything) and press Enter. Or drop the file on the window and go on with step 3.
2. The window **Import benchmark** opens in your downloads folder, or in your personal folder if there is none. After the first time it opens in the folder you used last, until you close Modelshot. Select the file and choose **Open**.
3. Look at what opens, and decide there if you want to keep it.

What opens depends on the ending of the file:

| Ending | What happens |
| --- | --- |
| `.modelshot-pack` | The [preview](#preview-a-benchmark) opens. Choose **Add to library** to keep the benchmark, or **Use in new snapshot** to run it without keeping it. If you go back without either, nothing is kept. |
| `.csv`, `.tsv` or `.txt` | The page [Questions from a spreadsheet](#questions-from-a-spreadsheet) opens with the questions it found. If you are writing a benchmark, they are for that one. |
| `.xlsx`, `.xls`, `.ods` or `.numbers` | These cannot be opened. The message asks you to save the spreadsheet as CSV, or to copy its two columns and paste them. CSV is a plain text form that every spreadsheet program can write. |

The window lists only folders and files of the first two kinds. To see every file, open the list at its lower right and choose **All files**.

Modelshot reads a file as text and never runs anything from it. A benchmark file can have up to 4 MiB, about four million letters, and a text file up to 1 MiB. A file is refused if it breaks a rule, was changed after it was saved, or contains an API key that Modelshot knows in this session. [A benchmark is not accepted](#a-benchmark-is-not-accepted) explains the messages.

A benchmark file carries a checksum, a short code computed from its content. A matching checksum shows that the content did not change on the way. It does not prove who wrote it, that the answers are right, or that you may pass it on.

In the terminal, use `modelshot benchmark add FILE`.

### Public example

A finished benchmark of 30 published reasoning questions that comes with the application. Open it to see a complete benchmark, or run it for a harder test than the built-in ones.

The row is **BIG-Bench Extra Hard**. Choosing it opens the [preview](#preview-a-benchmark) and downloads nothing. Its name in the preview, in a new snapshot and in the results is `BBEH-Modelshot-30`.

BIG-Bench Extra Hard, or BBEH, is a public collection of difficult questions. This selection has 10 on arithmetic in several steps, 10 on positions in space and 10 on order in time. All have level 3 and are checked as a [Short answer](#how-to-check-the-reply). Every snapshot asks the same 30, and each is worth 3.33 points of a score out of 100.

Know this before you run it with a real model:

- The questions are long. One run sends about 27,000 [tokens](#words-used-in-the-app) of text, before any answer. This is an estimate at four letters for each. A paid provider charges for them.
- A model can need a long answer to solve one. An answer that is cut off gets no grade. If that happens, raise the [output token cap](#output-token-cap).
- The questions do not ask for a line that says `The answer is:`, but the check looks for one. Without it, only a reply whose first line is the answer and nothing else can be right. Put `End your reply with one line in this form: The answer is: X` in the [system prompt](#system-prompt), and keep it the same in every run.
- The questions are public. A model may have seen them in training, so a high score can be memory.
- The selection is small and unofficial. Do not compare its score with published results, and do not read it as a measure of general ability.

The questions belong to their authors and are shared under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). If you change or pass on a copy, keep the author, the terms of reuse and the text about the source. That text asks to keep the questions out of training data.

In the terminal, `modelshot benchmark show example` describes it, and `modelshot snapshot --pack example` uses it.

### Preview a benchmark

Shows everything inside a benchmark before you use it: who wrote it, every question, every right answer and how a reply is checked. Reading it sends nothing.

The page **Benchmark** opens when you choose a row of your library or the public example, open a benchmark file, or save one that you wrote. It also shows the questions of a benchmark from the marketplace.

| Button | What it does |
| --- | --- |
| **Use in new snapshot** | Opens [New snapshot](#new-snapshot) with this benchmark selected. Nothing starts and nothing is sent yet. |
| **Add to library** | Keeps a copy on this computer. The button is missing when this exact benchmark is already in [your library](#your-library). |
| **Edit** | Opens a copy in the [editor](#benchmark-editor), to change it or to take only some of its questions. This version stays as it is. |
| **Back** | Returns to the marketplace if you came from there. Otherwise it returns to your draft if you are writing one, and to the lists if not. |

From top to bottom you see:

- The name, the version and the number of questions.
- The author and the terms of reuse.
- Whether each snapshot asks the same questions, or repeats one version of every question and asks another one that changes. See [Several versions of a question](#several-versions-of-a-question).
- **Source and verification**, closed at first: where the questions come from, how they were selected, a number called **Sampling seed** and the checksum. The seed is a number that some authors use to pick questions. It is **unspecified** if there is none. **Verified SHA-256** means that the content matches its checksum. It does not prove who wrote it.
- **Share a copy**, closed at first: the button to [export](#export-a-benchmark) the benchmark, and the one to [publish](#publish-a-benchmark) it. The second one appears after a first visit to the **Marketplace** page.
- **Questions**: one row for each question, with its first line and how a reply is checked. Choose a row to open it.

An open row shows the topic, the skill, the level and the ID of the question. The skill is left out if it is the same as the topic. Then come the whole question as the model receives it, the correct answer and the explanation. The model receives only the question. A question that a person judges also lists **What a good answer must do**. The two buttons at the right copy the question and the answer. Long text is cut, with a link to show all of it.

**This file has no checksum of its own. Check the author and the terms of reuse.** appears for a file that another program wrote without credits. You can use it as it is. If you choose **Edit** and save, it gets credits and a checksum. Fill in the credits first, because the editor can only put `Unknown` and `Check original terms` there.

After **Use in new snapshot**, the name of the benchmark stands in the fourth tile under **Benchmark** in the form. [Extra tasks](#extra-tasks), [Difficulty](#difficulty) and [Save defaults](#save-defaults) belong to the built-in questions, so they are hidden. To stop using your benchmark, choose a built-in size. The form forgets the benchmark when you close Modelshot, so add it to your library.

To run only a part of a large benchmark, choose **Edit**, clear the boxes of the questions you do not want and choose **Save new version**.

> If you are writing another benchmark and have not saved it, **Edit** does not open. Your unsaved draft returns to the screen and asks **Leave without saving? What you wrote will be lost.** Choose **Keep editing** and save the draft first if you need it.

In the terminal, use `modelshot benchmark show NAME --questions`.

### Export a benchmark

Writes a benchmark into one file, so that another person or another computer can ask exactly the same questions. Modelshot does not send the file anywhere.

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

A public list of benchmarks that people share. You can read what each one tests and download it into your library. It is free and needs no account.

A benchmark is a set of questions with expected answers. To open the list, choose **Marketplace** in the sidebar or press Ctrl and 4. **Browse the marketplace** on the [Benchmarks](#benchmarks-page) page leads here too.

Each row shows the title of a benchmark, a short description, how many questions it has, their language and the author. In a marketplace with accounts it also has the rating and the number of downloads. The tag **In your library** marks the ones you already have. The latest additions stand first. A benchmark with several versions has one row, for the newest version. Choose a row to [look at it](#look-at-a-shared-benchmark).

| Button | What it does |
| --- | --- |
| **Refresh** | Reads the public list again at once. It says **Reading…** until the list has arrived. |
| **Try again** | Appears when the list could not be read, and asks for it once more. |
| **Show 60 more** | Appears below the rows if more than 60 benchmarks match. The number is smaller near the end. |
| **Publish a benchmark** | Opens the form to [publish one of yours](#publish-a-benchmark). |
| **Sign in** or **Your account** | Opens the page to [sign in](#sign-in-to-a-marketplace), or [your account](#marketplace-account). |

A [list of your own](#share-your-own-benchmark) has no accounts, so the last two are missing there.

Modelshot reads nothing from the marketplace before you open this page. Then it asks for the list if it has none, or if the last one is more than a day old. It keeps the last list in the folder `marketplace` of your [data folder](#data-folder), so you can also read the page without a connection. You can delete that folder at any time. If you are signed in to a marketplace, that signs you out on this computer.

> The list, the files and the ratings come from `api.modelshot.dev`, the server of the marketplace. It sees your network address and what you ask for, and it counts how often each benchmark is downloaded, but not by whom. Looking around sends no key, snapshot or benchmark of yours.

| Message | What it means |
| --- | --- |
| **The marketplace is not available** | The list could not be read and there is no earlier copy. The text below it gives the reason. |
| **Check your internet connection and try again.** | The address did not answer. An earlier list stays on the page, with a sentence such as **This list was read 1 day ago.** After 30 days it gives the date. |
| **Nothing is published at its address yet, or this benchmark was removed.** | The address answered, but the file is not there. |
| **It received too many requests. Try again in a few minutes.** | Wait before you choose the button again. |
| **3 benchmarks need a newer version of Modelshot.** | These are left out. The others work as usual. |
| **Nothing here yet** | The list was read, but it has no benchmark that this version can show. |

A team can keep a list of its own. Set the variable `MODELSHOT_MARKETPLACE` to an `https` address or to a folder before you start the application. Instead of **api.modelshot.dev**, the last line of the page then names the website, or says that the list comes from a folder on this computer. [Share your own benchmark](#share-your-own-benchmark) explains how to make such a folder.

In the terminal, `modelshot marketplace list` shows the same list.

### Find a shared benchmark

A search field and two lists shorten the marketplace to the benchmarks you need. They only change the list on your computer and send nothing.

| Control | What it does | At first |
| --- | --- | --- |
| **Search benchmarks** | Keeps the benchmarks that contain every word you type | Empty |
| **Any language** | Keeps one language of the questions | All languages |
| **Any topic** | Keeps one topic, such as **Planning** | All topics |
| **Newest first** | Changes the order to **Most downloaded** or **Best rated**. It appears only in a marketplace with accounts. | Newest first |

The search reads the title, the description, the author, the language in English, the topics, the skills and the short name of each benchmark. It does not read the questions. The order of the words, capital letters and accents do not matter, and a part of a word is enough. For example, `sql english` finds a benchmark about SQL in English, and `comprension` finds a title with the Spanish word “comprensión”.

The number after a language or topic says how many benchmarks of the whole list have it. The other filters do not change that number. The topics with the most benchmarks stand first, and at most 40 are offered. Each list appears only if there is more than one language or topic to choose from.

The three filters work together. A row stays only if it meets all of them. **Nothing matches** means that no benchmark does. Use fewer words, or choose **Clear the filters** to see everything again.

The filters stay as they are while you look at a benchmark and come back. They are empty again after the next start.

In the terminal, use `modelshot marketplace list --search WORDS`, `--topic NAME` or `--language en`.

### Look at a shared benchmark

The page of one shared benchmark says what it tests, how its answers are graded, who wrote it and what its first question is. You can read it before you download anything.

| Line | What it says |
| --- | --- |
| **Questions** | How many there are, and how many the author calls easy, medium and hard. These are the [levels](#difficulty) 1, 2 and 3. |
| **Language** | The language of the questions. |
| **Grading** | How the answers get their points. A benchmark can use more than one way. |
| **Author** | The name that the author gave. Nobody has checked it. |
| **Earlier author** | Who wrote the questions before, if the file says it. |
| **Reuse terms** | What you may do with the text. See [Share your own benchmark](#share-your-own-benchmark). Terms that the questions had before still apply and stand here too. |
| **Version** | The version, the day it was added to the list and the size of the file. |

After the number of questions you read one of two sentences. **The same ones in every snapshot.** means that a recheck repeats all questions and adds no new ones. **Each has variants, so a recheck can ask new ones.** means that every question exists in several versions, so you also get a [Fresh score](#fresh-score).

The ways of grading are the ones that you can choose when you [write a benchmark](#how-to-check-the-reply):

| Under Grading | What counts |
| --- | --- |
| **Exact text** | The whole reply has to be the expected answer, letter by letter. |
| **JSON fields** | The answer is a list of named values, and every value counts. |
| **Short answer** | Only the last answer counts, so a model can reason first and end with “The answer is:”. |
| **Judged by a person** | You, or a model you choose, judge each answer by its criteria. |

**Published by** names the person on GitHub who sent the benchmark, and **Downloads** counts how often people have taken it. What they think of it stands below, under **Ratings**. A [list of your own](#share-your-own-benchmark) has no accounts, so all this is missing there. With an account you can also [rate](#rate-a-shared-benchmark) a benchmark on this page.

Below the lines stands **First question**, without its answer. A long question is cut. The button beside the title copies it.

- **Read all questions** opens every question with its expected answer in the [preview](#preview-a-benchmark). If the benchmark is not in your library, Modelshot downloads the file for this and does not keep it. **Back** returns to this page.
- **Download** adds the benchmark to your library. See [Download a shared benchmark](#download-a-shared-benchmark).
- **Report a problem** tells the moderators about a wrong answer, copied text or private data. See [Report a shared benchmark](#report-a-shared-benchmark). The button is missing in a list of your own.
- **Back** returns to the list.

Modelshot checks that the file is intact. It cannot check that every answer is right, that a question is fair or that the author owns the text. Read the questions before you rely on a score.

In the terminal, use `modelshot marketplace show NAME`.

### Download a shared benchmark

Saves a shared benchmark in your library, after a check that the file is complete and is the one the list describes. It is free and starts no run.

1. Open the benchmark in the marketplace and choose **Download**. The button says **Downloading…** until the file has arrived. You can leave the page in the meantime. If the download then fails, the message names the benchmark: **Not saved to your library: Reading SQL queries.**
2. Read the message **is in your library**, which starts with the title of the benchmark.
3. Choose **Use in new snapshot**, which takes the place of **Download**. It opens [New snapshot](#new-snapshot) with this benchmark selected. It does not choose a model, give a permission or send a question.

The benchmark then works without a connection. You also find it under [Your library](#your-library).

Before Modelshot saves anything, it compares the checksum of the file with the one in the list. A checksum is a code that reveals a changed file. The file may have at most 4 MiB, has to match its description and has to pass the same checks as an [imported benchmark](#import-a-benchmark). It holds questions, answers and grading rules, never a program.

Open **Name and verification** at the end of the page to see three details:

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

- **The marketplace.** Everyone who uses it can find your benchmark, and you publish it from the application. See [Publish a benchmark](#publish-a-benchmark).
- **A file for people you know.** Open the benchmark in [Your library](#your-library), then choose **Share a copy** and **Export benchmark…**. Send the file as you like. The others open it with **Import benchmark…**. See [Export a benchmark](#export-a-benchmark).
- **A list of your own.** A folder on a shared disk or on a web server works as a marketplace. The steps are below.

To make a list of your own you need the [command line](#command-line-basics):

1. Export the benchmark. Read all of its questions, answers, explanations and criteria once more.
2. Create an empty folder for the list, for example `my-marketplace`.
3. Describe the benchmark with `modelshot marketplace prepare`. You give it a title, a summary, topics, your name as author and the terms of reuse.
4. Add the described file with `modelshot marketplace accept`. The benchmark is then in the list.
5. Tell the others to set `MODELSHOT_MARKETPLACE` to the folder or to its `https` address. They find the benchmark under **Marketplace**.

[Marketplace commands](#marketplace-commands) has an example and every option.

The terms of reuse tell others what they may do with your text. Choose one of these five:

| Terms | What they allow |
| --- | --- |
| `CC-BY-4.0` | Anyone may use and change it if they credit the author. This is the default. |
| `CC0-1.0` | Anyone may use and change it without conditions. |
| `CC-BY-SA-4.0` | As the first, and shared changes need the same terms. |
| `MIT` | Terms made for software. The copyright notice has to stay. |
| `Apache-2.0` | Terms made for software, with permission to use patents. |

Give such terms only to text that you wrote or that you are allowed to pass on. If the file already names an author or other terms, Modelshot keeps them beside yours. **Private** and **Check original terms** are no terms of reuse, so yours take their place.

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
3. GitHub shows which application asks. Go on only if it says **Modelshot Marketplace** and you started this yourself a moment ago. It asks for your public data alone.
4. Return to Modelshot. The page goes on by itself.

> Never enter a code that somebody sent you. With it, that person would be signed in as you.

The marketplace learns your GitHub name and number, and the date you joined GitHub. Others see your name beside what you publish and rate. If GitHub refuses the code or it has expired, choose **Continue with GitHub** again for a new one.

You stay signed in for 90 days, also in the terminal on the same computer. The sign-in is a private file in the `marketplace` folder of your [data folder](#data-folder), and it is sent only to the marketplace that gave it.

**Sign out** in **Your account** ends it on this computer, even without a connection. If you are signed in on several computers, the page says so and offers **Sign out everywhere**. Use that when a computer is lost or shared. If the answer does not arrive, the page says that it may have been done, and reads your account again to show how it is now.

In the terminal: `modelshot marketplace login`, `modelshot marketplace logout` and `modelshot marketplace logout --everywhere`.

### Marketplace account

Your account page shows the benchmarks, ratings and reports that carry your name in the marketplace, and lets you take them back.

Choose **Your account** on the **Marketplace** page. It has up to three lists:

- **Your benchmarks** has every version you sent, with its state. **Waiting for approval** means that a person still has to read it. **Hidden by a moderator** comes with the reason.
- **Your ratings** has your stars and comments.
- **Your reports** has the reports you sent with your name, and whether a moderator has closed them.

**Delete…** beside a rating or a report asks once more before it deletes it. For a rating that a moderator has hidden, **Delete its text…** takes its place and leaves the hidden stars.

**Withdraw…** takes back a version. Nobody can download it any longer, but copies that people have stay with them. A version that was public stays in your list and cannot be used again, so a correction needs a higher version number, such as 1.1 after 1.0. A rating that a moderator hid also stays in the list after you delete it.

**Delete your account** removes your name, your ratings and every benchmark you published there, at once and for good. The names of benchmarks that were public stay taken, also for you, so that nobody can pass for you. Nothing on this computer changes. **What remains after that** opens the page of the marketplace that lists the rest. If no answer arrives, Modelshot looks at your account again. If it is gone, the page **Sign in** opens and warns that signing in would make a new account.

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
| **What it tests, in one or two sentences** | 20 to 280 characters |
| **Topics, separated by commas** | 1 to 5, such as `math, everyday life` |
| **Language of the questions** | The language they are written in. It starts as English, and people filter by it. |
| **Author, shown to everyone** | A name of your choice. Your GitHub name appears as the publisher in any case. |
| **What others may do with it** | The terms of reuse. See [the five you can choose](#share-your-own-benchmark). |
| **Name** and **Version** | Letters without accents, digits, hyphens, underscores and dots. The name belongs to you once it is published. |

**Look at this first** lists email addresses, personal paths and text that looks like a key. A key stops the publication. So does an API key that you entered since you started Modelshot, whatever it looks like. The rest is for you to judge. No check finds everything.

If the benchmark names another author or other terms, those credits stay in the file, and the form says so. Tick **This is my own work** only if the earlier name is yours too.

Until a person has approved one of your benchmarks, everything you send waits, at most three versions at a time. You find the answer in **Your account**. After that, new ones appear at once, unless a moderator had to hide something of yours or the same questions before.

A published version never changes. To correct it, publish it again under the same name with a higher version number, such as 1.1 after 1.0. One account can publish 10 versions in a day and have 10 MB in all, and a single file can have 1 MB.

In the terminal: `modelshot marketplace prepare` writes the file and `modelshot marketplace publish` sends it. See [Marketplace account commands](#marketplace-account-commands).

### Rate a shared benchmark

Give a benchmark one to five stars, and say in a few words what was good or wrong. Your rating helps others to choose, and it is public with your GitHub name.

Open a benchmark on the **Marketplace** page and go down to **Ratings**. Choose the stars, write a comment of up to 500 characters if you like, and choose **Publish my rating**. You can change it at any time. **Delete…** asks once more before it deletes it.

- Rate only benchmarks that you have used. The stars are about the questions, not about the model that answered them.
- You cannot rate your own benchmark.
- Your GitHub account must be at least 30 days old.
- A moderator can hide a comment that breaks the terms. You see the reason in its place, and in **Your account**.

The list of benchmarks shows a new rating within about ten minutes. **Best rated** also counts how many ratings there are, so one rating of five stars weighs less than many good ones.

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

**Waiting for approval** has everything from accounts without an approved benchmark. Later ones of an account wait here only if a moderator had to hide something of it, or the same questions before. **Read all questions** opens it, and only then can you choose **Approve**. That publishes exactly the file you have read. If its publisher has changed it in the meantime, the page says so and you read it again. You cannot approve one whose title or questions another public benchmark already has. **Refuse…** asks for the reason, and Modelshot cannot undo it.

**Reports** has the open reports, those about the same version together. **Hide it…** takes the benchmark out of the marketplace and closes the open reports about what it hides. Choose **Hide every version** if the problem is in all of them. **Close the reports** answers them and changes nothing else.

Modelshot cannot undo that. A hidden benchmark comes back only if its publisher sends a corrected version and you approve it.

**Hide…** beside a rating in the marketplace hides that one. Modelshot cannot undo that either.

A reason has at least 10 characters, and the person it concerns reads it. Say what is wrong and what would make it right.

**Close the account…** hides everything that an account has published and rated and closes the open reports about it. That person can no longer take part. Modelshot cannot undo this. Use it for repeated or serious abuse. You cannot close your own account here.

In the terminal: `modelshot marketplace moderate`, with `list`, `read`, `approve`, `hide`, `ratings`, `hide-rating`, `close-reports` and `close-account`.

## Write your own benchmark

You write questions whose right answers you know. Modelshot asks them, checks each reply, and asks the same questions again whenever you want to know if a model still answers as well.

A question and its answer are enough. Everything else has a value that works, and you can change it later. [Benchmark editor](#benchmark-editor) takes you through a first benchmark step by step.

### New benchmark

The first page asks how you can tell that an answer is right. Your choice opens a form that fits, or a page that brings in questions you already have. Nothing is saved or sent yet.

You reach it with **New benchmark** on the [Benchmarks](#benchmarks-page) page. Three other ways lead here too: **Write a new benchmark** under **Your own** in a new snapshot, **Write your own questions** on an empty **Snapshots** page or among the open [First steps](#first-steps), and **New benchmark** in [Find anything](#find-anything).

Under **How can you tell that an answer is right?** there are three choices:

| Choice | Take it when | How replies are checked |
| --- | --- | --- |
| **Each question has one short answer** | The answer is a word, a number or a letter, such as `Paris`, `85` or `B` | **Short answer** |
| **I will judge the answers myself** | You ask for an essay, a summary, a translation or an email | **I judge it** |
| **The answer is data in JSON** | Another program will read the answer, or you want several values at once | **JSON fields** |

If you are not sure, take the first one. It needs the least work, because Modelshot checks every reply for you.

The choice only sets how the first question is checked. Every question can be checked in its own way later, with [How to check the reply](#how-to-check-the-reply). There you also find a fourth way, **Exact text**.

Under **Or start from something ready** there are two more:

| Choice | What opens |
| --- | --- |
| **Paste questions from a spreadsheet** | A page for two columns, the question and its answer, or for a CSV file. See [Questions from a spreadsheet](#questions-from-a-spreadsheet). The questions are checked as a short answer. |
| **Change a finished example** | A benchmark with the name **Everyday questions** and three questions with their answers. Read them, replace them with your own, or save them as they are to see how it works. |

To paste questions that you want to judge yourself, choose **I will judge the answers myself** first, and then **Paste from a spreadsheet** in the form that opens. The second column is then what a good answer must do.

**Back** leads to the list of benchmarks. If you have a draft that is not saved yet, that draft appears in place of this page. Save it or leave it before you begin another.

In the terminal, `modelshot benchmark new --out quiz.json` writes a sheet that you fill in with your own editor.

### Benchmark editor

The form where you write a benchmark: its name, its questions with their answers, and how each reply is checked. Nothing is sent to a model from here.

Follow these steps once with the example. They cost nothing.

1. On the **Benchmarks** page choose **New benchmark**, then **Each question has one short answer**.
2. Type a **Name**, for example `Delivery desk`.
3. In **Question**, paste the first text below. In **Correct answer**, type `Wednesday`.
4. In **Try an answer**, type `The answer is: wednesday.` You read **Right. It gets full credit.**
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
| **Paste from a spreadsheet** | Adds [many questions at once](#questions-from-a-spreadsheet). |
| **More options** | Holds [Version and credits](#version-and-credits) and [several versions of a question](#several-versions-of-a-question). |

A name in the file can have letters from A to Z, digits, hyphens, underscores and dots, up to 64 in all. You can type any name. If it has to be written in another way, the line below shows how, such as **It will be shown as “Historia-de-Espana”.** for `Historia de España`.

When you edit a benchmark with two or more questions, each row has a box. Only questions with a mark go into the new version. **Select all** and **Clear selection** set every box, and the count beside them, such as **3 of 3 selected**, shows the result. A question without a mark stays in the draft and is not checked for mistakes. A message says how many the new version leaves out. The earlier version keeps every question.

A benchmark holds up to 50 questions. At 50 the buttons that add more disappear.

How many do you need? Every question weighs the same, so with 2 questions one failure costs half of the score, and with 20 it costs 5 points of 100. When you [compare two snapshots](#how-sure-a-comparison-is), fewer than 6 questions can never show that a change is unlikely to be chance. A range for the change needs at least 12. So plan 12 or more.

> A draft is not saved until you save the benchmark. You can visit other pages and it stays, but it is lost when Modelshot closes. If you choose **Back** with unsaved changes, you read **Leave without saving? What you wrote will be lost.** Choose **Keep editing** to go on, or **Discard draft** to give it up. If you close the window, Modelshot asks as well. See [Closing Modelshot](#closing-modelshot).

In the terminal, `modelshot benchmark edit NAME --out quiz.json` writes the questions into a sheet to change in your own editor, and `modelshot benchmark save quiz.json` saves it.

### Question and answer

Each question has a text that the model reads, the right answer that you know, and a note for you that says why it is right. The model never receives the last two.

**Question** is everything the model gets, together with a [system prompt](#system-prompt) if you set one. The model knows nothing about you, your other questions or earlier runs. So a good question:

- Gives every fact that is needed, with its units.
- Has one right answer, which you have checked yourself.
- Says how to round, what to do with a tie, and in which form to write the answer.
- Looks like the work you want the model to do.
- Is hard enough that some models fail. If every answer is right, a better model cannot show it.

For example, `When does the parcel arrive?` is weak, because the model does not know when it left. `A parcel leaves on Friday and arrives 3 working days later. On which weekday does it arrive?` can be answered.

The name of the second field depends on [how the reply is checked](#how-to-check-the-reply):

| Field | Used with | What to type |
| --- | --- | --- |
| **Correct answer** | **Short answer** | Only the answer, on one line, such as `Wednesday` or `135` |
| **Exact reply** | **Exact text** | The whole reply, letter by letter |
| **Correct answer, as JSON** | **JSON fields** | One JSON object, such as `{"city": "Paris"}` |
| **A good answer to compare with (optional)** | **I judge it** | An example that helps the person who judges |

Modelshot compares every reply with this text, except in the last case, where a person decides. If the text is wrong, right replies look wrong, and Modelshot cannot notice that. Work it out twice, or ask a second person.

**Why it is right (optional)** is a note, such as `Monday is day 1, Tuesday is day 2, Wednesday is day 3.` The results show it below the expected answer, so months later you see why a reply failed without solving the question again. If you leave it empty, **The author gave no explanation.** stands there.

A question can have up to 96 KiB, an answer up to 8 KiB and a note up to 4 KiB. One KiB is 1,024 bytes. A plain letter takes one byte and an accented one two, so 96 KiB is about 98,000 plain letters. No two questions of a benchmark can be the same.

> When you run the benchmark, each question goes to the provider you choose. The answer and the note stay on your computer, but anyone who gets the benchmark file, a snapshot made with it or a full report of that snapshot can read them. Leave out names, passwords and other private data.

There is one exception. The [AI judge](#ai-judge), which you start yourself from the command line, sends the question, the reply, your answer and the points of judgment to the model that judges.

In the terminal, the sheet has the fields `question`, `answer` and `explanation`. See [Benchmark commands](#benchmark-commands).

### How to check the reply

Decides how a reply of the model is compared with your answer. There are four ways: a short answer, the exact text, fields of data, or your own judgment. Each question can have a different one.

| Choice | Good for | Points |
| --- | --- | --- |
| **Short answer** | A word, a number or a letter, also after a long explanation | 1 or none |
| **Exact text** | A code or a fixed phrase, when the form itself is the test | 1 or none |
| **JSON fields** | Several values at once | 1 for the form and 1 for each right value |
| **I judge it** | Essays, summaries, translations and other free text | 1 for each point you list |

The points of a question are divided by the points it can have, so every question weighs the same. A new benchmark begins with the way you chose on the [first page](#new-benchmark), and a new question with the way of the one before it. Test your choice with [Try an answer](#try-an-answer).

**Short answer** looks in the reply for the last `The answer is` or `The final answer is`, with or without a colon, and reads the first line of text after it. If these words are missing, the first line of the reply must be the answer and nothing else.

| Correct answer | Reply | Result |
| --- | --- | --- |
| `Paris` | `It lies on the Seine. The answer is: paris.` | Right |
| `Paris` | `Paris` | Right |
| `Paris` | `The answer is: **Paris**` | Right |
| `Paris` | `**The answer is:** Paris` | No credit, the bold marks are around the wrong words |
| `Paris` | `The capital is Paris` | No credit, the answer does not stand alone |
| `Paris` | `The answer is: Paris, France` | No credit, there is another word |
| `85` | `The answer is: 85.0` | Right, the numbers are equal |
| `85` | `The answer is: 85 minutes` | No credit, there is a unit |
| `1000` | `The answer is: 1,000` | No credit, write numbers without a separator |
| `10.5` | `The answer is: 10,5` | No credit, the decimal sign differs |
| `B` | `The answer is: (B)` | Right |
| `Velázquez` | `The answer is: Velazquez` | No credit, the accent is missing |

Capital letters, a final dot, bold marks around the answer and a space after a comma do not matter. In `The answer is`, the capital T does. Say in your question which unit, language and decimal sign you expect.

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

**I judge it** gives no score by itself. Modelshot collects the replies, and you score each one afterwards with [Review an answer](#review-an-answer), or with the [AI judge](#ai-judge) from the command line. Until then the reply has no grade and is left out of the average. Under **What a good answer must do**, write one point in each field, such as `Names the two causes` or `Has fewer than 100 words`. **Add another point** adds a field, up to 12, and the cross removes one. Each point can have up to 1 KiB. Write points that a person can answer with yes or no, so that two people come to the same result.

In the terminal, the field `rule` of the sheet says it, with `short`, `exact`, `json` or `written`. `modelshot benchmark new --rule exact --out quiz.json` writes a sheet with this rule. With `--from FILE` it sets the rule for all questions of the file.

### Try an answer

Type what a model could reply, and see at once if it would count as right. It uses the same check as a real run. Nothing is sent, and what you type here is not saved.

The field is there for every question that Modelshot checks itself. It is missing with **I judge it**. The result appears when both your own answer and the reply you try are filled in.

| Message | What it means |
| --- | --- |
| **Right. It gets full credit.** | This reply earns every point. |
| **No credit. The final answer differs.** | Modelshot read an answer that is not yours. Look for a unit, a second word, a missing accent, bold marks around the wrong words, or a small letter at the start of `The answer is`. |
| **No credit. The reply has to be only the answer, or end with “The answer is: …”.** | The reply is a sentence, and Modelshot cannot tell which part is the answer. |
| **No credit. The text differs, spaces and signs included.** | With **Exact text**, every character counts. |
| **No credit. It must be one JSON object with exactly these fields.** | With **JSON fields**, there is other text, or a field is missing or too many. |
| **2 of 3 points. total should be 135.** | With **JSON fields**, this value differs. The others earn their points. |

See [How to check the reply](#how-to-check-the-reply) for the points of each way.

Test more than the perfect reply. For example:

- Your own answer with a full sentence around it.
- The answer with its unit, or without its accent.
- A wrong answer that looks similar. It must fail.

If a good reply gets no credit, change the question so that it asks for a clearer form, or take another way to check it.

The field holds one line. Line breaks in a text that you paste become spaces. So a reply that goes on after its answer on a new line can fail here and pass in a run. In a benchmark with [several versions](#several-versions-of-a-question), your reply is compared with the answer of **Version 1**.

In the terminal, use `modelshot benchmark try FILE --question 3 --answer TEXT`.

### Topic, level and ID

Labels that sort your questions, so the results can show which kind of question a model fails. They are not sent to the model and do not change how a reply is checked.

Open **Topic, level and ID** at the end of a question. You can leave everything as it is. It becomes useful when a benchmark has questions of different kinds.

| Field | What it is for | At first |
| --- | --- | --- |
| **Topic** | The subject, such as `history`. The results show the score and the changes of each topic. | `general` |
| **Skill** | What the question asks the model to do, such as `dates`. [Scores by skill](#scores-by-skill) shows a line for each topic and skill together. | `general` |
| **ID** | A name for this one question in the benchmark file and in the preview. No two questions can have the same. | `question-1`, `question-2` and so on |
| **Level** | How hard you think it is: 1 for easy, 2 for medium, 3 for hard. | 2 |

Give the same topic to questions that belong together, spelled the same way each time. Two or three topics with several questions each say more than ten topics with one.

Nobody checks the level. A question of level 3 is worth the same as one of level 1. In a benchmark with [several versions of each question](#several-versions-of-a-question), the changing questions with the same topic, skill and level are compared as one group.

You rarely need to change an ID. A question keeps its ID when you edit the benchmark. If you remove a question, a later version can give its ID to another one. The list of answers shows the first line of a question and not its ID.

Topic, skill and ID can have up to 64 letters from A to Z, digits, hyphens, underscores and dots. You can type anything. A label that has to be written in another way shows how below the field, such as **Saved as Historia-de-Espana.**

In the terminal, the sheet has the fields `topic`, `skill`, `level` and `id`.

### Questions from a spreadsheet

Adds many questions at once from two columns of a spreadsheet, or from a CSV file. You see what was understood before anything is added to your benchmark.

1. In your spreadsheet, select two columns: the question, and its correct answer. A third column can say why the answer is right.
2. Copy them, and paste them into the box on this page.
3. Look at the list below **3 questions found**, or whatever the number is. It shows the first five.
4. Choose **Add 3 questions**. The button shows how many will be added.

The page opens with **Paste questions from a spreadsheet** when you begin a benchmark, or with **Paste from a spreadsheet** below your questions. That button is missing in a benchmark with [several versions of a question](#several-versions-of-a-question), and a CSV file that you open then is refused, because it has one version of each question.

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

New questions are checked like the last question of your draft, and as a **Short answer** if there is none. With **JSON fields**, the second column has to hold JSON objects. With **I judge it**, the second column is what a good answer must do.

For short answers, **Ask the model to end with “The answer is: …”** adds a line to each question, so Modelshot finds the answer in a long reply. It is on at first. Leave it out if your questions already ask for it. See [How to check the reply](#how-to-check-the-reply).

| Message | What it means |
| --- | --- |
| **Every line needs a question and its answer. Copy both columns at once.** | No question was found. Often only one column was copied. |
| **1 line without a question or an answer is left out: “Capital?”.** | One of the two cells is empty, or the line is a title above the headings. The message quotes the first such line. |
| **1 line with too many columns left out. Copy only the question, the answer and the reason.** | Modelshot does not guess which column holds the answer, or whether the question needs another one. A cell that holds the separating sign has to stand in double quotes. |
| **A benchmark holds up to 50 questions. The first 50 are added.** | The rest is left out. The number is lower if your draft already has questions. |

Adding saves nothing yet. The questions stand closed in your list, where you can open and change each one. If the benchmark has no name, it gets the name of the file. A question that occurs twice is added twice, and [saving](#save-a-benchmark) then tells you which ones are the same. **Back** returns without adding anything and keeps your text. The form then says **3 pasted questions are not added yet.** or, for a file, **3 questions of the file are not added yet.** Choose **Show** to return to them or **Discard** to forget them. The benchmark is not saved before you decide. If you began with this page, **Back** asks before your text is lost.

In the terminal, `modelshot benchmark new --from FILE` reads a CSV file, and `modelshot benchmark new --from - --name NAME` the lines you paste. Both save the questions to your library. With `--out SHEET` they write a sheet that you can still change.

### Several versions of a question

Lets you write each question in three or more versions with other facts. Every snapshot repeats one version and also asks another one that changes, so a model cannot know it by heart.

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

A version number that tells two states of your benchmark apart, and four short notes about who wrote its questions and where they come from. You need none of them for a first try.

Open **More options** below the questions to see them.

**Version** matters after a change. A score only means something together with the questions behind it, so every saved change gets a version of its own. A new benchmark starts with `1`. When you [edit](#preview-a-benchmark) one, Modelshot fills in the next that is free in your library: `2` after `1`, `1.10` after `1.9`, and `beta-2` after `beta`. You can type another. It can have up to 64 letters from A to Z, digits, hyphens, underscores and dots. If it has to be written in another way, the line below says **Written as** and shows how.

The four notes stay with the benchmark, also when you share it:

| Field | What to write | At first |
| --- | --- | --- |
| **Author** | Who wrote the questions. Name the first author too if you copied something. | `Local author` |
| **Where the questions come from** | A book, an exam or a web address, or that you wrote them yourself | `Original` |
| **Terms of reuse** | What others may do with them, such as `Private` or the name of a license like `CC BY 4.0` | `Private` |
| **How they were selected** | Why these questions and not others, such as `The ten we get most often` | `Manual` |

They change nothing in how a model is tested. Fill them in before you share the benchmark, and best before the first snapshot. They help you too when you open the file a year later.

**Terms of reuse** is a note and not a lock. It stops nobody who has the file. Modelshot cannot tell if you have the right to share a text, so check that yourself.

When you edit a benchmark, the first three notes stay. **How they were selected** changes to `Manual selection or edit from SHA-256` and a long code. The code is the checksum of the version you started from, so a reader can see where yours comes from. You can add to it or write something else.

None of the four can be empty, and each can have up to 4,096 bytes, about as many letters. They hold no line breaks. A break that you paste becomes a space. The [preview](#preview-a-benchmark) shows the author and the terms below the name, and the other two under **Source and verification**.

This part also holds the box for [several versions of a question](#several-versions-of-a-question). That is something else: it writes one question in different ways inside the same benchmark.

In the terminal, the sheet has the fields `version`, `author`, `source`, `license` and `selection`.

### Save a benchmark

Checks what you wrote and keeps the benchmark in your library on this computer. Nothing is sent. If something is missing, Modelshot says what it is and takes you there.

The button at the top of the page is **Save benchmark** for a new one and **Save new version** when you edit one. If everything is there, the [preview](#preview-a-benchmark) of the finished benchmark opens with the message **Saved to your library.** From there you can use it in a new snapshot.

If something is missing, a line at the top says how much, and names the first thing. For example: **3 things left before it can be saved. Name: Give the benchmark a name.** Each field that needs you has a red outline with a message below it, and its question has a warning sign in the list. The first of them is ready for you to type. When it is right, its message disappears, and **Take me there** leads to the next one. When you read **Nothing is missing now.**, choose the button again.

| Message | What to do |
| --- | --- |
| **Give the benchmark a name.** | Type a name. |
| **Use at least one letter from A to Z or one digit.** | A name, topic, skill or ID has only signs or letters that the file cannot hold. Add a plain letter or a digit. |
| **Write the question.** | A question is empty. Fill it in, or remove it. |
| **This asks the same as question 1.** | Two questions are equal. Change or remove one. |
| **This repeats another version of the same question.** | Change the facts in one of the versions. |
| **Add the correct answer.** | Only a question that you judge yourself can do without one. |
| **This cannot be checked as a short answer.** and what to do | The answer has a line break, or signs that the check takes away or finds in an empty reply. Shorten it, or use another [way to check the reply](#how-to-check-the-reply). |
| **Write only the answer, without “The answer is”.** | Those words mark the answer in a reply, so they cannot be part of it. |
| **2 pasted questions are not added yet.** | You left the page [Questions from a spreadsheet](#questions-from-a-spreadsheet) without adding them. **Show** returns to them. **Discard** forgets them. |
| **Write the answer as JSON, such as {"city": "Paris"}.** | Check the braces, the quotes and the commas. |
| **The same field stands there twice. Keep one.** | Two fields have one name, so only one of them could count. |
| **Use 1 to 12 fields.** | Remove some, or ask for them in a second question. |
| **Rename the field** and more | A field name has a space, an accent or another sign, or is too long. |
| **The number in** a field **is too long to be compared exactly. Put it in quotes.** | Write it as text, and ask the model for text too. |
| **Use the same field names in every version.** | Compare them with **Version 1**. |
| **Write 3 to 128 versions of this question.** | The question has too few or too many [versions](#several-versions-of-a-question). Choose **Add version**, or remove some. |
| **Say what a good answer must do.** | A point is empty. Fill it in, or remove it with its cross. |
| **Question 1 has the same ID.** | Change one of the two under [Topic, level and ID](#topic-level-and-id). |
| **Select at least one question.** | Every box is empty. Set a mark. |
| **Add a question.** | The list is empty. Choose **Add question**. |
| **A benchmark holds up to 50 questions. Remove some.** | Write the rest as a second benchmark. |
| **Give it a version, such as 1.** | The version is empty, or it has no plain letter and no digit. |
| **Your library already has this version. Write another one.** | A benchmark with this name and version exists. Change one of the two. |
| **Fill in the four credits, each on one line.** | One of the [four notes](#version-and-credits) is empty or longer than 4,096 bytes. |
| **Shorten** and a size | A text is too long. The sizes are 96 KiB for a question, 8 KiB for an answer, 4 KiB for a note and 1 KiB for a point. |

Two more messages can stand in red above the page. **pack exceeds 4 MiB** means that the whole benchmark has too much text, about four million letters, so split it into two. **data containing a provider credential** means that one of your API keys is somewhere in the text. Remove it.

Saving writes one file into the folder `benchmarks` of your [data folder](#data-folder). It holds the questions, the answers, the notes, the points of judgment, the labels and the credits as readable text. What you typed in [Try an answer](#try-an-answer) is not in it, and neither are questions without a mark. A dot at the end of a short answer is left out, because the check ignores it.

A saved version never changes. **Save new version** writes a second file beside the first, even if you changed nothing. If the form of a new snapshot was using the earlier version, it takes the new one, and the message is **Saved to your library. New snapshot uses this version now.** Your snapshots keep the questions they were made with.

Snapshots made with two versions cannot be compared, however small the change is, even a credit. So correct your questions before you begin a long series. See [Two snapshots cannot be compared](#two-snapshots-cannot-be-compared).

Modelshot checks the form of what you wrote. It cannot tell that an answer is wrong or a question unclear. Read each question in the preview as if you were the model. Can you answer from the text alone, and is your answer the one below it?

In the terminal, `modelshot benchmark check FILE` names everything that is missing, and `modelshot benchmark save FILE` saves it.

## Settings and tools

### Settings page

The page where you choose how Modelshot looks and how it opens. It changes only the application itself, never your snapshots or the way a model is asked.

To open it, choose **Settings** near the bottom of the sidebar, or press Ctrl and `,`. On a Mac, press Command instead of Ctrl.

Every change works at once and is saved for the next start. There is no button to save, and the note beside the title says so: **Saved as you change them**.

| Setting | What it changes |
| --- | --- |
| **Language** | The language of the menus, the explanations and the results. See [Language](#language). |
| **Text size** | How large text and controls are. See [Text size](#text-size). |
| **Theme** | Light or dark colors. See [Theme](#theme). |
| **Sidebar** | Names or only icons at the left edge. See [Sidebar](#sidebar). |
| **Reduce motion** | Whether controls fade and slide. See [Reduce motion](#reduce-motion). |
| **First page** | The page you see after a start. See [First page](#first-page). |
| **Remember the window** | Whether the window opens with its last size. See [Remember the window](#remember-the-window). |
| **Tour** | **Take the tour** shows the application on a simulated example. See [The tour](#the-tour). |
| **First steps** | Shows or hides a short list for beginners on the Snapshots page. See [First steps](#first-steps). |
| **Data folder** | Shows where your files are. **Copy path** copies that place, so that you can paste it into a file manager or a terminal. See [Data folder](#data-folder). |

**Restore defaults** at the top right returns the look and the start of the application to their first state. See [Restore defaults](#restore-defaults).

The provider, the model and the options of a run are not on this page. You choose them in the form for a [new snapshot](#new-snapshot), and **Save defaults** there keeps some of them. See [Save defaults](#save-defaults). Commands in a terminal do not use the settings of this page.

While a run you started is in progress, **Settings** and **Tools** wait until it ends. You can still change the size of the text with the keys. A scheduled run does not block the page.

If a red box says **These settings last until you close Modelshot. They could not be saved**, the rest of the line gives the reason, such as a full disk or a missing permission. Correct it and change any setting again.

In the terminal, `modelshot config` shows and changes the defaults of a run. The other settings only change how the window looks.

### Language

The language that the application speaks: English, Spanish, French, German, Portuguese or Italian. Modelshot starts in English on every computer, whatever language your system uses.

To choose another one, open **Settings** and take it from the list beside **Language**, under **Appearance**. Before you have a snapshot, the six languages also stand at the bottom of the **Snapshots** page. Each one has the name that its speakers give it, so you find your own even if you cannot read the rest of the page. The change works at once.

It changes the menus, the buttons, the explanations, the messages, and the way dates and numbers are written. In a field for a number, such as **Temperature**, you can type a comma or a period before the decimals. These stay as they are:

- What a model receives. A question in other words is another question, and you could no longer compare its answers with the earlier ones.
- Questions, answers, reviews and names, which stay in the language in which somebody wrote them.
- Snapshots and exported files, which hold their notes in English. So a file means the same on every computer.

To ask a model in your own language, [write a benchmark](#new-benchmark) in it.

In the terminal, everything is in English, so that a script reads the same words on every computer. There is no command to change it.

### Text size

How large text and controls are on the screen, from 80% to 200%. Automatic chooses a size that suits the height of your display.

Make the letters bigger if you have to lean forward to read them. Everything else grows with them.

Choose it under **Appearance** in **Settings**:

- **Automatic** is on by default. If you clear the box, the size stays at the number that is shown.
- The minus and plus buttons change the size to the next step of 10%. They also turn **Automatic** off.

You can change the size on every page, also during a run:

| To do this | Use |
| --- | --- |
| Change the size step by step | Hold Ctrl and turn the mouse wheel, or pinch on a touchpad |
| Make text larger | Ctrl and `+` |
| Make text smaller | Ctrl and `-` |
| Return to **Automatic** | Ctrl and `0` |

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

Whether Modelshot uses light colors, dark colors, or follows the setting of your computer. Your files and results stay the same.

| Choice | What you see |
| --- | --- |
| **System** | The light or dark setting of Windows or macOS, also when it changes. This is the default. |
| **Light** | Dark text on a light page. |
| **Dark** | Light text on a dark page. |

On Linux the application does not receive the setting of the system, so **System** always means light colors there. Choose **Dark** yourself if you want it.

The change is visible at once and stays for the next start. There are three places to make it:

- **Settings**, under **Appearance**.
- **Tools**, also under **Appearance**.
- The [search](#find-anything), where the three are called **System theme**, **Light theme** and **Dark theme**.

In the terminal, the colors are those of your terminal, so there is no command for it.

### Sidebar

The sidebar is the column at the left edge that leads to every page. It can show icons with their names, or only the icons to leave more room for the page.

| Choice | What you see |
| --- | --- |
| **Automatic** | Names and icons while the window has room for both, and only icons in a narrow window. This is the default. |
| **Icons only** | Always only the icons. |

With **Automatic**, a larger [text size](#text-size) and this manual beside the page also take room. So the names can disappear although you did not change the window. Make the window wider, choose a smaller text or close the manual to see them again.

While you see only icons:

- Rest the pointer on an icon to read its name.
- The list **Recent** of your latest snapshots is reduced to the snapshot that is open. The [Snapshots page](#snapshots-page) still has all of them.
- A [schedule](#active-schedule) that is active shows as a dot on its icon.

Choose **Icons only** if you want a wide page for long answers, and know the icons already.

In the terminal, there is no sidebar and no command for it.

### Reduce motion

Stops the small movements of the application, such as switches that slide and panels that fade in. It is off by default.

Turn it on if movement on the screen tires or disturbs you. Controls then change at once, and the squares that show the progress of a run no longer pulse.

Nothing else changes. Modelshot does not read the similar setting of your operating system, so turn this one on yourself even if you use that one.

In the terminal, nothing moves, so there is no command for it.

### First page

The page that Modelshot shows after a start. Choose the one where you usually begin.

| Choice | Good if you mostly |
| --- | --- |
| **Snapshots** | Read and compare earlier results. This is the default. |
| **New snapshot** | Ask a model right away. It only opens the form. Nothing is sent before you start a run yourself. |
| **Benchmarks** | Write or edit your own questions. |

The choice counts from the next start. The page you are on stays open.

If you start Modelshot by opening a file, that file is shown instead of the first page.

In the terminal, each command goes straight to its result, so there is no first page.

### Remember the window

Opens Modelshot with the size that the window had when you closed it. It is on by default.

Modelshot keeps the width, the height and whether the window filled the whole screen. It does not keep the position, because your system decides where a window appears. If the last size does not fit the display, the window opens smaller.

If you turn it off, the kept size is deleted. From then on each start uses the usual first size, which is roomy and fits your display.

Turn it off, for example, if you share a computer or often change between a large display and a small one.

In the terminal, your terminal keeps its own window, so there is no command for it.

### Restore defaults

Returns the look and the start of the application to their first state with one click. Your snapshots, benchmarks and keys stay as they are.

The button stands at the top right of **Settings**. It works at once, without a question. The message **The interface is back to its defaults.** confirms it. There is no button to undo it, but you can choose each setting again.

| Returns to its first state | Value |
| --- | --- |
| [Language](#language) | English |
| [Text size](#text-size) | **Automatic** |
| [Theme](#theme) | **System** |
| [Sidebar](#sidebar) | **Automatic** |
| [Reduce motion](#reduce-motion) | Off |
| [First page](#first-page) | **Snapshots** |
| [Remember the window](#remember-the-window) | On |
| [First steps](#first-steps) | Shown up to the fifth snapshot or until every step is done |
| Width of the list of answers | The first width |

The button does not touch your snapshots and benchmarks, the pinned [baseline](#baseline), your [saved models](#saved-models), your [settings profiles](#settings-profiles), a remembered key, or what [Save defaults](#save-defaults) kept.

To return the form for a new snapshot to its first values, change them there and choose **Save defaults** again.

In the terminal, `modelshot config --reset` restores the defaults of a run. How the window looks has no command.

### Tools menu

A menu with actions that belong to no single page. It opens a file, starts the tour, makes an example, reads the list of snapshots again and changes the colors.

Choose **Tools** at the bottom of the sidebar.

| Item | What it does |
| --- | --- |
| **Open snapshot…** | Opens a snapshot from any folder. Ctrl and O does the same. You can also choose a benchmark file here. See [Open a snapshot file](#open-a-snapshot-file). |
| **Take the tour** | Shows the main parts of the application in about one minute, on a simulated example. See [The tour](#the-tour). |
| **Run offline example** | Makes two simulated snapshots and opens them as a comparison. |
| **Rebuild index** | Reads every saved snapshot again and makes a fresh list. See [Rebuild index](#rebuild-index). |
| **System**, **Light**, **Dark** | Choose the colors. See [Theme](#theme). |
| **Keyboard shortcuts** | Shows the list of keys. See [Keyboard shortcuts](#keyboard-shortcuts). |
| **About Modelshot** | Shows the version. **Typeface license** opens the license of the letters on the screen. |

**Run offline example** needs no account, key or network, and costs nothing. Its two snapshots have 12 questions each. The first has only correct answers, the second has some wrong ones, so you can see what a loss looks like. The questions are the same each time.

Each example is saved in a folder of its own inside `examples`, in your [data folder](#data-folder). It is not added to your saved snapshots. To see one of its files later, choose **Open snapshot…**. You can delete these folders at any time.

The example brings its own [baseline](#baseline). It goes when you go to another page of the sidebar or open another snapshot. If you had pinned one of your own, it returns then.

While a run you started is in progress, the menu waits until it ends. A scheduled run does not block it.

In the terminal, each entry is a command of its own, such as `modelshot manual`, `modelshot paths` or `modelshot --version`.

### Keyboard shortcuts

Keys that open pages, move through results and change the size of the text without the pointer. No shortcut starts a run or gives permission to send anything.

To see the list in the application, choose **Tools** and **Keyboard shortcuts**, or press Ctrl and `/`. On a Mac, press Command instead of Ctrl.

| Anywhere | Keys |
| --- | --- |
| New snapshot | Ctrl and N |
| Search everything | Ctrl and F, or Ctrl and K |
| Snapshots | Ctrl and 1 |
| Benchmarks | Ctrl and 2 |
| Schedule | Ctrl and 3 |
| Marketplace | Ctrl and 4 |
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
| Scroll a page | Page Up, Page Down, Home or End |
| Text larger, smaller or automatic | Ctrl and `+`, `-` or `0` |
| Text larger or smaller | Ctrl and the mouse wheel |
| Settings | Ctrl and `,` |
| Close a panel | Esc |
| Show the list of shortcuts | Ctrl and `/` |

| Help | Keys |
| --- | --- |
| Help for the control in use, or for the page | F1 |
| Help for anything on the screen | Ctrl and a click on it |

An outline marks the control that the keyboard is on. If you hold Ctrl for a moment, everything that has an explanation gets an outline. See [Help beside every option](#help-beside-every-option).

What else to know:

- The keys 1, 2, 3, J and K do nothing while you type in a field. The up and down arrows still move the list of answers while you search in it.
- The line between the list of answers and the answer is a control too. Move to it with Tab, then press left or right to change the width of the list. You can also drag it. A double click returns it to its first width.
- The keys of the first table, and those for **Settings** and for the list of shortcuts, wait while a run you started is in progress. They also wait while the **Review answer** form, a file dialog, the search or another panel is open, and while this manual covers the page.
- During [the tour](#the-tour), left and right change the step and Esc ends it.

In the terminal, the only keys are Ctrl and C, which end a run in order.

### Rebuild index

The index is a small file that lets the list of snapshots open fast. Rebuilding reads every snapshot file again and makes a new index. It does not change any snapshot.

Rebuild it when the list does not match the files on the disk:

- You copied, renamed, replaced or deleted files in the `snapshots` folder while the application was open.
- A command in a terminal saved a snapshot while the application was open.
- The Snapshots page shows **Index unavailable. Reading local files directly.** The index is damaged or cannot be opened. The list still works, but can take longer to load.

Choose **Tools**, then **Rebuild index**. With many or large files this can take a while. At the end one of two messages appears:

- **Re-read snapshot files and rebuilt history.** The list is up to date.
- **Re-read snapshot files. The index could not be written, so they are read every time.** The list is right, but the [data folder](#data-folder) cannot be written. Check the permissions of that folder and the free space on the disk.

Modelshot also reads the folder at each start and after each run, so you rarely need this. Only files directly in `snapshots` whose names end in `.modelshot` are listed.

Every file is checked on the way. A file that fails is shown as **Invalid snapshot** and stays where it is. The same snapshot under two names counts once. See [Interrupted, damaged and duplicate files](#interrupted-damaged-and-duplicate-files).

The index is the file `history.sqlite3` in the data folder. It holds file names, times, providers, model names, benchmark names and scores, but no questions or answers. A damaged one is not deleted. It gets a new name that starts with `history-damaged`.

Rebuilding cannot bring back a snapshot whose file is gone. For that you need a [backup](#back-up-or-move-your-data).

In the terminal, `modelshot history --rebuild` does the same and prints the list.

## Files and privacy

### Data folder

One folder on this computer holds everything Modelshot saves for you: snapshots, your own benchmarks, reports and settings. Removing the application leaves this folder in place.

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
| `history.sqlite3` | The [index](#rebuild-index), a list that can be made again. |
| `.lock` | An empty file. With it the application and the terminal take turns when both change something. |

Folders and files appear when they are first needed, so yours may have fewer.

Names that start with `preferences-before-reset`, `saved-before-reset`, `interface-damaged` or `history-damaged` are old files that could not be read. Modelshot keeps them instead of deleting them. The same is true of a file in `benchmarks` that ends in `.damaged`. You can delete them when you do not need what is inside.

On Linux and macOS, Modelshot creates its folders and files so that only your user account can read them. On Windows, the permissions of the parent folder apply.

To use another folder, set the variable `MODELSHOT_HOME` to a full path before you start the application or a command. Both use it. This keeps separate projects apart:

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

Your snapshots exist only on this computer until you copy them. A copy of the data folder is a backup of all of them, and the same copy moves your work to another computer.

To make a backup:

1. Let every run end, then close the application.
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
3. Start the application. The snapshots appear in the list. If the application was open while you copied, choose **Rebuild index** under **Tools**.

The same snapshot under two names counts once. To check one file, give its path to this command:

```sh
modelshot verify before.modelshot
```

An older version of Modelshot may refuse files from a newer one, so install the same version or a newer one.

Keep the data folder itself on a disk of this computer. A run with a real model needs to lock a file there, and some network disks cannot do that. A folder that is copied to a cloud service sends your questions and answers there.

> A backup is not encrypted. Whoever can open it can read every question and answer in it.

### Private information

What stays on this computer, what is sent to others, and what your files can reveal. Modelshot works without an account and sends no usage data.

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

No question goes to a cloud provider before you allow it. See [Where prompts go](#where-prompts-go), [AI judge](#ai-judge) and [Marketplace page](#marketplace-page). A saved report loads nothing from the network when you open it.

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

An [API key](#api-key) is never written to a file of Modelshot. It stays in memory until you close the application. If you tick the box to [remember the key](#remember-a-key), the password store of your system keeps it. That protects the key if someone copies your disk, but not from another program that runs with your account. See [Remember a key](#remember-a-key).

Modelshot also looks for the keys it knows in your texts and files:

- If an answer repeats your key, the answer is discarded.
- A run whose questions or system prompt contain the key does not start.
- A benchmark, a saved model, a settings profile or saved defaults that contain the key are refused.
- A report that contains a key is not saved, whether you typed the key, Modelshot remembers it, or an [environment variable](#api-key) holds it.
- A snapshot that contains the key of an environment variable is not opened. A key that you typed or that Modelshot remembers is not looked for there.

This finds only a complete key of at least 8 characters, not a part of it or a changed form. So never type a key into a question, a model identifier, a system prompt or a command. If others may have seen a key, revoke it on the website of the provider.

Before you remove Modelshot from a computer, untick **Save this key securely in …** for each provider. The password store would keep the [saved keys](#remember-a-key) otherwise.

A checksum in a snapshot shows that the file was not altered by accident. It does not prove who wrote it.

If you find a security problem, do not describe it in the public list of problems. Report it through the [security page](https://github.com/occarjlg6/modelshot/security).

### Damaged preferences

The file with your saved defaults cannot be read, so Modelshot started with safe offline defaults. Your snapshots are not affected, and the old file is kept.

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

In the terminal, `modelshot config --reset` does the same for the preferences, and `modelshot saved reset` for the saved models and profiles. If the application is open, start it again afterwards.

## Command line

### Command line basics

The modelshot command does the work of the application from a terminal. It suits scripts and computers without a screen, and it uses the same saved files.

The command is part of the package with the application. In that folder, type `./modelshot` on Linux and macOS or `.\modelshot.exe` in PowerShell instead of `modelshot`. From the source code, run `cargo fetch --locked` and then `cargo install --path crates/modelshot-cli --frozen`.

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

`modelshot help` and `modelshot --help` list all commands in groups, and the variables and exit codes below. `modelshot snapshot --help` explains the options of one, and `modelshot --version` shows the version.

In this chapter, a word in capital letters stands for a value that you type. Write numbers as in the window: `0.7` or `0,7`, and `1000` or `1,000`. A `\` at the end of a line means that the command continues on the next line. In PowerShell, leave it out and write the whole command on one line.

**The application and the terminal**

What you can do in the window, you can do here. Most sections of this manual have a line that begins with "In the terminal" and names the command. Snapshots, benchmarks, defaults, saved models, settings profiles, remembered keys and the pinned baseline are shared, so a change in one place shows up in the other.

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

To let a long `watch` go on after you close the terminal, start it with `nohup` on Linux and macOS. On Linux, the command `kill` with the number of the process then stops it and saves. On macOS it ends at once, and `modelshot recover` saves the answers.

**Variables for the folders**

| Variable | What it changes |
| --- | --- |
| `MODELSHOT_HOME` | The [data folder](#data-folder). It needs a full path. Without it, the usual folder of your system is used. |
| `MODELSHOT_MARKETPLACE` | The place of the [marketplace](#marketplace-page), an `https` address or a folder. Without it, Modelshot uses its own at `https://api.modelshot.dev/v1/`. |

The application reads both variables too. Set them before you start it. For example, this command creates a second data folder, apart from your own, on Linux and macOS:

```sh
MODELSHOT_HOME="$HOME/trial" modelshot init
```

### Name a snapshot

Every command that reads a snapshot takes the same names for it. You can name a file, the first characters of its ID, the newest snapshot or the pinned baseline.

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

`modelshot baseline SNAPSHOT` pins a snapshot of your `snapshots` folder, as the bookmark beside each snapshot does in the application. Copy a file from another place there first. Without a name it shows the pinned one, and `--clear` unpins it.

### Setup commands

Prepare the data folder, choose the defaults of new snapshots and read this manual. These commands need no key and send nothing.

`init` creates the [data folder](#data-folder) and shows where it is. Every other command creates it too when it needs it. `paths` only shows the places of your files. For a script, `modelshot paths --only snapshots` prints one path and nothing else. The other names are `data`, `preferences`, `index`, `benchmarks`, `saved` and `exports`.

`config` shows your defaults. With an option it changes them, for the application too:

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

The snapshot command asks the questions of a benchmark and saves the answers. The recheck command repeats a saved snapshot once, and the watch command repeats it at a set interval.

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

Use these when you can reach a model only through its own page or program. One command writes a sheet of questions, and the other reads the answers you put into it.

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
| `--subject NAME` | `unknown` | Where the answers came from: `consumer` for a chat application, `local` for a model on your computer, `agent` for a program that works in several steps, `api` for a direct connection, or `unknown`. It is a note and does not change the grades. |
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

Neither command sends anything. What you type into the page of a model goes to its provider.

### Reading commands

These commands show what a snapshot holds, check that its file is intact and compare two snapshots. They send nothing and change nothing.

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

`deterministic` means the automatic rules, `ai` a judge and `human` a person. See [How answers are graded](#how-answers-are-graded). An answer that has no such grade counts as ungraded then.

If the questions of your own benchmark change, each one has a Replay version and a Fresh version. Its number names both then, so the program asks you for one, such as `replay-001` or `fresh-001`.

| Option of `compare` | Default | What it does |
| --- | --- | --- |
| `--details` | Off | Shows everything: the scores and [tests](#changes-by-task-group) of every category, how each run went, the settings that differ and the answers that stayed the same |
| `--diff` | Off | Shows line by line how the two answers to a question differ |
| `--fresh` | Off | Shows the Fresh answers of the newer snapshot too. They have no earlier answer. |
| `--threshold N` | 0.05 | The smallest change that you would care about, 0 to 1. The value 0.05 is 5 percentage points. |
| `--fail-on-regression` | Off | Ends with exit code 1 if any Replay question scored lower, or if none can be compared |

`--fail-on-regression` is for scripts. It reacts to one lost answer, which chance alone can cause. It is not proof that the model changed. See [How sure a comparison is](#how-sure-a-comparison-is). A bad result without this option still ends with 0.

`find` shows the answers that hold all the words, in upper or lower case and with or without accents. It also looks in the question and its name, and a part of a longer word is enough. With `--baseline SNAPSHOT` it looks in the answers of an earlier snapshot too, and `--limit N` changes how many it shows, which is 50.

`verify` takes one or more snapshots. It prints a line with **Verified** for each, or it says what is wrong. It cannot tell who wrote the file.

`inspect` and `compare` also read the examples of the first version, the files of `modelshot demo --legacy`. For those, leave out all options except `--failures` and `--fail-on-regression` of `compare`.

If you read **incompatible runs**, see [Two snapshots cannot be compared](#two-snapshots-cannot-be-compared).

### Grading and review commands

These commands add or repeat a grade without changing the snapshot you name. The result is a new file, so the earlier grade can always be read again.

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

Write a report that others can read without Modelshot, make an image for a post, list the snapshots you have saved, and save the answers of a run that was interrupted.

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
| `--method NAME` | Newest valid grade | Uses only `deterministic`, `ai` or `human` grades. With `ai` and `human` the report leaves out the answers that have no such grade. |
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

Write your own questions with any text editor, try answers on them, and add, read or share the benchmarks of your library. These commands send nothing.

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
| `--rotating` | Gives each question [several versions](#several-versions-of-a-question) |
| `--no-finish` | Does not add the line that asks the model to end with "The answer is: X". In `edit` it goes with `--from` and counts for those questions. For the others, change `ask_to_finish` in the sheet. |
| `--example` | For `new`. Starts from three finished questions. |
| `--rule RULE` | For `new`. [How replies are checked](#how-to-check-the-reply): `short`, `exact`, `json` or `written` |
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

- `list` shows the benchmarks on offer, each with its short name, version, title, summary, number of questions, language, terms and author.
- `show NAME` describes one benchmark, with its author, its versions and its first question. It names an earlier author or earlier terms when the file has them.
- `get NAME` downloads one benchmark, checks it and adds it to [your library](#your-library), where the application finds it too. Doing it twice changes nothing.

`NAME` can have a version, such as `read-sql@1`. Without one you get the newest.

> These three read the list from `api.modelshot.dev` each time, unless you add `--offline` to `list` or `show`. The server sees your network address like any website. They send no key, snapshot or benchmark, and they cost nothing.

| Option | Default | What it does |
| --- | --- | --- |
| `--search WORDS` | All | For `list`. Keeps the benchmarks whose description contains every word. |
| `--language NAME` | All | For `list`. Keeps one language, by its code or its English name, such as `es` or `Spanish`. |
| `--topic NAME` | All | For `list`. Keeps one topic. Repeat it for several at once. |
| `--topics` | Off | For `list`. Shows the languages and topics with the number of benchmarks. |
| `--sort ORDER` | `newest` | For `list`. Starts with the `newest`, or in a marketplace with accounts with `downloads` or `rating`. |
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
| `--terms NAME` | From the benchmark, or `CC-BY-4.0` | The [terms of reuse](#share-your-own-benchmark): `CC-BY-4.0`, `CC0-1.0`, `CC-BY-SA-4.0`, `MIT` or `Apache-2.0`. If the benchmark has others, they stay in the file and in the list, except `Private` and `Check original terms`. |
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

These commands do in the terminal what the marketplace pages do with an account. They share the sign-in with the application, so it is enough to sign in once.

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
| `ratings NAME` | Shows the ratings of a benchmark |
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

Keep the key of a cloud provider, see which models a provider offers, and give a name to the models and settings you use often.

**Which key a run uses**

Without an option, a run takes the key from the environment variable of the provider, a named value that the terminal hands to the programs it starts. If there is none, it takes the key that you saved here or in the application. The variables are `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`, `GEMINI_API_KEY` and `OPENROUTER_API_KEY`.

> A saved key gives no permission. A run with a cloud provider needs `--allow-remote` every time.

| Value of `--key-from` | Where the key comes from |
| --- | --- |
| `auto` | The variable, or else the saved key |
| `env` | Only the variable |
| `saved` | Only the saved key |
| `ask` | You type it. It is not shown or saved. |
| `stdin` | One line of standard input |

**Save a key**

`key` keeps a key in the password store of your system, the same place that the application [uses](#remember-a-key). That works on Windows, and on Linux with GNOME Keyring. On macOS nothing is saved, so use the variable or `--key-from ask`.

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

`models` prints the [list](#models-of-a-provider) that the provider gives. `--search WORDS` keeps some of them, `--model ID` says whether one is in the list, and `--json` prints it for other programs. `key check` and `models` contact a cloud provider only with `--allow-remote`. They send the key and no question.

**Saved models**

```sh
modelshot saved model add ollama llama3.2 --name home
modelshot snapshot --saved-model home
```

`saved model` has `list`, `add`, `edit` and `delete`. They change the [saved models](#saved-models) of the application too.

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

These commands help you plan a careful study. They check whether the levels of difficulty behave as planned, estimate how many questions you need, and test the protection for submitted programs.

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

`sandbox` has no options. It checks whether this computer can run Rust programs written by a model in an isolated container, which needs Docker on Linux. It prints the name of the required image, which is the prepared system inside the container. Modelshot never downloads it by itself. If something is missing, the command names it and ends with exit code 1. Runs without `--execute-code` do not need it. See [Code execution](#code-execution).

## When something goes wrong

### The app does not start

What to do if no window appears, or if the application closes at once. Your saved snapshots are not affected.

Start the application from a terminal and read the last line. It names what is missing.

```sh
modelshot-desktop
```

If the application came as a package, open the terminal in its folder. On Linux type `./modelshot-desktop`, on a Mac `./Modelshot.app/Contents/MacOS/modelshot-desktop`. The line starts with `Modelshot desktop`. On Windows the application prints nothing, so run `.\modelshot.exe init` in PowerShell. It shows the messages about the data folder.

| The line contains | What to do |
| --- | --- |
| **A graphical session is required.** | The terminal has no screen, for example on a remote computer. Start the application from the desktop, or use the [command line](#command-line-basics). |
| **Missing Linux keyboard libraries.** | Install the packages below. |
| **MODELSHOT_HOME must be an absolute path** | The variable holds a short path such as `work`. Write it in full, such as `/home/ana/work`, or remove the variable. |
| **could not find a user data folder. Set MODELSHOT_HOME** | The system does not report a home folder. Set the variable. See [Data folder](#data-folder). |
| **local storage error** | The data folder cannot be created or read. The rest of the line gives the reason, such as a missing permission or a full disk. |
| **Failed to open connection to X server** | The variable `DISPLAY` names a screen that does not answer. Start the application from a terminal inside your desktop. |
| Another text with **winit** or **glutin** | The graphics driver or the desktop session has a problem. Update the driver. On Linux, also install the packages below. |

On Debian or Ubuntu:

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

On Windows the application needs Direct3D 12. If no window appears there, update Windows and the graphics driver.

If the system says that the program cannot run, the package may be for another processor or system. Take the one for yours. The packages are not signed by a verified publisher, so your system may warn you. Keep its protection on, and never dismiss a warning that the application is damaged or harmful. Compare the package with its checksum on the [Releases page](https://github.com/occarjlg6/modelshot/releases), or build the application from the source code.

If the window opens but looks wrong, with text that is too large or too small, press Ctrl and `0`. See [Text size](#text-size). To return the whole look to its first state, use [Restore defaults](#restore-defaults).

If the window opens with a message, the application works:

- **The pinned snapshot is missing or changed, so nothing is pinned now. Choose a baseline in Snapshots.** The file was moved, deleted or edited. Pin another [baseline](#baseline).
- **Could not read preferences.json. Started with offline defaults.** See [Damaged preferences](#damaged-preferences).
- **Could not open**, then the name of a file that you opened together with the application. See [A file does not open](#a-file-does-not-open).

### A run does not start

What to do if the button for a run stays gray, or if a message appears instead of a run. In both cases no question was sent and nothing was charged.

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
| **This is not a whole key. Copy it again, without spaces.** | Part of the key is missing, or something else was copied with it. |
| **OpenAI did not accept this key. Copy it again or create a new one.** | The provider refused the key. Look in your account whether it still exists. |

If the list of models does not appear, you can still start the run. **Load models** only helps you to choose a name, and you can type the exact name instead.

| Message | What to do |
| --- | --- |
| **Nothing answers at http://127.0.0.1:8080. Start the server, or change its address in Advanced settings.** | The [server](#server-address) on this computer does not run, or uses another port. |
| **Could not reach OpenAI. Check the internet connection and try again.** | Check your connection, and a firewall or proxy if you have one. |
| **OpenAI is limiting requests. Wait a moment and try again.** | Wait, or type the name. |
| **OpenAI does not let this key list models. You can still type the exact ID.** | The key has limited rights. It may still work for a run. |
| **Your local server asks for a key, and Modelshot sends none to local servers.** | Turn off the key in the settings of that server. |
| **The list of Ollama is empty. You can still type an exact ID.** | No model is installed there. Install one first. |

If the key cannot be remembered, it stays usable until you close the application. So you can start the run and look at this later. The password store is the program of your system that keeps passwords. See [Remember a key](#remember-a-key).

| Message | What to do |
| --- | --- |
| **Your key is saved. The password store is locked.** | Choose **Unlock** and enter the password that your system asks for, or type the key for this session. |
| **The password store stayed locked, so the key was not saved.** | Tick the box again and enter the password in the window of your system. |
| **No password store answers on this computer, so the key was not saved.** | On Linux, Modelshot needs GNOME Keyring in your desktop session. Without it, enter the key after each start. |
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
- **the run ended early, because the file for its answers took no more** often means a full disk. The answers that had arrived are saved. Make room and take a new snapshot.
- **the snapshot is saved in** a file, **but the file with the answers of its run could not be moved away** means that nothing is missing. Delete the file that ends in `.pending`.
- **the schedule ended after 1 of 3 runs** and a reason appear when `watch` ends early. The message then names the command that goes on with the runs that are left. Add the other options you gave. If the amount of `--stop-at` is used up, there is no such command.

### Requests fail

What it means if a provider or a server gives an error instead of an answer. A failed request leaves an answer without a grade, and it never counts as wrong.

If not one answer arrived in full, the message starts with **No answer could be graded.** and gives the reason of the first failure:

| Reason | What to do |
| --- | --- |
| **The provider did not accept the API key (HTTP 401).** | The key is wrong or revoked, or may not use this model. HTTP 403 and HTTP 400 API_KEY_INVALID mean the same. Enter another [API key](#api-key). |
| **The local server asks for a password or a key (HTTP 401).** | Turn that off in the server. Modelshot sends no key to a server on this computer. |
| **The provider turned the request away because of its rate limit.** | This is HTTP 429. You sent too many requests in a short time, or the quota or credit of your account is used up. Wait, or check your account. |
| **The model or the address was not found (HTTP 404).** | Check the [model identifier](#model-identifier) letter by letter. |
| **The provider returned an error (HTTP 500).** | Numbers from 500 mean a problem at the provider. Try again later. If it is a server on this computer, look at what the server itself says. 400 means that the model does not exist under this name, or that it does not take an option, such as [temperature](#temperature) or [reasoning effort](#reasoning-effort). Correct the [identifier](#model-identifier), or leave the option empty. |
| **The provider could not be reached.** | Check your internet connection. |
| **The local server did not answer.** | Start the server on this computer, and compare its port with the [server address](#server-address). |
| **The model did not answer in time.** | Raise [Timeout](#timeout), or check that the server is not overloaded. |
| **The answers were cut off at the output token cap.** | Raise the [output token cap](#output-token-cap). A model that thinks before it answers needs more room. |
| **The provider reported a refusal instead of an answer.** | The model or a filter declined. Another model may answer. |
| **The reply could not be read as an answer.** | Check that you chose the right provider for this server. |
| **The provider did not confirm that its answer was complete.** | Read the replies in **Answers**. The server ends them in an unusual way. |
| **The reply repeated a credential, so it was discarded.** | The answer contained your key. Create a new key and revoke the old one. |

If only some requests failed, open the snapshot, choose **Answers** and then **Ungraded**. Beside each answer stands a status, such as **Timeout** or **Rate limited**. [Response statuses](#response-statuses) explains each one. **Ungraded** also lists complete answers that wait for a [review](#review-an-answer).

The HTTP number is a code in the reply of the server. You find it under **Response metadata** below an answer, after the word `finish`, as in `HTTP 429`.

Modelshot gives up early, so that a problem does not cost more. The remaining questions are then listed as **Not sent**. If some answers had arrived, a message starts with **Modelshot gave up after earlier failures**, with the number of requests that were not sent and the reason. With a [limit in USD](#stop-after-reported-usd), a run also ends when the cost of its last request is not known. The message then starts with **The last request failed and its cost is not known** or **The provider did not report the whole cost of the last request**. Modelshot gives up:

- after HTTP 401, 403 or 400 API_KEY_INVALID
- after a reply that repeats your key
- after the same failure three times in a row, if it is **Timeout**, **Rate limited**, **Transport error** or **Provider error**
- if the provider asks for a wait that is longer than 30 seconds or than your timeout

What arrived before the failure stays in the snapshot. Solve the problem and take a new snapshot, or [recheck](#recheck) the same baseline again. [Retries](#retries) repeats a request after a short failure by itself, but each attempt can be charged.

> A request that timed out or was stopped may still be charged. Check the usage page of your provider before you repeat a run.

If a run ended without a snapshot:

- **The run was not saved as a snapshot. Solve the problem and choose Recover offline in Snapshots to save the answers that are kept.** The first part of the message names the problem, such as a full disk, and says if the last answer is lost.
- **A run was interrupted** on the Snapshots page means that the application closed during a run. **Recover offline** saves the answers that arrived and sends nothing. See [Interrupted, damaged and duplicate files](#interrupted-damaged-and-duplicate-files).

If a schedule ends early, the message starts with **The schedule stopped.** The runs before it are saved.

| Reason | What it means |
| --- | --- |
| **No answer could be graded.** | In the last run no answer arrived in full. The reason stands behind it and is explained in the table above. Solve the problem, then start the [schedule](#schedule) again. |
| **The run ended early.** or **Capture failed or stopped early.** | Some answers arrived in the last run, but Modelshot gave up before the end. Open its snapshot, solve the problem, then start the schedule again. |
| **Provider-reported spending reached the session stop threshold.** | The amount in [Stop after reported USD](#stop-after-reported-usd) was reached. |
| **The provider did not report the whole cost of the last run, so the spending stop cannot work.** | A charge was missing, or another account pays a part of it. Look at your account for the cost before you start again. |

If you read **The marketplace is not available**, the list of benchmarks could not be read. It comes from `api.modelshot.dev` and needs an internet connection. The page gives the reason, such as **Check your internet connection and try again.** or **It received too many requests. Try again in a few minutes.** Choose **Try again** when the cause is gone. Benchmarks that you downloaded before work without a connection. See [Marketplace page](#marketplace-page).

### A file does not open

What the message means if Modelshot refuses a file. It checks every file before it shows it, and the file itself stays as it is.

No tool repairs a damaged snapshot, so keep a [backup](#back-up-or-move-your-data).

The message starts with **Could not open** and the name of the file. In a terminal it starts with **cannot read** and gives the reason in shorter words, such as **The file was changed or damaged after it was saved.** For a snapshot, the application adds one of these:

| Message | What it means and what to do |
| --- | --- |
| **There is no such file.** | It was moved, renamed or deleted. If the list still shows it, choose **Rebuild index** in **Tools**. |
| **Snapshot SHA-256 mismatch.** | The content changed after it was saved, by an edit or by a damaged copy. Copy the file again from its source. |
| **Invalid JSON document.** | The file is cut off, or it is not a snapshot. |
| **Invalid snapshot JSON** | Parts of the file are missing or unknown. It may come from a newer version of Modelshot. |
| **Unsupported schema or grading version.** or **Unsupported benchmark version.** | A newer version wrote it. Update Modelshot. |
| **Inconsistent evidence, execution cases, configuration or scoring.** | The parts of the file do not fit together. Do not trust its scores. |
| **The saved tasks differ from the generator output.** | The questions are not the ones that this seed gives. Do not trust its scores. |
| **Snapshot exceeds the 64 MiB limit.** | The file is too large to be opened. |
| **Snapshot I/O failed** | The disk or the system refused to read it. The rest of the line gives the reason, such as a missing permission. |
| **Refusing to use or save data containing a provider credential** | The file holds an API key that you use on this computer. Others may have seen it, so revoke that key at its provider. |

A file in your `snapshots` folder that fails is listed as **Invalid snapshot** on the Snapshots page. See [Interrupted, damaged and duplicate files](#interrupted-damaged-and-duplicate-files).

If you drop a file on the window, one of these can appear:

- **Wait for the end of this run, then drop the file again.** A run is in progress.
- **Save or cancel this review, then drop the file again.** The form **Review answer** is open.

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

When you save a file, **already exists. Choose a new filename to preserve the original** or **Report already exists. Choose a different filename.** means that the name is taken. Modelshot never replaces an existing file with a result. **Could not save report** is followed by the reason.

### Two snapshots cannot be compared

A comparison is fair only if both snapshots asked the same questions in the same way. Otherwise Modelshot refuses it and shows what differs.

The page then says **These snapshots cannot be paired, because they did not ask the same questions in the same way.** The table below it marks each line with **Same** or **Differs**:

| Line | What has to match |
| --- | --- |
| **Answers** | Both **Simulated** or both **Real** |
| **Benchmark** | The same benchmark and version, size, level and extra tasks |
| **Replay seed** | The same number. It decides which questions are asked. |
| **Attempts** | The same number of attempts for each question |
| **Grader** | The same version of the rules that give the points |

What to do:

- If **Answers** differs, choose two snapshots of the same kind. A simulation says nothing about a real model.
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
- **observed a lower replay task score.** This is the result you asked for with `--fail-on-regression`, not a defect.

### A benchmark is not accepted

What to correct if Modelshot refuses a benchmark that you write, import or download. A benchmark is a set of questions with their expected answers.

While you write a benchmark, the [benchmark editor](#benchmark-editor) names the problem beside the field or the question:

| Message | What to do |
| --- | --- |
| **Give the benchmark a name.** | Fill in the name. It needs at least one letter from A to Z or one digit. |
| **Select at least one question.** or **Add a question.** | Tick a question in the list, or write one. |
| **A benchmark holds up to 50 questions. Remove some.** | Divide the questions between two benchmarks. |
| **This asks the same as question 3.** | Change or remove one of the two. |
| **Add the correct answer.** | The [check of the reply](#how-to-check-the-reply) needs something to compare with. |
| **This cannot be checked as a short answer.** and what to do | The chosen check reads only one line, and an answer made only of signs can match an empty reply. Shorten the answer, or choose another check. |
| **Shorten the question to 96 KiB.** | The text is too long. The limits are 8 KiB for the answer, 4 KiB for the explanation and 1 KiB for each criterion. |
| **Write 3 to 128 versions of this question.** | See [Several versions of a question](#several-versions-of-a-question). |
| **Say what a good answer must do.** | A question that a person or an AI judges needs 1 to 12 criteria. |
| **Write the answer as JSON, such as {"city": "Paris"}.** | Use 1 to 12 named fields inside curly brackets. |
| **Your library already has this version. Write another one.** | Raise the number. See [Version and credits](#version-and-credits). |
| **Fill in the four credits, each on one line.** | Author, license, source and how you chose the questions. |

One KiB is 1024 plain letters. Accented letters and other scripts take more room.

For questions from a spreadsheet:

- **Save the spreadsheet as CSV and choose that file, or copy its two columns and paste them in a new benchmark.** Modelshot does not read the file of a spreadsheet program directly. CSV is a simple text form that spreadsheet programs can save.
- **Every line needs a question and its answer. Copy both columns at once.** No line that you pasted has both.
- **This file is larger than 1 MiB. A benchmark holds up to 50 questions, so keep only their rows.**

See [Questions from a spreadsheet](#questions-from-a-spreadsheet).

For a benchmark file, the message names the file, then **invalid benchmark:** and the reason. These words mean only that the benchmark breaks a rule. Ask its author for a corrected file, or correct it yourself:

| Message | What it means |
| --- | --- |
| **supply a name, version and 1 to 50 families** | The name or version is missing, is longer than 64 signs or has other signs than letters, digits, `-`, `_` and `.`, or the number of questions is wrong. A family is one question with its versions. |
| **expected schema 1 and one unique identifier per problem** | Two questions have the same ID, or a newer version of Modelshot wrote the file. |
| **provide author, license, source and selection as single lines** | A credit is empty or has a line break. |
| **duplicate prompt, empty or oversized field** | Two questions are equal, a field is empty, or a text is too long. |
| **invalid category, skill, difficulty** and more | The topic, the skill or the level of a question is missing or not allowed, or the number of its versions is. A level is 1, 2 or 3. Every question has one version, or every question has 3 to 128. |
| **BBEH requires a versioned manifest** | The file has a question that is checked as a [short answer](#how-to-check-the-reply), but no credits. |
| **written tasks need 1 to 12 explicit criteria** | A question for a judge has no criteria or too many. |
| **json_fields expects an object with 1 to 12 named fields** | The expected answer is not a list of named values. |
| **json_fields variants in a family must use the same field names** | The versions of one question have different field names in their expected answers. |
| **executable pack content is unsupported** | A benchmark may hold only text, never a program. |
| **community pack SHA-256 mismatch** | The file was changed after it was saved. Get the original again. |
| **It is larger than the limit of 4 MiB** | The file is too large. Divide it into two benchmarks. |

A text such as **unknown field**, **missing field** or **invalid JSON or unexpected field type** comes with a line and a column. It points at a typing mistake in the file. A file that contains your API key is refused too.

In your library and in the marketplace:

- **This file cannot be read** marks a benchmark in [your library](#your-library) that was damaged or changed. Import or download it again.
- **This benchmark cannot be used: it differs from the one in the list. Refresh the list and try again.** The file was changed after the list was read. Choose **Refresh** on the [Marketplace page](#marketplace-page).
- **3 benchmarks need a newer version of Modelshot.** They are left out of the list. The others work as usual.

An accepted benchmark has the right form. That does not mean that its expected answers are right, so [try an answer](#try-an-answer) and look at a [preview](#preview-a-benchmark) before you use it.
