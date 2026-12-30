# Project status

**Current milestone · M9 development candidate 0.3.0.** The P0 and P1 review covers scoring, coverage, generators, offline reports, BYOK, community authoring and native distribution. Part of [P2 and P3](PREVIEW_BACKLOG.md) is implemented and [under review](#backlog-work-under-review). The rest and P4 remain open. The CLI, native desktop and local packaging tools are ready for owner review. The [QA review](QA_REVIEW.md) tracks all 26 findings from 0.2.0 and gives a short acceptance exercise. The project is licensed under the [GNU AGPL 3.0](../LICENSE). Published versions are on the [releases page](https://github.com/occarjlg6/modelshot/releases). See the [roadmap](../ROADMAP.md) for scope.

## First public alpha

The owner published [`v0.3.0-alpha.1`](https://github.com/occarjlg6/modelshot/releases/tag/v0.3.0-alpha.1), the first public version, on 29 December 2026. It was built from `5a63da0`. The website was deployed with it and shows the new screens.

- The [package workflow](RELEASE.md#package-workflow) accepts alpha tags and copies the release notes from `docs/releases/` into the draft. It refuses a public version without notes.
- The installation guides in the six languages, the manual and the file in each package say what macOS and Windows show on the first start of an app without a verified signature, how to open it, and that Smart App Control of Windows 11 does not allow it.
- The README begins with what the program does. It, the security policy, the roadmap, the installation guide and the form for bug reports say what is true of a published alpha.
- `zbus`, which the Linux build uses to reach the password store, is at 6.9.0. Before, another program of the same user could cut the connection ([RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724)).

**After publishing.** The public files are the ones that were checked in the draft, and the download page offers them in the six languages. With the commands of that page, the program was installed, used, updated and removed on Ubuntu 22.04 and 24.04, macOS 26 on Apple silicon, macOS 15 on Intel and Windows Server 2025, all on machines of GitHub. The app opened on both Macs and on Windows.

**Before publishing.** On 29 December 2026 the screens of `abff81f` were used with clicks and keys on the Windows Server 2025 and macOS 26 machines of GitHub: the example, two checks of the same questions, a question written by hand, the last step of a paid check with its empty box, the tour, every page, the dark theme, German and Spanish. Data saved by preview 2 opened in the new version on both. On Windows the install script installed, updated and removed the program, also while it was open. On Linux the install script worked with a package made from these changes. The website was built with a sample release and offered the four packages. `cargo audit` reports nothing but `ttf-parser`, which is no longer maintained ([RUSTSEC-2026-0192](https://rustsec.org/advisories/RUSTSEC-2026-0192.html)) and has no known vulnerability. Only the Linux build contains it. `winit` uses it for the title of the window where the Wayland desktop draws none. `npm audit` names packages that only take part in building the website.

**Not verified.** The warnings of Windows were taken from the guides of Microsoft, because the machines of GitHub do not show them. The message of macOS 26 was seen on one of those machines and on a Mac of the owner, with the words that the guide quotes. The steps after it were not followed there. No real provider was contacted with these packages.

**Known limit.** Where the processor draws the window, a frame can take so long that Tab and the next key arrive together. The key then goes into the field before. This was seen once on the Windows machine of GitHub.

Private vulnerability reporting is on, the `website` environment accepts tags `v*`, and the files of a published release cannot be changed.

**Next steps.** Read what the first users report. A Developer ID would remove the block on macOS. Signing for Windows is a separate decision.

## Waiting for a rate limit

A check stopped at the first rate limit that did not pass within seconds. With the 20 requests a minute of the free models of OpenRouter, a check of 50 questions ended with 20 answers. [ADR 077](DECISIONS.md#adr-077--wait-when-the-provider-limits-requests) has the decisions.

- After HTTP 429 a check waits and sends the same question again, for up to five minutes a question. It reads the wait that the provider names. A used-up quota still ends the check at once.
- The app shows the time left on the page of the check and on the active schedule, in the six languages. The terminal prints a line for each wait, also for an AI judge. **Stop** and Ctrl+C end a wait at once.
- Refused requests do not count toward **Max requests** and are not in the snapshot. The file format did not change.
- [`docs/releases/v0.3.0-alpha.2.md`](releases/v0.3.0-alpha.2.md) has the notes of the next alpha. The owner decides when it is published.

**Local verification.** On Linux, 1,144 Rust tests, formatting and Clippy with Rust 1.101.0 passed. Six of the tests are new. Against a local server that takes 20 requests a minute, the terminal answered 50 of 50 questions in 3 minutes and 10 seconds, and `v0.3.0-alpha.1` opened and verified the file. The real window under Xvfb, with 5 requests every 30 seconds, waited and finished in English. In Spanish, **Parar** ended a wait at once, kept the answers and sent nothing more. A free model of OpenRouter answered 38 questions through nine waits before the try was stopped after eight minutes. It cost nothing.

**Not verified.** The limits of Anthropic, OpenAI and Gemini, and their used-up quotas, come from their documentation and were tested with fixtures only.

## Notes on the model beside the score

A public analysis of a coding app led to two notes in a comparison. [ADR 076](DECISIONS.md#adr-076--tell-what-changed-in-the-model-beside-the-score) has the decisions.

- A result says when the server named another model than before, with the number of answers and the names.
- A result says when the model reasoned at least 10% less or more for the same request and the sign test over the questions agrees. The score, the verdict and `--fail-on-regression` did not change.
- The app has both notes in the six languages. The terminal and the exported page have them in English. A redacted report has neither.
- Direct connections to Anthropic now record the reasoning tokens. Gemini records zero when its total leaves no room for more.
- The README and the manual say that Modelshot measures a model through an API or a local server, and not an app such as Claude Code, Codex or Antigravity.

**Local verification.** On Linux, 1,137 Rust tests, formatting and Clippy with Rust 1.100.1 passed. 16 of the tests are new. With the saved replies of GPT-6.3 to 50 questions, served by a local program, the real window under Xvfb in Spanish and the terminal said that the model reasoned 55% less after a change from medium to low effort (13,518 to 6,058 tokens) and that 41 of 50 answers came with another name. The verdict was **No clear change** in both. Nothing was sent to a provider.

**Not verified.** The fields of Anthropic and Gemini come from their documentation and were tested with fixtures only.

## Corrections after an outside review

Another AI model reviewed the code at the request of the owner and proposed twelve corrections in [pull request 72](https://github.com/occarjlg6/modelshot/pull/72). Each fault was reproduced in `main` before its correction was accepted. Eleven are in, three of them changed.

- **CSV.** With a space after only some commas, as in `Capital of Spain?, Madrid,It is the capital`, the explanation became the answer. Now the answer is read where the first line names the columns, in files and in pasted text. Without that line the explanation still becomes the answer, which the preview shows. A question with a comma that nobody put in quotes stays whole.
- **Format-only answers.** For **Exact text**, `3.1` counted as right content in the wrong format where the answer is `3.10`. Now only the literal text counts, also in bold, in quotes or with a final period. The index of the history is made again once.
- **Files.** A second repair of a damaged benchmark no longer replaces the first damaged copy. Restoring an unsaved question set leaves other files alone whose names begin in the same way.
- **Comparisons.** A recheck that repeats every answer of a regraded snapshot is a run of its own. For Fresh questions, a change of the person or the judge is found in the group that is compared, and not by the number of the attempt.
- **Providers.** The spending stop of OpenRouter also ends a run when only the reply, and not the later lookup, reports a linked account. An answer that Ollama cut off is kept if the run is stopped before the second request.
- **Terminal.** `trend` ends at the snapshot that was named when two have the same time. `mock:example` is refused outside the offline example. Version numbers with more than 38 digits are in order.

**Not included.** With Ollama, the review before a run does not count the second request for an answer that the context cut off. The proposed limit is right, and it doubles the number of requests on the screen for every run with Ollama, which the manual describes in another way. It needs new texts in six languages.

**Windows and macOS.** The window of `5a63da0` was used on the machines of GitHub with the same scenarios as before, a CSV file with such spaces, cells pasted from a spreadsheet, and checks that `41818f8` had saved. The list of checks was the same after the update.

## Deleting a model

A person who tried the alpha found no way to take a model off **Your models**, and the owner asked for a button that asks for confirmation. [ADR 075](DECISIONS.md#adr-075--delete-a-model-from-the-app-after-a-question) has the decisions.

- The bin on a card and **More → Delete model…** in a result open a dialog. It names the model, the question set and the number of checks. Only **Delete model** deletes them, and the files do not go to the trash.
- `modelshot delete MODEL` lists the snapshots, and `--yes` deletes them.
- The manual and the five translations describe it.

**Local verification.** On Linux, 1,111 Rust tests, formatting and Clippy with Rust 1.100.1 passed. 7 of the tests are new. In the real window under Xvfb, in Spanish and English and in the dark theme, Escape, Enter and **Keep it** left every file, and **Delete model** removed the three checks of one card and left the other card of the same model. The model stayed away after a restart, and the open window followed a deletion from the terminal. The checks were synthetic, and no provider was contacted.

**Windows and macOS.** On the Windows Server 2025 and macOS 26 machines of GitHub, the window of `41818f8` was used in English with four simulated checks. Escape and **Keep it** left every file. **Delete model**, from a card and from a result, removed only the checks of that card. The models stayed away after a restart, and the terminal deleted the rest. While another program held a file on Windows, and in a folder without write permission on macOS, the model stayed on the page and a message named the file and the cause. A second try after that deleted it.

## Simpler screens

The owner found snapshots hard to understand and the interface difficult, and chose a mockup of a simpler version. [ADR 074](DECISIONS.md#adr-074--show-the-answer-first-and-keep-the-method-one-click-away) has the decisions. No function was removed, and the engine, the files and the terminal commands are the same.

- The app says check, question set, before and now, and right. The terminal and the files keep snapshot, benchmark, baseline and full credit.
- The start page lists the models and says for each one whether it answers worse. **Menu** holds the other pages. The sidebar is a choice in **Settings → Navigation**.
- A result begins with **It got worse**, **It got better** or **No clear change**, taken from the exact test, and the questions that moved. Statistics, evidence and configuration are under **More**.
- A check has three steps: model, questions, check. A person can type or paste questions with their answers. The permission for a paid check is asked for in the last step and is never ticked in advance.
- The manual, the tour, the five translations, the glossary and the guides follow the new screens.
- The home page and the marketplace pages of the website say the same words in the six languages, with new pictures, a new drawing and a new picture for shared links. They are online since the first public alpha.
- The window says in plain words what is known about the cost with each provider. The terminal keeps the names of the fields that OpenRouter returns.

**Local verification.** On Linux, 1,104 Rust tests, formatting and Clippy with Rust 1.100.1 and 1.101 passed. 18 of the tests are new and cover the start page, the result and the three steps. The website passed its 96 tests and builds the manual in the six languages. In the real window under Xvfb, in Spanish and English, the example, a check of eight pasted questions against a local synthetic server, its repetition with worse answers, and the last step of a paid check with its empty box worked as described. No provider was contacted. Windows and macOS followed with the [first public alpha](#first-public-alpha).

**Next steps for the owner.** Try the new screens. The terms and the privacy notice of the marketplace still say benchmark, because the text of a legal page is a separate decision.

## Clearer comparisons

A test user did not understand the result of the exact test, and the page did not say clearly that it compares two snapshots. [ADR 072](DECISIONS.md#adr-072--say-what-a-comparison-compares-and-what-its-test-found) has the decisions.

- The exact test reports **Change detected** or **No clear change**, in the app, the terminal, the reports and the manual.
- A comparison names the baseline and this snapshot with their times. The headline says "than in the baseline", and the map is called **Changes by question**.
- The snapshots of the offline example are a week apart and stay marked as simulated.
- `short_v1` gives credit to a right amount with its unit, such as `$85` for 85, also if the question says "amount of", mentions another unit or counts something else in a condition. A snapshot of an earlier preview can be refused if the grade of such an answer changed.
- The built-in question about an inventory asks for only the number. New snapshots use generator `modelshot/3`, which earlier previews cannot open.

- The line that asks for the final answer is now `The answer is: …`. The X of the former one could be taken for the X of a question. Finished benchmarks keep their line, and [ADR 073](DECISIONS.md#adr-073--leave-no-letter-in-the-line-that-asks-for-the-final-answer) has the reasons.

The pictures of the website show these texts and are online since the first public alpha.

**Local verification.** On Linux, 1,083 Rust tests, formatting and Clippy with Rust 1.101 passed. 432,913 saved replies were graded with the rule before and after: 50 differ, and all of them are right answers that count now. The comparison and the tour were tried in the window, in English and German.

## Clearer alarms

A pilot with real models showed that Modelshot warned too often about nothing and could miss an exchange of models. [ADR 071](DECISIONS.md#adr-071--let-only-the-exact-test-raise-an-alarm) has the numbers and the decisions.

- The headline of a comparison says how many questions scored lower only for the format. The next line counts the answers with the right content in any format. The strict score is the same as before.
- `none` is a reasoning effort for OpenAI, OpenRouter, Local server, Ollama and Anthropic. A note says when more than 85% of the answers are right, so that a change can go unnoticed.
- The exact test is the only alarm, also for `compare --fail-on-regression`. The label "abrupt change" and the option `--threshold` of `history` and `trend` are gone.
- The default output token cap is 4,096. Saved defaults, profiles and rechecks keep theirs.
- Every run of a schedule repeats the baseline and is compared with it.

The requests for `none` follow the documentation of each provider and were tested with fixtures, not with paid models. The rule with a reference of several days is not part of this.

**Local verification.** In the real window on Linux, in Spanish, a comparison with 9 of 13 losses only for the format, a schedule of several runs, each with the baseline as its source, and the choice of `none` for Ollama worked against a synthetic server.

## A typical offline example

The offline example, the tour and `modelshot demo` show 25 questions about the messages of an online shop, the same as the home page of the website. The score falls from 91.7% to 73.4%: 8 answers lower, 2 higher and some with partial credit. Before, two of six answers fell from 100% to 0%. [ADR 070](DECISIONS.md#adr-070--show-a-typical-comparison-in-the-offline-example) explains the choices. The questions are in English in every language of the app, like the built-in ones. `demo --legacy` and files of earlier examples still open and verify.

The tour, the example, its report and its image were tried with clicks and keys in the window on the Windows Server 2025 and macOS 26 machines of GitHub, and the tour, the example and a recheck of it on Linux, without a fault. Snapshots, a benchmark, the baseline and settings saved with preview 2 opened on Windows and macOS with the same scores. Preview 3 and earlier do not open a comparison of this example.

## Shorter manual

The owner found the manual far too long and not written like the manual of a developer tool. It was rewritten in English and in the five translations, and went from about 68,600 to 15,500 English words and from 158 to 148 headings. It starts from the English draft in PR 50.

- Ten sections were merged into the section where a reader looks for them. The addresses of the four that the website showed as pages lead to their new place.
- The manual names every command. The options are in the [command reference](COMMANDS.md) and in `--help`.
- A setting that only the window has needs no line about the terminal.

## Lists that follow the data folder

The owner downloaded a benchmark in a terminal on Windows with the window open. The Benchmarks page still said that there were none, and the file dialog showed "Application Data", a folder that nobody may open. [ADR 063](DECISIONS.md#adr-063--look-at-the-data-folder-instead-of-asking-the-system) explains the decisions.

- Benchmarks, snapshots, interrupted runs, saved models and profiles that the terminal or another window changes appear about a second later, without **Refresh** or **Rebuild index**.
- The file dialog on Windows leaves out what Windows marks as hidden and as part of the system. A folder without permission says so in words.
- `modelshot marketplace get` says that the benchmark is in the library and where the window shows it. It no longer prints a path that looks like a file to import.
- A baseline that the terminal or another window pins becomes the baseline of the window, which says so. The window used to go on with the earlier one, so both gave different comparisons. An unpin in the window, and a recheck that ends there, no longer replace the one that another program pinned meanwhile. A snapshot that the terminal saved a moment ago can be pinned.
- In the file dialog on Windows, the button `C:` leads to the drive and not to the folder where the program was started. The dialog no longer asks every drive when it opens, so one that is gone does not hold it up, and the folders of such a drive keep their usual names. On Linux, the list of devices names this computer and mounted disks only.
- Two windows that read the history at the same moment no longer say that the index is unavailable.

**Local verification.** Linux passed 985 Rust tests, strict Clippy with Rust 1.97 and 1.100.1, and formatting. In the real window under Xvfb, a benchmark downloaded in the terminal, one moved away and back, a snapshot, a run that was killed and its recovery appeared without a click, and two open windows stayed in step. A test on the Windows runner makes such a link, looks at the painted dialog and lists the real folder of its user.

**Known limits.** The defaults of a form, keys saved in the terminal and the account of the marketplace do not follow, on purpose. The library of the dialog still asks a drive on the thread of the window for a path that is typed and when a file is saved there, and Modelshot asks for the Downloads folder of the user, so a drive that is gone can hold it up in those cases. After a relative path or `..` is typed on Windows, the button for the parent folder does not lead to its parent. No network drive was available for a test. The library also sorts capitals before small letters.

## Checks on GitHub

A draft pull request gets quick checks on Linux, a ready one the complete checks on three systems, and `main` a complete check at night. See [the guide](../CONTRIBUTING.md#checks-on-github) and [ADR 069](DECISIONS.md#adr-069--check-a-batch-once-on-every-system).

| Complete checks | Before | Dependencies compiled anew | Dependencies restored |
| --- | --- | --- | --- |
| Linux | 12 to 16 min | 6 min | 4 min |
| macOS | 13 to 15 min | 11 min | 6 min |
| Windows | 16 to 22 min | 12 min | 9 min |

The numbers of before are from three pull requests of 23 December 2026, the others from one run each on the same day. The machines of GitHub differ: another run on Linux that compiled everything anew took 9 minutes. The window check of a manual or nightly run is left out. The quick checks take about half a minute less than the complete ones on Linux. The number of tests is the same on each system: 1,071 on Linux, 1,062 on macOS and 1,045 on Windows. The part that does not come from stored dependencies comes from leaving out debug information and from no longer compiling again for the password store and the clipboard.

The first complete run on `main` failed on macOS and opened [an issue](https://github.com/occarjlg6/modelshot/issues/53). A test could not make its temporary folder, because the system said that a new name was taken. The reason is not known. Such a test now takes another name. The next run passed and closed the issue.

**Draft release.** On 24 December 2026 the package workflow created the draft `v0.3.0-preview.4` from `efeda03`, with the owner's approval. It attached the packages of the four targets, and all four passed `scripts/verify_download.py`. The draft is not published.

The owner turned on the branch rule for `main` on 24 December 2026. It requires **Ready to merge** and lets nobody pass without it.

## Website

`website/` holds the site for modelshot.dev, as described in [ADR 047](DECISIONS.md#adr-047--make-one-static-website-from-the-texts-of-the-repository) and [its guide](../website/README.md): home, downloads, documentation made from the manual, installation guides, the shared benchmarks and the legal pages, in six languages. It is online at https://modelshot.dev since 2026-12-22, before the first release, as the owner decided. Until a release is published, every page with the install command says so.

- `curl -fsSL https://modelshot.dev/install.sh | sh` and `irm https://modelshot.dev/install.ps1 | iex` install, update and remove Modelshot for the current user. They work once a release is published. Until then they say that there is none.
- The download page offers what `website/scripts/release.mjs` finds on GitHub. Without a published release it says so and leads to the source code.

**Verification.** All texts exist in the six languages. The automatic checks compare every language with the English text, follow every link of the built site and look for scripts, styles and fonts that its security policy would block. A browser went through the main pages at widths from 320 to 1280 pixels, in light and dark, with the keyboard and without JavaScript. axe-core found no accessibility problem on them. The installers ran on Linux, macOS and Windows on GitHub against a made-up release. The same browser went through the pages at their real address, together with the marketplace server. Still untested: the installers with a published release.

**Next steps for the owner.** Publish a release and try both commands on a Mac and a Windows computer that has never seen Modelshot. The site builds the manual in the six languages from [its translations](#six-languages). A change in `main` is online after the next deployment.

## Six languages

The owner asked for the application, the website and the marketplace in English with Spanish, French, German, Portuguese and Italian. The branch `claude/project-thread-5tj4qz` brings the languages of the application and of the manual, as described in [TRANSLATION.md](TRANSLATION.md) and [ADR 055](DECISIONS.md#adr-055--keep-english-in-the-code-and-translate-at-the-screen).

- The application starts in English on every computer. The welcome page and **Settings** hold the choice, which works at once and stays in `interface.json`.
- The menus, buttons, explanations, messages, dates and numbers of the window change, and so does the manual that it opens. Questions, prompts, grades, snapshots, exports and the terminal do not, so a result means the same whatever language somebody reads it in.
- Each language has the 2,161 texts of the window and of the messages of the engine, and the whole manual. The [glossary](glossary/README.md) holds the terms and the reasons for them.
- The English of the window, of the terminal and of the manual follows [the writing guide](WRITING.md): conventional terms, short headings and no explanations that a developer does not need. The translations follow the new English.

**Local verification.** Linux x86-64 passed 859 Rust tests, strict Clippy with Rust 1.97 and 1.100.1, and formatting. The layout tests read every page in each language at each window size and fail when a text does not fit, when a text has no translation or when a translation loses a part in braces, a number or the final sign. All 178 screens of each language were painted and looked at beside their texts, before the last corrections of the window joined. That found 112 faults, now corrected. The website passed its own checks and builds the manual in the six languages from these files.

**Known limits.** Texts that people wrote, such as a benchmark or its description in the marketplace, stay as they were written.

## Back and forward

The owner asked for a local history like the one of a web page. The branch `claude/project-thread-sg2fwt` adds it, as described in [ADR 067](DECISIONS.md#adr-067--go-back-and-forward-by-watching-the-screen). The side buttons of the mouse, Alt with the arrow keys (Command on a Mac) and two arrows beside the name lead to the last 50 screens, with their tab, filter, answer and form. No permission returns, and no run starts or is repeated.

**Verification.** Linux x86-64 passed 1060 Rust tests including 499 desktop tests, strict Clippy, formatting, the website tests and the offline demo. One test walks at random through the window and checks that as many steps forward as back show the same screens again, that no draft is lost, no permission returns and no run starts. It walks 6 ways of 60 actions each, and 500 of them passed (`MODELSHOT_WALKS=500`). In the real window under Xvfb, xdotool pressed the two side buttons, the keys and the arrows. The same answer behind the same filter came back, and the screens differed only in the arrows. A review of the code found 29 problems and a second one refuted one of them. Most were ways to lose the text of a form or to be sent to and fro between two pages. The others are corrected. Three testers then drove it in the real window, at 117 points in the results, the forms, the languages and the window sizes. No draft was lost and no permission returned. They found five small faults, now corrected: Alt with the arrow keys turned the tour, a snapshot whose file had a new name could not be pinned, and three sentences of the manual were not exact.

**Known limits.** The history ends when the app closes. The strip of icons has no arrows. The side buttons were tried on Linux with X11, on Windows and on macOS with simulated presses, and not with a real mouse. For Wayland the toolkit reports the same two buttons, read in its source code and not tried.

## First use of the desktop

The branch `claude/project-thread-fyjevl` answers the first reports from people who tried the desktop on Linux: small text, no explanation of the screens, and a benchmark editor with too many choices. [ADR 037](DECISIONS.md#adr-037--keep-interface-settings-apart-and-help-before-asking) explains the decisions. File formats, scoring and the CLI did not change.

- **Text and settings.** The first text size is 110%, and **Automatic** follows the display. Ctrl with the mouse wheel or the plus and minus keys changes it from 80% to 200%. **Settings** holds text size, theme, sidebar, motion, first page and window. They are saved in `interface.json`.
- **Benchmarks.** **New benchmark** starts from one question, how an answer is checked. Only a name, the questions and their answers are required. Problems are shown at their place. Questions can be pasted from a spreadsheet or read from a CSV file. The library shows names and question counts, and the New snapshot form offers saved benchmarks by name.
- **First steps.** A tour of eight steps points at a simulated comparison and at the form for a snapshot. Snapshots lists the first steps until they are done or hidden. Schedule offers saved snapshots, or says that one is needed. When the baseline is a simulation and the model is real, it leads to the first real snapshot.
- **Smaller corrections.** Opening the form of a recheck no longer replaces the baseline. A review starts without a verdict. Simulated models have the names of the form instead of `perfect` and `regressed`. Lists and search name the benchmark of a snapshot. Answers that need a person say so and lead to the form that judges them. Closing the window asks first when a draft, a judgment or a schedule would be lost.

**Local verification.** Linux x86-64 passed 252 Rust tests including 153 desktop tests, strict Clippy, formatting, the API documentation, both offline demos and the window check. The desktop tests paint 103 screens, menus and dialogs at seven window sizes and in both themes. Simulated newcomers without knowledge of the project used the real window under Xvfb and met 25 obstacles in the earlier interface. A second round, together with a review of the code, found 35 more problems, which are corrected. Two reviews of those corrections found 23 and 11 further problems, each confirmed by a second reader or by a test that failed before its correction. Most were ways to lose unsaved work or the place of the cursor. They are corrected. This is no substitute for real people.

## Desktop redesign under review

The branch `ui/fable-visual-revamp` changes how the desktop looks and how its screens are organized, as described in [the user guide](USAGE.md#desktop). It builds on `ui/simplify-desktop`. The existing 0.3.0 review downloads retain the prior interface. All builds use the same Rust engine, CLI, schemas and preferences. Compare the source revisions when reporting an issue.

- A sidebar holds New snapshot, the search, Snapshots, Benchmarks, Schedule, Marketplace, recent files and Tools. It becomes an icon rail in narrow windows. The open snapshot stays reachable from every page.
- An open result has one header and three tabs. Overview states the result in one sentence, keeps graded coverage under each score and draws every answer as one sign that leads to its evidence. Answers keeps the list beside the question, the expected answer and both responses with changed lines marked. The last tab holds the record or the statistics.
- The result separates the observed difference from the exact test. It places the test against the 5% level and says what the number means. Missing answers are described as outside the score.
- New snapshot and Schedule keep a summary beside the form with the question count, the destination and the only main action. For a network run the next page reviews limits, cost availability, permissions and the key in use. Permission is never preselected. The capture button stays disabled until it is given, and the line below names what is missing. A setting the engine would refuse is outlined in the form, where it can be corrected, and holds the next step until then. A comparison pin leaves the independent editor draft untouched.
- Colors, spacing, type sizes and controls come from `style.rs` and `widgets.rs`. Every text uses one of seven sizes. The light and dark palettes were chosen separately. Every status has its own shape or a word besides its color. The owner approved bundling the Inter typeface under the SIL Open Font License 1.1. The license is in `crates/modelshot-card/assets/fonts/` and in **Tools → About Modelshot**. See [ADR 036](DECISIONS.md#adr-036--check-every-screen-as-painted-shapes).
- The key of a cloud provider goes right below the provider in New snapshot. **Load models** fills the model identifier from the list of that provider. The key ends with the session unless a box, empty by default, asks the password store of the system to keep it. See [the provider guide](PROVIDERS.md#keys-in-the-desktop-application) and [ADR 044](DECISIONS.md#adr-044--ask-for-the-key-beside-the-provider-and-list-models-on-request).

**Local verification.** Linux x86-64 passed 205 Rust tests including 95 desktop tests, strict Clippy, formatting and both offline demos. The desktop tests paint 96 screens, menus and dialogs without a display. Half of them are states that ordinary use seldom reaches, such as every way a request can fail, several attempts per question, reviews by a person or a model, and a paid schedule. They check each one at seven window sizes for cut or overlapping text, shortened dates and scores, and a main action that left the window. They measure text contrast of at least 4.5:1 in both themes, also with the pointer on a control, and confirm that the answer signs differ by shape alone. They press Tab through every screen and check that it reaches each control, scrolls it into view and marks it. The debug build was also inspected under X11 with Xvfb and software rendering at 880 × 600, 1160 × 815 and 1920 × 1080, and at 1.5 scale. The [acceptance exercise](QA_REVIEW.md#simplified-desktop-acceptance) was completed by hand at 880 × 600. A loopback test server covered the running state and failed requests. For the keys and model lists, simulated servers stood in for the four cloud providers, and GNOME Keyring 46 ran with a password, without one, locked, absent and with its files in another folder. No hosted provider, real credential or real schedule was used. Credential Manager is only exercised by the check on the Windows runner. The box that remembers a key was never seen in use on Windows.

**Known limits.** Screen readers are not supported. The custom controls report a role and a name, but the toolkit's AccessKit bridge is switched off. It would add 43 packages. At 880 × 600 the folder path in the file dialog, a library component, is partly covered. `START_HERE.txt` uses the labels of this interface, so the copies inside the older 0.3.0 packages differ from it.

**Next review.** Follow the [simplified desktop exercise](QA_REVIEW.md#simplified-desktop-acceptance) on WSLg and native desktops. WSLg previously disconnected during resizing on the original 0.3.0 build. Its cause and behavior with the new interface remain unverified. Mac, Windows and Wayland still need native checks. Measure usability with first-time users before making a quantitative improvement claim.

## Sharing a result under review

The owner expects many readers of Reddit and asked for a button that makes an image for a post. [ADR 056](DECISIONS.md#adr-056--share-a-result-as-an-image-that-stands-on-its-own) explains the decisions and [the manual](MANUAL.md#share-an-image) the use.

- **Share** on a snapshot or a comparison shows the image as it will be. **Copy image**, **Save image…** and **Copy text** are its three actions, and light or dark is its one setting. `modelshot share` does the same in a terminal.
- The image holds the scores, their coverage, one sign for every answer, the certainty of a change and how it was measured. It never holds a question or an answer. The name of a benchmark that nobody else can know needs a tick.
- Since 23 December 2026 it also has the time in UTC, the model version that the server reported, the count of right answers in the wrong format and **output limit** in place of "up to". Snapshots record the quantization that Ollama reports beside the digest, as an optional field. Files without it keep their checksum.

**Local verification.** On Linux x86-64 the workspace passed 814 Rust tests including 349 desktop tests. Two more are ignored, because they use the password store and the clipboard of the system. Strict Clippy 1.100.1, formatting, the API documentation and the offline demo passed too. So did the checks of the website, where the section has its own page. The real window was used on X11 to copy, save and compare, and the image that `xclip` pasted had the same pixels as the saved one. The command was also tried on Wayland with `sway`. The checks on GitHub copy an image and paste it with programs of the system. They passed on Linux, macOS and Windows.

**Not verified.** Nobody has pasted an image on Reddit yet, and its editor may accept only an uploaded file. KDE was not tried. The checks on macOS and Windows use the command and not the window.

## Marketplace redesign under review

The owner found the list of shared benchmarks too condensed and asked for the author, the date and a chart of the latest downloads. [ADR 060](DECISIONS.md#adr-060--show-how-a-shared-benchmark-is-received-without-calling-it-good) explains the decisions and [the manual](MANUAL.md#marketplace-page) the pages.

- Each row of the list has the author, the date, the number and difficulty of the questions, the downloads of the last 30 days as bars and the rating. All rows share one scale.
- The page of a benchmark shows the same with labels, the skills it tests, a sample question, how answers are graded and what people wrote.
- `modelshot marketplace list`, `show` and `ratings` print the same data, and `--sort recent-downloads` is new. The pages of the website under `/marketplace/` use it too.
- The marketplace server has counted downloads by day since 22 December 2026, after the owner agreed. It keeps one number for each benchmark and day, and nothing about who downloads.

**Local verification.** On Linux x86-64, with the work of `main`, all 874 Rust tests pass, and three are ignored because they write pictures, open the password store or use the clipboard. Strict Clippy with Rust 1.97 and 1.100.1, formatting, the 76 tests of the website, its build and the 13 tests of the built pages pass too. The screens were painted and looked at with the counts of the first day and with imagined ones of three months, in six languages and at sizes from 774 × 544 to 1440 × 952. The website was read in Chromium against a stand-in server with the same two lists.

**Known limits.** Nobody has used the new pages yet, and nobody has rated a benchmark on the real server. The website shows the new pages after its next deployment, and they were not opened in Firefox or Safari.

## Sidebar button and keyboard layouts

The owner asked for a small button and a shortcut that collapse the sidebar, and for shortcuts that work on every keyboard. [ADR 057](DECISIONS.md#adr-057--read-shortcuts-by-character-with-the-digits-by-place) explains the rules and [the manual](MANUAL.md#keyboard-shortcuts) the use.

- The button beside the name, Ctrl+B and Command+B collapse the sidebar to its icons and expand it. They change the setting **Sidebar**, so the choice is kept.
- Ctrl+4 now opens the marketplace on French and Belgian keyboards, Ctrl+1 opens the snapshots on Czech and Slovak ones, Ctrl+2 and Ctrl+3 work on Thai ones, and Ctrl+/ on Russian ones.

**Local verification.** On Linux x86-64 the workspace passed 865 Rust tests, strict Clippy with Rust 1.97 and 1.100.1, and formatting. One of the tests presses every shortcut on 54 layouts. In the real window under X11, each of Ctrl+1 to Ctrl+4, Ctrl+B, Ctrl+, and Ctrl+/ was pressed with the US, Dvorak, Spanish, French, German, Czech, Russian, Greek, Hebrew and Thai layouts of the system.

**Not verified.** Nobody has tried other layouts by hand on macOS, Windows or Wayland. The pictures in `docs/images/` do not show the button yet.

## Corrections from two outside reviews

The owner had two other AI models review the code and the program, without seeing each other's work. They named 26 points. Before anything changed, 21 of them were reproduced with the program and 5 were read in the code. 21 are faults, four are faults only in part or need very unusual conditions, and one is a decision that is written down. This branch corrects 22 points. [ADR 058](DECISIONS.md#adr-058--tell-a-change-of-the-model-from-a-change-of-the-grading) and [ADR 059](DECISIONS.md#adr-059--keep-an-answer-that-was-paid-for) hold the decisions.

- **Comparisons.** A review, a judgment or a regrade of the same answers no longer looks like a new run of the model. An answer that was graded in another way has its own sign and never counts as lower or higher. Another judge or other settings of the judge are named. A score that rests on part of the answers says on how many. The shared image and the report without private text name the same changes as the comparison.
- **Answers that were paid for.** An empty refusal and an identity field that is too long no longer cost the answer and its price. A run ends before its file is full. After Ctrl+C no question is sent, also while Ollama is still naming its models.
- **Keys.** A verdict from a file and a review in the window are refused when they hold something that looks like a key.
- **Rust programs.** Output is cut at 16 KiB. Before, more than that left the program without a grade.
- **Smaller points.** The history index notices a score that changed inside it. Two windows that close together keep the settings of both. Snapshots of the same second have different names in the lists. Rechecks of an own benchmark with other seeds ask other new questions. A judge with settings that its provider refuses is stopped before the request. A command copied on Windows cannot put the value of a variable into `cmd.exe`.

**Local verification.** On Linux x86-64 the workspace passed 888 Rust tests, 21 of them new, strict Clippy with Rust 1.97 and 1.100.1, formatting, the API documentation and the offline demo. Three more tests are ignored, because they use the password store or the clipboard of the system or only paint pictures. Chromium went through full and redacted reports at 390 and 1,300 pixels. A reviewed copy was compared with its original in the real window under X11. The providers were servers on the same computer, and nothing was paid for.

**Not verified.** The new limit of the sandbox was tried with a stand-in for Docker, because this computer cannot offer the container. Run the [sandbox checks](THREAT_MODEL.md#optional-rust-execution) on one that can. Nothing was run on Windows or macOS by hand.

**Next.** The new rule for short answers, in the section below, closes three more points. An AI judge still takes one answer at a time. Screen readers remain [a decision for the owner](DECISIONS.md#adr-036--check-every-screen-as-painted-shapes).

## A new rule for short answers

Both reviews found right answers that got no credit because of the way they were written. [ADR 061](DECISIONS.md#adr-061--read-the-final-answer-of-a-reply-and-do-not-guess) holds the decisions and [the manual](MANUAL.md#grading-method) the use.

- New benchmarks, and new versions of old ones, are graded by the final answer of a reply, whatever form it has. `**Answer:** 42`, `$\boxed{42}$` and the answer on the line below `The answer is:` count, and so do `1,000` and `1.000` for `1000`. Two answers in one reply or another word get no credit.
- The question decides about units and options. After `How many minutes does it take?` both `85` and `85 minutes` count, and in a list of options the letter or the text of the right one is enough. If the question names no unit, the reference decides. Its unit is part of the answer, and the same amount in another unit counts. A reference without a unit leaves it to the reply. **Test an answer** says when only the unit differs.
- Numbers are compared by their value, so `1/4` counts for `0.25`, and `seven` for `7`. Numbers in words count up to twenty. A version, a code and the output of a program are compared as text.
- A sentence that only repeats the question counts, such as `The capital of France is Paris.` for `Paris`. Dates and times count in any usual form, unless the question asks for one such as `HH:MM`. An article or a small word such as `in` before the answer does not matter.
- Older benchmarks, their snapshots and the BBEH selection keep BBEH v1 and their scores. The program names that rule **Short answer (BBEH v1)** and says when a new version changes it.
- A benchmark from the editor, a sheet or a file is refused when no reply could match one of its short answers, and for `1,234`, which can mean two numbers. The editor and a sheet also refuse a JSON number that would lose digits in the comparison.

**Corrected before any release.** Three testers who had not written the rule tried about 560 replies in the terminal, in the window and through the code. The rule then changed in these points:

- *Credit that was wrong.* A list below `The answer is:` counted by its first line. A correction counted only after a word such as **Actually**, so `The answer is: 42` and `This is wrong.` below it earned the point. LaTeX lost its groups, so `2^{n+1}` counted as `2^n+1`. A minus with a space on its own line was taken for the sign of a list. A reply that took its answer back in a whole sentence, as in **Wait, Ana was not in the room. It was Ben.**, still got credit for Ana.
- *Credit that was missing.* Answers in a sentence such as **So it is 42.** or **Therefore, x = 5**, a list with one item on each line, roots, formulas such as H₂O, a link or a footnote beside the answer, and word orders of the other five languages.
- *Units and options.* `85 minutes` for `85` earned nothing, also when the question asked for minutes, and neither did the text of an option in place of its letter. This cost 87 of 662 replies of real models their point. The rule now also knows about 150 units by symbol and by name, so `12 GB` counts after `How many gigabytes…?`. `8849 m` for `8849` still earned nothing after `How tall is Mount Everest?`, and 46 of 66 usual questions of this kind gave no credit. Now the number decides if the reference has no unit, and `75 mph` earns nothing after a question in kilometres.
- *Explanations after the answer.* `The total must be 180°` took the credit from 90, and `Why other answers are wrong:` was read as the final answer. An answer A earned nothing above notes on the options B, C and D.
- *Corrections of an option or a list.* `C. On second thought, it is the shark.` kept its point where the shark was A, and so did `Ana, Ben. Wait, I forgot Eva. It is Ana, Ben and Eva.`
- *Speed.* A reply of 32 KiB that was made to be slow took several seconds. The worst of 576 such replies now takes 1.3 seconds in a build for tests.
- *Whole sentences.* The first version that read them accepted the words of the question in any order. An independent test with 11,768 replies found 1,159 wrong ones that got credit because of it, and the change was held back. Now 217 wrong replies of that test get credit and 1,003 right ones get none. With the rule before it there were 625 and 2,158.
- *Strange texts.* An unusual space in a question and an enormous number as the answer to a question about a time could stop the program.
- *Older benchmarks.* `modelshot benchmark check` and `try` say again when no reply can match an answer such as `Paris.` under BBEH v1.

**Real models.** Five free models of OpenRouter answered questions written for this, 662 times and at no cost. 646 replies count. Of the other 16, two are wrong, eight are in another language, such as `green` after a question in Portuguese, and six have a form that the rule does not read. Of 95 replies to questions that asked for a last line `The answer is: …`, 91 count, and the other four are translations. A false answer was put into the 662 replies 1,570 times, and none of them gets credit. The AI model that wrote the rule read the replies that earned nothing. No person has checked them.

**Local verification.** On Linux x86-64 the workspace passed 1071 Rust tests including 502 desktop tests, strict Clippy with Rust 1.97 and 1.100.1, formatting, the API documentation and the offline demo. Three more tests are ignored, because they use the password store or the clipboard of the system or only paint pictures. Three tables hold 13,007 replies: 7,196 that count and 5,811 that do not, 9,767 of them with a question. Every reference of the shared benchmarks and of the BBEH selection was written in 46 ways. Both rules accept 2,840 of these 6,532 replies and only the new one accepts the rest. Of 228,456 wrong replies that a program made from the same references, 3,177 get credit. 1,224 of those give the same value in another form, and most of the others have a line without meaning beside the right answer. More than a million real questions and replies with random changes found no other failure of the reader. A benchmark was written, tried, saved and answered by hand in the terminal and in the real window under X11, in Spanish.

**Not verified.** Nothing was run by hand on Windows or macOS. A snapshot with the new rule that a development build took before the last correction is refused if one of its answers would now get another grade.

**In the marketplace.** With the owner's approval, the server has accepted the new rule since 2026-12-23, and the six shared benchmarks that used BBEH v1 have a version 2 with it. The questions and answers are those of version 1, which stays available. The public files are the same as in `catalog/listings`. One was downloaded from the real server, and a simulated snapshot of it earned full credit. A preview from before this rule lists version 2 and cannot open it.

**Next step for the owner.** Publish packages that contain the rule.

## Right answers in the wrong format

In the run with real models, all five final answers of one model that lost points were right and only broke the format. The owner asked for a second result beside the score, which stays strict. [ADR 062](DECISIONS.md#adr-062--count-right-answers-in-the-wrong-format-beside-the-strict-score) holds the decision.

- **Every category of the built-in benchmark is read.** Before, only integers in Markdown, vectors with other spaces and JSON in a code fence were recognized. Now the final answer is also found in bold, in a box, after "Answer:" or at the end of an explanation, for numbers, vectors, orderings and JSON.
- **An answer that is not certain is counted apart** as unclear and never as right. Exact texts of other benchmarks stay unverified, because their form is unknown.
- **Where it shows.** Below the score of each track in the desktop, in comparisons for both runs, in the terminal, the report and the table by skill. An answer that needed reading says what was read.
- **Grades and files stay as they were.** The counts are derived when a snapshot is read, so older snapshots show them too. The history index is built again once.

**Corrected after independent tests.** In a reply of several short lines the first line was taken as the final answer, so a wrong one could count as right and the other way round. A JSON object that the reply itself called wrong counted as right. Now the start and the end of such a reply have to agree, and what follows an object is read. The owner's own run with `gpt-oss:20b` showed one more gap: `NM O EJ` for `NMOEJ` was unclear, although only spaces were wrong. Orderings with any sign between the letters and vectors without brackets are now read. The history index is built again once more.

**Local verification.** Tables with about 270 answers written by hand cover all forms and languages of an announcement. The built-in questions were also answered with 128,000 generated replies in 140 usual forms, half of them with other signs in the answer. No wrong answer counted as right and no right one as wrong, and about 2 in 100 right ones stayed unclear. In 38,000 more replies that contradict themselves, only the final answer counted. Free models answered about 240 generated questions at no cost. The AI model that wrote this change read the results one by one and found no wrong answer that was taken as right. No person has checked them. Some right answers stay unclear, such as an answer that is given twice in one line. Repeated text of 32 KiB, made to be slow, took at most 0.6 seconds for each answer in a build for tests. The window reads an open answer once and no longer for every frame.

## Manual and help under review

The owner asked for a complete manual and for a click beside each option that opens the exact place that explains it. Both read the same text, [MANUAL.md](MANUAL.md), as described in [ADR 046](DECISIONS.md#adr-046--keep-one-manual-and-give-every-option-an-address-in-it) and [the user guide](USAGE.md#ask-about-an-option).

- The manual covers the pages, settings, commands, files and messages of this interface, and it starts with a run that needs no provider.
- A "?" stands beside the settings and titles of every page. Clicking it, or clicking any control while Ctrl or Command is held, opens the manual at the section for that control. F1 does the same for the control that has the keyboard. The page, the draft, a typed key and a given permission stay as they were.
- The manual also opens from the sidebar as a book with contents and search, and from the command line with `modelshot manual`. The search takes a whole question or a copied message, and **Search…** lists sections too. Both programs write the manual as a PDF of 130 pages with links and bookmarks. Packages carry that file as `MANUAL.pdf`.

**Local verification.** On Linux x86-64 this branch, which joins the work described in the sections above and below, passed 467 Rust tests including 293 desktop tests. One more is ignored, because it opens the password store of the system. Strict Clippy with Rust 1.97 and 1.100.1, formatting and the offline demo passed too. The tests paint every screen and fail when a control leads to no section, when a section that the app points at does not exist, when a link in the manual leads nowhere, and when the command chapter differs from the `--help` of any command. They click with Ctrl on the permission boxes, on **Capture snapshot** and on several choices, and check that nothing is given, started or chosen. Three readers compared every sentence of the manual with the code, the command line and the real window, and corrected about 70. The release build was inspected under X11 with Xvfb and software rendering at 880 × 600, 1160 × 815 and 1391 × 884, with synthetic keys and a loopback test server. A script read the PDF back and checked its 141 bookmarks and 820 links. The Linux package passed its smoke test and the window check. GitHub ran the tests on Linux, macOS and Windows.

**Known limits.** The manual is in English like the interface. It was compared with the source code section by section, so it describes what the program does today. The PDF was opened with Poppler and MuPDF, not with the readers of macOS or Windows. Ctrl with a click on macOS is the secondary click of the system, so Command is the key there, and that has not been tried on a Mac. Nobody new to Modelshot has read it yet.

## Terminal and application in step

The owner keeps the command line on one condition: every function of the application also works in the terminal, now and after each change. [ADR 051](DECISIONS.md#adr-051--every-function-of-the-application-works-in-a-terminal) to [ADR 054](DECISIONS.md#adr-054--say-first-what-changed-and-keep-the-tables-for-whoever-asks) hold the decisions.

- **What is new in the terminal.** Own benchmarks from a sheet or a spreadsheet, keys in the password store, the models of a provider, saved models and settings profiles, a search in the answers, the list and the chart of the history, the pinned baseline, the review of an answer, and a run that ends in order after Ctrl+C. Each of them uses the same code and the same files as the window.
- **What keeps both in step.** [PARITY.md](PARITY.md) names the command for each control of the window, or the reason why only a window needs it. One test walks through every screen and one reads the names of all buttons in the code. Both fail when a control has no line. Others fail when a command in that list or in the manual does not exist, when a section of the manual with a control has no line about the terminal, when [COMMANDS.md](COMMANDS.md) differs from the program, and when the same choices in the window and in the terminal give two different runs.
- **What only one of them has.** The theme, the text size, the tour and the places of panels need a window. An AI judge, calibration, power and grades by method are in the terminal only.

**Local verification.** All 704 tests of the workspace pass on Linux with formatting, Clippy with warnings as errors, both demos and the build of the website, with the corrections of the second round above. The checks on GitHub run the same tests on Linux, macOS and Windows. Independent readers compared the program with the window, the code and the manual in several rounds and tried the commands by hand. Their first 118 faults and about 80 smaller ones from the checks afterwards were corrected or decided otherwise. A comparison with 2,500 tables made by chance, in the form that spreadsheets save, read 8 of them wrongly. All 8 have no headings, commas between the columns and semicolons in a question. The page and the terminal show the questions before they are used. The trials used simulations and servers on the same computer. In the first round one trial sent a single request for the list of models to a hosted provider, with a made-up key and no question. The provider refused it. Later rounds ran in a network that holds nothing but the computer itself.

**Not verified.** No hosted model was asked, no real key was used and nothing was paid for. The key commands were tried with GNOME Keyring 46 and a made-up key, which was saved, listed, found by a dry run and deleted. No file held it as readable text. They were not tried on Windows, where only the test of the password store itself runs. Submitted Rust programs were not run, because this computer cannot offer the container they need. On Windows and macOS only the tests ran. Nobody has used the commands by hand there.

## Backlog work under review

Points #03, #11, #12, #13, #14 and #16 of the [backlog](PREVIEW_BACKLOG.md) are implemented in the desktop. The snapshot schemas, the scoring, `preferences.json` and the commands of the CLI are unchanged.

- **Saved models and settings profiles.** Both live in `saved.json`, which has no field for a key or a permission. Choosing one fills in the form and contacts nobody. The form names each limit a profile raises, each setting the provider does not take and a cap that covers part of the plan. See [the guide](USAGE.md#saved-models-and-settings-profiles), [ADR 038](DECISIONS.md#adr-038--keep-saved-models-and-profiles-in-a-file-of-the-desktop) and [ADR 039](DECISIONS.md#adr-039--let-a-profile-decide-every-setting-it-covers).
- **Search.** Ctrl+F and Ctrl+K find pages, settings, saved entries, snapshots and the answers of the open snapshot, scroll to the result and highlight it for one second. See [ADR 041](DECISIONS.md#adr-041--search-one-list-and-point-at-the-result).
- **Report names** hold the UTC time to the millisecond and take a number when the name is in use.
- **Provider signs** are neutral initials. No provider was found to clearly permit its logo as a label. See [ADR 040](DECISIONS.md#adr-040--name-providers-by-initials-until-a-logo-is-permitted).
- **Forced X11 window loss.** Reproduced apart from the normal close, which is not affected: exit code 0 and unchanged files. In 85 forced losses during a capture on the earlier code no file was damaged. 81 left a recoverable checkpoint and four a complete snapshot, and at most the one answer in flight was missing. The process now waits for that answer and saves it. This held in 50 of 50 losses with `xdotool windowclose`, in two separate rounds. When the X11 connection itself is killed, the process usually ends first and the checkpoint remains. See [ADR 042](DECISIONS.md#adr-042--save-the-answer-in-flight-when-the-interface-fails).

**Local verification.** Linux x86-64 passed 198 Rust tests including 92 desktop tests, strict Clippy, formatting, the API docs and the offline demo. The desktop tests ran with `opt-level=1` to save time. Every answer came from a simulation or from a server on the same computer. No provider was contacted. A person has not yet followed the new steps in the [acceptance exercise](QA_REVIEW.md#simplified-desktop-acceptance).

**Not verified.** The X11 tests used a virtual X server and debug builds. A real X server, a graphics driver, Wayland, macOS and Windows were not tried. Neither was a wait that reaches the 120-second limit.

**Open for the owner.** Whether to ask a provider for written permission to show its logo.

## What works

- The CLI and native desktop share two domain libraries and one I/O engine. [Architecture](ARCHITECTURE.md) maps the crates. [Decisions](DECISIONS.md) traces the design from the small offline demonstration.
- The desktop and `modelshot marketplace` list, verify and download [benchmarks that people share](MARKETPLACE.md). `catalog/` holds eight original benchmarks with 145 questions and the BBEH subset. On Linux x86-64 the workspace with the marketplace passed 193 tests, strict Clippy, formatting and the offline demo. The list and the description were also inspected in a window of 1160 × 815 with software rendering.
- `modelshot demo` saves two recheckable schema 2 records of a fixed benchmark with 25 questions and explains the simulated losses and gains. `demo --legacy` retains the three-task schema 1 fixture. Both formats verify offline.
- Schema 2 supports seeded replay and fresh tracks, repetitions, private data packs, Rust reading and repair, math, ordering, constrained JSON, synthetic policy rules, long context, written rubrics and optional sandboxed Rust programs.
- Provider adapters support mock and manual inputs, Ollama, compatible loopback servers and four hosted APIs using the user's own credentials. Explicit permissions, request caps and optional foreground schedules bound dispatch. Money is recorded only from supported OpenRouter responses. Model revisions remain unknown when a provider omits them.
- JSON snapshots are authoritative. Preferences and a rebuildable SQLite history index use an OS-specific personal directory. Duplicate copies count once. Synced checkpoints support recovery of interrupted model captures without another API request. Offline inspection survives damaged preferences, and an explicit reset preserves the previous file.
- Offline verification, regrading, immutable review history, AI judge evidence, paired and fresh comparisons, calibration profiles, exact power, trends and self-contained HTML and JSON exports are available. See [methodology](METHODOLOGY.md) and [the user guide](USAGE.md).
- The [package workflow](RELEASE.md#package-workflow) prepares the ZIPs for both Mac architectures, native Windows x64 and Linux x86-64. No build carries a verified publisher identity. Mac bundles are ad hoc signed locally. The owner can attach checked packages to an unpublished preview draft.

## Build and verify

Use current stable Rust with rustfmt and Clippy, a native compiler and [the platform prerequisites](INSTALL.md). The first command prepares an empty cache and needs registry access.

```sh
cargo fetch --locked
cargo build --workspace --frozen
cargo fmt --all --check
cargo clippy --workspace --all-targets --frozen -- -D warnings
cargo test --workspace --frozen
cargo doc --workspace --no-deps --frozen
cargo run --frozen -- demo
cargo run --frozen -p modelshot-desktop
```

The last command needs a graphical session. Use the [CLI workflow](USAGE.md#first-captures) for two full schema 2 studies. Use an absolute `MODELSHOT_HOME` to isolate a test directory. API credentials, a display and Docker are unnecessary for ordinary workspace tests.

## End-to-end test of 0.3.0

On 2026-12-22 the desktop window and every command were driven offline on Linux x86-64, under X11 with Xvfb and software rendering. Synthetic servers on the loopback address answered as Ollama, an OpenAI-compatible server, Anthropic, OpenAI, Gemini and OpenRouter, with correct, wrong, slow, cut and refused answers. The test used synthetic keys, temporary data folders and no network.

**Coverage.** Eight areas listed 417 options and states. 325 worked, 84 showed a defect and 8 could not be tried there. They gave 121 findings, some of them the same defect seen from two areas.

**Fixed.** The changes since commit `8d51789` keep three things that could be lost or misread.

- *Work that was not saved.* Closing the window asks before a draft or a written review is lost. A run that cannot be written, for example on a full disk, keeps its answers for **Recover offline**, which was tried after space was freed. A file dropped on a review no longer discards it.
- *What was sent.* Stop ends a wait between retries at once, and no request follows. An answer that stalls halfway is a timeout. A temperature that Anthropic refuses is outlined in the form.
- *What a result says.* An incomplete run leads with its graded count. A comparison says which questions both scores use, and names answers graded in another way. The history leaves out runs in progress. A schedule tells how it ended, on its own page and wherever the person is.

**Checked after the fixes.** Linux x86-64 passed 209 Rust tests including 100 desktop tests, strict Clippy, formatting, the offline demo and the report checks at 390 and 1,300 pixels. In the real window a second pass covered the full disk and its recovery, Stop during a long wait, a schedule of two runs that completed, one that stopped because its server was down, a double click on the bookmark and on **Review schedule**, and Tab through 58 snapshots. GitHub Actions runs the same tests on Linux, macOS and Windows.

**Second round, on the joined work.** The same day the application was driven again with saved models, profiles, search, the tour, the manual, the marketplace and the benchmark editor in it. 791 options and states were listed. 675 worked, 95 showed a defect, none of them critical or high, and 21 could not be tried there. Four readers then read the corrections without knowing the reasons for them and found 29 more points. The most serious one was in a correction: a new wording of the status **Not sent** had changed a sentence that the digest of a snapshot covers, so older files with such an answer could not be opened. The recorded sentences are fixed now and have a test of their own. The other corrections concern these places.

- *Results.* A run that was given up early says why, also when a USD limit or the length of a question was the reason. An answer that waits for a judgment is no longer called lost.
- *The editor.* The headings of a spreadsheet decide which sign separates its columns and which column is which. A line that nobody can assign is left out and counted. Two different benchmarks with one name and version can be told apart, and saving looks at the folder again.
- *The keyboard.* A list that was opened with the keyboard closes after the choice and gives the cursor back. After a deletion the cursor is on **Undo**.
- *The window.* A fullscreen window does not replace the size to come back to, also with a second display. The tour can go back from its last steps.

**Third round, on the corrections.** Five testers repeated 101 corrected points in the real window and in the terminal. 82 were gone, 13 were corrected only in part, 2 were still there and 4 were not meant to change. They also found 47 further points, one critical, 10 medium and 36 low. The critical one, older snapshots with an unsent answer that could not be opened, was corrected before the join. A later change corrects what a person notices first of the rest.

- *Models and keys.* Two models with long names and a day of retirement can be told apart in the list. A key pasted into a review, a schedule or a system prompt is refused where it stands. A refused key is told apart from other failures.
- *Coming back.* The open snapshot, a review and the form return to the place where they were left. The end of a schedule is visible also when its form was scrolled.
- *The keyboard.* A long list follows the arrow keys. One Escape leaves a Save dialog that was only opened.
- *Words.* Written answers that wait for a person are no longer called ungraded in a comparison, and the exported report shows **To judge**. A number typed as `4k` leaves the value as it was and has a red outline meanwhile.

An independent reading of that change found 13 faults in it, all corrected. Three testers then repeated 22 points in the real window with a release build. 14 were gone, 8 were corrected only in part and none was still there. Of 13 further points, none serious, 10 are corrected as well. Another reader found two faults in the new search for headings below a title, which are corrected too.

- *Spreadsheets.* Headings are also found below a title. A third column such as **Options** is named, because it is read as the reason and never sent to the model.
- *The keyboard.* The title of a comparison gets the cursor after another snapshot was chosen in it.
- *Lists.* Snapshots of the same hour show their exact time in a schedule. The end of a long OpenRouter identifier stays readable.

**Shared image and marketplace accounts.** Two testers drove the last corrections, the shared image and the accounts of the marketplace in the real window, against a local marketplace service. 25 points gave 14 findings, one of them high: a list opened behind the panel it belongs to. All are corrected. Two testers and two readers then checked them again and found every one gone, with 14 further points next to them, 6 medium and 8 low. Those are corrected and covered by tests. The arrow keys inside the format list of the file dialog remain a limit of the library that draws it.

- *What was written.* Ratings, reports and moderation reasons that are not sent stay with their benchmark and their author. Closing the window and signing out ask before they are lost.
- *Lists and questions.* An open list lies in front of its panel and behind a later dialog. A question that opens below the visible part scrolls into view.
- *The keyboard.* A key that is held presses a button once, except on the buttons of a number, which run on. A file name can be typed as soon as **Save image…** is chosen.

Two testers and a reader repeated the 12 points that a tester could reach in a build of that state. All 12 worked, with 11 further small points next to them, also corrected and covered by tests. A saved model with a long name keeps to its column. A moderation reason that was not sent waits for the moderator who wrote it. **Tab** goes on from the control that **Enter** pressed. Two points stay: Escape in a list of the comparison title closes the list and its panel together, and Enter in the same instant as the last letter of a file name is lost.

**Six languages.** Five testers then drove the window in Spanish, German, French, Italian and Portuguese, with a release build: 39 points about first use, results, runs and their errors, the editor, the marketplace with accounts, schedules, the manual, large text and the scale of a laptop. 29 worked, 10 worked in part and none failed or crashed. They gave 23 findings, 3 medium and 20 low, two of them the same. 19 are corrected.

- *Names.* The title of a comparison shows a part of both models, and its tooltip both names. The long alias of a saved model no longer pushes the form over the summary. A long model name leaves the name of its benchmark in the choice of snapshots. In a narrow list the ID of a built-in question keeps its number and the first letter of its track.
- *Numbers.* The chart of a comparison no longer lies over the exact tests when there is no room for it, which only German text brought about. Latencies have the separators of the language.
- *Words.* A file that is no snapshot is called that, and not invalid JSON. The verb for planning finds the page **Schedule** in each language.
- *Typing.* A new settings profile has the cursor in its name, and a click beside it no longer drops what was typed. A new question of the editor scrolls into view.

Two testers and two readers then checked these corrections. Of 17 findings that the testers repeated, 12 were gone and 5 only in part. For example, the message about a saved manual still lay behind the manual from the second time on, and the title of a comparison cut two names alike when they differ only in the middle. That made 16 small points in all, which are corrected too.

- *Names.* A long model name keeps the part that tells it from the others, also in the list of snapshots and in the sidebar.
- *The keyboard.* An **Enter** that is held down opens a form and does not send it. **Tab** enters the manual at the section that was asked for, and a dialog that opens again at its first control. The form of a saved model has the cursor in its alias, and **Enter** saves it.
- *What was typed.* A form comes back after **Keep it open**. A report without words does not pass its choices on to the next person who signs in.

**The joined state.** After the join with the corrections of the two outside reviews and with the new marketplace, five testers used the window and the terminal once more with a release build. Their 39 points were the earlier findings, long names, forms, the keyboard, every command, full disks, comparisons with gaps, the marketplace with accounts and download counts, and the first half hour of a new person in English and Spanish. 28 worked, 11 worked in part, and none failed or crashed. With a reader of the corrections they gave 19 findings, 1 medium and 18 low, some of them the same. All are corrected.

- *Names.* A long model name keeps the part that tells it from its neighbor also when an unrelated model is in the list. That was the medium one.
- *Results.* A comparison with gaps says on how many questions **graded the same way in both runs** it rests, in the window and in the report. An answer over 32 KiB is named as one possible reason for an unreadable reply.
- *The keyboard.* A form that comes back after **Keep it open** has its cursor, also when a schedule that failed ended the question. **Tab** goes on near a button that its own press has replaced. After a question of the editor was removed, the cursor is on **Undo**. In a newly opened form, Undo no longer brings the words of another entry.
- *The marketplace.* The dots for the days before a publication are always drawn. A report without a name is called that, because the marketplace does not know whether its author has an account.
- *The terminal.* Every number can be written as the manual says, such as `0,30` or `1,000`, and `0,200` is never read as 200. An example that cannot be saved on a full disk leaves no empty folder. Sorting by ratings says so when the marketplace has none.

The tests added for these corrections fail without them.

Left as they are: **Week** writes `7d` in every language, although Italian and French also teach their own letter. A tooltip can stay over the manual until the pointer moves. Below the smallest size of the window, which window managers respect, a step of the tour is cut off.

**The corrections, tried again.** Two testers repeated the 16 different findings and a reader read the change. 14 were gone, 2 were left in part, and there were 5 new ones, all low. All are corrected, with a test for each:

- *The terminal.* `--effect` and `--threshold` take `-0,3` too. An example that cannot be saved removes only the folders and files that it made. Every number of `account` can be written as the manual says.
- *The editor.* **Undo** and **Add question** keep their place, so the keyboard goes on from there. After **Remove version** the cursor is on the question.
- *Reports and the image.* A right answer in the wrong format has the sign of the answer map, and the columns of a report fit on a page of 1,300 points while its folds are closed. With a fold open, the table scrolls inside its frame.

Two testers and a reader then tried the new rule for short answers from outside, with about 560 replies. What concerns the rule itself is in the section on it. The rest is corrected here:

- A snapshot with a rule, a provider or a field that this version does not know says that a newer version wrote it, if its checksum fits. Before, it was called damaged. A benchmark with a later schema says so too, and one with an unknown rule names it, its line and both causes: a typing mistake or a newer version. The first public version needs this, because it will meet such files.
- A comparison that cannot be made names the grading methods when they differ. It said **Same** for two versions of a benchmark with another rule for short answers.
- **Test an answer** keeps the lines of a pasted reply, so it gives the same result as a run.
- `modelshot benchmark edit` makes a version with the present rule from a benchmark with the first one, as the window does, and `check` and `save` say so for a sheet.

Two readers then read this change, and two more tried to refute what they found. 14 details and one medium point were left: a typing slip in a rule was taken for a newer version. All were corrected before the change went into `main`.

**Real providers.** With the consent of the owner, 20 trials used real models of Anthropic, OpenAI, Google and Mistral through OpenRouter, 14 from the terminal and 6 from the window. They covered a snapshot of 50 questions, rechecks, comparisons, a schedule of two runs, a USD limit, a request limit, a cut answer, a judge, the list of models and two model names that do not exist. OpenRouter reported 0.40293529 USD in all. Models that are billed to an account linked at OpenRouter report no charge, so a USD limit ends such a run after its first answer, as the application now says.

**Windows, macOS, Wayland and two programs at once.** The owner met two faults on a real Windows computer that no test here had shown. So four readers looked for more of that kind: in the system calls for each platform, in the window and the terminal used at the same time, and in the behavior of the desktop. They tried what Linux, Wine and a nested Wayland session allow. 120 points gave 45 findings, and four other readers tried to refute them. The confirmed ones that belong here are corrected, most with a test:

- *Work that was not saved.* On a Mac, Cmd+Q and signing out end the application without a question. An unsaved benchmark now opens again at the next start without a file, with text that was pasted and not added yet.
- *Schedules.* After sleep, a schedule on Windows waits for the network as it does elsewhere. Before, its first run failed and the schedule ended.
- *Files.* Text files that Windows PowerShell saves are read, also in UTF-16. A name that Windows cannot give a file is refused with the reason, and a name with a colon no longer hides a report. **Show in folder** opens the place of a saved file.
- *Keys.* **Remove** does not delete a newer key that another program saved. A key that was deleted in the terminal is no longer shown as saved.
- *Network.* The proxy that is set by hand in Windows and macOS is used for providers and the marketplace. A setup script is not read.
- *The window.* Cmd+W and Cmd+M work on a Mac. The window has a title bar on GNOME with Wayland. Running Rust submissions opens no black window on Windows.
- *Installing.* On Linux the installer adds its line to `~/.bashrc` or `~/.zshrc`, and to the profile that a login shell of bash reads when that profile leaves `~/.bashrc` out. A profile that cannot be written no longer ends the installation. Uninstalling on Windows while Modelshot is open says why nothing was removed, and a removal that failed can be tried again.

**Real Windows and macOS.** A script then drove the packages on machines of GitHub with Windows Server 2025 and macOS 26, with real clicks, keys and screenshots. On both, these worked: the first window, the example, a report and its place in the file manager, the shared image on the clipboard, a snapshot dropped on the window, a benchmark written by hand with the question before closing, the dark theme and German. On Windows also these: the installer, the Start menu, the removal while the window is open and closed, files written by both versions of PowerShell, a key in the Credential Manager from the window and the terminal, and a benchmark and a snapshot of the terminal that appeared in the open window. On macOS also these: Cmd+Q and Cmd+W with an unsaved benchmark, and the warning of Gatekeeper about an application without a signature. These machines have no real graphics card.

**The first window on a Mac.** On that machine, the first window was sometimes drawn slanted for a few seconds, in 7 of 20 first starts. It got its size right after its first picture. Now it opens with its size, and none of 47 starts was slanted: 24 first starts, 6 with a large text size, 6 after a larger display, 8 maximized and 3 with a saved size. Without the correction, 4 of 14 starts in the same session were. Nobody has tried this on a Mac with a graphics card.

**The file dialog, the lists and back and forward on both.** On Windows Server 2025, a benchmark that the terminal downloaded appeared in the open window. The file dialog listed the folder of the user without "Application Data" and opened a benchmark from there. Alt with the arrow keys and the side buttons led to the expected page. On macOS, Command with the arrow keys and the side buttons did the same, and in a text field those keys moved the cursor.

**Windows without a graphics card.** There, Direct3D 12 draws with the processor. On three machines of GitHub with an AMD EPYC 7763, one picture of a window of 1200 × 760 took 0.3 seconds, and 0.65 with the file dialog open. On one with an Intel Xeon 8573C it took 0.03 and 0.08. In five other runs, a folder of the dialog appeared 1.4 to 3.4 seconds after the click on four machines and after 0.3 seconds on the fifth. The processor was busy all that time, and other ways to present the pictures changed little on the slow machines. This is a limit of the software renderer of Windows. The manual says so.

**Local models.** Ollama 0.40.25 ran four small models on this computer, without a graphics card. Each of these was done in the window or the terminal, and most in both: the list of models, a snapshot of 12 questions, one stopped halfway, a recheck, a comparison and a model that is not downloaded. **Standard** with its 50 questions took 7 minutes with a model of 360 million parameters. Two of its questions are longer than that model takes, and the snapshot says so. The server of llama.cpp answered the same questions, also with a context that is too small for them and with a model that thinks. This found three faults, all corrected with a test:

- *Long questions.* Ollama gives a model 4,096 tokens on a computer with little graphics memory and cuts a longer question without a word. The two questions of **Quick** with long tables lost their beginning, so the model could not answer them. Modelshot now asks for the room that the question and its answer need. A question that is still too long gets no grade and says why. See [ADR 066](DECISIONS.md#adr-066--ask-ollama-for-the-context-that-a-question-needs).
- *Little memory.* The first correction kept the longer context for the rest of the run, also when the computer lacks the memory for it. Every later question then failed, and the run ended. Now such a question fails alone. This was repeated with a second server that had too little memory for the two long questions: only those two failed, and with the first correction the run had stopped after three failures.
- *Room for the answer.* A text of a language with long words can take more tokens than the estimate. Ollama then took the question and cut the answer off, here after 257 of 512 tokens. Modelshot now asks once more with enough room, and the same question got all 512.
- *Texts without words.* A question with 1,500 random codes did not fit in the first context. Ollama refused it, Modelshot asked again with twice the context, and the model answered.
- *The estimate of input tokens.* It counted a quarter of the bytes and showed less than half of the real number, because the long questions are full of numbers. It showed 5,911 for a **Quick** snapshot that took between 12,636 and 14,345. Now it shows about 13,750. Four tokenizers and the counts of OpenRouter were compared for it.

The owner made a snapshot with a model of 20 billion parameters in Ollama on Windows. **Thorough** was not run on a local model here.

**The whole manual once more.** On 2026-12-23 five testers went through every section of the manual in the real window and in the terminal, in English, German, French, Portuguese and Italian, with a build of commit `7031dcf`. Of 150 options and states 137 worked, 12 did not match and one could not be tried. Two other testers repeated what did not match and rated all of it low. All of it is corrected except one point that is a known limit.

- *Keys in the terminal.* A benchmark, a report or a run whose text repeats a key kept in the password store is refused, as in the window. The terminal compared only the keys of environment variables. It never asks for the password of the store for this.
- *A check that compared nothing.* `compare --fail-on-regression` ends with 1 when both names stand for the same snapshot. A script passed before when no new snapshot had been made.
- *The window.* **Enter** turns the tour also after a click beside its card. A baseline pinned in the terminal reaches **Schedule** when the person comes from **New snapshot**. The preview of a benchmark without a checksum shows the SHA-256 again, which a merge had dropped, and `modelshot benchmark show` prints it.
- *The manual.* Seven quoted messages and names now have the words of the screen. A comparison of every quoted text of the five translations with the texts of the application found no other.

**Not tested.** Isolated Rust execution, because the test machine has cgroup v1 and Modelshot refuses it as intended. macOS by a person, a desktop with Wayland outside a nested session, a physical GPU, sleep of a real computer, screen readers, and direct connections to Anthropic, OpenAI and Google with a key of their own.

**Left as they are.** These need a decision or belong to other work.

- BBEH v1 compares the reference as written, so a reference such as `Paris.` or `$5$` can never match, not even with the same text. New benchmarks no longer use that rule.
- JSON numbers above 64 bits, or with more digits than a double holds, are compared after rounding. The editor and a sheet refuse such a number in an answer. A reply that differs from the answer only beyond those digits still counts as equal.
- A JSON answer that repeats a field at its outer level is refused. Inside a nested object the last one counts.
- The bundled fonts have no Chinese, Japanese, Korean, Arabic, Hebrew, Hindi, Thai or emoji shapes. Such text appears as empty boxes. The stored text is not affected.
- The System theme is always light on Linux. The file dialog names a file that exists already only when the pointer rests on its button.

## Verification notes

**0.3.0 review.** Linux x86-64 passed 111 Rust tests with zero ignored, formatting, strict Clippy and the current and legacy demos. The local release archive passed extraction, the independent 180-criterion check, a fixed BBEH pack run, checksum verification and an X11 virtual-display startup check. Offline Chromium checks passed at 390 and 1,300 pixels. No paid provider requests were made. Generator 2, playback of the stored generator 1 plan, fixed and rotating collections, the BBEH sample, isolated temporary keys and report controls have offline regression checks. The optional `python3 scripts/check_reports.py target/debug/modelshot` exercise uses Playwright and local Chromium to test exported HTML at 390 and 1,300 pixels. Use the exact candidate revision for [download verification](RELEASE.md). The 0.2.2 checksums and test counts below are historical.

**0.2.2 platform changes.** SQLite now resolves the parent directory on Unix while refusing a linked index. This fixes a native macOS failure reproduced on a Linux symlink. The local HTTP failure test now accepts and closes its own connections, avoiding a race with port reuse and Windows timeout behavior. Test sockets explicitly use blocking reads after acceptance to account for Winsock. The desktop has a branded icon, Windows version resources, system clipboard support and a rendered-window test. Windows uses Direct3D 12 after an OpenGL startup failure on the native runner. [First-run instructions](../START_HERE.txt) ship with each package.

**Native 0.2.2 review builds.** [The second packaging run](https://github.com/occarjlg6/modelshot/actions/runs/50365364027) used [commit `a23761e`](https://github.com/occarjlg6/modelshot/tree/a23761e3bd1cf735e7be35a02db2cb6548f41e01) and Rust 1.100.1. All four hosts passed formatting, strict Clippy and frozen release tests with zero ignored tests. The packaged CLI ran offline and the extracted desktop rendered its sidebar and main content on every host. The three Unix-only tests cover two kinds of symlinks and a broken pipe. The checksums identify these particular archives. They cannot authenticate the publisher.

| Package | Native runner | Rust tests | ZIP SHA-256 |
| --- | --- | --- | --- |
| Apple Silicon | macOS 26 | [100 passed](https://github.com/occarjlg6/modelshot/actions/runs/50365364027/job/155377941968) | `97f0249b625c7c9350d9259d5b5e7deba038bd1a0892cb615bc7d76a994d2e46` |
| Intel Mac | macOS 15 | [100 passed](https://github.com/occarjlg6/modelshot/actions/runs/50365364027/job/155377942416) | `ad1de2c57b90ad7f9f162211580f0a25b78574e31d3d73266a33809b3c5d55e3` |
| Windows x64 MSVC | Windows Server 2025 | [97 passed](https://github.com/occarjlg6/modelshot/actions/runs/50365364027/job/155377942576) | `8bebcdf88ca99e96d79f0d8cd1643636847b79fe3582ef4cd85de2b923fb24df` |
| Linux x86-64 | Ubuntu 22.04 | [100 passed](https://github.com/occarjlg6/modelshot/actions/runs/50365364027/job/155377942628) | `e1fcedfb62fe1d9e48edf5e4145d30d2396560de1ab3ca92232a5782559f0c79` |

The [earlier run](https://github.com/occarjlg6/modelshot/actions/runs/50363610973) required a separate Visual C++ runtime. The current packages supersede that build. Both Windows executables link the runtime statically. Native `dumpbin` and a second check of the downloaded imports confirmed this. Windows used the Direct3D 12 CPU adapter. The Mac app bundles passed strict verification of their local ad hoc signatures after extraction. No Developer ID, notarization or Windows Authenticode signature is present.

**Independent checks.** All four ZIPs matched the native job records, GitHub asset digests and detached SHA-256 files. Each ZIP includes the compiler, target, source commit, lockfile digest and third-party notices. The independent Python checker reproduced 180 criteria in the standard synthetic comparison. The downloaded Linux CLI ran with networking disabled in Debian 12. On a virtual X11 display the desktop passed clipboard, example, failure filtering, export and reopen checks. The CLI and desktop reports both showed the two simulated losses offline in Chromium at 390 and 1,300 CSS pixels. WebKitGTK also loaded the CLI report directly from disk at 390 and 1,150 CSS pixels with networking disabled. Safari on macOS still needs a device check.

An early test forcibly destroyed the X11 window with `xdotool windowclose`, triggering a `BadWindow` panic in winit. Repeating the test with the normal `WM_DELETE_WINDOW` close request gave two clean process exits and byte-identical stored evidence. Use the normal request for shutdown checks. Abrupt loss of the underlying X11 window still terminates the process. [Later tests](#backlog-work-under-review) measured what happens to a capture in that case.

The [owner checklist](RELEASE.md#owner-checklist) covers first launch on personal devices, including downloads marked by Gatekeeper or SmartScreen. Hosted runners cannot establish consumer security prompts, physical GPU compatibility or accessibility. Public bug and private report templates live in `.github`. The owner selected GitHub private vulnerability reporting. The form requires separate activation in repository settings.

**0.2.1 review history.** The checks below used controlled fixtures and simulated outcomes. No paid inference, real user schedule or public release took place.

- **Rust workspace.** On Linux x86-64 with Rust 1.100.1, all 98 tests passed with no failures or ignored tests. The same 98 passed in release mode from a clean Git export built in a Debian 12 container with networking disabled. Formatting, strict Clippy and Rust API docs with warnings denied passed. Workflow lint passed. The local RustSec database at `d1dd20eee` contained 1,662 advisories. The locked dependency scan reported no findings.
- **Evidence and statistics.** Scripted standard runs showed nine paired full-credit losses, no gains, 25 retained pairs and 25 new fresh prompts. The [independent checker](../examples/check_pair.py) reproduced all 180 original criteria and exact p = 0.00390625. It checked 12 pairs across all presets and extreme seeds, rejected reversed lineage and detected tampering even after the content ID was recomputed. A separate exact rational calculation reproduced 40.67% power for the worked example. This checks arithmetic only.
- **Compatibility.** Verified and inspected six 0.2.0 files with unchanged byte hashes. Covered both schemas, missing responses, a failed endpoint and a historical pack whose field names differ between variants. The new reader can recheck that pack. New definitions must pass the stricter rule.
- **Local providers.** Ollama 0.40.24 served a synthetic one-layer GGUF model with cloud access disabled. The native and compatible loopback adapters each completed three requests and skipped nine under a request cap. The native digest matched. Spending remained unknown. HTTP fixtures covered authentication failures, retry delays, finish reasons and credential echoes. Synthetic charges, missing charges and linked accounts exercised accounting and aggregate redaction.
- **Isolated Rust.** The cloud daemon lacked required resource limits and Modelshot correctly refused it. A disposable Linux VM with no network adapter, Docker 29.9.2, cgroup v2 and the pinned image passed all seven [sandbox checks](THREAT_MODEL.md#optional-rust-execution). The reference, fenced reference, deliberately wrong program, compiler diagnostic, process failure, timeout and excessive output all gave the expected results. Only fixed trusted examples ran.
- **Desktop.** Linux X11 checks with a virtual display covered the example, comparison, independent metadata panels, file-dialog search, the 880 × 600 minimum and 150% scaling. Headless egui tests covered human review, manual pack input and import, recovery, cancellation on close, persistent pins and focus during delivery of a scheduled result. A simulated clock exercised 10,000 scheduling intervals without starting an actual schedule.
- **Offline reports.** Chromium checks at 390 and 1,360 CSS pixels covered full, partial, aggregate, legacy, historical and manual-answer reports. Script-shaped text remained inert. Both example comparisons matched their input files. The partial report exposed all nine newly ungraded replay attempts and 18 ungraded responses overall. A larger report with 2,120 responses and 1,590 evidence rows supported filtering and expansion without external requests.
- **Storage.** Eight concurrent clients saved 1,200 synthetic snapshots. After deliberate index corruption and a rebuild all 1,200 source hashes were unchanged. A test replaced file contents while preserving length and modification time and confirmed cache invalidation.
- **Distribution.** The package smoke test included the current and legacy demos, a flaky recheck, paired scoring, the bundled private pack, HTML, aggregate JSON, history reconstruction and preference recovery. Each ZIP contained the CLI, desktop, guides, examples and a dependency inventory. Both extracted Linux clients launched. A minimal Debian system without the keyboard libraries ran the demo and received setup instructions on desktop launch. Strict Clippy and both builds passed for Windows x86-64 GNU. Both Windows clients launched under Wine 10. The Linux and Wine clients verified the same evidence with a non-ASCII file path and exported byte-identical JSON. Only the benchmark and core crates were checked for Apple Silicon macOS. Neither Wine nor a cross-target check establishes native platform support.

## Known limitations

- The marketplace reads `https://api.modelshot.dev/v1/`, which is online since 22 December 2026. Automatic tests use a loopback server and a folder, and never that address. Accounts, publishing, ratings, reports and moderation are in the desktop and in the terminal. Digests in the list show damage, not authorship. The behavior on Windows and macOS has not been checked. The level of each starter question has not been calibrated. The texts of its pages exist in six languages, but the application still speaks English everywhere. Choosing a language comes with the translated manual.
- API aliases cannot prove model versions. Hosted model support and per-request charge reporting require independent live validation before commercial reliance. A request limit bounds the number of attempts. No adapter guarantees a hard currency budget. [Provider details](PROVIDERS.md) explain unknowns and post-call thresholds.
- Users must protect plaintext files, backups and exports. A valid content ID cannot prove authorship or provenance. There is no general cross-schema migration. A v1 demo has no fresh tasks to migrate faithfully.
- Scheduling lasts only while a client remains active. An interrupted or timed-out request may have been billed. Recovery cannot recover an incomplete answer or stand-alone judge call.
- Difficulty is structural. Calibration is descriptive for the chosen observations. Small, related samples and repeated monitoring limit statistical conclusions. No universal capability ranking or contamination detector is claimed.
- The Rust container shares a kernel with its Docker host. It requires separate security review. Elapsed sandbox times include compilation and startup. The multi-file task measures constrained repairs, without running arbitrary repository checkouts.
- Every function of the desktop works in the terminal, as [PARITY.md](PARITY.md) lists. The other way round, an AI judge, calibration, power and filters by grading method exist only in the terminal. [The threat model](THREAT_MODEL.md) covers the trust boundaries.

## Remaining work and decisions

1. **Recommended next step.** Complete the [owner checklist](RELEASE.md#owner-checklist) on a personal Mac, Windows PC and Linux desktop. Start with the [offline preview exercise](QA_REVIEW.md). Include permissions, graphics, keyboard access, file dialogs and cross-platform evidence transfer.
2. Review hosted adapters against sanitized, provider-supplied examples and compare billing evidence to the corresponding provider records. Do not spend money or upload private prompts as a routine test.
3. Review the sandbox, scoring and statistical methodology independently. Use a predeclared collection of prompts and model revisions for real difficulty calibration.
4. Confirm private reporting is active. Decide support policy, code signing and distribution permissions. Follow [release preparation](RELEASE.md) only after these decisions.
