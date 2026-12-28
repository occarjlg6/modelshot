# Modelshot 0.2.1 audit follow-up

The 0.2.0 audit reported two high, ten medium and fourteen low priority findings. This candidate addresses all 26 in code, tests or documentation. The [0.2.2 native checks](PROJECT_STATUS.md#verification-notes) cover all three platforms. First launch on personal devices remains an owner check. No public release has been issued.

## What to try first

Start with the desktop **Take the tour**, **See an example** or the CLI workflow below. Use an empty working directory and a temporary absolute `MODELSHOT_HOME`. All results here are simulated. No credentials, payments, network access, daemon or compiler are needed with a built CLI.

```sh
modelshot demo --out demo
modelshot inspect demo/latest.modelshot --failures
modelshot recheck demo/baseline.modelshot --model mock:flaky --fresh-seed 43 --out partial.modelshot
modelshot verify partial.modelshot
modelshot compare demo/baseline.modelshot partial.modelshot --failures
modelshot export partial.modelshot --baseline demo/baseline.modelshot --out partial.html
```

The example has 25 replay tasks. In its second snapshot 8 scripted answers score lower and 2 higher. The flaky recheck leaves 9 of 25 responses ungraded. The 16 graded responses all have full credit. In the comparison, look for nine newly ungraded replay attempts, a partial coverage warning and no paired score decline. In the desktop, pin the baseline with its bookmark, open the second file, choose **All answers** and expand the response metadata on both sides.

## Findings and changes

IDs correspond to the 0.2.0 review. The [methodology](METHODOLOGY.md) defines the scoring and inference rules. The [user guide](USAGE.md) covers the related commands and desktop controls.

| ID | Change in this candidate | Verification or constraint |
| --- | --- | --- |
| H1 | Show graded coverage, partial labels and matched replay counts across history, comparisons, CLI, desktop and reports. Exclude incomplete runs from trends. | The standard flaky fixture shows 32/50 graded, 16/25 per track and nine newly ungraded replay attempts. Missing work never earns a zero by default. |
| H2 | Scope expansion state to a snapshot pair, task, attempt and side. | A headless egui test opens the evidence and independently toggles both metadata panels. Also exercised in the native Linux window. |
| M1 | Identify strict-score misses from outer whitespace or a complete fence. Flag comparisons dominated by them. | Exact points stay unchanged. Prose and incorrect JSON fields remain failures. |
| M2 | Ignore short placeholders in the echo scan and refuse to authenticate with them. Name only the matching variable. | A synthetic key echoed by a loopback server is discarded. Cross-provider checks remain active for plausible keys. |
| M3 | Compare known identity values from completed responses on both sides. | Missing fields, failed requests and empty identities cannot establish a changed revision. |
| M4 | Give a reason when a bootstrap interval cannot be computed. | Mixed quick and standard contain singleton fresh strata. Thorough can help when observations vary. Retain the planned stratification. |
| M5 | Require an explicit or configured provider for non-mock IDs. Stop repeated endpoint failures and authentication failures. | A dead endpoint gives three transport failures, nine unsent attempts, a saved record and a failing CLI exit. An empty or aborted capture stops a schedule. |
| M6 | Refuse overwrites up front, identify stale checkpoints, give the recovery command and archive recovered personal checkpoints in the desktop. | Repeating recovery can reuse a verified identical default result. Explicit outputs must be new. |
| M7 | Exclude the remaining spending limit from comparable settings while preserving it as evidence. | Synthetic reported charges and a changing balance keep the same series and calibration key. |
| M8 | Build redacted reports from an allowlist of aggregate information. | Tests include constructed OpenRouter charges and a different judge provider. No identity, billing, judge details or private pack names in redacted HTML or JSON. |
| M9 | Use a recheckable schema 2 demo on both clients. | Two examples hold the same 25 tasks and answers. Historical files remain readable. Use `demo --legacy` for the older fixture. |
| M10 | Render settings, status, response identity, usage and latency with shared labels. | Absent values appear as unknown. Exact text is quoted and escaped. Detailed evidence remains available. |
| L1 | Use an ASCII arrow in desktop comparison headings. | Checked in the Linux desktop. |
| L2 | Identify invalid fields, sheet entries, paths, missing companions and pack limits. | Input and dry-run tests require actionable error messages. |
| L3 | Reserve the banner area, show inline review errors, improve field sizing and dialog contrast, separate export paths and label history cards. | Verified personal pins survive restart. Schedules leave the active page, review and pin alone. Saved defaults retain local endpoint and extra tasks. Permissions reset. Identical offline regrades avoid duplicate desktop records. Charts distinguish overlapping tracks. |
| L4 | Hash the bounded source bytes before accepting a history cache hit. | A same-length, same-timestamp edit invalidates the cached result. |
| L5 | Explain linked upstream charges separately from missing charges. | A reported amount can exist while the total remains unknown. |
| L6 | Reject mock judges early. Accept one complete JSON fence around a valid verdict or Rust fence around a submission. | Preserve original text and historical failed verdicts. Candidate code still requires verified isolation. |
| L7 | Measure peak-to-trough drawdown and require at least 12 observed task units for bootstrap intervals. | A dip followed by recovery remains visible. Repeats and planned weights cannot inflate the sample count. |
| L8 | Warn on self-comparison and direct reversed lineage. Add `--fail-on-regression`. | The opt-in gate detected any lower matched task mean or absence of comparable replay data. Since [ADR 071](DECISIONS.md#adr-071--let-only-the-exact-test-raise-an-alarm) the exact test decides. |
| L9 | Report substituted fresh seeds, enforce common JSON keys across new pack variants and validate endpoint paths during previews. | The stored seed is the one actually used. Prior schema 2 reader behavior is preserved. |
| L10 | Handle closed stdout and stderr pipes without panic. | Exercised with both pipe readers closed on Unix. |
| L11 | Create private demo directories and files. | Unix modes are restricted to the owner for both formats. Windows relies on the parent directory's access controls. |
| L12 | Document Linux runtime packages and check the keyboard libraries before launching the desktop. | Both headless launch and a minimal Debian image without the keyboard libraries gave actionable instructions. The CLI demo worked in the minimal image. |
| L13 | Require an absolute home override and let explicit reset move a symbolic link itself. | The target stays untouched. |
| L14 | Support local end-of-sequence markers, respect bounded Retry-After delays and distinguish blocked credential echoes. | An unknown finish reason preserves text for inspection and withholds a grade because completion is uncertain. |

## Proposed preview scope

- **Test the offline desktop and CLI on all three platforms.** The 0.2.2 candidate adds native review packages for Apple Silicon and Intel Macs, Windows x64 and Linux x86-64. Include mock benchmarks, manual sheets, inspection, comparisons, private packs and reports. Use the same evidence files for repeatable cross-platform checks. Complete the [device checklist](RELEASE.md#owner-checklist) before claiming physical-device support.
- **Treat other integrations as experimental.** The Ollama protocol check uses a synthetic local model. Hosted billing and provider behavior have no live validation. An output cap can truncate a reasoning answer. Never infer money from tokens or silently assume a revision.
- **Keep execution opt-in.** The trusted smoke suite tests specific Docker controls. A separate security review is needed before inviting arbitrary submissions. A timed-out program remains ungraded, with coverage visible.
- **Collect minimal feedback.** Ask testers for the build, operating system, command or screen, expected behavior, observed behavior and a synthetic reproduction. Keep real answers, keys, private packs and security reports out of public issues.

See [verification results and open decisions](PROJECT_STATUS.md), [platform prerequisites](INSTALL.md) and [distribution gates](RELEASE.md). The preview still requires the owner's publication decision.

## Simplified desktop acceptance

Use an empty personal folder and a new process with no provider credentials. Keep network access off.

1. At 880 × 600, choose **Take the tour** and go through its eight steps with the arrow keys. Return to the start page and choose **See an example**. The first line should say **It got worse**, with 22 of 25 right before and 15 now, and eight questions below it. Choose the first one. The right answer should stand beside both responses.
2. Open **More → All answers** and move between the answers that changed with the arrow keys, then switch to **All** to see 25 pairs. Open **More → Statistics** and look for both scores and the exact test. Open **More → Export a report** and check the privacy warning before exporting.
3. Choose **Your models → Add a model** and then Anthropic. The cursor should be in **API key**, with **Get a key** beside it. Type a made-up key of eight characters or more and a made-up model ID, and leave **Load models** alone, because it would contact Anthropic. **Save this key securely in GNOME Keyring** should be empty (Windows names its own store, a Mac shows no box). In the second step, choose **Use 25 example questions**. In the third one, the box that agrees to send and pay should be empty and **Check now** disabled. Open **More options**, enter a request cap of one, and look for partial coverage and unavailable exact spending. Tick the box, choose **Back** and return. The box should be empty again. Leave without checking. No check should appear.
4. Make an offline check with the built-in questions and **All correct**. Choose **More → Try another model** and use **Some unavailable**. Confirm that two answers have no grade, that they are named apart and that none of the matched questions counts as wrong. Verify that **Schedule** requires a separate review. Leave without starting it.
5. In the first step of a check, choose Anthropic, type a synthetic identifier and choose **Save this model**. Do the same with two more, and give one an alias. Close the application and open it again. Switch between the three and check that the questions stay as they were. No key or permission should come back.
6. In the last step, open **More options → Advanced settings** and choose **Save as profile…**, set **Max requests** to 1, name it Single request and save it. Choose the profile under **Settings profile**. The form should say that it asks only a part of the planned questions. Choose **Default settings** once more and check that it names the cap it removed and that the seed is the same.
7. Press Ctrl+F, type `temperature` and press Enter. The search should open the settings and highlight the field for a second. Open the offline example, press Ctrl+K, type a word from an answer and press Enter. The answer should open with that word highlighted.
8. Choose **More → Export a report** twice. Each suggested name should hold the current UTC time. Type the name of the first report by hand and check that the application refuses to replace it.
9. Hold Ctrl and turn the mouse wheel. The size appears on screen for a moment and the text follows. Choose the dark theme in **Settings**, quit and start again. Size, theme and window are as you left them. **Restore defaults** returns to 110%.
10. Choose **Settings → Navigation → Sidebar**. At 880 × 600 the sidebar has no button, and Ctrl+B says what is needed. Widen the window until the names appear and press Ctrl+B. The sidebar should collapse to icons and expand with the next press. Do the same with the button beside the name, collapse it once more, quit and start again. It should still be collapsed. Switch the system to another keyboard layout, such as Spanish, French or Russian, and check Ctrl+1 to Ctrl+5, Ctrl+B and Ctrl+/.
11. In the second step of a check, type a question and leave its answer empty. The step should say which answer is missing. Paste two columns from a spreadsheet and check the rows. Then choose **Menu → Question sets → New question set → Short answers** and **Save question set** at once. Follow **Go to problem** until nothing is missing. Use the saved set in a simulated check.

## 0.3.0 acceptance from the desktop review

| Review IDs | Exercise |
| --- | --- |
| 05, 09 | Inspect the original vector and explanation separately from strict points. Try an ambiguous competing vector and an interrupted answer. |
| 06, 07, 08 | Preview Quick with one authorized request, without sending it. Check the planned one of twelve tasks. Restart and confirm that the key and permission have gone. On Linux or Windows, tick **Save this key securely in …** with a made-up key and restart. The key should be back and the permission should not. Untick the box and look for *Modelshot* in the password settings of the system. Nothing should be left. |
| 20, 22, 23 | Confirm two tasks per level per Quick track. Compare a repeated check, expand the operation mix and check repeated-attempt coverage by skill. Verify a generator 1 record and its original strict grades. |
| 17, 18, 19 | Export an individual snapshot and a comparison. Check that the change filters require pairs and disappear on Fresh. Expand a category and jump to a skill. Run `python3 scripts/check_reports.py target/debug/modelshot` with optional Playwright and Chromium. |
| 02 | Change the text size with the wheel, the keys and Settings. Look for cut text at 200% in a small window, and check that Tab still reaches every control. |
| 01 | Open an answer behind a filter, go to Settings and back with the side button of the mouse, with Alt and Left and with the arrow. The same answer should be open. Fill in a new check, allow it, leave and come back. The text should be there and the permission should not. |
| 21, 24 | Create a question set, save one with several versions of each question, and exchange one and ten selected problems between data folders. Use the BBEH pilot offline with mock answers. Check the selection hash, previous version, missing Fresh track and rejection of altered data. |
| 10 | Verify the extracted package and compare all four downloaded archives against the candidate revision as described in [release preparation](RELEASE.md#download-verification-for-maintainers). |

The [remaining proposals](PREVIEW_BACKLOG.md) keep their original P2–P4 IDs.
