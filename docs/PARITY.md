# The application and the terminal

Every function of the application also works in the terminal. This page names
the command for each control of the window, or says why only a window needs it.
It follows the order of [the manual](MANUAL.md). The
[command reference](COMMANDS.md) explains every option.

`field`, `number` and `list` are controls whose name stands beside them, and
`NAME` is something you or somebody else named. In a command, words in capitals
are yours to fill in. `SNAPSHOT` is a file, the start of an ID, `latest` or
`baseline`. A name without this kind of type stands for something the window
shows without a control, or for a button that only appears at some moments.

<!--
Three tests keep this page true. One walks through every screen of the
application and fails when a control is missing here. One reads the names of all
buttons in its code, so that a closed menu or a rare moment hides none. The
last fails when a command or an option named here does not exist. When you add a
control, add its command and a line here.
-->

## [Quickstart](MANUAL.md#quickstart)

| In the window | In the terminal |
| --- | --- |
| `Run offline example` | `modelshot demo` |

## [Guided tour](MANUAL.md#guided-tour)

| In the window | In the terminal |
| --- | --- |
| `End the tour` `Finish` `Next` `Previous` `Take the tour` | Window only: the tour points at parts of the window. `modelshot demo` makes the same example and says what to run next. |
| Take the tour again | `modelshot demo`, which makes a new example each time |

## [First steps](MANUAL.md#first-steps)

| In the window | In the terminal |
| --- | --- |
| `First steps` `Hide` | Window only: the list of first steps is a part of the page. `modelshot manual first steps` explains them. |
| `Recheck it` | `modelshot recheck latest` |
| `Take the tour` | `modelshot demo` |
| `Write your own questions` | `modelshot benchmark new --out SHEET` |

## [Interface overview](MANUAL.md#interface-overview)

| In the window | In the terminal |
| --- | --- |
| `NAME` | `modelshot history --last 3` |
| `Dismiss` | Window only: a message in a terminal needs no button. |
| Show in folder | Window only: a command prints the path of the file that it saved. |

## [Back and forward](MANUAL.md#back-and-forward)

| In the window | In the terminal |
| --- | --- |
| `Go back` `Go forward` | Window only: the terminal has no pages. |

## [Search](MANUAL.md#search)

| In the window | In the terminal |
| --- | --- |
| `Search…` `field` | `modelshot find SNAPSHOT WORDS` for answers, `modelshot history --search WORDS` for snapshots, `modelshot benchmark list --search WORDS`, `modelshot manual WORDS`. `modelshot saved model list` and `modelshot saved profile list` show the saved entries |

## [Contextual help](MANUAL.md#contextual-help)

| In the window | In the terminal |
| --- | --- |
| `Manual` | `modelshot manual`, and `--help` after any command |
| Save as PDF | `modelshot manual --out FILE.pdf` |

## [Closing Modelshot](MANUAL.md#closing-modelshot)

| In the window | In the terminal |
| --- | --- |
| `Close` `Close now` `Keep it open` | Ctrl+C stops after the request in progress and saves, a second one quits at once. |

## [Snapshots page](MANUAL.md#snapshots-page)

| In the window | In the terminal |
| --- | --- |
| Show snapshots | `modelshot history` |
| `Snapshots` `field` `Clear search` | `modelshot history`, `modelshot history --search WORDS` |
| `Open NAME` | `modelshot inspect SNAPSHOT` |

## [Open a snapshot file](MANUAL.md#open-a-snapshot-file)

| In the window | In the terminal |
| --- | --- |
| `Open a snapshot file…` `Open snapshot…` | `modelshot inspect FILE` |

## [Score history](MANUAL.md#score-history)

| In the window | In the terminal |
| --- | --- |
| The chart of the scores | `modelshot trend`, or `modelshot trend SNAPSHOT` |

## [Baseline](MANUAL.md#baseline)

| In the window | In the terminal |
| --- | --- |
| `Pin as baseline. Later snapshots are compared with it.` `Pin this snapshot as the baseline` | `modelshot baseline SNAPSHOT`, then `modelshot compare baseline latest` |
| `Unpin. New snapshots stop being compared with this one.` | `modelshot baseline --clear` |
| `This snapshot is the baseline. New comparisons start from it.` | `modelshot baseline` |
| `Repeat NAME` `Choose a file…` | `modelshot watch SNAPSHOT --every 6h` |
| `Choose another` `Keep the current one` | Window only: a command names its snapshot each time. |
| `New snapshot` | `modelshot snapshot` |

## [Interrupted, damaged and duplicate files](MANUAL.md#interrupted-damaged-and-duplicate-files)

| In the window | In the terminal |
| --- | --- |
| `Recover offline` | `modelshot recover FILE` |
| `Duplicate files counted once (N)` | `modelshot history` |

## [New snapshot](MANUAL.md#new-snapshot)

| In the window | In the terminal |
| --- | --- |
| `New snapshot` `Capture snapshot` `Take that snapshot` | `modelshot snapshot` |
| `Start new instead` | `modelshot snapshot`, which never takes settings from the last recheck |

## [Provider](MANUAL.md#provider)

| In the window | In the terminal |
| --- | --- |
| `Anthropic` `Google Gemini` `Local server` `Ollama` `OpenAI` `OpenRouter` `Simulation` | `modelshot snapshot --provider PROVIDER`, with the word `anthropic`, `gemini`, `compatible`, `ollama`, `openai`, `openrouter` or `mock` |
| `Manual import` | `modelshot prepare`, then `modelshot import` |
| `Change model` | `modelshot recheck SNAPSHOT --provider PROVIDER --model MODEL` |

## [API key](MANUAL.md#api-key)

| In the window | In the terminal |
| --- | --- |
| `field` | `modelshot snapshot --key-from ask`, or the variable of the provider such as `ANTHROPIC_API_KEY` |
| `Get a key` | `modelshot key list` shows the page of each provider |
| `Change` | `modelshot snapshot --key-from ask`, instead of the variable |
| `Remove key` | Window only: a key typed in the terminal is forgotten when the command ends. |
| `Remove and delete` | `modelshot key forget PROVIDER` |

## [Remember a key](MANUAL.md#remember-a-key)

| In the window | In the terminal |
| --- | --- |
| `Save this key securely in NAME` | `modelshot key save PROVIDER` |
| `Use it` | `modelshot snapshot --key-from saved` |
| `Unlock` | `modelshot key unlock` |
| `Delete it` | `modelshot key forget PROVIDER` |

## [Model identifier](MANUAL.md#model-identifier)

| In the window | In the terminal |
| --- | --- |
| `field` | `modelshot snapshot --model MODEL` |

## [Model list](MANUAL.md#model-list)

| In the window | In the terminal |
| --- | --- |
| `Load models` `Refresh` | `modelshot models --provider PROVIDER` |

## [Saved models](MANUAL.md#saved-models)

| In the window | In the terminal |
| --- | --- |
| `Manage…` `Edit…` `Details` `NAME` `Close` | `modelshot saved model list` |
| `list` `Use` | `modelshot snapshot --saved-model NAME` |
| `Save this model` | `modelshot saved model add PROVIDER MODEL` |
| `Edit` `field` `Save changes` `Cancel` | `modelshot saved model edit NAME` |
| `Delete` | `modelshot saved model delete NAME` |
| `Keep old file and start over` | `modelshot saved reset` |
| Undo | `modelshot saved model delete` prints the command that brings the entry back |

## [Simulated responses](MANUAL.md#simulated-responses)

| In the window | In the terminal |
| --- | --- |
| `All correct` `Some incorrect` `Some unavailable` | `modelshot snapshot --model mock:perfect`, `mock:regressed` or `mock:flaky` |

## [Benchmark size](MANUAL.md#benchmark-size)

| In the window | In the terminal |
| --- | --- |
| `Quick` `Standard` `Thorough` | `modelshot snapshot --preset quick`, `standard` or `thorough` |
| `Your own` `NAME` | `modelshot snapshot --pack BENCHMARK` |
| Write a new benchmark | `modelshot benchmark new --out SHEET` |

## [Advanced settings](MANUAL.md#advanced-settings)

| In the window | In the terminal |
| --- | --- |
| `Advanced settings` | Window only: it folds and unfolds settings that all have an option of their own. |

## [Extra tasks](MANUAL.md#extra-tasks)

| In the window | In the terminal |
| --- | --- |
| `Rust submission` | `modelshot snapshot --code` |
| `Written rubric` | `modelshot snapshot --writing` |
| `Multi-file repair` | `modelshot snapshot --repository` |

## [Difficulty](MANUAL.md#difficulty)

| In the window | In the terminal |
| --- | --- |
| `list` | `modelshot snapshot --difficulty 2` |

## [Attempts per task](MANUAL.md#attempts-per-task)

| In the window | In the terminal |
| --- | --- |
| `number` | `modelshot snapshot --repeats 3` |

## [Seed](MANUAL.md#seed)

| In the window | In the terminal |
| --- | --- |
| `field` | `modelshot snapshot --seed 42` |

## [Settings profiles](MANUAL.md#settings-profiles)

| In the window | In the terminal |
| --- | --- |
| `Manage…` `Close` | `modelshot saved profile list` |
| `NAME` | `modelshot saved profile show NAME` |
| `list` `Use this profile` | `modelshot snapshot --saved-profile NAME` |
| Default settings | `modelshot snapshot --default-settings` |
| `New profile` `Save as profile…` `field` `Save profile` `Cancel` | `modelshot saved profile add NAME` |
| `Edit` | `modelshot saved profile edit NAME` |
| `Duplicate` | `modelshot saved profile copy NAME` |
| `Delete` | `modelshot saved profile delete NAME` |

## [Server address](MANUAL.md#server-address)

| In the window | In the terminal |
| --- | --- |
| `field` | `modelshot snapshot --endpoint URL` |

## [Output token cap](MANUAL.md#output-token-cap)

| In the window | In the terminal |
| --- | --- |
| `field` `number` | `modelshot snapshot --max-output-tokens 2048` |

## [Retries](MANUAL.md#retries)

| In the window | In the terminal |
| --- | --- |
| `field` `number` | `modelshot snapshot --retries 2` |

## [Timeout](MANUAL.md#timeout)

| In the window | In the terminal |
| --- | --- |
| `field` `number` | `modelshot snapshot --timeout-seconds 180` |

## [Temperature](MANUAL.md#temperature)

| In the window | In the terminal |
| --- | --- |
| `field` | `modelshot snapshot --temperature 0` |

## [Top p](MANUAL.md#top-p)

| In the window | In the terminal |
| --- | --- |
| `field` | `modelshot snapshot --top-p 0.9` |

## [Reasoning effort](MANUAL.md#reasoning-effort)

| In the window | In the terminal |
| --- | --- |
| `list` | `modelshot snapshot --reasoning-effort low` |

## [System prompt](MANUAL.md#system-prompt)

| In the window | In the terminal |
| --- | --- |
| `field` | `modelshot snapshot --system TEXT` or `modelshot snapshot --system-file FILE` |
| `Include a system prompt` | `modelshot saved profile add NAME --system TEXT`, or `modelshot saved profile add NAME --from SNAPSHOT --with-system-prompt` |
| `Send it here too` | `modelshot recheck SNAPSHOT --keep-system-prompt` |
| `System prompt included` | `modelshot snapshot --dry-run` |

## [Save defaults](MANUAL.md#save-defaults)

| In the window | In the terminal |
| --- | --- |
| `Save defaults` | `modelshot config --provider PROVIDER --model MODEL`, with `--endpoint`, `--preset`, `--repeats`, `--max-output-tokens`, `--code`, `--writing` and `--repository` for the other settings |

## [Questions in a run](MANUAL.md#questions-in-a-run)

| In the window | In the terminal |
| --- | --- |
| `Review questions` `Benchmark details` `Show all N lines` | `modelshot snapshot --dry-run --show-questions` |

## [Data sent to providers](MANUAL.md#data-sent-to-providers)

| In the window | In the terminal |
| --- | --- |
| The panel beside the form | `modelshot snapshot --dry-run` |

## [Code execution](MANUAL.md#code-execution)

| In the window | In the terminal |
| --- | --- |
| `Run Rust submissions only with verified Docker limits` | `modelshot snapshot --execute-code` |
| `Tests and diagnostics` | `modelshot inspect SNAPSHOT --task ID` |

## [Manual import](MANUAL.md#manual-import)

| In the window | In the terminal |
| --- | --- |
| `Prepare answer sheet…` | `modelshot prepare --out FILE` |
| `Import answers…` | `modelshot import SHEET --model MODEL` |

## [Review requests](MANUAL.md#review-requests)

| In the window | In the terminal |
| --- | --- |
| `Review snapshot` | `modelshot snapshot --dry-run` |
| `Review schedule` | `modelshot watch SNAPSHOT --every 6h --dry-run` |
| `Capture snapshot` | `modelshot snapshot` |
| `Start schedule` | `modelshot watch SNAPSHOT --every 6h` |
| `Back` | Window only: it returns to the form. |

## [Max requests](MANUAL.md#max-requests)

| In the window | In the terminal |
| --- | --- |
| `field` | `modelshot snapshot --max-requests 20` |

## [Stop after reported USD](MANUAL.md#stop-after-reported-usd)

| In the window | In the terminal |
| --- | --- |
| `field` | `modelshot snapshot --stop-at 0.50` |

## [Request details](MANUAL.md#request-details)

| In the window | In the terminal |
| --- | --- |
| `Request details and questions` | `modelshot snapshot --dry-run --show-questions` |

## [Authorize a run](MANUAL.md#authorize-a-run)

| In the window | In the terminal |
| --- | --- |
| `I authorize sending these prompts and paying for this run.` `Capture snapshot` | `modelshot snapshot --allow-remote` |
| `I authorize sending prompts and paying for all runs in this schedule.` `Start schedule` | `modelshot watch SNAPSHOT --every 6h --allow-remote` |

## [Run progress](MANUAL.md#run-progress)

| In the window | In the terminal |
| --- | --- |
| `Stop after request` | Ctrl+C |

## [Recheck](MANUAL.md#recheck)

| In the window | In the terminal |
| --- | --- |
| `Recheck` `Capture snapshot` | `modelshot recheck SNAPSHOT`. The window also pins the repeated snapshot as the baseline. In the terminal `modelshot baseline SNAPSHOT` does that |

## [Schedule](MANUAL.md#schedule)

| In the window | In the terminal |
| --- | --- |
| `Schedule` | `modelshot watch SNAPSHOT --every 6h` |

## [Interval](MANUAL.md#interval)

| In the window | In the terminal |
| --- | --- |
| `Hour` `hours` `Day` `Week` `field` | `modelshot watch SNAPSHOT --every 6h` |

## [Number of runs](MANUAL.md#number-of-runs)

| In the window | In the terminal |
| --- | --- |
| `number` | `modelshot watch SNAPSHOT --every 6h --runs 7` |

## [First run](MANUAL.md#first-run)

| In the window | In the terminal |
| --- | --- |
| `Start now` | `modelshot watch SNAPSHOT --every 6h --start-now` |

## [Active schedule](MANUAL.md#active-schedule)

| In the window | In the terminal |
| --- | --- |
| `Stop schedule` | Ctrl+C |

## [Results page](MANUAL.md#results-page)

| In the window | In the terminal |
| --- | --- |
| `Overview` `Answers` `Analysis` `Details` | `modelshot inspect SNAPSHOT`, `modelshot compare BASELINE LATEST` |

## [Compare two snapshots](MANUAL.md#compare-two-snapshots)

| In the window | In the terminal |
| --- | --- |
| `Compare` `Change snapshots` `Choose baseline file…` `Choose latest file…` `list` | `modelshot compare BASELINE LATEST` |
| `Compare with the baseline` | `modelshot compare baseline SNAPSHOT` |
| `This snapshot` | `modelshot inspect SNAPSHOT` |

## [Interpreting score changes](MANUAL.md#interpreting-score-changes)

| In the window | In the terminal |
| --- | --- |
| The verdict and p | `modelshot compare BASELINE LATEST` |

## [Answer map](MANUAL.md#answer-map)

| In the window | In the terminal |
| --- | --- |
| `Answer map` | `modelshot inspect SNAPSHOT --list` |

## [Caveats](MANUAL.md#caveats)

| In the window | In the terminal |
| --- | --- |
| `View settings` | `modelshot compare BASELINE LATEST` |

## [Answers](MANUAL.md#answers)

| In the window | In the terminal |
| --- | --- |
| `Answers` `All` `View answers` `View N answers` | `modelshot inspect SNAPSHOT --list` |
| View the answer, Show less, Show the whole text | `modelshot inspect SNAPSHOT --task ID`, which prints every text whole |
| `Below full credit` | `modelshot inspect SNAPSHOT --only below` |
| `Ungraded` `View N ungraded answers` | `modelshot inspect SNAPSHOT --only ungraded` |
| View N ungraded answer | `modelshot inspect SNAPSHOT --only ungraded` |
| `Changed` `View N changed answers` | `modelshot compare BASELINE LATEST --only changed` |
| View the changed answer | `modelshot compare BASELINE LATEST --only changed` |
| `Judge N answers` | `modelshot review SNAPSHOT` |
| Judge N answer | `modelshot review SNAPSHOT` |
| `field` | `modelshot inspect SNAPSHOT --search WORDS` |
| Search all answers | `modelshot inspect SNAPSHOT --search WORDS`, without `--only` |
| `Next answer` `Previous answer` | `modelshot inspect SNAPSHOT --task ID` |
| `Width of the answer list` | Window only: the terminal has no columns to drag. |

## [Evidence for one answer](MANUAL.md#evidence-for-one-answer)

| In the window | In the terminal |
| --- | --- |
| `Copy question` | `modelshot inspect SNAPSHOT --task ID --field question` |
| `Copy expected answer` | `modelshot inspect SNAPSHOT --task ID --field expected` |
| `Copy model response` | `modelshot inspect SNAPSHOT --task ID --field answer` |
| `Copy smallest observed failure, scored` `Response metadata` | `modelshot inspect SNAPSHOT --task ID` |

## [Response statuses](MANUAL.md#response-statuses)

| In the window | In the terminal |
| --- | --- |
| Why an answer has no grade | `modelshot inspect SNAPSHOT --only ungraded` |

## [Grading](MANUAL.md#grading)

| In the window | In the terminal |
| --- | --- |
| `criteria earned full points` `more criteria lost points` | `modelshot inspect SNAPSHOT --task ID` |

## [Review an answer](MANUAL.md#review-an-answer)

| In the window | In the terminal |
| --- | --- |
| `Judge this answer` `Review answer` | `modelshot review SNAPSHOT --task ID` |
| `Passed` `Did not pass` `field` `Save review` | `modelshot review SNAPSHOT --task ID --reviewer NAME --mark pass:REASON` |
| `Copy question` `Copy expected answer` `Copy model response` | `modelshot inspect SNAPSHOT --task ID --field question`, `--field expected` or `--field answer` |
| `Original and review history` | `modelshot inspect SNAPSHOT --task ID` |
| `Cancel` | Window only: a command that only shows an answer saves nothing. |

## [Record](MANUAL.md#record)

| In the window | In the terminal |
| --- | --- |
| The facts of a snapshot | `modelshot inspect SNAPSHOT`, and `modelshot verify SNAPSHOT` for its integrity |

## [Regrade offline](MANUAL.md#regrade-offline)

| In the window | In the terminal |
| --- | --- |
| `Regrade offline` | `modelshot regrade SNAPSHOT` |

## [AI judge](MANUAL.md#ai-judge)

| In the window | In the terminal |
| --- | --- |
| `Unusable judge responses (grade unchanged)` | `modelshot inspect SNAPSHOT --task ID` |

## [Scores by skill](MANUAL.md#scores-by-skill)

| In the window | In the terminal |
| --- | --- |
| The table | `modelshot inspect SNAPSHOT --skills` |

## [Model and configuration](MANUAL.md#model-and-configuration)

| In the window | In the terminal |
| --- | --- |
| Requested and reported | `modelshot inspect SNAPSHOT` |

## [Changes by task group](MANUAL.md#changes-by-task-group)

| In the window | In the terminal |
| --- | --- |
| The table | `modelshot compare BASELINE LATEST --skills` |

## [Limits of a comparison](MANUAL.md#limits-of-a-comparison)

| In the window | In the terminal |
| --- | --- |
| The list | `modelshot compare BASELINE LATEST --details` |

## [Fresh operations](MANUAL.md#fresh-operations)

| In the window | In the terminal |
| --- | --- |
| The counts | `modelshot compare BASELINE LATEST --details` |

## [Export a report](MANUAL.md#export-a-report)

| In the window | In the terminal |
| --- | --- |
| `Export report` `Full evidence` | `modelshot export SNAPSHOT` |
| `Aggregate only` | `modelshot export SNAPSHOT --redact` |
| `Export comparison HTML…` | `modelshot export SNAPSHOT --baseline BASELINE` |
| `Include history` | `modelshot export SNAPSHOT --with-history` |
| `Selected snapshots` | `modelshot export SNAPSHOT --baseline BASELINE` names them when it has saved the report |

## [Share an image](MANUAL.md#share-an-image)

| In the window | In the terminal |
| --- | --- |
| `Share` `Save image…` `Close` | `modelshot share SNAPSHOT` |
| The same on **Compare** | `modelshot share SNAPSHOT --baseline BASELINE` |
| `Copy image` | `modelshot share SNAPSHOT --copy` |
| `Copy text` | `modelshot share SNAPSHOT --text` |
| `Light` `Dark` | `modelshot share SNAPSHOT --dark` |
| `Show the name of the benchmark` | `modelshot share SNAPSHOT --benchmark-name show` |

## [Benchmarks page](MANUAL.md#benchmarks-page)

| In the window | In the terminal |
| --- | --- |
| `Benchmarks` | `modelshot benchmark list` |

## [Built-in benchmarks](MANUAL.md#built-in-benchmarks)

| In the window | In the terminal |
| --- | --- |
| `Quick` `Standard` `Thorough` | `modelshot benchmark show quick`, `standard` or `thorough` |

## [Your library](MANUAL.md#your-library)

| In the window | In the terminal |
| --- | --- |
| `NAME` `Refresh` | `modelshot benchmark list` |
| `Add to library` | `modelshot benchmark add FILE` |

## [Import a benchmark](MANUAL.md#import-a-benchmark)

| In the window | In the terminal |
| --- | --- |
| `Import benchmark…` | `modelshot benchmark add FILE`, or `modelshot benchmark new --from FILE --out SHEET` for a CSV file |

## [Public example](MANUAL.md#public-example)

| In the window | In the terminal |
| --- | --- |
| `BIG-Bench Extra Hard` | `modelshot benchmark show example` |

## [Preview a benchmark](MANUAL.md#preview-a-benchmark)

| In the window | In the terminal |
| --- | --- |
| `Question N` | `modelshot benchmark show BENCHMARK --question 3` |
| `Copy question` `Copy correct answer` | `modelshot benchmark show BENCHMARK --question 3 --field question` or `--field answer` |
| `Source and verification` | `modelshot benchmark show BENCHMARK` |
| `Use in new snapshot` | `modelshot snapshot --pack BENCHMARK` |
| `Back` | Window only: it returns to the list. |

## [Export a benchmark](MANUAL.md#export-a-benchmark)

| In the window | In the terminal |
| --- | --- |
| `Share a copy` `Export benchmark…` | `modelshot benchmark export BENCHMARK --out FILE` |

## [Marketplace page](MANUAL.md#marketplace-page)

| In the window | In the terminal |
| --- | --- |
| `Marketplace` `Browse the marketplace` `Refresh` `Try again` | `modelshot marketplace list` |

## [Find a shared benchmark](MANUAL.md#find-a-shared-benchmark)

| In the window | In the terminal |
| --- | --- |
| `field` | `modelshot marketplace list --search WORDS` |
| `list` | `modelshot marketplace list --topic TOPIC --language en`, `modelshot marketplace list --sort recent-downloads` |
| `Clear the filters` | `modelshot marketplace list` |
| Show N more | `modelshot marketplace list` shows them all |

## [Benchmark details](MANUAL.md#benchmark-details)

| In the window | In the terminal |
| --- | --- |
| `NAME` `Copy sample question` | `modelshot marketplace show NAME` |
| How many gave each number of stars, under **Rating** | `modelshot marketplace ratings NAME` |
| `View all questions` | `modelshot marketplace show NAME --questions` |
| `Back` | Window only: it returns to the list. |

## [Download a shared benchmark](MANUAL.md#download-a-shared-benchmark)

| In the window | In the terminal |
| --- | --- |
| `Download` `Copy terminal command` | `modelshot marketplace get NAME` |
| `Name and verification` | `modelshot marketplace show NAME` |

## [Share your own benchmark](MANUAL.md#share-your-own-benchmark)

| In the window | In the terminal |
| --- | --- |
| A file for a list | `modelshot marketplace prepare BENCHMARK --title TEXT --summary TEXT --topics LIST --out FILE`, `modelshot marketplace accept FILE --catalog FOLDER` |

## [Sign in to a marketplace](MANUAL.md#sign-in-to-a-marketplace)

| In the window | In the terminal |
| --- | --- |
| `Sign in` `Continue with GitHub` | `modelshot marketplace login` |
| Copy the code and open GitHub | `modelshot marketplace login` prints the code and the address |
| `Sign out` | `modelshot marketplace logout` |
| `Sign out everywhere` | `modelshot marketplace logout --everywhere` |
| Stay signed in | Window only: it answers a question about what is not sent. |
| `Terms` `Privacy` | `modelshot marketplace login` prints both addresses before the code |
| `Back` | Window only: it returns to the list. |

## [Marketplace account](MANUAL.md#marketplace-account)

| In the window | In the terminal |
| --- | --- |
| `Your account` `Try again` | `modelshot marketplace account` |
| `Withdraw…` | `modelshot marketplace withdraw NAME VERSION --yes` |
| Withdraw it | `modelshot marketplace withdraw NAME VERSION --yes` |
| `Delete…` `Delete it` `Delete comment…` | `modelshot marketplace unrate NAME`, `modelshot marketplace unreport NUMBER` |
| `Delete your account` `Delete everything` | `modelshot marketplace delete-account --yes` |
| Delete my account…, What is kept | `modelshot marketplace delete-account` says what remains and deletes nothing |
| `Keep it` `Keep my account` | Window only: they answer a question of the window. The command asks for `--yes` instead. |
| `Back` | Window only: it returns to the list. |

## [Publish a benchmark](MANUAL.md#publish-a-benchmark)

| In the window | In the terminal |
| --- | --- |
| `Publish a benchmark` `list` `field` | `modelshot marketplace prepare BENCHMARK --title TEXT --summary TEXT --author NAME --topics LIST --language en --terms CC-BY-4.0 --name NAME --version VERSION --out FILE` |
| `View all questions` | `modelshot benchmark show BENCHMARK --questions` |
| Publish to the marketplace… | `modelshot marketplace prepare BENCHMARK --title TEXT --summary TEXT --topics LIST --out FILE`, `modelshot marketplace publish FILE` |
| When the file names somebody else: `This is my own work. Do not credit the earlier author, NAME.` | `modelshot marketplace prepare BENCHMARK --title TEXT --summary TEXT --topics LIST --out FILE --own-work` |
| `Read the terms` | `modelshot marketplace publish FILE` |
| `I wrote these questions or may share them under these terms, and they hold nothing private.` `I accept the terms of HOST of DATE.` `Publish` | `modelshot marketplace publish FILE --accept-terms DATE --accept-remarks` |
| `Go to Benchmarks` | `modelshot benchmark new --out SHEET` |
| `Back` | Window only: it returns to the list. |

## [Rate a shared benchmark](MANUAL.md#rate-a-shared-benchmark)

| In the window | In the terminal |
| --- | --- |
| What others say | `modelshot marketplace ratings NAME` |
| `Try again` | `modelshot marketplace ratings NAME` |
| `Sign in to rate it` | `modelshot marketplace login` |
| `star` `stars` `field` `Change my rating` | `modelshot marketplace rate NAME --stars NUMBER --text TEXT` |
| Publish my rating | `modelshot marketplace rate NAME --stars NUMBER --text TEXT` |
| `Delete…` `Delete it` | `modelshot marketplace unrate NAME` |
| `Keep it` | Window only: it answers a question of the window. |

## [Report a shared benchmark](MANUAL.md#report-a-shared-benchmark)

| In the window | In the terminal |
| --- | --- |
| `Report a problem` `list` `field` `Send the report` | `modelshot marketplace report NAME --reason wrong --detail TEXT` |
| `Send it with my GitHub name` | `modelshot marketplace report NAME --reason wrong --detail TEXT --nameless` |

## [Moderation page](MANUAL.md#moderation-page)

| In the window | In the terminal |
| --- | --- |
| `Moderation` `Refresh` | `modelshot marketplace moderate list` |
| `View all questions` | `modelshot marketplace moderate read NAME VERSION` |
| `Approve` | `modelshot marketplace moderate approve NAME VERSION --sha256 DIGEST` |
| `Reject…` `Reject` `Hide it…` `Hide it` `field` | `modelshot marketplace moderate hide NAME --version VERSION --note TEXT`, `modelshot marketplace moderate hide NAME --every-version --note TEXT` |
| `Hide…` | `modelshot marketplace moderate hide-rating NAME --account NUMBER --note TEXT` |
| Hide version NAME, Hide every version | `modelshot marketplace moderate hide NAME --version VERSION --note TEXT`, `modelshot marketplace moderate hide NAME --every-version --note TEXT` |
| `Close the report` `Close the reports` | `modelshot marketplace moderate close-reports NAME VERSION --report NUMBER` |
| `Close the account` | `modelshot marketplace moderate close-account NUMBER --yes` |
| `Close the account…` | `modelshot marketplace moderate close-account NUMBER` says what would happen and closes nothing |
| `Back` `Cancel` | Window only: they leave the page or the question without a decision. |

## [New benchmark](MANUAL.md#new-benchmark)

| In the window | In the terminal |
| --- | --- |
| `New benchmark` `Write your own questions` | `modelshot benchmark new --out SHEET` |
| `Short answers` | `modelshot benchmark new --rule short --out SHEET` |
| `JSON answers` | `modelshot benchmark new --rule json --out SHEET` |
| `Written answers` | `modelshot benchmark new --rule written --out SHEET` |
| `Edit an example` | `modelshot benchmark new --example --out SHEET` |
| `Back` | Window only: it returns to the list. |

## [Benchmark editor](MANUAL.md#benchmark-editor)

| In the window | In the terminal |
| --- | --- |
| `Edit` | `modelshot benchmark edit BENCHMARK --out SHEET` |
| `Include question N` `Select all` `Clear selection` | `modelshot benchmark edit BENCHMARK --only 1-10 --out SHEET` |
| `Question N` `Add question` `Move up` `Remove` `field` `number` | `modelshot benchmark edit BENCHMARK --out SHEET`, then change the sheet in your own editor |
| `Back` | Window only: the sheet is a file that stays where it is. |

## [Question and answer](MANUAL.md#question-and-answer)

| In the window | In the terminal |
| --- | --- |
| `field` | `modelshot benchmark edit`, then fields `question`, `answer` and `explanation` of the sheet |

## [Grading method](MANUAL.md#grading-method)

| In the window | In the terminal |
| --- | --- |
| `Short answer` `Exact text` `JSON fields` `Written answer` | `modelshot benchmark new --rule RULE --out SHEET`, or field `rule` of the sheet |
| `Ask the model to end with “The answer is: …”` | `modelshot benchmark new --no-finish --out SHEET` leaves it out |
| `Add criterion` `Remove criterion` `field` | `modelshot benchmark edit`, then field `criteria` of the sheet |

## [Test an answer](MANUAL.md#test-an-answer)

| In the window | In the terminal |
| --- | --- |
| `field` | `modelshot benchmark try SHEET --question 3 --answer TEXT` |

## [Topic, level and ID](MANUAL.md#topic-level-and-id)

| In the window | In the terminal |
| --- | --- |
| `Topic, level and ID` | `modelshot benchmark edit`, then fields `topic`, `skill`, `level` and `id` of the sheet |

## [Import from a spreadsheet](MANUAL.md#import-from-a-spreadsheet)

| In the window | In the terminal |
| --- | --- |
| `Paste questions from a spreadsheet` `Paste from a spreadsheet` `Choose a CSV file…` `Add questions` `Add N questions` `Add N question` | `modelshot benchmark new --from FILE --out SHEET` |
| `field` | `modelshot benchmark new --from - --name NAME --out SHEET` reads what you paste |
| `Back` | Window only: it returns to the questions. |
| `Show` `Discard` | Window only: rows that you pasted and did not add wait there. The terminal reads them once and keeps nothing. |

## [Question versions](MANUAL.md#question-versions)

| In the window | In the terminal |
| --- | --- |
| `Write several versions of each question` | `modelshot benchmark new --rotating --out SHEET` |
| `Add version` | `modelshot benchmark edit`, then field `versions` of the sheet |
| Remove version, Undo | take the version out of the sheet, or put it back, in your own editor |

## [Version and credits](MANUAL.md#version-and-credits)

| In the window | In the terminal |
| --- | --- |
| `More options` `field` | `modelshot benchmark edit`, then fields `version`, `author`, `source`, `license` and `selection` of the sheet |

## [Save a benchmark](MANUAL.md#save-a-benchmark)

| In the window | In the terminal |
| --- | --- |
| `Save benchmark` `Save new version` | `modelshot benchmark save SHEET` |
| `Go to problem` | `modelshot benchmark check SHEET` names the place of everything that is missing |
| Hide | Window only: it puts the line away that says when nothing is missing any more. |
| `Discard draft` `Keep editing` | Window only: the sheet is a file of yours. Delete it or keep it. |

## [Settings page](MANUAL.md#settings-page)

| In the window | In the terminal |
| --- | --- |
| `Settings` | Window only: the page is about how the window looks. `modelshot config` holds the defaults of a run and `modelshot paths` shows the data folder. |

## [Language](MANUAL.md#language)

| In the window | In the terminal |
| --- | --- |
| `list` `Deutsch` `English` `Español` `Français` `Italiano` `Português (Brasil)` | Window only: the terminal, its reports and its files are always in English, so that a script reads the same words everywhere. |

## [Text size](MANUAL.md#text-size)

| In the window | In the terminal |
| --- | --- |
| `Automatic` `Larger text` `Smaller text` | Window only: your terminal has its own text size. |

## [Theme](MANUAL.md#theme)

| In the window | In the terminal |
| --- | --- |
| `Dark` `Light` `System` | Window only: your terminal has its own colors. |

## [Sidebar](MANUAL.md#sidebar)

| In the window | In the terminal |
| --- | --- |
| `Automatic` `Icons only` | Window only: the terminal has no sidebar. |
| `Collapse sidebar` `Expand sidebar` | Window only: the terminal has no sidebar. |

## [Reduce motion](MANUAL.md#reduce-motion)

| In the window | In the terminal |
| --- | --- |
| `Reduce motion` | Window only: nothing moves in the terminal. |

## [Startup page](MANUAL.md#startup-page)

| In the window | In the terminal |
| --- | --- |
| `Snapshots` `New snapshot` `Benchmarks` | Window only: a command goes straight to its result. |

## [Restore window size](MANUAL.md#restore-window-size)

| In the window | In the terminal |
| --- | --- |
| `Restore window size` | Window only: your terminal keeps its own window. |

## [Restore defaults](MANUAL.md#restore-defaults)

| In the window | In the terminal |
| --- | --- |
| `Restore defaults` | Window only: it restores how the window looks. `modelshot config --reset` restores the defaults of a run. |

## [Tools menu](MANUAL.md#tools-menu)

| In the window | In the terminal |
| --- | --- |
| `Tools` `Close` | Window only: it opens and closes a menu. |
| `About Modelshot` | `modelshot --version` |
| `License and source code` | `modelshot --version`, which prints both addresses |
| `Typeface license` | Window only: the terminal uses your own typeface. |

## [Keyboard shortcuts](MANUAL.md#keyboard-shortcuts)

| In the window | In the terminal |
| --- | --- |
| `Keyboard shortcuts` `Close` | Window only: the keys work in the window. `modelshot --help` lists the commands. |

## [Rebuild index](MANUAL.md#rebuild-index)

| In the window | In the terminal |
| --- | --- |
| `Rebuild index` | `modelshot history --rebuild` |

## [Data folder](MANUAL.md#data-folder)

| In the window | In the terminal |
| --- | --- |
| `Copy path` | `modelshot paths` |

## [Damaged preferences](MANUAL.md#damaged-preferences)

| In the window | In the terminal |
| --- | --- |
| `Keep old file and reset defaults` | `modelshot config --reset` |
