# Modelshot manual

Press F1 or select a question mark in the app to open the section for a control. Shortcuts are written with Ctrl. On macOS, use Command.

## Get started

### Overview

Modelshot asks a language model your questions, grades the answers and saves them as a check. Checking again on another day shows whether the model answers worse, and on which questions.

Your own questions are the same in every check. In the terminal and in the files, a check is a snapshot and a question set is a benchmark.

A lower result does not show that the model changed. Sampling, settings and missing answers also move it. See [Interpreting score changes](#interpreting-score-changes).

Modelshot measures the model behind the API of a provider or a local server. It does not see a change that affects only an app, such as Claude Code, Codex or Antigravity, or only its subscription.

Checks stay on this computer. Questions leave it only when you run a cloud model or a local server that forwards them. See [Data sent to providers](#data-sent-to-providers).

### Quickstart

See two simulated checks. The example works offline, without an account or an API key.

1. Select **See an example** on the start page or in **Menu**.
2. Read the first line: **It got worse**. Before, 22 of 25 answers were right. Now 15 are.
3. Select a question to compare both answers with the right one.

The 25 questions are about the messages of an online shop. **Statistics** shows the same result in detail: the score falls from 91.7% to 73.4%, eight answers went from right to wrong and one the other way, and the exact test reports **Change detected** (p = 0.039).

To check a real model, select **Add a model** and follow the [three steps](#new-check). Cloud providers may bill the check.

In the terminal: `modelshot demo`.

### Guided tour

Eight steps through a simulated comparison. The tour sends no requests.

Start it on the start page, in **Menu** or in [Settings page](#settings-page). Move with the arrow keys and leave with Escape. Your open check, form and [earlier check](#earlier-check) come back afterwards.

The two example files are saved under `examples` in the [data folder](#data-folder), not in your list of checks.

In the terminal: `modelshot demo` creates the same example.

### First steps

A list on the page with all checks: tour, first check, first repetition and first question set of your own.

It disappears when all four are done or when you save a sixth check. **Hide** removes it earlier. To show it again, turn on **First steps** in [Settings page](#settings-page).

In the terminal: `modelshot snapshot`, `modelshot recheck latest` and `modelshot benchmark new --out quiz.json`.

### Your models

The start page shows each model that you have checked, with its last result.

A card compares the first check of the model with the last one: how many answers were right **Before** and **Now**, and whether the [exact test](#interpreting-score-changes) finds a change. Select the card to open the [result](#result), or its bin to [delete the model](#delete-a-model).

**Add a model** starts a [new check](#new-check). The button below the cards leads to [All checks](#all-checks). Checks with other questions of the same model have a card of their own.

In the terminal: `modelshot history`.

### Menu

Leads to everything that is not on the current page: search, all checks, question sets, the marketplace, the schedule, the tour, the manual and the settings.

While a check that you started is in progress, only the manual is available. Scheduled checks do not block the app, and the bar beside the menu shows their progress.

If you prefer a sidebar that is always in view, change [Navigation](#navigation).

In the terminal: `modelshot --help` lists the commands. The app and the terminal use the same files.

### Interface overview

The bar at the top has the name of the app, which leads to your models, the arrows to go back and forward, and the menu.

What is needed less often stays closed until you ask for it:

- **More options** in a [new check](#new-check) holds the limits, the settings of the requests and other questions.
- **More** in a [result](#result) holds the schedule, the statistics, the images and the reports.
- After a file is saved, **Show in folder** opens its location.

With the [sidebar](#navigation) on, a bookmark marks the [earlier check](#earlier-check), and **Schedule** shows **Active** while a schedule waits.

In the terminal: `modelshot --help` lists the commands. The app and the terminal use the same files.

### Back and forward

Moves through the last 50 pages, checks, tabs and manual sections of this session. Forms and filters are restored.

Use the arrows beside Modelshot, Alt+Left and Alt+Right, or the side buttons of the mouse. On macOS the keys are Command+Left and Command+Right. In a text field they move the cursor instead.

Going back never starts a check and never restores an authorization. Navigation is off during a check that you started and while a dialog is open.

### Search

Finds pages, settings, checks, models, question sets, manual sections and the answers of the open check. It works offline.

Press Ctrl+K or Ctrl+F, type part of a name and press Enter. Selecting a setting shows it without changing it. Selecting an action starts it, but search never sends questions or authorizes a check.

Answers are searched only in the open check, from two letters on, with up to 50 matches.

In the terminal: `modelshot find SNAPSHOT WORDS` for answers, `modelshot history --search WORDS` for checks, `modelshot manual WORDS` for help.

### Contextual help

Opens the manual at the section for a control, without activating the control.

- Hover over a question mark for a summary, or select it to open the section.
- Hold Ctrl to outline every control that has help, and click one.
- Press F1 for the focused control or the current page.

The manual opens beside the page, or over it in windows narrower than about 1,160 points. **Read the whole manual** shows it as a page and **Save as PDF…** exports it.

In the terminal: `modelshot manual WORDS`, or `--help` after any command.

### Closing Modelshot

Closing asks for confirmation if a check, a schedule or unsaved text would be lost.

During a check, Modelshot waits for the current request and saves its response. **Close now** exits at once. The answers received earlier can be [recovered](#interrupted-damaged-and-duplicate-files) at the next start.

> A request that was already sent to a cloud provider can still finish and be billed.

Closing ends the [schedule](#schedule) and removes unsaved [API keys](#api-key) from memory. A check form is kept only through [Save defaults](#save-defaults).

On macOS, Command+Q and signing out close the app without confirmation. An unsaved question set is restored at the next start. Reviews, ratings and reports are not.

In the terminal: Ctrl+C once finishes the current request and saves the answers. Twice exits at once.

### Glossary

Terms with a specific meaning in Modelshot.

| Term | Meaning |
| --- | --- |
| Check | The questions, answers, settings and grades of one day. A snapshot in the terminal. |
| Question set | A list of questions with their answers. A benchmark in the terminal. |
| [Before](#earlier-check) | The check that a result is compared with. A baseline in the terminal. |
| Right | The answer earned every point of its question, which the terminal calls full credit |
| Wrong | The answer earned fewer points, even if a part of it is right |
| [Replay](#replay-score) | Questions repeated word for word in every check |
| [Fresh](#fresh-score) | Questions that are new in each check |
| [Coverage](#graded-coverage) | Share of the planned answers that have a grade |
| [Format-only](#format-only-answers) | Right content in the wrong format, scored as wrong |
| [Exact test, p](#interpreting-score-changes) | Probability of a split at least this uneven if gains and losses were equally likely |
| [Attempt](#attempts-per-task) | One response to a question |
| [Judge](#ai-judge) | A model that grades written answers |
| [Regrade](#regrade-offline) | Applying the automatic rules again to saved answers |
| [Seed](#seed) | Number that selects the generated questions |
| [Version of a question](#question-versions) | One of several variants of the same problem |

## Saved checks

### All checks

Lists the saved checks with their Replay and Fresh scores, the newest first.

- A score such as **4/6 graded** is incomplete and covers only the graded answers. A dash means that the track has no questions.
- The bookmark makes a check the one that [later checks are compared with](#earlier-check). It moves to the top, and every other row offers **Compare with the earlier check**.
- The folder icon [opens a file](#open-a-check-file) from another folder.

To delete one check, delete its file. **Details** shows the path under **File**. To delete all checks of a model, see [Delete a model](#delete-a-model). Modelshot cannot restore deleted files.

In the terminal: `modelshot history` lists the checks and `modelshot inspect SNAPSHOT` shows one.

### Delete a model

Removes a model from the start page and deletes the files of all checks on its card.

Select the bin on the card, or open the result and select **More** › **Delete model…**. A dialog says how many checks will be deleted. This cannot be undone, and the files do not go to the trash.

- Checks of the same model with other questions are on another card and stay.
- [Saved models](#saved-models), question sets, API keys and exported reports stay.
- A model with an [active schedule](#active-schedule) cannot be deleted. Stop the schedule first.

In the terminal: `modelshot delete MODEL` lists the checks of the model with all question sets. Add `--yes` to delete them, or `--benchmark NAME` to choose one set.

### Open a check file

Opens a check from any folder. The file is verified first and never modified.

Press Ctrl+O, drop the file on the window or pass its path to `modelshot-desktop`. Dropping files does not work on Linux with Wayland. The limit is 64 MiB.

Opened files are not added to the list. To add one, copy it to `snapshots` in the [data folder](#data-folder).

Verification detects changed content and recalculates the automatic grades. It does not prove who created the file or that a model wrote the answers. See [A file does not open](#a-file-does-not-open).

In the terminal: `modelshot inspect FILE`.

### Score history

Charts the Replay and Fresh scores of comparable checks over time. It needs at least two complete ones.

A series has the same provider, model, settings, question set, attempts and grading rules. Changing the timeout or the request limit starts a new series. Partial, recovered, reviewed and regraded checks are left out.

Points are spaced evenly in the order of the checks, not by elapsed time. Select a point to open its check.

In the terminal: `modelshot trend`, or `modelshot trend SNAPSHOT` for another series.

### Earlier check

The check that new ones are compared with. It is also the one that a new schedule repeats.

A result calls it **Before**. Modelshot chooses it by itself: [Check again](#check-again) compares with the check that it repeats. To choose another one, select the bookmark in **All checks** or above an open check. Choosing does not change the file, and an active schedule keeps the check that it started with.

- A partial check can bias every comparison. Prefer a complete one.
- A file outside the data folder stays chosen only until you close Modelshot.
- If the file is moved, changed or deleted, no check is chosen.

In the terminal: `modelshot baseline SNAPSHOT` chooses it, `modelshot baseline` shows it and `modelshot baseline --clear` leaves none.

### Simulated and partial tags

Tags beside the model name show where the answers come from and whether any grade is missing.

| Tag | Meaning |
| --- | --- |
| **Simulated** | Scripted answers, not a real model. Cannot be compared with real checks. |
| **Partial** | At least one planned answer has no grade. The score covers the rest and can be biased in either direction. |
| **Recovered** | Saved from an interrupted check, with every answer graded. |

To find the gaps, open **Answers** and select **Ungraded**. Modelshot cannot ask only the missing questions again. Fix the cause and check again.

In the terminal: the same tags read `SIMULATED` and `PARTIAL`.

### Interrupted, damaged and duplicate files

The page with all checks reports checks that did not finish, files that fail verification and copies of the same check.

- **A check was interrupted**: the answers received are in a `.pending` file. **Recover offline** turns them into a check and sends nothing. The first unanswered request may have been billed.
- **Damaged file**: the file is damaged, was edited, exceeds 64 MiB or was written by a newer version. It stays on disk but not in the list. [Open it](#a-file-does-not-open) for the exact error.
- **Duplicate files counted once**: open the row to see the paths.

If a check is still active in another window or terminal, wait for it or stop it there before recovering.

In the terminal: `modelshot history` lists these files and `modelshot recover FILE` recovers a check.

## Check a model

### New check

Asks a model your questions and saves the answers. It has three steps.

1. **Model**: choose the [provider](#provider) and the [model](#model-identifier), and paste the [API key](#api-key) if it needs one.
2. **Questions**: write [your questions](#your-questions) with their right answers, or choose others under **More options**.
3. **Check**: agree to what is sent and what it may cost, and select **Check now**.

Nothing is sent before the last step. **More options** holds the [limits](#review-requests), the [settings of the requests](#advanced-settings) and [Save defaults](#save-defaults). The numbers at the top lead back to a step.

For a first test of a cloud model, set [Max requests](#max-requests) to 2. The check sends at most two requests, which may be billed, and is **Partial**.

To repeat an earlier check, use [Check again](#check-again) instead.

In the terminal: `modelshot snapshot`.

### Your questions

Write your own questions and the answer that counts as right for each one. Every check asks the same ones.

Type a question and its answer in each row, or copy two columns of a spreadsheet and paste them in the first field. **Use 25 example questions** fills the list with questions to try. A question set holds up to 50.

- Ask for one short answer: a number, a word or an option. The [short answer](#grading-method) rule compares it.
- Include every fact that the model needs. It sees only the question.
- With fewer than 6 questions, any change can be chance. With 25, only large drops are noticed.

The questions are saved in [your library](#your-library) when the check starts. To change them later, open the result and select **More** › **Change the questions**. Another version of the questions starts a new series, because only checks with the same questions can be compared.

For questions with several values, written answers or several versions, use the [question set editor](#question-set-editor).

In the terminal: `modelshot benchmark new --out quiz.json`, then `modelshot benchmark save quiz.json`.

### Provider

The service or program that runs the model. It determines where questions are sent and who may bill them.

| Provider | Runs on | Needs |
| --- | --- | --- |
| **Anthropic** (Claude), **OpenAI**, **Google Gemini** | Cloud | [API key](#api-key) |
| **OpenRouter** | Cloud, on the servers of other providers | [API key](#api-key) |
| **Ollama** | This computer | A running server and an installed model |
| **Local server** | This computer | A server with an OpenAI-compatible API that accepts requests without a key |
| **Simulation** | This computer | Nothing. Answers are [scripted](#simulated-responses). |
| **Manual import** | Anywhere | [Answers you collect](#manual-import) |

Switching providers keeps the question set and the request settings and clears the authorization. Only OpenRouter reports the cost of each request.

OpenRouter has been tested with real models. The direct connections to Anthropic, OpenAI and Google Gemini have been tested with prepared replies only.

In the terminal: `modelshot snapshot --provider NAME`, with `ollama`, `compatible`, `openai`, `openrouter`, `anthropic`, `gemini` or `mock`.

### API key

Authenticates requests to a cloud provider. Modelshot sends the key only to that provider and never writes it to its own files.

To set a key, select **Get a key**, create one at the provider and paste it into the field. A chat subscription may not include API access. The key stays in memory until you select **Remove key** or close Modelshot, unless you [save it](#remember-a-key).

The key can also come from an environment variable: `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `GEMINI_API_KEY` or `OPENROUTER_API_KEY`. A key in the field takes precedence. `.env` files are not read.

**Key ready** means that a key is present. **Key accepted** means that the provider returned its model list with it.

> Do not enter a key anywhere else. Model names and system prompts are saved in the check, and not every key can be recognized.

In the terminal: `modelshot snapshot --key-from ask` prompts for the key. Otherwise the environment variable is used first, then the saved key.

### Remember a key

Stores the key in the password store of the operating system. Without it, the key is forgotten when you close Modelshot.

| System | Store |
| --- | --- |
| Windows | Windows Credential Manager |
| Linux | GNOME Keyring, protected with a password |
| macOS | Not supported. Use an environment variable. |

Select **Save this key securely in …** below the key. A saved key takes precedence over an environment variable in the app. Clear the box to delete the saved copy.

> Programs that run under your account may be able to read the store. Do not save keys on a shared account.

On Linux, Modelshot checks that the keyring file is encrypted before saving. If the store is locked, select **Unlock**. If it has no password or is not available, the key works for this session only.

In the terminal: `modelshot key save PROVIDER`, `modelshot key list` and `modelshot key forget PROVIDER`.

### Model identifier

The exact name of the model in the API of the provider. It can differ from the name in a chat app.

- **OpenRouter** uses `VENDOR/MODEL`.
- **Google Gemini** uses the name without `models/`.
- **Ollama** and **Local server** use the name of the installed model.

Select **Load models** to choose from a [list](#model-list). A name that is not in the list is sent as typed, and a wrong one fails with **Provider error**.

An alias can point to a newer model later. The check also records the model and version that the provider reports.

Length: 1 to 256 bytes.

In the terminal: `modelshot snapshot --provider ollama --model llama3.2`.

### Model list

Loads the models of the provider. It sends the key of a cloud provider, but no question set questions.

Select **Load models**, type to filter and press Enter. The list is kept in memory until the key or the address changes.

- **Deprecated** and **Retires** mark models that may stop answering. Hover for the date.
- **Other uses, like images, sound or batches** holds models that are unlikely to fit.
- A key may be allowed to run a model and not to list it. In that case type the identifier.

The request does not count toward [Max requests](#max-requests). Providers do not state whether it is free.

In the terminal: `modelshot models --provider PROVIDER`, with `--allow-remote` for a cloud provider.

### Saved models

Models that you keep to reuse their provider, identifier and server address. API keys are not included.

Select **Save this model** below the identifier and **Choose a saved model** above the providers. **Manage…** opens the list to rename or delete entries. Existing checks are not affected.

The list holds up to 200 models and is stored in `saved.json` in the [data folder](#data-folder), as plain text.

In the terminal: `modelshot saved model list` and `modelshot snapshot --saved-model NAME`.

### Simulated responses

Scripted answers that show how scoring works without a model.

| Choice | Result | Name in the terminal |
| --- | --- | --- |
| **All correct** | Every answer is right | `mock:perfect` |
| **Some incorrect** | Two of every six answers are wrong | `mock:regressed` |
| **Some unavailable** | Two of every six answers are missing, so the check is **Partial** | `mock:flaky` |

When you repeat the offline example, **Example model** gives the scripted answers of the example again.

In the terminal: `modelshot snapshot --model mock:regressed`.

### Question set size

The number of built-in questions. More questions detect smaller changes, take longer and may cost more.

| Size | Replay and Fresh | Input, about |
| --- | --- | --- |
| **Quick** | 6 and 6 | 14,000 tokens |
| **Standard** | 25 and 25 | 95,000 tokens |
| **Thorough** | 50 and 50 | 240,000 tokens |

Use **Quick** to test a connection. With the default six questions per track, neither score has a 95% interval. The exact test reaches its threshold only if all six Replay answers go from right to wrong, or all six the other way.

The questions cover programming, math, reasoning, instruction following and context, and are generated on this computer from a [seed](#seed).

Choose the size under **More options** in the second step of a [new check](#new-check). A repeated check keeps the size of the first one.

In the terminal: `modelshot snapshot --preset standard`, or `--pack NAME` for your own question set.

### Advanced settings

Request limits, generation settings and question options. The list depends on the provider and the question set.

[Extra tasks](#extra-tasks) and [Difficulty](#difficulty) apply to built-in question sets. [Reasoning effort](#reasoning-effort) applies to every connection except Google Gemini. Repeated and scheduled checks keep the questions, so they show only request settings.

A red outline marks an invalid value. Decimals accept a point or a comma.

In the terminal: `modelshot snapshot --help` lists all settings.

### Extra tasks

Adds one Replay and one Fresh question of another kind to a built-in question set.

| Task | The model has to | Graded by |
| --- | --- | --- |
| **Written rubric** | Explain a policy in free text | [A person or an AI judge](#review-an-answer) |
| **Rust submission** | Write a Rust program | Tests in a [container](#code-execution) |
| **Multi-file repair** | Fix two errors in three files | Automatic rule, without running code |

An ungraded answer makes the check **Partial**. Each extra task forms a group of one. If that group enters the [Fresh comparison](#fresh-score), no interval is available.

In the terminal: add `--writing`, `--code` or `--repository` to `modelshot snapshot`.

### Difficulty

Higher levels use longer lists, more rules and longer documents.

**Mixed** combines the three levels. If scores stay near 0% or 100%, choose another level so that changes become visible. A single question of level 3 can have 32,000 input tokens. With level 3, **Quick** has about 64,000 instead of 14,000.

Default: **Mixed**. Values: **Mixed**, 1, 2 or 3. Only checks with the same difficulty can be compared.

In the terminal: `modelshot snapshot --difficulty 2`.

### Attempts per task

Asks each question several times, in separate requests. The question score is the average of its graded attempts.

Attempts show how much answers vary under identical settings. They multiply the requests: with 3 attempts, **Quick** sends 36 instead of 12. The exact test is available only with one attempt.

Default: 1. Range: 1 to 10.

In the terminal: `modelshot snapshot --repeats 3`.

### Seed

Selects the generated questions. The seed is not sent to the model and does not make its answers repeatable.

Leave the field empty to take a seed from the clock. The same seed gives the same questions if the size, difficulty, extra tasks and Modelshot generator are the same.

When you check again, **Fresh seed** affects only the Fresh questions. If it would repeat earlier questions, Modelshot uses another seed and records both.

Default: **Automatic**. Range: whole numbers from 0 to 18446744073709551615.

In the terminal: `modelshot snapshot --seed 42`.

### Settings profiles

A named set of request settings to reuse with other models.

A profile holds the [Output token cap](#output-token-cap), [Max requests](#max-requests), [Retries](#retries), [Timeout](#timeout), [Temperature](#temperature), [Top p](#top-p), [Reasoning effort](#reasoning-effort) and, if you include it, the [System prompt](#system-prompt). It does not hold the model, the question set, the spending stop or a key.

Select **Save as profile…** to store the current settings. Applying a profile resets the settings that it does not define, except the system prompt, and clears the authorization.

> If a profile includes instructions for the model, they are sent with every request and saved in each check.

The app and the terminal share up to 200 profiles in `saved.json`.

In the terminal: `modelshot saved profile list` and `modelshot snapshot --saved-profile NAME`.

### Server address

The address of Ollama or your local server. It has to be on this computer.

Only `http` is accepted. Defaults: `http://127.0.0.1:11434` for Ollama and `http://127.0.0.1:8080` for Local server. Write another port as `http://127.0.0.1:1234`, without a path such as `/v1`. `localhost` and `[::1]` also work.

Select **Load models** to test the connection.

In the terminal: `modelshot snapshot --endpoint URL`.

### Output token cap

The maximum length of an answer in tokens. An answer that reaches the cap is cut off and not graded.

Some providers count hidden reasoning as output, so a low cap can leave the answers of a reasoning model cut off or empty. A higher cap raises the possible cost of each request. With Ollama it also takes more memory, because the context must have room for the whole answer.

Default: 4,096. Range: 1 to 32,768.

In the terminal: `modelshot snapshot --max-output-tokens 8192`.

### Retries

Repeats a request after a connection failure, a timeout or a server error. Wrong answers are never retried.

> Every retry may be billed and counts toward [Max requests](#max-requests).

Modelshot waits 0.5, 1 and 2 seconds, or longer if the provider asks for it. If the provider asks for more than 30 seconds or more than the [timeout](#timeout), the check stops. [Stop after reported USD](#stop-after-reported-usd) turns retries off.

A rate limit needs no retry, because the check [waits and continues](#check-progress).

Default: 0. Range: 0 to 3.

In the terminal: `modelshot snapshot --retries 2`.

### Timeout

The longest wait for a response, in seconds. A request that times out has no answer and is not graded.

Raise it for slow reasoning models or a local model that has to load first. The provider may still finish and bill a request that timed out here.

Default: 90. Range: 1 to 900.

In the terminal: `modelshot snapshot --timeout-seconds 180`.

### Temperature

Controls how much answers vary. Lower values are more consistent, but 0 does not guarantee identical answers.

Leave the field empty to use the default of the provider. Some models reject this setting. Keep it constant between checks, because it can change the scores.

Default: not sent. Range: 0 to 2, or 0 to 1 for Anthropic.

In the terminal: `modelshot snapshot --temperature 0`.

### Top p

Limits sampling to the most likely tokens whose probabilities add up to this value.

Leave the field empty to use the default of the provider. Some models reject this setting or its combination with [Temperature](#temperature).

Default: not sent. Range: 0 to 1.

In the terminal: `modelshot snapshot --top-p 0.9`.

### Reasoning effort

How much a reasoning model thinks before it answers. Higher levels take longer and can use more billable tokens.

**none** asks for an answer without reasoning. It is faster and cheaper, and the scores usually leave more room to show a change. A check without reasoning cannot show a change that affects only the reasoning.

OpenAI, OpenRouter and Local server take every level. Ollama and Anthropic take only **none**, and Google Gemini takes no level. A model can reject a level or ignore it without notice. If answers are truncated, raise the [Output token cap](#output-token-cap).

Default: not sent. Values: **none**, **minimal**, **low**, **medium**, **high** and **xhigh**.

In the terminal: `modelshot snapshot --reasoning-effort none`.

### System prompt

Sets the instructions sent before every question. Use the ones of your application to test the model under the same conditions.

Instructions can change scores. A prompt such as "always explain your answer" conflicts with questions that require only a number. The prompt adds input tokens to every request.

> The prompt is saved in the check in full. Do not include keys or private data.

When you switch providers, this setting is not sent until you select **Send it here too**.

Default: empty. Limit: 16 KiB.

In the terminal: `modelshot snapshot --system TEXT` or `--system-file FILE`.

### Save defaults

Keeps the current choices as the defaults of new checks, in the app and in the terminal.

Saved: provider, model, server address, question set size, extra tasks, attempts and output token cap.

Not saved: every other setting, API keys and authorizations. For those settings, use a [profile](#settings-profiles).

In the terminal: `modelshot config --provider PROVIDER --model MODEL` saves them and `modelshot config` shows them.

### Questions in a check

Each request holds one question, without earlier answers. Replay questions are sent first, then Fresh.

| Skill | Task |
| --- | --- |
| **Rust iterators** | Give the output of a program |
| **Integer reasoning** | Calculate a number |
| **Precedence** | Order letters from clues |
| **JSON constraints** | Return a filtered and sorted list as JSON |
| **Two hop retrieval** | Find a value through two tables |
| **Fictional policy** | Apply invented rules to a case |

**More options** › **Request details and questions** shows the exact prompts before a check. Expected answers stay hidden. A schedule can show only the Replay questions, because the Fresh ones are chosen at each check.

In the terminal: `modelshot snapshot --dry-run --show-questions`.

### Data sent to providers

Shows where the questions go. Cloud providers receive them only after you authorize a check.

| Destination | What happens |
| --- | --- |
| **Stays on this computer** | Simulation. Nothing is sent. |
| **You collect the answers** | Manual import. Modelshot sends nothing. |
| **Goes to a server on this computer** | Ollama or Local server. The server may forward the questions to a cloud service without Modelshot knowing. |
| **Goes to Anthropic** or another provider | Encrypted connection to the provider. OpenRouter passes the questions to another host. |

A request holds the model identifier, one question, the system prompt and the generation settings. Expected answers, grading rules and seeds are never sent to the tested model. The [AI judge](#ai-judge) does receive the expected answer and the criteria.

No server of Modelshot receives questions, answers or keys from a check. For other connections, see [Private information](#private-information).

In the terminal: the line that starts with `Goes to` in `modelshot snapshot --dry-run`.

### Code execution

Runs the Rust programs written by the model, to grade them. Each runs in a Docker container without network or access to your files.

> Containers share the kernel of the system and are not a perfect barrier. Leave this off if you do not accept that risk.

It requires Docker on this computer with Linux containers. Modelshot does not download the image. On Linux or macOS:

```sh
digest=996ea1f6b13cbc7c6af06cca5e109a178aadc9717bfcd58ca64240f9bbc15e7c
docker pull rust@sha256:$digest
modelshot sandbox
```

On Windows, write the digest directly after `sha256:`.

Select **Run Rust submissions only with verified Docker limits** before each check. The permission is never saved. Without it, programs are saved and not graded, and they cannot be run later.

Limits: 1 processor, 768 MiB of memory, 15 seconds to compile and 3 seconds to run. Errors of the program score zero. A timeout or a Docker failure leaves it ungraded.

In the terminal: `modelshot sandbox` checks Docker and `modelshot snapshot --execute-code` allows it for one check.

### Manual import

Grades answers that you collect elsewhere, for example in a chat app.

1. Choose **Manual import** and a question set, and select **Prepare answer sheet…**.
2. Send each `prompt` of the sheet in a new conversation.
3. Replace `null` in `answer` with the response, as a JSON string: `\n` for a line break, `\"` for a quote and `\\` for a backslash.
4. Enter a **Model name**, select **Import answers…** and choose the sheet.

```json
{
  "task": "replay-001",
  "attempt": 1,
  "prompt": "The question, already filled in",
  "answer": "First line\nSecond \"quoted\" line"
}
```

> Keep the `.private.json` file beside the sheet. It holds the expected answers, so do not give it to the model.

An answer that stays `null` is **Missing** and not graded. An empty string is graded as wrong. Do not change other fields or the order. The limit is 32 KiB for each answer.

Manual imports cannot be scheduled. [Check again](#check-again) prepares a new sheet.

In the terminal: `modelshot prepare --out FILE` and `modelshot import FILE --model NAME`.

## Review and start

### Review requests

What a check can send at most: requests, output tokens and an estimate of the input tokens. The last step of a check has it among its options, and a schedule shows it before it starts.

- **Requests**: questions × attempts × (1 + retries), up to [Max requests](#max-requests).
- **Output tokens**: requests × [output token cap](#output-token-cap).
- **Input tokens**: an estimate for the full plan with all retries. A request limit does not lower it.

For schedules, requests cover all checks but token counts cover one check. Apply the provider's input and output rates separately, then multiply the estimated cost of one check by the number of checks.

**Request details and questions** shows the settings that will be sent and the full prompts. **Not set** lists settings left to the provider, whose defaults may change.

In the terminal: add `--dry-run` to `modelshot snapshot`, `modelshot recheck` or `modelshot watch`. With `--show-questions` it also prints the prompts.

### Max requests

The highest number of requests in a check, retries included. It does not cap the cost.

Questions beyond the limit are **Over the limit** and the check is **Partial**. Replay questions are sent first, so a low limit can leave out all Fresh questions. In a schedule, the limit applies to each check.

Repeated and scheduled checks inherit the limit. Remove it after a test.

Default: empty, the full plan. Range: whole numbers from 1.

In the terminal: `modelshot snapshot --max-requests 20`.

### Stop after reported USD

Stops the check once the charges reported by OpenRouter reach this amount. The last request can exceed it.

> This is not a guaranteed limit. Set a spending limit in your account at the provider.

If OpenRouter omits the charge or reports separate billing through a linked account, Modelshot stops. A failed request can still incur charges. Setting this threshold disables [retries](#retries).

In a schedule, the amount covers all checks together. A repeated check starts with the amount of the earlier one, which for a scheduled check is the balance left at that time.

Default: empty, no stop. Range: more than 0, with up to 18 decimals.

In the terminal: `modelshot snapshot --stop-at 0.50`.

### Authorize a check

Permits sending the questions to a cloud provider and paying for the check. The permission is never saved.

Enter an [API key](#api-key), select the box and then **Check now**. The box starts empty every time. In a schedule, one authorization covers all checks. Changing a limit or the key, or leaving the page, clears it.

> Modelshot cannot promise what a check will cost. Set a spending limit in your account at the provider before you start.

Only OpenRouter reports the cost of each request, and it can be incomplete. For other providers, check your account.

Local servers and simulations need no authorization.

In the terminal: `--allow-remote` authorizes one `modelshot snapshot`, or the whole schedule in `modelshot watch`.

### Check progress

Requests are sent one at a time. You can stop a check and keep the answers received.

**Stop** waits for the current request, which may be billed, and marks the rest **Cancelled**.

When the provider limits requests, the check waits for the time that the provider names, or for 5 to 60 seconds, and sends the question again. The time left is on the page. Refused requests do not count toward [Max requests](#max-requests).

A check stops by itself when:

- three requests in a row fail in the same way, retries included
- the provider rejects the key, or a response contains it
- the quota is used up, or a question would wait more than five minutes for a rate limit
- after another error, the provider asks for a longer wait than [Retries](#retries) allows
- it reaches [Max requests](#max-requests) or [Stop after reported USD](#stop-after-reported-usd)

Each answer from a real model is written to disk when it arrives, so an interrupted check can be [recovered](#interrupted-damaged-and-duplicate-files).

In the terminal: Ctrl+C stops after the current request.

## Repeat and schedule

### Check again

Asks the same questions another day and compares both results.

1. Open the result and select **Check again**.
2. Agree to send the questions and pay for the answers, if the provider needs it.
3. Select **Check now**.

The model, its settings and the limits are those of the earlier check. **Change model or settings** opens them. To ask another model the same questions, open **More** in the result and select **Try another model**.

The check that you repeat becomes the [earlier check](#earlier-check). A simulation cannot be compared with a real check.

In the terminal: `modelshot recheck SNAPSHOT`.

### Schedule

Repeats a check at a fixed interval while Modelshot is open. It repeats the earlier check that you choose.

1. In a result, open **More** and select **Check every day**. Or open the page and choose a check under **Check to repeat**.
2. Set the [interval](#interval), the [number of checks](#number-of-checks) and the [first check](#first-check).
3. Select **Review schedule**, check the limits and select **Start schedule**.

One authorization covers all checks. The key is kept in memory until the schedule ends.

> Closing Modelshot ends the schedule. It cannot wake the computer or keep it from sleeping.

Simulated and real answers cannot be mixed. To schedule a real model from a simulated check, select **Prepare that check** first. Manual imports cannot be scheduled.

In the terminal: `modelshot watch SNAPSHOT --every 6h`.

### Interval

The time between the starts of two checks. They never overlap.

Choose a preset or type a whole number with a unit: `s`, `m`, `h`, `d` or `w`, for example `90m`. Starts that fall into another check are skipped. After the computer sleeps, one overdue check starts and the rest are skipped.

Default: `24h`. Range: 1 second to 365 days.

In the terminal: `modelshot watch SNAPSHOT --every 6h`.

### Number of checks

How many checks the schedule makes, including an immediate first one.

Seven checks of **Quick** send up to 84 requests without retries. The review page shows the total.

Default: 7. Range: 1 to 100,000.

In the terminal: `modelshot watch SNAPSHOT --every 6h --runs 7`.

### First check

Starts the first check at once instead of after one interval.

Later checks keep the time of day at which you start the schedule.

Default: off.

In the terminal: `modelshot watch SNAPSHOT --every 6h --start-now`.

### Active schedule

Shows the next start and the progress of the schedule. The rest of the app stays available.

Every check repeats the one that the schedule started with and is compared with it, not with the last one. A slow decline therefore adds up.

A scheduled check waits for a check that you started. Only one schedule can be active. **Stop schedule** finishes the current request and saves its answer.

A schedule stops early if a check has no complete responses or a response marked **Not sent** or **Discarded**. It also stops if reported charges reach the [spending threshold](#stop-after-reported-usd) or Modelshot cannot verify them. Reaching [Max requests](#max-requests) alone does not stop the schedule.

In the terminal: `modelshot watch` prints the next start. Ctrl+C stops it.

## Results

### Result

What a check says about the model: whether it answers worse than before, how many answers are right and which ones are not.

| First line | When |
| --- | --- |
| **It got worse**, **It got better** | The [exact test](#interpreting-score-changes) finds a change, in this direction |
| **No clear change** | The difference is small enough to be chance, or there are too few questions |
| **22 of 25 right** | There is no earlier check to compare with |

**It got worse** is about the answers, not about the cause. Settings, routing and chance can also move them.

Below stand the questions that were right before and are wrong now, then the ones that changed the other way. Select a question to read the right answer and what the model said each time. An answer that is missing or has no grade is not counted. A note says how many answers are wrong [only for the format](#format-only-answers).

**Check again** repeats the questions. **More** has the rest: the schedule, other questions or models, images, reports and the other tabs.

In the terminal: `modelshot compare BASELINE LATEST`, or `modelshot inspect SNAPSHOT` for one check.

### Statistics and details

The tabs behind the result. The button More opens them, and so do the keys 1 to 4.

- **Statistics** (key 2): scores, answer map and caveats.
- **Answers** (key 3): each question with its response and grade.
- **Details** or **Analysis** (key 4): settings and scores by group.

Switch between **This check** and **Compare** at the top. The bookmark compares [later checks](#earlier-check) with the open one. **Share** creates an [image](#share-an-image) and **Export report** a [file](#export-a-report).

In the terminal: `modelshot inspect SNAPSHOT` or `modelshot compare BASELINE LATEST`.

### Compare two checks

Compares a check with an earlier one of the same question set. The model and the request settings may differ.

Select **Compare** and choose the checks under **Before** and **Now**. The line below the name of the model gives the time of both. A check that you [repeat](#check-again) is compared by itself.

If the two cannot be paired, a table marks what **Differs**:

| Row | What has to match |
| --- | --- |
| **Answers** | Both simulated or both real |
| **Question set** | Question set and version, size, difficulty and extra tasks |
| **Replay seed** | The seed of the Replay questions |
| **Attempts** | Attempts for each question |
| **Grader** | The version of the grading rules |

To get a matching pair, open the earlier check and select **Check again**.

Checks in the first file format can only be compared with each other, through **Export report**, and cannot be repeated.

In the terminal: `modelshot compare baseline latest`.

### Replay score

The average score on the questions that are identical in every check. This is the score to follow over time.

Each question scores points earned divided by points available, averaged over its graded attempts. All graded questions weigh the same. Questions without a grade are left out, so read the score together with its [coverage](#graded-coverage).

A comparison uses only attempts that were graded by the same method in both checks. **Every graded answer:** shows the score of each check alone if it differs.

Changes are in percentage points (**pp**). If one of six equally weighted questions drops from every point to none and the others stay unchanged, the score goes down by 16.7 pp.

In the terminal: `modelshot inspect SNAPSHOT` and `modelshot compare BASELINE LATEST`.

### Fresh score

Fresh measures performance on new questions. When you check again, the Fresh sample excludes all prompts of the earlier check. Other checks can share prompts.

Modelshot averages the graded attempts for each question, then groups questions by category, skill and difficulty. A group counts only if both checks have grades in it and all use the same grading method. Each group mean is weighted by the planned number of questions in that group.

Fresh has no exact test. For the interval, Modelshot resamples questions independently within each group and check.

A 95% interval requires at least 12 graded questions per check across the included groups, with at least two per group in each check. Scores must vary enough within groups. Modelshot omits the interval for regraded copies or if any Fresh prompt in the latest check appears anywhere in the earlier check.

With complete grades and no extra tasks, **Thorough** meets the sample size requirements. **Standard** needs a fixed [difficulty](#difficulty).

In the terminal: `modelshot compare BASELINE LATEST --fresh` includes the latest Fresh responses.

### Graded coverage

The share of planned answers that have a grade. Answers without a grade are not counted as wrong.

With **4/6 graded** and a score of 100.0%, two results are unknown. The score can be biased in either direction.

Common causes are [failed requests](#response-statuses), written answers that wait for a [review](#review-an-answer) and programs that [did not run](#code-execution).

In the terminal: `modelshot inspect SNAPSHOT --only ungraded --list`.

### Format-only answers

Counts answers with the right content in the wrong format. They still score as wrong.

For **Exact text** and **JSON fields**, Modelshot extracts the final answer without looking at the expected one, for example from bold text, a code block or the last line, and then compares both.

- **Format-only**: the extracted answer matches.
- **Unclear**: no single final answer could be extracted, as in "42 or 43".

If the count rises between two checks, check those answers before you read the drop as a loss of ability. A comparison says how many questions scored lower only for the format, and how many answers have the right content in any format. The score does not change.

In the terminal: `modelshot inspect SNAPSHOT` shows the counts, and `--skills` shows them by skill.

### Interpreting score changes

The exact test compares how many answers went from right to wrong with how many went the other way. The exploratory 95% interval estimates the change in mean score, including partial credit.

**Exact test.** McNemar's test counts only answers that changed between right and wrong, and an answer is right only with full credit. A drop from 100% to 75% counts as one loss. A drop from 75% to 50% does not count.

For a fixed number of such changes, the p-value is the probability of a split at least as uneven as the observed one, in either direction, assuming independent pairs and equally likely gains and losses.

| Verdict | Meaning |
| --- | --- |
| **Change detected** | p is at or below the **5% threshold**. The difference is larger than random variation usually explains. The [result](#result) then says **It got worse** or **It got better**. |
| **No clear change** | p exceeds 0.05. The difference could be random variation. This does not show that nothing changed, because a small question set can miss a real difference. |
| **Nothing to test** | No answer changed between right and wrong. Partial scores may still have changed. |
| **No exact test** | Several attempts for each question, no comparable answers, or a regraded copy of the same check. |

With five answers that went wrong and none the other way, p = 0.0625. With six, p = 0.03125. Reversing both numbers gives the same p-value.

**Exploratory 95% interval.** Modelshot takes 4,000 bootstrap samples of the per-question differences, drawing with replacement. It computes the mean difference for each sample. If the interval includes zero, the direction is uncertain. There is no interval for a regraded copy, fewer than 12 comparable questions or too little variation in the paired differences.

- p is not the probability that nothing changed, and a small p does not prove that the model changed. Settings and routing also affect answers.
- The 5% threshold applies to one comparison. Repeated tests can increase the chance of at least one false positive. This includes the checks of a [schedule](#schedule).
- Correlated errors on similar questions can make the evidence look stronger than it is.
- If more than 85% of the answers of a check are right, whatever their format, Modelshot reports that. A weaker model could score the same, so a change can go unnoticed. Use a higher [difficulty](#difficulty) or, if the model takes it, the [reasoning effort](#reasoning-effort) **none**.

In the terminal: `modelshot compare BASELINE LATEST` reports the verdict and, when available, the counts and p-value.

### Model and reasoning changes

Two notes below a result: the server named another model, or the model reasoned much less or more. They help to explain a change and do not count in the result.

| Note | When it appears |
| --- | --- |
| Another model | You asked for the same model, and the server gave another name or version than before with some answers. The note counts them and shows the names. |
| Less or more reasoning | You sent the same request, and the reasoning tokens for the same questions changed by at least 10%. More questions moved in that direction than random variation usually explains. |

Less reasoning does not mean worse answers, and a smaller model can reason more than a larger one. Read the questions that changed before you draw a conclusion.

The names and the tokens are the ones that the provider reports. Ollama and some local servers do not report reasoning tokens. With Anthropic, the note needs two checks made with a version later than 0.3.0-alpha.1.

In the terminal: `modelshot compare BASELINE LATEST`.

### Answer map

One marker for each answer, in rows by category. Select a marker to open the answer.

For one check, the map is called **Every answer**. In a comparison it is called **Changes by question**, and the arrows show how each score differs from the one before.

| Marker | Meaning |
| --- | --- |
| Red with a down arrow | **Scored lower** than before |
| Green with an up arrow | **Scored higher** |
| Amber with a dash | **Lost its grade** |
| Gray with a plus sign | **Newly graded** |
| Gray with two arrows | **Grading method changed**, so the scores are not compared |
| Pale green with a check mark | **Right** |
| Pale red with a cross | **Wrong** |
| Red outline with lines | [Format-only](#format-only-answers) |
| Dashed outline | **Ungraded** |

The legend counts attempts and the summary counts questions, so the numbers can differ. With the keyboard, use Tab, the arrow keys and Enter.

In the terminal: `modelshot inspect SNAPSHOT --list`.

### Answers

Lists the answers of a check, or the Replay answers of a comparison, with filters by result.

**Changed** shows answers whose score, grade or grading method changed. **Search answers** looks in IDs, categories and skills. To search the text of the responses, use [Search](#search).

Move with Up and Down, or K and J. Drag the divider to resize the list.

In the terminal: `modelshot inspect SNAPSHOT --list`, with `--only below` or `--only ungraded`.

### Answer details

The question, the expected answer, the response and the reason for each lost point.

In a comparison, **Before** and **Now** highlight what differs. **Why this score** lists the points by rule. For **Exact text** and **JSON fields** it separates **Content** from **Format**, and **Read as** shows the answer that was extracted.

- **Response metadata**: status, reported model, latency, tokens and cost.
- **Tests and diagnostics**: the test cases of a program and the errors of the sandbox.
- **Original and review history**: earlier grades.

A complete answer without a score waits for a [review](#review-an-answer), or its program did not [run](#code-execution).

In the terminal: `modelshot inspect SNAPSHOT --task ID`, with `--text` for the full texts.

### Response statuses

What happened to each request. Only complete responses are graded, and failed requests are not counted as wrong.

| Status | Cause |
| --- | --- |
| **Complete** | The whole response arrived. |
| **Missing** | The answer sheet had no answer. |
| **Timeout** | No response within the [timeout](#timeout). |
| **Rate limited** | The provider limits requests. |
| **Transport error** | The connection failed. |
| **Provider error** | The provider returned an error. |
| **Refused** | The provider reported a refusal or a filter. |
| **Truncated** | The [output token cap](#output-token-cap) or the context of the model was reached. |
| **Over the limit** | [Max requests](#max-requests) or the [spending stop](#stop-after-reported-usd) was reached. |
| **Cancelled** | You stopped the check before this question. |
| **Interrupted** | The check ended before the answer was saved. |
| **Not sent** | The check stopped after earlier failures. |
| **Discarded** | The response contained your API key. |
| **Unconfirmed** | The server did not confirm that the response was complete. |
| **Invalid response** | The response could not be read or exceeded 32 KiB. |

> A failed request may have been billed, above all after **Timeout** or **Interrupted**.

See [Requests fail](#requests-fail) for solutions.

In the terminal: `modelshot inspect SNAPSHOT --only ungraded`.

### Grading

How points are assigned. Most answers are graded by a rule, and written answers by a person or an AI judge.

| Rule | Points |
| --- | --- |
| **Exact text** | 1 if every character matches |
| **JSON fields** | 1 for the set of keys and 1 for each correct value |
| **Short answer** | 1 if the final answer matches |
| **Written answer** | 1 for each criterion that is met |
| **Rust program** | 1 for a successful exit with one output line per test, plus 1 for each of the 30 tests passed |

Built-in JSON and policy questions use **JSON fields**, and the others **Exact text**. See [Grading method](#grading-method) for the rules in detail.

**Short answer (BBEH v1)** is an older rule, kept so that existing question sets stay comparable. It accepts only an answer alone on the first line, or after the exact words `The answer is` or `The final answer is`, without bold.

In the terminal: `modelshot inspect SNAPSHOT --task ID` shows the points by rule.

### Review an answer

Grades a written answer or replaces an automatic grade. The review is saved as a new check and the original stays unchanged.

1. Select a **Complete** answer in **Answers**.
2. Select **Judge this answer**, or **Review answer** if it already has a grade.
3. Enter your name and, for each criterion, **Passed** or **Did not pass** with a reason.
4. Select **Save review**.

An answer without criteria is right or wrong. In a comparison, review the same question in both checks, because grades by different methods are not compared.

> Your name and reasons are saved in the check and appear in full reports.

In the terminal: `modelshot review SNAPSHOT` lists the answers that wait, and `--task ID` opens one.

### Record

The origin of the check, its reported cost and the verification of its file.

- **Saved**: when it was made, reviewed or regraded, in UTC.
- **Design**: questions by track and difficulty. **6 Replay (2/2/2)** has two for each level.
- **Spending**: the reported cost. If it is not available or incomplete, check your account at the provider.
- **Kind**: first check, repeated check, review, regrade or recovery.
- **Integrity**: **SHA-256 verified** means that the content matches its checksum. It does not show who created the file.

In the terminal: `modelshot inspect SNAPSHOT` shows the record and `modelshot verify SNAPSHOT` checks the file.

### Regrade offline

Applies the automatic rules again to the saved answers. It sends no requests and runs no code.

A new check is saved only if a grade changes. Reviews are kept, and missing answers stay without a grade.

In the terminal: `modelshot regrade SNAPSHOT`.

### AI judge

A second model that grades written answers. It runs from the terminal, and the app shows its verdicts and cost.

```sh
modelshot judge FILE --task replay-007 \
    --provider ollama --model NAME
```

> The judge receives the question, the expected answer, the criteria and the response. A cloud judge needs `--allow-remote` and may bill each request.

A response can mislead the judge. Check its reasoning under **Why this score**. An unusable verdict leaves the grade unchanged.

Judge costs are separate from the costs of the check. The new check includes earlier judgments and their charges. Adding totals across copies counts those charges more than once.

In the terminal: `modelshot judge SNAPSHOT --task ID --provider PROVIDER --model MODEL`.

### Scores by skill

The score and coverage of each skill in one check.

**Range within task** is the average gap between the best and the worst attempt at a question. It needs several [attempts](#attempts-per-task).

In **Quick**, each row is a single question. Do not draw conclusions about a skill from it.

**Possible ceiling · all perfect** and **Possible floor · all zero** mark skills with at least 12 questions in which a change in one direction could not be seen.

In the terminal: `modelshot inspect SNAPSHOT --skills`.

### Model and configuration

What was requested from the provider and what the provider reported back.

**Requested** lists the settings of the check. **Not set** marks settings left to the provider.

**Returned** lists the model, version, host and token counts that the provider reported. For Ollama it includes the digest and the quantization of the model file. **Latency** is measured by Modelshot and includes retries, but not the wait for a rate limit. **Not reported** does not mean zero or off.

Identical names and versions do not prove that the same model served both checks.

In the terminal: `modelshot inspect SNAPSHOT`.

### Changes by task group

Compares each category of the two checks, with its change, interval and exact test.

A category counts only comparable answers, so its score can differ from the score of the check alone. A hollow point has no interval. Hover over it for the reason.

Use p for **Replay, all**. For a single category use the value under **Holm**, which corrects for testing several categories at once. It does not correct for checks repeated over time.

In the terminal: `modelshot compare BASELINE LATEST --details`.

### Limits of a comparison

Lists what can bias a comparison: missing grades, changed settings and repeated Fresh questions.

Before you report a change, check the coverage, the settings that differ and the changed answers. Then [check again](#check-again) later to see whether it persists.

| Warning | Meaning |
| --- | --- |
| **SIMULATED** | Scripted answers, not a real model. |
| **PARTIAL** | Answers that had a grade in the earlier check have none now. |
| **Excluded** | Number of answers that could not be compared. |
| **Reversed order** | The two checks are swapped. |
| **The second check is not a direct repetition** | It did not repeat this one. The questions still match. |
| **Both checks hold the same answers** | One is a regraded or reviewed copy, so there is no test and no interval. |
| **The AI judge or its settings are not the same** | Different judges can grade the same answer differently. |
| **Not the same person graded both checks** | Different people can grade the same answer differently. |
| **Fresh prompts overlap** | A Fresh prompt in the latest check already appears in the earlier check. Fresh scores are descriptive only. |
| **Fresh operation counts differ** | The mix of Fresh questions changed. Rely on Replay. |
| **Replay and fresh scores diverged further** | The gap grew by at least 5 points. This alone does not show that the model had seen the questions. |

**Settings that differ** shows the values of both checks. **Fresh operations by design level** counts the kinds of Fresh questions in each.

In the terminal: `modelshot compare BASELINE LATEST --details`. The option `--method` compares only one grading method.

### Export a report

Export a check or comparison as a single HTML file. Open it offline in a browser with JavaScript enabled.

| Option | Contents |
| --- | --- |
| **Full evidence** | Questions, answers, settings, costs and reviews |
| **Aggregate only** | Scores, coverage and warnings, without texts or names |

> A full report contains everything in the check. Check it for private data before you share it. The scores of an aggregate report can still identify a check.

**Include history** adds the scores of earlier comparable checks. A report cannot be repeated, so keep the check.

In the terminal: `modelshot export SNAPSHOT`, with `--redact` for the aggregate report.

### Share an image

Creates a PNG of the result, without questions or answers. Nothing is uploaded.

Select **Share**, then **Copy image**, **Save image…** or **Copy text**. The image shows the scores, the number of questions, the interval if there is one, and the model, settings and time. It is always in English.

- A simulated result is marked **SIMULATED, NO REAL MODEL**.
- The name of your own question set is hidden unless you select **Show the name of the question set**.
- The server address, costs and names of reviewers are left out.

On Linux, paste the image before you close Modelshot.

In the terminal: `modelshot share SNAPSHOT`, with `--baseline BASELINE` for a comparison and `--copy` for the clipboard.

## Question sets

### Question sets page

Lists the built-in sizes, your library and a public example.

Select a question set to preview its questions. **New question set** opens the [editor](#new-question-set), **Import question set…** opens a [file](#import-a-question-set) and **Browse the marketplace** lists [shared question sets](#marketplace-page).

In the terminal: `modelshot benchmark list`.

### Your library

The question sets saved on this computer, with one entry for each version.

Select an entry to preview, use, edit or export it. To delete one, delete its `.modelshot-pack` file from `benchmarks` in the [data folder](#data-folder). Checks keep their own copy of the questions.

In the terminal: `modelshot benchmark list` and `modelshot benchmark add FILE`.

### Import a question set

Opens a question set file or a table of questions. The file is checked first, and no code in it is executed.

| File | Result |
| --- | --- |
| `.modelshot-pack` | Opens a [preview](#preview-a-question-set). **Add to library** saves a copy. Limit: 4 MiB. |
| `.csv`, `.tsv`, `.txt` | [Imports the rows](#import-from-a-spreadsheet) as questions. Limit: 1 MiB. |
| `.xlsx`, `.ods`, `.numbers` | Not supported. Save the table as CSV first. |

A file with errors is refused with the reason. **community pack SHA-256 mismatch** means that the file changed after it was saved. **This question set needs a newer version of Modelshot.** means that you have to update.

A valid checksum does not show who wrote the questions, whether the answers are right or whether you may share them.

In the terminal: `modelshot benchmark add FILE`.

### Public example

30 published reasoning questions from BIG-Bench Extra Hard: arithmetic in several steps, spatial reasoning and order of events.

They are harder than the built-in questions. A check uses about 32,000 to 36,000 input tokens. The questions do not change, so there is no Fresh score.

- The questions are graded with [Short answer (BBEH v1)](#grading). Add a [System prompt](#system-prompt) such as `End your reply with one line in this form: The answer is: …` and keep it in every check.
- Models may have seen these questions in training. The selection is unofficial and small, so its scores are not comparable with published ones.

License: [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). The spatial questions include text from [SpatialEvalLLM](https://github.com/runopti/SpatialEvalLLM), Copyright (c) 2024 Yutaro Yamada, under the [MIT License](https://github.com/runopti/SpatialEvalLLM/blob/main/LICENSE). Keep both notices if you share the questions.

In the terminal: `modelshot snapshot --pack example`.

### Preview a question set

Shows the questions, expected answers, grading methods and credits. Nothing is sent.

**Use in a new check** selects the question set for a check and **Edit** opens a copy in the [editor](#question-set-editor). **Source and verification** shows the origin and the checksum.

To ask only some questions, select **Edit**, clear the rest and select **Save new version**.

In the terminal: `modelshot benchmark show NAME --questions`.

### Export a question set

Saves a question set as a file for another computer. Nothing is uploaded.

Open the preview and select **Share a copy** › **Export question set…**. The other person selects **Import question set…**.

> The file contains every question and expected answer as plain text. Check it for private data. Questions that become public may enter the training data of models.

In the terminal: `modelshot benchmark export NAME --out FILE`.

## Marketplace

### Marketplace page

Lists question sets shared by other people. Browsing and downloading are free and need no account.

Select a row for the details. **Downloads** charts the last 30 days. A rating average needs at least five ratings. Neither shows that the answers are right.

> The server `api.modelshot.dev` receives your network address and the requests for lists and files. It counts downloads by day without recording who made them. No API key, check or question set of yours is sent.

The list is stored for offline use and loaded again when it is more than a day old. **Refresh** loads it now. Nothing is requested until you open this page.

To use another list, set `MODELSHOT_MARKETPLACE` to a folder or an `https` address before you start Modelshot. See [Marketplace commands](#marketplace-commands).

In the terminal: `modelshot marketplace list`.

### Find a shared question set

Filters the list by text, language and topic, on this computer.

The search looks in the title, description, author, topics and skills, not in the questions. All words have to match, and accents do not matter. The list can be sorted by date, downloads or rating.

In the terminal: `modelshot marketplace list --search WORDS`, with `--topic NAME`, `--language en` or `--sort recent-downloads`.

### Question set details

The author, license, skills and a sample question of a shared question set.

- **Author** is the name that the publisher wrote. **Published by** is the GitHub account.
- **View all questions** shows them with their expected answers. Read them before you rely on a score.
- **Earlier author** names the source of an adapted question set, whose license still applies.

In the terminal: `modelshot marketplace show NAME`.

### Download a shared question set

Checks the file against the list and saves it to your library.

Select **Download**, then **Use in a new check**. The question set also works offline from then on. A new version is saved beside the earlier one. Only checks of the same version can be compared.

If the file differs from the list, nothing is saved. Select **Refresh** and try again. If it still differs, [report it](#report-a-shared-question-set).

In the terminal: `modelshot marketplace get NAME`.

## Publish and rate question sets

### Sign in to a marketplace

Signs in with GitHub to publish and rate question sets. Modelshot never sees your password.

1. Select **Marketplace** › **Sign in** › **Continue with GitHub**.
2. Select **Copy the code and open GitHub** and paste the code at `https://github.com/login/device`.
3. Approve **Modelshot Marketplace** and return to the app.

> Enter only a code that you requested yourself. A code from somebody else gives that person access in your name.

The marketplace receives your GitHub name, account number and registration date. The app and the terminal share the session, which lasts 90 days. **Sign out everywhere** ends all sessions.

In the terminal: `modelshot marketplace login` and `modelshot marketplace logout`.

### Marketplace account

Your published question sets, ratings and signed reports, with their status.

- **Withdraw…** stops new downloads of a version. Copies already downloaded remain, and the version number cannot be used again.
- **Delete your account** removes your name, ratings and published question sets for good. The names of question sets that were public stay reserved. Files on this computer are not affected.

In the terminal: `modelshot marketplace account`, `modelshot marketplace withdraw NAME VERSION` and `modelshot marketplace delete-account`.

### Publish a question set

Makes a question set public, with all its questions and expected answers. It is sent only when you select Publish.

> Remove personal and confidential data first. Withdrawing a version does not remove copies that others downloaded.

1. Save the question set to [your library](#your-library).
2. Open its preview and select **Share a copy** › **Publish to the marketplace…**.
3. Fill in the title, description, topics and license, and confirm both boxes.
4. Select **Publish**.

| License | Conditions |
| --- | --- |
| `CC-BY-4.0` | Attribution. This is the default. |
| `CC0-1.0` | None. |
| `CC-BY-SA-4.0` | Attribution, and the same license for adaptations. |
| `MIT` | Keep the copyright and license notice. |
| `Apache-2.0` | Keep the notices. Includes a patent grant. |

Publish only what you have the right to share. Earlier authors and terms stay in the file.

Your first versions wait for approval by a moderator. A published version cannot be changed. To correct it, publish a higher version. Limits: 1 MB for each file, 10 MB for each account and 10 versions a day.

In the terminal: `modelshot marketplace prepare` creates the file and `modelshot marketplace publish` sends it.

### Rate a shared question set

One to five stars and an optional comment, public under your GitHub name.

Your GitHub account must be at least 30 days old, and you cannot rate your own work. You can change or delete the rating later. New ratings can take about ten minutes to appear.

In the terminal: `modelshot marketplace rate`, `modelshot marketplace unrate` and `modelshot marketplace ratings`.

### Report a shared question set

Tells the moderators about wrong answers, copied work, private data or harmful content. No account is needed.

Select **Report a problem**, choose a reason and name the question. The publisher does not see who sent the report. If you are signed in, clear **Send it with my GitHub name** to leave your name out. Reports without a name cannot be deleted later.

In the terminal: `modelshot marketplace report` and `modelshot marketplace unreport`.

### Moderation page

Approves new question sets and handles reports. Only moderators see it.

- **Waiting for approval**: read all questions to enable **Approve**. The approval covers only the file that you read.
- **Reports**: **Hide it…** removes the version and closes its reports. **Close the reports** leaves it public.
- **Close the account…** hides everything that the account published and blocks it.

> These decisions cannot be undone. The person affected sees the reason that you write.

In the terminal: `modelshot marketplace moderate`.

## Write a question set

### New question set

Starts the editor for questions with other kinds of answers. For short answers, the second step of a check is enough.

The choice sets how the first question is graded, and each one can be changed later.

| Choice | For |
| --- | --- |
| **Short answers** | Words, numbers or options, such as `Paris`, `85` or `B` |
| **Written answers** | Free text graded by a person or an AI judge |
| **JSON answers** | Several values at once |

**Paste questions from a spreadsheet** imports a [table](#import-from-a-spreadsheet). **Edit an example** opens three finished questions.

In the terminal: `modelshot benchmark new --out quiz.json`.

### Question set editor

Writes and changes questions on this computer. A question set holds up to 50.

1. Enter a **Name** with letters from A to Z, digits, hyphens, underscores or periods.
2. Write each [question and its answer](#question-and-answer) and choose a [Grading method](#grading-method).
3. Check replies with [Test an answer](#test-an-answer).
4. Select [Save question set](#save-a-question-set).

The [exact test](#interpreting-score-changes) needs at least six comparable Replay questions to reach its threshold. An interval needs at least 12. Other conditions also apply.

The draft survives a change of page but is not saved until you save it. Questions that are not selected stay out of the saved version.

In the terminal: `modelshot benchmark edit NAME --out quiz.json`, then `modelshot benchmark save quiz.json`.

### Question and answer

The text sent to the model and the answer used for grading.

The model sees only the question and the [system prompt](#system-prompt). Include every fact, the unit, the rounding and the form of the answer.

| Incomplete | Complete |
| --- | --- |
| `When does the parcel arrive?` | `A parcel leaves on Friday and arrives 3 working days later. Do not count the day it leaves. On which weekday does it arrive?` |

**Explanation (optional)** appears in the results below the expected answer.

> Anyone with the question set, a check or a full report can read the answers and explanations.

Limits: 96 KiB for a question, 8 KiB for an answer and 4 KiB for an explanation.

In the terminal: the fields `question`, `answer` and `explanation` of the sheet. See [Benchmark commands](#benchmark-commands).

### Grading method

Choose a grading rule for each question. Modelshot divides points earned by points available before averaging question scores.

**Short answer** extracts the final answer before comparing it with the reference. It recognizes `The answer is: 42`, `Answer: 42`, `\boxed{42}` and equivalent phrases in Spanish, French, German, Portuguese and Italian. Without a marker, put the answer on its own on the first or last line, or restate the question as in `The capital of France is Paris.`

| Expected | Response | Credit |
| --- | --- | --- |
| `Paris` | `It lies on the Seine. The answer is: paris.` | Yes |
| `Paris` | `The answer is: Paris, France` | No, extra word |
| `Velázquez` | `The answer is: Velazquez` | No, missing accent |
| `42` | `The answer is: 42 or 43` | No, two answers |
| `42` | `The answer is: 42. No, wait: 41` | No, withdrawn |
| `1000` | `The answer is: 1,000` | Yes |
| `0.25` | `The answer is: 1/4` | Yes, same value |
| `85` | `The answer is: $85` | Yes, unless the question uses another currency |
| `08:30` | `The answer is: 8:30 AM` | Yes |
| `85 minutes` | `85` | No, unless the question names the unit |
| `85 minutes` | `1 hour 25 minutes` | Yes, unless the question asks for minutes |
| `B` for `A) Shark B) Dolphin` | `Dolphin` | Yes |
| `B` for `A) Shark B) Dolphin` | `A) Dolphin` | No, conflicting label |
| `Yes` for `What does print("Yes") show?` | `yes` | No, case matters here |
| `1/3` | `0.33` | No, rounded value |
| `3.10` as a version | `3.1` | No |

Short answers generally ignore case, bold markup and a final period. The question can impose a format such as `YYYY-MM-DD`. In reference answers, omit thousands separators and use a decimal point. In a response, `1,234` can match either `1234` or `1.234`.

**Ask the model to end with “The answer is: …”** adds that instruction, in English, to the question. Clear it if your question already says how to end.

**Exact text** compares every character, including spaces and line breaks. Ask for the exact output without commentary.

**JSON fields** requires a single JSON object with no surrounding text or code fence. Define 1 to 12 keys. The exact key set earns one point. Each matching value earns one point even if a key is missing or extra. Key order is irrelevant. `135`, `135.0` and `"135"` are distinct.

For **Written answer**, define 1 to 12 yes-or-no criteria such as `Names the two causes`. The response remains ungraded until a [person](#review-an-answer) or an [AI judge](#ai-judge) applies them.

In the terminal: the field `rule` of the sheet, with `short`, `exact`, `json` or `written`.

### Test an answer

Grades a sample response with the rule of the question. The sample is neither sent nor saved.

Try correct answers in several forms and also plausible wrong ones. If a correct answer fails, make the question more precise or change the [grading method](#grading-method).

Not available for **Written answer**. For a question with several versions, it tests **Version 1**.

In the terminal: `modelshot benchmark try FILE --question 3 --answer TEXT`.

### Topic, level and ID

Labels that group questions in the results. They are not sent to the model and do not affect grading.

| Field | Use | Default |
| --- | --- | --- |
| **Topic** | Groups scores by subject | `general` |
| **Skill** | Splits a topic further | `general` |
| **Level** | Your estimate: 1 easy, 2 medium, 3 hard | 2 |
| **ID** | Identifies the question in files and commands | `question-1` |

In the terminal: the fields `topic`, `skill`, `level` and `id` of the sheet.

### Import from a spreadsheet

Adds questions from a table with the question in one column and the answer in the next.

1. Select **Paste from a spreadsheet** and paste both columns, or select **Choose a CSV file…**.
2. Check the preview and select **Add**.

A third column is saved as the explanation, whatever its heading is. It is not sent to the model, so answer options have to be part of the question.

- Excel, Numbers and OpenDocument files have to be saved as CSV in UTF-8 first.
- Headings such as `Question` and `Answer`, or `Pregunta` and `Respuesta`, are recognized. A column of row numbers is left out.
- Put a cell in double quotes if it contains a separator or a line break.
- Rows without a question or an answer are left out and counted.

For **Written answer**, the second column holds the criteria. For **JSON fields**, it holds the JSON object.

In the terminal: `modelshot benchmark new --from FILE`.

### Question versions

Several variants of each question, so that a later check can also ask new ones.

Turn it on in **More options** › **Write several versions of each question**. It applies to the whole question set. One version repeats as Replay and another one changes in each check as [Fresh](#fresh-score), so every check sends twice as many requests.

Write 3 to 128 versions of the same difficulty that change only the facts. With three, the two Fresh versions alternate.

In the terminal: `modelshot benchmark new --rotating --out quiz.json`.

### Version and credits

The version number and the author, source, license and selection method of the question set.

Every saved change needs a new **Version**, and the editor suggests the next one. Checks of different versions cannot be compared, even if only the credits changed.

Fill in the credits before you share the question set. If you adapted questions, credit the original author and check that the license allows it.

In the terminal: the fields `version`, `author`, `source`, `license` and `selection` of the sheet.

### Save a question set

Checks the draft and saves it as a new version in your library.

If something is missing, the editor marks the field and **Go to problem** opens it. Saved versions are never overwritten.

- **The comma can mean thousands or decimals. Write the number without it, or with a point for decimals.** Write `1234` or `1.234` instead of `1,234`.
- **This cannot be checked as a short answer.** Use one line, or change the [Grading method](#grading-method).
- **A question set holds up to 50 questions. Remove some.** Split it into several.

Modelshot verifies the form, not whether your answers are right. Correct them before you start a series, because a new version starts a new one.

In the terminal: `modelshot benchmark check FILE` and `modelshot benchmark save FILE`.

## Settings and tools

### Settings page

Language, appearance and startup of the app. Changes apply at once and do not affect checks or requests.

The settings of a check are in [New check](#new-check). To keep them, use [Save defaults](#save-defaults).

In the terminal: `modelshot config` holds the defaults of a check. The settings on this page apply only to the app.

### Language

The language of the app and the manual. The default is English, whatever the language of the system.

Questions, answers, saved files, reports and the terminal stay in the language they were written in or in English. The questions sent to a model do not change with this setting.

### Text size

Makes letters and controls bigger or smaller, from 80% to 200%. The default is 110%.

Use Ctrl with `+`, `-` or the mouse wheel, and Ctrl+`0` to reset. **Automatic** chooses a size from the height of the display.

### Theme

Light mode, dark mode or the theme of the system. On Linux, the last option always uses light colors.

### Navigation

Shows the pages in a menu at the top or in a sidebar that is always in view. The default is the menu.

The sidebar also lists the latest checks and has the menu **Tools**.

### Sidebar

Shows names beside the icons if there is room, or icons only. Ctrl+B switches between both, and turns the sidebar on if the menu is in use.

The sidebar is there if [Navigation](#navigation) is set to **Sidebar**. If the names do not come back, widen the window, reduce the [Text size](#text-size) or close the manual.

### Reduce motion

Turns off animations. It is off by default and does not follow the setting of the system.

### Startup page

The page that opens when Modelshot starts. By default it is the one with your models.

### Restore window size

Opens the window with its last size. If it is off, the app uses a default size for the display.

### Restore defaults

Resets every setting on this page at once, without confirmation.

Checks, question sets, keys, the earlier check, saved models and profiles are kept, and so are the defaults of a check.

In the terminal: `modelshot config --reset` resets the defaults of a check instead.

### Tools menu

A menu of the sidebar that opens files, starts the tour and the offline example, rebuilds the index and shows the version and the license.

Without the sidebar, [Menu](#menu), [All checks](#all-checks) and [Settings page](#settings-page) have the same actions.

**See an example** compares two simulated checks. They are saved under `examples` in the [data folder](#data-folder) and can be deleted.

In the terminal: `modelshot demo`, `modelshot history --rebuild` and `modelshot --version`.

### Keyboard shortcuts

Shortcuts follow the character that a key types, so they work with any keyboard layout. None of them starts a check.

| Action | Keys |
| --- | --- |
| New check | Ctrl+N |
| Search | Ctrl+K or Ctrl+F |
| Your models, All checks, Question sets, Schedule, Marketplace | Ctrl+1 to Ctrl+5 |
| Open a file | Ctrl+O |
| Settings | Ctrl+, |
| Back and forward | Alt+Left and Alt+Right |
| Tabs of a result | 1 to 4 |
| Next and previous answer | Down or J, Up or K |
| Sidebar | Ctrl+B |
| Text size | Ctrl+`+`, Ctrl+`-` and Ctrl+`0` |
| Help for the focused control | F1 |
| List of shortcuts | Ctrl+/ |

On macOS use Command, also for back and forward. On a layout without a key for `/`, type the character as usual: on a Spanish keyboard the last shortcut is Ctrl+Shift+7.

### Rebuild index

Reads all check files again and rebuilds the list. The files are not changed.

Use it if a check is missing from the list or if the app reports **Index unavailable. Reading local files directly.** Only `.modelshot` files directly in `snapshots` are listed.

In the terminal: `modelshot history --rebuild`.

## Files and privacy

### Data folder

Where Modelshot keeps checks, question sets and settings. Uninstalling the app does not delete it.

| System | Location |
| --- | --- |
| Windows | `%LOCALAPPDATA%\Modelshot\data` |
| macOS | `~/Library/Application Support/io.github.occarjlg6.Modelshot` |
| Linux | `~/.local/share/modelshot`, or under `XDG_DATA_HOME` |

| Name | Contents |
| --- | --- |
| `snapshots` | One file for each check |
| `benchmarks` | Your library |
| `exports` | Reports, images and answer sheets |
| `examples`, `recovered` | Simulated examples and files of recovered checks |
| `marketplace` | Stored list and session |
| `preferences.json`, `saved.json`, `interface.json` | Defaults, saved models and profiles, and settings of the app |
| `history.sqlite3` | Index of the list, which can be rebuilt |

To use another folder, set `MODELSHOT_HOME` to a full path before you start the app or a command:

```sh
export MODELSHOT_HOME="$HOME/modelshot-work"
modelshot-desktop
```

In PowerShell, use `$env:MODELSHOT_HOME = "$HOME\modelshot-work"`.

In the terminal: `modelshot paths`.

### Back up or move your data

Copy the data folder while Modelshot is closed. There is no automatic backup.

To move to another computer, install the same version or a newer one, start it once, close it and copy the files into its data folder.

- Leave out `marketplace`, because its session file gives access to your account, and `history.sqlite3`, which is rebuilt.
- Saved API keys are in the password store of the system. Enter them again on the new computer.
- Keep the folder on a local disk. Some network drives do not support the file locks that a check needs.

> The files are not encrypted. Anyone who can read the copy can read the questions and answers.

In the terminal: `modelshot verify FILE` checks a copied check.

### Private information

Modelshot collects no usage data. Your data stays on this computer except for the connections listed here.

| Action | What is sent |
| --- | --- |
| Check of a cloud model | Questions, system prompt, settings and API key to the provider |
| OpenRouter cost lookup | Request ID and API key to OpenRouter if the response omits the charge and includes an ID |
| Local server | Questions, system prompt and settings. The server may forward them. |
| **Load models** | A request for the list, with the key of a cloud provider |
| [AI judge](#ai-judge) | Question, expected answer, criteria and response, to the provider of the judge |
| **Marketplace** | Requests for lists and files, and what you publish, rate or report |

Checks, reports and question sets are plain files. A check holds the questions, answers, system prompt, settings and costs. Only an [aggregate report](#export-a-report) leaves them out.

Modelshot refuses to save or send text in which it recognizes one of your API keys, and discards responses that contain one. It recognizes only complete keys, so revoke any key that may have been exposed.

Report vulnerabilities in private through the [security page](https://github.com/occarjlg6/modelshot/security).

### Damaged preferences

If a settings file cannot be read, Modelshot keeps it and starts with defaults. Checks are not affected.

For `preferences.json`, select **Keep old file and reset defaults**. For `saved.json`, select **Details** › **Keep old file and start over**. The old file moves to a folder in the [data folder](#data-folder), where you can open it in a text editor. A damaged `interface.json` is replaced without a message.

In the terminal: `modelshot config --reset` and `modelshot saved reset`.

## Command line

### Command line basics

The command modelshot asks the same questions and reads the same files as the app. It does not need a graphical desktop.

Its words are those of the files: a `snapshot` is a check, a `benchmark` is a question set and the `baseline` is the earlier check.

```sh
modelshot demo
modelshot snapshot --model mock:perfect --seed 42
modelshot history
```

`modelshot COMMAND --help` explains every option of a command. The same text is in the [command reference](https://modelshot.dev/docs/command-line/reference/).

**Names of checks.** For `SNAPSHOT`, use a path, a unique ID prefix of at least four characters, `latest` or `baseline`. A file with the same name in the current directory takes precedence.

**Permission.** Cloud providers require `--allow-remote`. Commands do not ask for confirmation. Use `--dry-run` to see the requests first.

**Files.** Existing files are never overwritten. Without `--out`, checks are saved in the [data folder](#data-folder).

**Exit codes**

| Code | Meaning |
| --- | --- |
| 0 | Success. A check counts as success if at least one response is complete. |
| 1 | The command or a requested check failed. |
| 2 | Invalid arguments. |
| 130 | Stopped with Ctrl+C, or the reader of the output closed. |

Results go to standard output, errors and progress to standard error.

**Environment variables**

| Variable | Use |
| --- | --- |
| `MODELSHOT_HOME` | Full path of the [data folder](#data-folder) |
| `MODELSHOT_MARKETPLACE` | Folder or `https` address of another [marketplace](#marketplace-page) |
| `ANTHROPIC_API_KEY`, `OPENAI_API_KEY`, `GEMINI_API_KEY`, `OPENROUTER_API_KEY` | [API keys](#api-key) |

### Setup commands

Prepare the data folder, set the defaults of new checks and read the manual.

| Command | Use |
| --- | --- |
| `init` | Creates the data folder and shows its path |
| `paths` | Shows where files are kept. `--only snapshots` prints one path. |
| `config` | Shows or changes the [defaults](#save-defaults). `--reset` restores them. |
| `demo` | Creates and compares two simulated checks |
| `manual` | Prints a section, searches the manual or saves it with `--out FILE.pdf` |

```sh
modelshot config --provider ollama --model llama3.2
modelshot manual output token cap
```

### Check and repeat commands

Check a model once, repeat a check, or repeat it on a schedule.

| Command | Use |
| --- | --- |
| `snapshot` | Asks the questions and saves the answers |
| `recheck SNAPSHOT` | Asks them again and prints the comparison |
| `watch SNAPSHOT` | Repeats it at an interval while the terminal is open |
| `prepare` | Writes an answer sheet for a [manual import](#manual-import) |
| `import` | Grades a completed sheet |

```sh
modelshot snapshot --provider openai --model MODEL_ID --dry-run
modelshot recheck latest --model mock:regressed
modelshot watch latest --every 6h --runs 7
```

> `--allow-remote` permits sending the questions to a cloud provider, which may bill them. In `watch` it covers all checks.

`recheck` and `watch` inherit the settings and limits of the check. `--unset NAME` removes one of them. When you change the provider, also give `--model`. The system prompt is dropped unless you add `--keep-system-prompt`.

`watch` needs `--runs` for a cloud provider. It ends after the last check, when `--stop-at` is reached or when a check fails.

`prepare --baseline SNAPSHOT` repeats the Replay questions of a check. Keep the `.private.json` file beside the sheet.

### Reading commands

Show, compare, search and verify checks. They work offline and change nothing.

| Command | Use |
| --- | --- |
| `inspect SNAPSHOT` | Settings, scores and answers |
| `compare BASELINE LATEST` | What changed, with the exact test |
| `find` | Searches questions and answers |
| `verify` | Checks the checksum, the questions and the automatic grades |

```sh
modelshot inspect latest --only below --list
modelshot inspect latest --task replay-001 --text
modelshot compare baseline latest --details
```

For checks in the current format, `compare --fail-on-regression` exits with code 1 if the [exact test](#interpreting-score-changes) finds a drop: p is at or below 0.05 and more answers went from right to wrong than the other way. It also exits with 1 if the test is not possible, because of several attempts per question, fewer than six comparable Replay questions, the same check twice or a regraded copy. A lower score alone does not count. Without this flag, a successful comparison exits with 0 even if scores fall.

`--threshold` marks score changes of at least this size. It affects neither the exact test nor the exit code. The default is 0.05, which is 5 percentage points.

### Grading and review commands

Grade saved answers again, by rule, by a person or by a judge. The result is a new check.

| Command | Use |
| --- | --- |
| `regrade` | Applies the automatic rules again, offline |
| `review SNAPSHOT` | Lists answers that wait for a person, shows one or grades it |
| `judge` | Sends one written answer to an [AI judge](#ai-judge) |

```sh
modelshot review latest --task replay-007 --reviewer "Ana" \
    --mark "pass:Explains R1 correctly." \
    --mark "pass:Explains the hold under R2." \
    --mark "fail:Leaves out the limit in R3."
```

Give one `--mark` for each criterion, in order. `--verdict FILE` reads them from a JSON file.

> `judge` sends the question, the expected answer, the criteria and the response. A cloud judge needs `--allow-remote` and may bill the request.

If the verdict of the judge cannot be used, the reply is saved, the grade stays and the exit code is 1.

### Export and history commands

Write reports and images, list checks and recover interrupted checks.

| Command | Use |
| --- | --- |
| `export SNAPSHOT` | Writes an HTML or JSON [report](#export-a-report). `--redact` leaves out texts and names. |
| `share SNAPSHOT` | Creates an [image](#share-an-image). `--copy` puts it on the clipboard. |
| `history` | Lists checks. `--json` prints full IDs and paths. |
| `delete MODEL` | Lists the checks of a [model](#delete-a-model). `--yes` deletes them. |
| `baseline` | Chooses the [earlier check](#earlier-check) |
| `trend` | Shows how the score of one series moved |
| `recover` | Saves the answers of an [interrupted check](#interrupted-damaged-and-duplicate-files), without sending anything |

```sh
modelshot history --since 7d --model llama3.2
modelshot export latest --baseline baseline --out report.html
modelshot share latest --baseline baseline --copy
```

`trend` needs at least three checks to describe a pattern. It reports the slope per check, the largest step and the largest fall from an earlier high, in percentage points. These are descriptions, not tests.

### Benchmark commands

Create, check and keep question sets. All of them work offline.

| Command | Use |
| --- | --- |
| `benchmark list` | Lists the library, the built-in sizes and the public example |
| `benchmark show NAME` | Describes a question set. `--questions` prints the questions. |
| `benchmark new` | Starts a sheet, or imports a table with `--from FILE` |
| `benchmark edit NAME` | Starts a new version |
| `benchmark check FILE` | Lists what is missing |
| `benchmark try FILE` | Grades a sample answer |
| `benchmark save FILE` | Saves a sheet to the library |
| `benchmark add FILE` | Adds a finished question set to the library |
| `benchmark export NAME` | Writes a copy to share |

```sh
modelshot benchmark new --example --out quiz.json
modelshot benchmark check quiz.json
modelshot benchmark try quiz.json --question 1 --answer 85
modelshot benchmark save quiz.json
modelshot snapshot --model mock:perfect --pack Everyday-questions
```

Each JSON sheet entry needs `question` and `answer`. For `"rule": "written"`, `criteria` is required and the reference answer is optional. For rotating questions, put `question`, `answer` and any `explanation` inside each entry of `versions`. The fields `topic`, `skill`, `level` and `id` are optional.

`NAME` means the newest version. Write `Quiz@2` for another one.

### Marketplace commands

Find, download, publish and rate shared question sets, or keep a list for a team.

| Command | Use |
| --- | --- |
| `marketplace list`, `show`, `get` | Browse, read the details and [download](#download-a-shared-question-set). No account is needed. |
| `marketplace login`, `logout`, `account` | [Sign in](#sign-in-to-a-marketplace), sign out and show your account |
| `marketplace prepare`, `publish`, `withdraw` | [Publish](#publish-a-question-set) a version or take it back |
| `marketplace ratings`, `rate`, `unrate` | Read, give and delete [ratings](#rate-a-shared-question-set) |
| `marketplace report`, `unreport` | Send and delete a [report](#report-a-shared-question-set) |
| `marketplace delete-account` | Deletes the account and everything it published |
| `marketplace accept`, `index` | Maintain a list in a folder |
| `marketplace moderate` | For moderators: `list`, `read`, `approve`, `hide`, `ratings`, `hide-rating`, `close-reports` and `close-account` |

To publish, prepare a file and send it. The first `publish` prints the address and date of the terms and sends nothing. Repeat it with `--accept-terms DATE` to accept them and publish.

```sh
modelshot marketplace prepare my-quiz \
    --title "Dates and calendars" \
    --summary "Counts days and compares time zones." \
    --author "Ana" --topics "dates, planning" --out dates.json
modelshot marketplace publish dates.json
```

> `moderate hide` and `moderate hide-rating` act at once and cannot be undone. `withdraw`, `delete-account` and `moderate close-account` show what they would do until you add `--yes`.

**A list for a team.** A marketplace can be a folder on a shared drive or a web server. Add prepared files to it and set `MODELSHOT_MARKETPLACE` to its path or `https` address on each computer.

```sh
mkdir team-list
modelshot marketplace accept dates.json --catalog team-list
modelshot marketplace list --from team-list
```

### Key and model commands

Manage keys, models and profiles from the terminal.

| Command | Use |
| --- | --- |
| `key list` | Shows which key each provider would use |
| `key save PROVIDER` | Saves a key in the [password store](#remember-a-key) |
| `key check PROVIDER` | Asks the provider whether it accepts the key |
| `key unlock` | Unlocks the password store |
| `key forget PROVIDER` | Deletes the saved key. Revoke it at the provider if it was exposed. |
| `models --provider PROVIDER` | Lists the models of a provider |
| `saved model` | `list`, `add`, `edit` and `delete` [saved models](#saved-models) |
| `saved profile` | `list`, `show`, `add`, `edit`, `copy` and `delete` [settings profiles](#settings-profiles) |
| `saved reset` | Sets a damaged `saved.json` aside |

`--key-from` chooses the key of a check: `auto` (the environment variable, then the saved key), `env`, `saved`, `ask` (hidden prompt) or `stdin`.

Do not write a key as an argument, because the shell keeps it in its history.

```sh
modelshot key save anthropic
modelshot models --provider ollama --search llama
modelshot saved model add ollama llama3.2 --name home
modelshot saved profile add careful --temperature 0 --retries 2
modelshot snapshot --saved-model home --saved-profile careful
```

### Study design commands

Plan the number of questions and check the difficulty levels.

| Command | Use |
| --- | --- |
| `calibrate` | Fresh scores by skill and level, to see whether higher levels were harder |
| `power` | How often a comparison of this size would detect a real change |
| `sandbox` | Checks whether Docker can run [Rust programs](#code-execution) |

```sh
modelshot power --pairs 50 --discordance 0.30 --effect 0.15
```

With 50 questions, 30% of answers that change and 15 percentage points between losses and gains, the power is 40.67%. A study of this size would miss the change more often than not. The calculation assumes independent questions with one attempt each.

## Troubleshooting

### The app does not start

Start the app from a terminal and read the last line, which names the cause.

- Linux: `./modelshot-desktop`
- macOS: `./Modelshot.app/Contents/MacOS/modelshot-desktop`
- PowerShell: `.\modelshot-desktop.exe 2>&1 | ForEach-Object { "$_" }`

| Message | Solution |
| --- | --- |
| **A graphical session is required.** | Start it in a desktop session, or use the [command line](#command-line-basics). |
| **Missing Linux keyboard libraries.** | Install the packages below. |
| **MODELSHOT_HOME must be an absolute path** | Set a full path or remove the variable. |
| **cannot save a file in the folder** | Check the permissions and the free space. |
| **winit** or **glutin** | Update the graphics driver. On Linux, also install the packages below. |

On Debian or Ubuntu:

```sh
sudo apt-get install libx11-6 libxcursor1 libxi6 libxrandr2 \
  libxcb1 libxkbcommon0 libxkbcommon-x11-0 libwayland-client0 \
  libegl1 libgl1 libgl1-mesa-dri
```

Windows requires Direct3D 12. Without a graphics card, for example in a virtual machine, the window reacts slowly.

The packages are not signed. Compare the checksum with the [Releases page](https://github.com/occarjlg6/modelshot/releases) before you open one. On a Mac, the message that Apple could not verify “Modelshot” is free of malware means that Apple has not checked the app. If the checksum matches, close the message without moving the app to the Trash and select **Open Anyway** in **System Settings › Privacy & Security**. If the system says that the app is damaged or will damage your computer, delete it.

### A check does not start

The message below the button or in the terminal names what is missing. No question has been sent.

| Message | Solution |
| --- | --- |
| **Your local server asks for a key, and Modelshot sends none to local servers.** | Turn off the key of the local server. |
| **Could not reach OpenAI. Check the internet connection and try again.** | Behind a proxy, set `HTTPS_PROXY`, for example to `http://proxy.example:8080`. Proxy scripts are not supported. |
| **Files on this disk cannot be locked, so two programs could change one at the same time.** | Move the [data folder](#data-folder) to a local disk. |
| **Refusing to use or save data containing a provider credential** | Remove the API key from the question, the name or the system prompt. |
| **The earlier check and the model must both be real or both simulated.** | Choose another model or another [earlier check](#earlier-check). |
| **the key in OPENAI_API_KEY cannot be used** | Correct or remove the variable. No other key is tried. |
| **remote access requires explicit --allow-remote** | Add `--allow-remote` to authorize the requests and their cost. |
| **a simulation sends no requests** | Choose a real model or remove the setting. |

If a key cannot be saved, see [Remember a key](#remember-a-key).

### Requests fail

A failed request leaves its question without a grade. Open an ungraded answer to see the status and the HTTP code.

| Code or status | Cause and solution |
| --- | --- |
| HTTP 400 | The model rejects a setting or its name is wrong. Check the [identifier](#model-identifier) and clear [temperature](#temperature), [top p](#top-p) and [reasoning effort](#reasoning-effort). |
| HTTP 401 or 403 | The key is wrong, revoked or has no access to the model. A local server must accept requests without a key. |
| HTTP 404 | The model or the address does not exist. |
| HTTP 429, **Rate limited** | The quota is used up, or the limit lasts more than [five minutes](#check-progress). Check the quota and the credit of your account, or try again later. |
| HTTP 5xx | An error at the provider. Try again later, or read the log of the local server. |
| **Timeout** | Raise the [Timeout](#timeout). |
| **Transport error** | Check the connection, or that the local server runs at the [server address](#server-address). |
| **Truncated** | Raise the [Output token cap](#output-token-cap). If the context of the model is full, use a longer one: up to 12,000 tokens for **Quick** and 40,000 for the other sizes and for level 3. |
| **Discarded** | The response contained your key. Replace the key and check the server. |

The check stops after three equal failures in a row and at once if the key is rejected. The answers received are kept. After solving the problem, [check again](#check-again) or start a new check.

> Requests that timed out or were stopped may have been billed. Check your account before you repeat a check.

### A file does not open

The file could not be read or failed verification. Modelshot does not change it and cannot repair it.

| Message | Cause and solution |
| --- | --- |
| **SHA-256 mismatch in the file of the check** | The content changed after it was saved. Copy the original again. |
| **The file is not a check of Modelshot, or it is damaged.** | Another kind of file or an incomplete copy. |
| **A newer version of Modelshot wrote this file. Update Modelshot.** | Install the current version. |
| **Inconsistent evidence, execution cases, configuration or scoring.** | The grades do not follow from the answers. Do not rely on the scores. |
| **The saved tasks differ from the generator output.** | The questions do not match the seed. Do not rely on the scores. |
| **The file of the check could not be read or written** | The disk or the permissions. The message gives the reason. |
| **Refusing to use or save data containing a provider credential** | The file contains one of your API keys. Revoke it at the provider. |

For an answer sheet, keep the file that ends in `.private.json` in the same folder with its original name. If an entry does not match, restore its original question and order.
