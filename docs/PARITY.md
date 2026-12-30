# The application and the terminal

Every function of the application also works in the terminal. This page names
the command for each control of the window, or says why only a window needs it.
It follows the order of [the manual](MANUAL.md). The
[command reference](COMMANDS.md) explains every option.

`field`, `number` and `list` are controls whose name stands beside them, and
`NAME` is something you or somebody else named. In a command, words in capitals
are yours to fill in. `SNAPSHOT` is a file, the start of an ID, `latest` or
`baseline`. The terminal calls a check a snapshot, a question set a benchmark
and the check that others are compared with the baseline. A name without this kind of type stands for something the window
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
| `See an example` | `modelshot demo` |

## [Guided tour](MANUAL.md#guided-tour)

| In the window | In the terminal |
| --- | --- |
| `End the tour` `Finish` `Next` `Previous` `Take the tour` | Window only: the tour points at parts of the window. `modelshot demo` makes the same example and says what to run next. |
| Take the tour again | `modelshot demo`, which makes a new example each time |

## [First steps](MANUAL.md#first-steps)

| In the window | In the terminal |
| --- | --- |
| `First steps` `Hide` | Window only: the list of first steps is a part of the page. `modelshot manual first steps` explains them. |
| `Check it again` | `modelshot recheck latest` |
| `Take the tour` | `modelshot demo` |
| `Write your own questions` | `modelshot benchmark new --out SHEET` |

## [Your models](MANUAL.md#your-models)

| In the window | In the terminal |
| --- | --- |
| `Your models` `Modelshot, Your models` | `modelshot history` |
| `Open NAME` | `modelshot compare baseline latest`, or `modelshot inspect SNAPSHOT` |

## [Menu](MANUAL.md#menu)

| In the window | In the terminal |
| --- | --- |
| `Menu` | Window only: it opens and closes a menu. `modelshot --help` lists the commands. |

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
| `Search…` `field` | `modelshot find SNAPSHOT WORDS` for answers, `modelshot history --search WORDS` for checks, `modelshot benchmark list --search WORDS`, `modelshot manual WORDS`. `modelshot saved model list` and `modelshot saved profile list` show the saved entries |

## [Contextual help](MANUAL.md#contextual-help)

| In the window | In the terminal |
| --- | --- |
| `Manual` | `modelshot manual`, and `--help` after any command |
| Save as PDF | `modelshot manual --out FILE.pdf` |

## [Closing Modelshot](MANUAL.md#closing-modelshot)

| In the window | In the terminal |
| --- | --- |
| `Close` `Close now` `Keep it open` | Ctrl+C stops after the request in progress and saves, a second one quits at once. |

## [All checks](MANUAL.md#all-checks)

| In the window | In the terminal |
| --- | --- |
| Show checks | `modelshot history` |
| `All checks` `See all N checks` `See the only check` `Earlier checks` `field` `Clear search` | `modelshot history`, `modelshot history --search WORDS` |
| `Open NAME` | `modelshot inspect SNAPSHOT` |

## [Delete a model](MANUAL.md#delete-a-model)

| In the window | In the terminal |
| --- | --- |
| `Delete model…` | `modelshot delete MODEL --benchmark NAME`, which lists the checks and deletes nothing |
| `Delete model` | `modelshot delete MODEL --benchmark NAME --yes` |
| `Keep it` `Close` | Window only: they answer a question of the window. The command asks for `--yes` instead. |

## [Open a check file](MANUAL.md#open-a-check-file)

| In the window | In the terminal |
| --- | --- |
| `Open a check file…` | `modelshot inspect FILE` |

## [Score history](MANUAL.md#score-history)

| In the window | In the terminal |
| --- | --- |
| The chart of the scores | `modelshot trend`, or `modelshot trend SNAPSHOT` |

## [Earlier check](MANUAL.md#earlier-check)

| In the window | In the terminal |
| --- | --- |
| `Compare later checks with this one` | `modelshot baseline SNAPSHOT`, then `modelshot compare baseline latest` |
| `Stop comparing later checks with this one` | `modelshot baseline --clear` |
| `Later checks are compared with this one.` | `modelshot baseline` |
| `Repeat NAME` `Choose a file…` | `modelshot watch SNAPSHOT --every 6h` |
| `Choose another` `Keep the current one` | Window only: a command names its check each time. |
| `New check` | `modelshot snapshot` |

## [Interrupted, damaged and duplicate files](MANUAL.md#interrupted-damaged-and-duplicate-files)

| In the window | In the terminal |
| --- | --- |
| `Recover offline` | `modelshot recover FILE` |
| `Duplicate files counted once (N)` | `modelshot history` |

## [New check](MANUAL.md#new-check)

| In the window | In the terminal |
| --- | --- |
| `New check` `Add a model` `Prepare that check` | `modelshot snapshot` |
| `Try another model` | `modelshot recheck SNAPSHOT --provider PROVIDER --model MODEL` |
| `Model` `Questions` `Check` `Continue` `Back` | Window only: they go from one step to another. A command takes everything at once. |
| `Start new instead` | `modelshot snapshot`, which never takes settings from the last check |

## [Your questions](MANUAL.md#your-questions)

| In the window | In the terminal |
| --- | --- |
| `field` `Add another` `Remove question N` | `modelshot benchmark new --out SHEET`, then change the sheet in your own editor |
| `Use N example questions` | `modelshot benchmark new --example --out SHEET` |
| Use N example question | `modelshot benchmark new --example --out SHEET` |
| `Change the questions` | `modelshot benchmark edit BENCHMARK --out SHEET` |
| `Write my own` | `modelshot benchmark new --out SHEET` |
| `Other questions…` | `modelshot snapshot --preset quick`, or `modelshot snapshot --pack BENCHMARK` |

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
| `Manage…` `Manage models…` `Edit…` `Details` `NAME` `Close` | `modelshot saved model list` |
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
| Example model | `modelshot recheck FILE` with a check of the offline example. It keeps the model. |

## [Question set size](MANUAL.md#question-set-size)

| In the window | In the terminal |
| --- | --- |
| `Quick` `Standard` `Thorough` | `modelshot snapshot --preset quick`, `standard` or `thorough`. `modelshot benchmark show quick` describes a size |
| A saved question set | `modelshot snapshot --pack BENCHMARK` |
| Write your own questions | `modelshot benchmark new --out SHEET` |

## [Advanced settings](MANUAL.md#advanced-settings)

| In the window | In the terminal |
| --- | --- |
| `Advanced settings` `More options` | Window only: it folds and unfolds settings that all have an option of their own. |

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
| `Manage…` `Manage profiles…` `Close` | `modelshot saved profile list` |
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

## [Questions in a check](MANUAL.md#questions-in-a-check)

| In the window | In the terminal |
| --- | --- |
| `Review questions` `Question set details` `Show all N lines` | `modelshot snapshot --dry-run --show-questions` |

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
| `More options` | `modelshot snapshot --dry-run` |
| `Review schedule` | `modelshot watch SNAPSHOT --every 6h --dry-run` |
| `Check now` | `modelshot snapshot` |
| `Start schedule` | `modelshot watch SNAPSHOT --every 6h` |
| `Back` | Window only: it returns to the form. |
| `Request details and questions` | `modelshot snapshot --dry-run --show-questions` |

## [Max requests](MANUAL.md#max-requests)

| In the window | In the terminal |
| --- | --- |
| `field` | `modelshot snapshot --max-requests 20` |

## [Stop after reported USD](MANUAL.md#stop-after-reported-usd)

| In the window | In the terminal |
| --- | --- |
| `field` | `modelshot snapshot --stop-at 0.50` |

## [Authorize a check](MANUAL.md#authorize-a-check)

| In the window | In the terminal |
| --- | --- |
| `I agree to send these questions to OpenRouter and to pay what it charges for the answers.` `Check now` | `modelshot snapshot --allow-remote` |
| I agree to send these questions to NAME and to pay what it charges for the answers. | The same for every other provider |
| `I authorize sending prompts and paying for all checks in this schedule.` `Start schedule` | `modelshot watch SNAPSHOT --every 6h --allow-remote` |

## [Check progress](MANUAL.md#check-progress)

| In the window | In the terminal |
| --- | --- |
| `Stop` | Ctrl+C |

## [Check again](MANUAL.md#check-again)

| In the window | In the terminal |
| --- | --- |
| `Check again` `Check now` | `modelshot recheck SNAPSHOT`. The window also compares later checks with the one that it repeats. In the terminal `modelshot baseline SNAPSHOT` does that |
| `Change model or settings` | `modelshot recheck SNAPSHOT --provider PROVIDER --model MODEL` |
| `Back` | Window only: it returns to the result. |

## [Schedule](MANUAL.md#schedule)

| In the window | In the terminal |
| --- | --- |
| `Schedule` `Check every day` | `modelshot watch SNAPSHOT --every 6h` |

## [Interval](MANUAL.md#interval)

| In the window | In the terminal |
| --- | --- |
| `Hour` `hours` `Day` `Week` `field` | `modelshot watch SNAPSHOT --every 6h` |

## [Number of checks](MANUAL.md#number-of-checks)

| In the window | In the terminal |
| --- | --- |
| `number` | `modelshot watch SNAPSHOT --every 6h --runs 7` |

## [First check](MANUAL.md#first-check)

| In the window | In the terminal |
| --- | --- |
| `Start now` | `modelshot watch SNAPSHOT --every 6h --start-now` |

## [Active schedule](MANUAL.md#active-schedule)

| In the window | In the terminal |
| --- | --- |
| `Stop schedule` | Ctrl+C |
| `Schedule is active` `Scheduled check, N of N answers` | `modelshot watch` prints its progress and the next start |

## [Result](MANUAL.md#result)

| In the window | In the terminal |
| --- | --- |
| `More` | Window only: it opens and closes a menu. Each entry has a command of its own. |
| Compare with it | `modelshot compare BASELINE LATEST` |

## [Statistics and details](MANUAL.md#statistics-and-details)

| In the window | In the terminal |
| --- | --- |
| `Result` `Statistics` `Answers` `Analysis` `Details` | `modelshot inspect SNAPSHOT`, `modelshot compare BASELINE LATEST` |

## [Compare two checks](MANUAL.md#compare-two-checks)

| In the window | In the terminal |
| --- | --- |
| `Compare` `Choose other checks` `Choose the file of the earlier check…` `Choose latest file…` `list` | `modelshot compare BASELINE LATEST` |
| `Compare with the earlier check` | `modelshot compare baseline SNAPSHOT` |
| `This check` | `modelshot inspect SNAPSHOT` |

## [Fresh score](MANUAL.md#fresh-score)

| In the window | In the terminal |
| --- | --- |
| `View statistics` | `modelshot compare BASELINE LATEST --fresh` |

## [Interpreting score changes](MANUAL.md#interpreting-score-changes)

| In the window | In the terminal |
| --- | --- |
| The verdict and p | `modelshot compare BASELINE LATEST` |

## [Model and reasoning changes](MANUAL.md#model-and-reasoning-changes)

| In the window | In the terminal |
| --- | --- |
| The notes below a result | `modelshot compare BASELINE LATEST` |

## [Answer map](MANUAL.md#answer-map)

| In the window | In the terminal |
| --- | --- |
| `Answer map` | `modelshot inspect SNAPSHOT --list` |

## [Answers](MANUAL.md#answers)

| In the window | In the terminal |
| --- | --- |
| `Answers` `All` `All answers` `View answers` `View N answers` | `modelshot inspect SNAPSHOT --list` |
| `NAME` | `modelshot inspect SNAPSHOT --task ID` |
| `Show the other N questions` | `modelshot inspect SNAPSHOT --list` |
| Show N more, Show the other N answers, Show the other answer, Show the other question | `modelshot inspect SNAPSHOT --list` |
| View the answer, Show less, Show the whole text | `modelshot inspect SNAPSHOT --task ID`, which prints every text whole |
| `Wrong` | `modelshot inspect SNAPSHOT --only below` |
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

## [Answer details](MANUAL.md#answer-details)

| In the window | In the terminal |
| --- | --- |
| `Copy question` | `modelshot inspect SNAPSHOT --task ID --field question` |
| `Copy expected answer` `Copy right answer` | `modelshot inspect SNAPSHOT --task ID --field expected` |
| `Copy model response` | `modelshot inspect SNAPSHOT --task ID --field answer` |
| `Copy smallest observed failure, scored` `Response metadata` | `modelshot inspect SNAPSHOT --task ID` |

## [Response statuses](MANUAL.md#response-statuses)

| In the window | In the terminal |
| --- | --- |
| Why an answer has no grade | `modelshot inspect SNAPSHOT --only ungraded` |

## [Grading](MANUAL.md#grading)

| In the window | In the terminal |
| --- | --- |
| `Why it counts as wrong` `criteria earned full points` `more criteria lost points` | `modelshot inspect SNAPSHOT --task ID` |
| Why it counts as right, Why it has no grade | `modelshot inspect SNAPSHOT --task ID` |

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
| `Technical details` | `modelshot inspect SNAPSHOT`, and `modelshot verify SNAPSHOT` for its integrity |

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
| `View settings` | `modelshot compare BASELINE LATEST` |
| Requested and reported | `modelshot inspect SNAPSHOT` |

## [Changes by task group](MANUAL.md#changes-by-task-group)

| In the window | In the terminal |
| --- | --- |
| The table | `modelshot compare BASELINE LATEST --skills` |

## [Limits of a comparison](MANUAL.md#limits-of-a-comparison)

| In the window | In the terminal |
| --- | --- |
| `View settings` | `modelshot compare BASELINE LATEST` |
| The list and the counts | `modelshot compare BASELINE LATEST --details` |

## [Export a report](MANUAL.md#export-a-report)

| In the window | In the terminal |
| --- | --- |
| `Export report` `Export a report` `Full evidence` | `modelshot export SNAPSHOT` |
| `Aggregate only` | `modelshot export SNAPSHOT --redact` |
| `Export comparison HTML…` | `modelshot export SNAPSHOT --baseline BASELINE` |
| `Include history` | `modelshot export SNAPSHOT --with-history` |
| `Selected checks` | `modelshot export SNAPSHOT --baseline BASELINE` names them when it has saved the report |

## [Share an image](MANUAL.md#share-an-image)

| In the window | In the terminal |
| --- | --- |
| `Share` `Share an image` `Save image…` `Close` | `modelshot share SNAPSHOT` |
| The same on **Compare** | `modelshot share SNAPSHOT --baseline BASELINE` |
| `Copy image` | `modelshot share SNAPSHOT --copy` |
| `Copy text` | `modelshot share SNAPSHOT --text` |
| `Light` `Dark` | `modelshot share SNAPSHOT --dark` |
| `Show the name of the question set` | `modelshot share SNAPSHOT --benchmark-name show` |

## [Question sets page](MANUAL.md#question-sets-page)

| In the window | In the terminal |
| --- | --- |
| `Question sets` | `modelshot benchmark list` |

## [Your library](MANUAL.md#your-library)

| In the window | In the terminal |
| --- | --- |
| `NAME` `Refresh` | `modelshot benchmark list` |
| `Add to library` | `modelshot benchmark add FILE` |

## [Import a question set](MANUAL.md#import-a-question-set)

| In the window | In the terminal |
| --- | --- |
| `Import question set…` | `modelshot benchmark add FILE`, or `modelshot benchmark new --from FILE --out SHEET` for a CSV file |

## [Public example](MANUAL.md#public-example)

| In the window | In the terminal |
| --- | --- |
| `BIG-Bench Extra Hard` | `modelshot benchmark show example` |

## [Preview a question set](MANUAL.md#preview-a-question-set)

| In the window | In the terminal |
| --- | --- |
| `Question N` | `modelshot benchmark show BENCHMARK --question 3` |
| `Copy question` `Copy correct answer` | `modelshot benchmark show BENCHMARK --question 3 --field question` or `--field answer` |
| `Source and verification` | `modelshot benchmark show BENCHMARK` |
| `Use in a new check` | `modelshot snapshot --pack BENCHMARK` |
| `Back` | Window only: it returns to the list. |

## [Export a question set](MANUAL.md#export-a-question-set)

| In the window | In the terminal |
| --- | --- |
| `Share a copy` `Export question set…` | `modelshot benchmark export BENCHMARK --out FILE` |

## [Marketplace page](MANUAL.md#marketplace-page)

| In the window | In the terminal |
| --- | --- |
| `Marketplace` `Browse the marketplace` `Refresh` `Try again` | `modelshot marketplace list` |

## [Find a shared question set](MANUAL.md#find-a-shared-question-set)

| In the window | In the terminal |
| --- | --- |
| `field` | `modelshot marketplace list --search WORDS` |
| `list` | `modelshot marketplace list --topic TOPIC --language en`, `modelshot marketplace list --sort recent-downloads` |
| `Clear the filters` | `modelshot marketplace list` |
| Show N more | `modelshot marketplace list` shows them all |

## [Question set details](MANUAL.md#question-set-details)

| In the window | In the terminal |
| --- | --- |
| `NAME` `Copy sample question` | `modelshot marketplace show NAME` |
| How many gave each number of stars, under **Rating** | `modelshot marketplace ratings NAME` |
| `View all questions` | `modelshot marketplace show NAME --questions` |
| `Back` | Window only: it returns to the list. |

## [Download a shared question set](MANUAL.md#download-a-shared-question-set)

| In the window | In the terminal |
| --- | --- |
| `Download` `Copy terminal command` | `modelshot marketplace get NAME` |
| `Name and verification` | `modelshot marketplace show NAME` |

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

## [Publish a question set](MANUAL.md#publish-a-question-set)

| In the window | In the terminal |
| --- | --- |
| `Publish a question set` `list` `field` | `modelshot marketplace prepare BENCHMARK --title TEXT --summary TEXT --author NAME --topics LIST --language en --terms CC-BY-4.0 --name NAME --version VERSION --out FILE` |
| `View all questions` | `modelshot benchmark show BENCHMARK --questions` |
| Publish to the marketplace… | `modelshot marketplace prepare BENCHMARK --title TEXT --summary TEXT --topics LIST --out FILE`, `modelshot marketplace publish FILE` |
| When the file names somebody else: `This is my own work. Do not credit the earlier author, NAME.` | `modelshot marketplace prepare BENCHMARK --title TEXT --summary TEXT --topics LIST --out FILE --own-work` |
| `Read the terms` | `modelshot marketplace publish FILE` |
| `I wrote these questions or may share them under these terms, and they hold nothing private.` `I accept the terms of HOST of DATE.` `Publish` | `modelshot marketplace publish FILE --accept-terms DATE --accept-remarks` |
| `Go to Question sets` | `modelshot benchmark new --out SHEET` |
| `Back` | Window only: it returns to the list. |
| A file for a list | `modelshot marketplace prepare BENCHMARK --title TEXT --summary TEXT --topics LIST --out FILE`, `modelshot marketplace accept FILE --catalog FOLDER` |

## [Rate a shared question set](MANUAL.md#rate-a-shared-question-set)

| In the window | In the terminal |
| --- | --- |
| What others say | `modelshot marketplace ratings NAME` |
| `Try again` | `modelshot marketplace ratings NAME` |
| `Sign in to rate it` | `modelshot marketplace login` |
| `star` `stars` `field` `Change my rating` | `modelshot marketplace rate NAME --stars NUMBER --text TEXT` |
| Publish my rating | `modelshot marketplace rate NAME --stars NUMBER --text TEXT` |
| `Delete…` `Delete it` | `modelshot marketplace unrate NAME` |
| `Keep it` | Window only: it answers a question of the window. |

## [Report a shared question set](MANUAL.md#report-a-shared-question-set)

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

## [New question set](MANUAL.md#new-question-set)

| In the window | In the terminal |
| --- | --- |
| `New question set` | `modelshot benchmark new --out SHEET` |
| `Short answers` | `modelshot benchmark new --rule short --out SHEET` |
| `JSON answers` | `modelshot benchmark new --rule json --out SHEET` |
| `Written answers` | `modelshot benchmark new --rule written --out SHEET` |
| `Edit an example` | `modelshot benchmark new --example --out SHEET` |
| `Back` | Window only: it returns to the list. |

## [Question set editor](MANUAL.md#question-set-editor)

| In the window | In the terminal |
| --- | --- |
| `Edit` `Change the questions` | `modelshot benchmark edit BENCHMARK --out SHEET` |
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

## [Save a question set](MANUAL.md#save-a-question-set)

| In the window | In the terminal |
| --- | --- |
| `Save question set` `Save new version` | `modelshot benchmark save SHEET` |
| `Go to problem` | `modelshot benchmark check SHEET` names the place of everything that is missing |
| Hide | Window only: it puts the line away that says when nothing is missing any more. |
| `Discard draft` `Keep editing` | Window only: the sheet is a file of yours. Delete it or keep it. |

## [Settings page](MANUAL.md#settings-page)

| In the window | In the terminal |
| --- | --- |
| `Settings` | Window only: the page is about how the window looks. `modelshot config` holds the defaults of a check and `modelshot paths` shows the data folder. |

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

## [Navigation](MANUAL.md#navigation)

| In the window | In the terminal |
| --- | --- |
| `Menu` `Sidebar` | Window only: the terminal has no pages. |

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
| `Your models` `Add a model` `Question sets` | Window only: a command goes straight to its result. |

## [Restore window size](MANUAL.md#restore-window-size)

| In the window | In the terminal |
| --- | --- |
| `Restore window size` | Window only: your terminal keeps its own window. |

## [Restore defaults](MANUAL.md#restore-defaults)

| In the window | In the terminal |
| --- | --- |
| `Restore defaults` | Window only: it restores how the window looks. `modelshot config --reset` restores the defaults of a check. |

## [Tools menu](MANUAL.md#tools-menu)

| In the window | In the terminal |
| --- | --- |
| `Tools` `Close` | Window only: it opens and closes a menu. |
| `About Modelshot` `Show version` | `modelshot --version` |
| `License and source code` | `modelshot --version`, which prints both addresses |
| `Typeface license` | Window only: the terminal uses your own typeface. |

## [Keyboard shortcuts](MANUAL.md#keyboard-shortcuts)

| In the window | In the terminal |
| --- | --- |
| `Keyboard shortcuts` `Show shortcuts` `Close` | Window only: the keys work in the window. `modelshot --help` lists the commands. |

## [Rebuild index](MANUAL.md#rebuild-index)

| In the window | In the terminal |
| --- | --- |
| `Rebuild index` `Rebuild` | `modelshot history --rebuild` |

## [Data folder](MANUAL.md#data-folder)

| In the window | In the terminal |
| --- | --- |
| `Copy path` | `modelshot paths` |

## [Damaged preferences](MANUAL.md#damaged-preferences)

| In the window | In the terminal |
| --- | --- |
| `Keep old file and reset defaults` | `modelshot config --reset` |
