# Commands of Modelshot

This page lists every command and every option. It is written by the program itself with `modelshot reference`, so do not edit it by hand. The manual explains the same commands with examples under [Command line basics](MANUAL.md#command-line-basics).

## Set up

Prepare this computer, keep your defaults and find the manual.

### modelshot init

Create a personal data directory, preferences and rebuildable history index.

```sh
modelshot init
```

### modelshot config

Read or set non-secret defaults.

```sh
modelshot config [OPTIONS]
```

| Option | Default | What it does |
| --- | --- | --- |
| `--reset` | Off | Preserve the previous file and restore safe offline defaults. |
| `--provider PROVIDER` | None | Ask this provider unless a command names another. |
| `--model MODEL` | None | Ask this model unless a command names another. |
| `--endpoint URL` | None | Where Ollama or your local server listens, or usual for its usual address. |
| `--preset SIZE` | None | How many built-in questions: quick, standard or thorough. |
| `--repeats NUMBER` | None | Attempts per question, 1 to 10. |
| `--max-output-tokens NUMBER` | None | The most tokens one answer may use, 1 to 32768. |
| `--code BOOL` | None | Whether to add the Rust programs: true or false. |
| `--writing BOOL` | None | Whether to add the open questions that a person grades: true or false. |
| `--repository BOOL` | None | Whether to add the repair of a small repository: true or false. |

### modelshot paths

Show where Modelshot keeps its files on this computer.

```sh
modelshot paths [OPTIONS]
```

| Option | Default | What it does |
| --- | --- | --- |
| `--only NAME` | None | Print one path and nothing else, for scripts: data, preferences, snapshots, index, benchmarks, saved or exports. |

### modelshot demo

Save a simulated pair and compare them entirely offline.

```sh
modelshot demo [OPTIONS]
```

| Option | Default | What it does |
| --- | --- | --- |
| `--legacy` | Off | Generate the original three-task v1 fixture for compatibility checks. |
| `--seed NUMBER` | `42` | The number that decides the questions. |
| `--out FILE` | None | New directory for this pair (defaults to a timestamped folder in modelshot-runs). |

### modelshot manual

Read the manual, or save it as a PDF.

```sh
modelshot manual [OPTIONS] [TOPIC]...
```

| Option | Default | What it does |
| --- | --- | --- |
| `TOPIC` | None | Name of a section or a chapter, or words to look for (default: the contents). |
| `--search` | Off | List the sections with these words, even if one has them as its name. |
| `--all` | Off | Print the whole manual. |
| `--out FILE` | None | New PDF file with the whole manual. |

## Keys, models and settings

Keep the key of a provider, see which models it offers and give a name to the ones you use.

### modelshot key

Save, check and delete the API keys of the hosted providers.

### modelshot key list

Say which key a run would use for each provider. Opens and contacts nothing.

```sh
modelshot key list
```

### modelshot key save

Keep the key of a provider in the password store of your system.

Modelshot asks for the key and does not show it. A key you saved before is replaced. The key goes to GNOME Keyring on Linux and to Windows Credential Manager on Windows, which encrypt it. Modelshot never writes it to a file, and it saves nothing if the store would not encrypt it. macOS has no store that Modelshot can use safely, so nothing is saved there.

This protects the key if someone gets your disk or a backup. It does not protect it from a program that runs with your account, which can ask for it as Modelshot does. Save no key on an account you share.

```sh
modelshot key save [OPTIONS] <PROVIDER>
```

| Option | Default | What it does |
| --- | --- | --- |
| `PROVIDER` | Required | anthropic, openai, gemini or openrouter. |
| `--stdin` | Off | Read the key from standard input instead of asking for it, one line. |
| `--from-env` | Off | Save the key that the environment variable of the provider holds now. |

### modelshot key check

Ask a provider whether it accepts your key, without asking a question.

The provider gets the key and a request for its list of models. No question of a benchmark is sent. The providers do not say whether this request is free of charge.

```sh
modelshot key check [OPTIONS] <PROVIDER>
```

| Option | Default | What it does |
| --- | --- | --- |
| `PROVIDER` | Required | anthropic, openai, gemini or openrouter. |
| `--allow-remote` | Off | Allow sending the key to this provider. No question goes with it. |
| `--key-from WHERE` | `auto` | Where to take the key from.<br>`auto`: The environment variable, or else the key you saved.<br>`env`: Only the environment variable.<br>`saved`: Only the saved key, unlocking the password store if it asks for it.<br>`ask`: Type it now. It is not shown or saved.<br>`stdin`: One line of standard input. |

### modelshot key unlock

Open the password store and say which saved keys can be read.

Your system can ask for the password of the store in a window of its own.

```sh
modelshot key unlock
```

### modelshot key forget

Delete the saved key of a provider.

```sh
modelshot key forget <PROVIDER>
```

| Option | Default | What it does |
| --- | --- | --- |
| `PROVIDER` | Required | anthropic, openai, gemini or openrouter. |

### modelshot models

List the models that a provider offers.

```sh
modelshot models [OPTIONS]
```

| Option | Default | What it does |
| --- | --- | --- |
| `--provider PROVIDER` | None | ollama, compatible, openai, openrouter, anthropic or gemini (default: the saved one). |
| `--endpoint URL` | None | Where your local server listens, e.g. http://127.0.0.1:8080. |
| `--search WORDS` | None | Show only the models whose ID or name holds all of these words. |
| `--model ID` | None | Say whether this exact ID is in the list. The exit code is 1 when it is not. |
| `--json` | Off | Print the list as JSON. |
| `--allow-remote` | Off | Allow sending your key to a hosted provider. No question goes with it. |
| `--key-from WHERE` | `auto` | Where to take the key of a hosted provider from.<br>`auto`: The environment variable, or else the key you saved.<br>`env`: Only the environment variable.<br>`saved`: Only the saved key, unlocking the password store if it asks for it.<br>`ask`: Type it now. It is not shown or saved.<br>`stdin`: One line of standard input. |

A hosted provider gets your key and a request for its list. A server on this computer gets the request alone. No question of a benchmark is sent, and the request does not count toward --max-requests. The providers do not say whether it is free of charge.

### modelshot saved

Keep models and groups of settings under a name.

### modelshot saved model

Keep the exact model IDs that you use, with a short name if you like.

### modelshot saved model list

List the saved models by provider.

```sh
modelshot saved model list [OPTIONS]
```

| Option | Default | What it does |
| --- | --- | --- |
| `--provider PROVIDER` | None | Only the models of this provider. |
| `--json` | Off | Print them as JSON. |

### modelshot saved model add

Save a model. Nothing is asked of its provider.

```sh
modelshot saved model add [OPTIONS] [PROVIDER] [ID]
```

| Option | Default | What it does |
| --- | --- | --- |
| `PROVIDER` | None | ollama, compatible, openai, openrouter, anthropic or gemini. |
| `ID` | None | The exact ID of the model at that provider. |
| `--name ALIAS` | None | A short name of your own. |
| `--endpoint URL` | None | Where your local server listens, when that is not its usual address. |
| `--from SNAPSHOT` | None | Save the model of this snapshot: a file, the start of an ID, latest or baseline. |

### modelshot saved model edit

Change what you give and leave the rest of a saved model alone.

```sh
modelshot saved model edit [OPTIONS] <NAME>
```

| Option | Default | What it does |
| --- | --- | --- |
| `NAME` | Required | Its name, its ID, or PROVIDER:NAME. |
| `--name ALIAS` | None | The new short name. |
| `--id ID` | None | The new exact ID. |
| `--endpoint URL` | None | Where your local server listens now. |
| `--unset SETTING` | None | Take away the short name with name, or go back to the usual address with endpoint. |

### modelshot saved model delete

Delete a saved model. Snapshots stay as they are.

```sh
modelshot saved model delete <NAME>
```

| Option | Default | What it does |
| --- | --- | --- |
| `NAME` | Required | Its name, its ID, or PROVIDER:NAME. |

### modelshot saved profile

Keep groups of request settings under a name.

### modelshot saved profile list

List the saved profiles and what each one sets.

```sh
modelshot saved profile list [OPTIONS]
```

| Option | Default | What it does |
| --- | --- | --- |
| `--json` | Off | Print them as JSON. |

### modelshot saved profile show

Show a profile, or what a run with it would ask of a model.

```sh
modelshot saved profile show [OPTIONS] <NAME>
```

| Option | Default | What it does |
| --- | --- | --- |
| `NAME` | Required | The profile to show. |
| `--provider PROVIDER` | None | Show what a run would ask of this provider. |
| `--model ID` | None | The ID of the model to ask. |
| `--saved-model NAME` | None | Show what a run would ask of this saved model. |

### modelshot saved profile add

Save settings under a name. What you leave out keeps its default.

```sh
modelshot saved profile add [OPTIONS] <NAME>
```

| Option | Default | What it does |
| --- | --- | --- |
| `NAME` | Required | The name of the new profile. |
| `--from SNAPSHOT` | None | Start with the settings of this snapshot: a file, the start of an ID, latest or baseline. |
| `--with-system-prompt` | Off | Keep the system prompt of that snapshot too. Every run with this profile sends it. |
| `--temperature NUMBER` | None | How freely the model chooses its words, 0 to 2. Not every model takes it. |
| `--top-p NUMBER` | None | Choose only among the likeliest words that add up to this share, 0 to 1. |
| `--reasoning-effort LEVEL` | None | How much the model should reason: minimal, low, medium, high or xhigh. |
| `--max-output-tokens NUMBER` | None | The most tokens one answer may use, 1 to 32768. |
| `--timeout-seconds SECONDS` | None | How long to wait for one answer, 1 to 900. |
| `--retries NUMBER` | None | Additional attempts after transient errors, 0 to 3. |
| `--max-requests NUMBER` | None | The most requests of one run, retries included. |
| `--system TEXT` | None | The system prompt. It is sent with every question of a run. |
| `--system-file FILE` | None | Read the system prompt from a UTF-8 file. |

### modelshot saved profile edit

Change what you give and leave the rest of a profile alone.

```sh
modelshot saved profile edit [OPTIONS] <NAME>
```

| Option | Default | What it does |
| --- | --- | --- |
| `NAME` | Required | The profile to change. |
| `--name NEW` | None | The new name. |
| `--unset SETTING` | None | Let a setting go back to its default, such as temperature or system. Repeat it for several.<br>One of `temperature`, `top-p`, `reasoning-effort`, `max-output-tokens`, `timeout-seconds`, `retries`, `max-requests`, `system`. |
| `--temperature NUMBER` | None | How freely the model chooses its words, 0 to 2. Not every model takes it. |
| `--top-p NUMBER` | None | Choose only among the likeliest words that add up to this share, 0 to 1. |
| `--reasoning-effort LEVEL` | None | How much the model should reason: minimal, low, medium, high or xhigh. |
| `--max-output-tokens NUMBER` | None | The most tokens one answer may use, 1 to 32768. |
| `--timeout-seconds SECONDS` | None | How long to wait for one answer, 1 to 900. |
| `--retries NUMBER` | None | Additional attempts after transient errors, 0 to 3. |
| `--max-requests NUMBER` | None | The most requests of one run, retries included. |
| `--system TEXT` | None | The system prompt. It is sent with every question of a run. |
| `--system-file FILE` | None | Read the system prompt from a UTF-8 file. |

### modelshot saved profile copy

Save a second profile with the same settings.

```sh
modelshot saved profile copy <NAME> [NEW]
```

| Option | Default | What it does |
| --- | --- | --- |
| `NAME` | Required | The profile to copy. |
| `NEW` | None | The name of the copy, chosen for you if omitted. |

### modelshot saved profile delete

Delete a profile. Snapshots stay as they are.

```sh
modelshot saved profile delete <NAME>
```

| Option | Default | What it does |
| --- | --- | --- |
| `NAME` | Required | The profile to delete. |

### modelshot saved reset

Put a saved.json that cannot be read aside and start with an empty list.

```sh
modelshot saved reset
```

## Benchmarks

Write your own questions, or use those that other people share.

### modelshot benchmark

Write, check and keep your own benchmarks.

### modelshot benchmark list

List the benchmarks of your library, the built-in sizes and the public example.

```sh
modelshot benchmark list [OPTIONS]
```

| Option | Default | What it does |
| --- | --- | --- |
| `--search WORDS` | None | Show only those that mention every one of these words in their name, version or size. |
| `--json` | Off | Write the list as JSON on standard output. |

### modelshot benchmark show

Describe a benchmark and read its questions, without running or adding it.

```sh
modelshot benchmark show [OPTIONS] <BENCHMARK>
```

| Option | Default | What it does |
| --- | --- | --- |
| `BENCHMARK` | Required | A file, NAME or NAME@VERSION of your library, example, quick, standard or thorough. |
| `--questions` | Off | Print every question in full, with its answer. |
| `--question NUMBER` | None | Print one question in full, by its number or its ID. |
| `--hide-answers` | Off | Leave out answers, explanations and what a good answer must do. |
| `--field PART` | None | Print this text of the question and nothing else, for a file or another program.<br>`question`: What the model reads.<br>`answer`: The correct answer.<br>`explanation`: Why it is right. |
| `--version-of-question NUMBER` | None | Only this version of a question that has several, counted from 1. |
| `--seed NUMBER` | None | Which questions a built-in size shows. A snapshot with the same seed asks them. |

### modelshot benchmark check

Check a benchmark, a sheet or a file of rows, and list everything that is missing.

```sh
modelshot benchmark check <FILE>
```

| Option | Default | What it does |
| --- | --- | --- |
| `FILE` | Required | A sheet, a .modelshot-pack file, a CSV or TSV file, or a NAME of your library. |

### modelshot benchmark new

Start a benchmark, empty or from the rows of a spreadsheet.

With --out it writes a sheet, a text file that you fill in with any editor. Then run benchmark check and benchmark save on that file. Without --out it saves the questions to your library at once, which needs --from or --example.

Rows have two columns, the question and its correct answer, and maybe a third that says why. With --rule written, the second column says what a good answer must do.

A benchmark holds up to 50 questions. A question can have 96 KiB, an answer 8 KiB, an explanation 4 KiB, and the whole benchmark 4 MiB.

```sh
modelshot benchmark new [OPTIONS]
```

| Option | Default | What it does |
| --- | --- | --- |
| `--name TEXT` | None | What the benchmark is called. Without it, the name of the file of --from. |
| `--from ROWS` | None | Take the questions from a CSV or TSV file, or from standard input with -. |
| `--example` | Off | Start from three finished questions. |
| `--rule RULE` | `short` | How replies are checked: short, exact, json or written<br>short looks for the answer at the end of the reply. exact wants the whole reply letter by letter. json wants an object with the same fields and values. written is for a person, who scores each reply afterwards. In a sheet every question has a rule of its own. |
| `--rotating` | Off | Give each question several versions, so that a snapshot also asks one that changes. |
| `--no-finish` | Off | Do not add the line that asks the model to end with "The answer is: X". |
| `--out SHEET` | None | Write a sheet to this new file instead of saving to your library. |
| `--dry-run` | Off | Show what would be made and what is missing, and write nothing. |
| `--next-version` | Off | Take the next free version when your library already has this one. |

### modelshot benchmark edit

Make a new version of a benchmark, whole or in part. The earlier one stays.

With --out it writes a sheet to change with any text editor. Without --out it saves the new version to your library at once.

```sh
modelshot benchmark edit [OPTIONS] <BENCHMARK>
```

| Option | Default | What it does |
| --- | --- | --- |
| `BENCHMARK` | Required | NAME or NAME@VERSION of your library, example or a file. |
| `--out SHEET` | None | Write a sheet to this new file instead of saving to your library. |
| `--only QUESTIONS` | None | Keep only these questions, by number or ID, such as 1-10,15. |
| `--from ROWS` | None | Add the rows of a CSV or TSV file, or of standard input with -, as further questions. They are checked like the last one. |
| `--no-finish` | Off | Do not add the line that asks the model to end with "The answer is: X" to those rows. |
| `--name TEXT` | None | Give the new version another name. |
| `--rotating` | Off | Give each question several versions, so that a snapshot also asks one that changes. |
| `--fixed` | Off | Keep only the first version of each question, so that every snapshot asks the same. |

### modelshot benchmark try

Try a reply on a question and see whether it would count as right, and why not.

```sh
modelshot benchmark try [OPTIONS] --question <NUMBER> <BENCHMARK>
```

| Option | Default | What it does |
| --- | --- | --- |
| `BENCHMARK` | Required | A sheet, a .modelshot-pack file, a NAME of your library, or example. |
| `--question NUMBER` | Required | The question, by its number or its ID. |
| `--answer TEXT` | None | The reply to try. |
| `--answer-file FILE` | None | Read the reply from a file, or from standard input with -. One line break at its end is dropped. |
| `--version-of-question NUMBER` | `1` | Which version of a question that has several, counted from 1. |

### modelshot benchmark save

Check a sheet and save it to your library as a finished benchmark.

```sh
modelshot benchmark save [OPTIONS] <SHEET>
```

| Option | Default | What it does |
| --- | --- | --- |
| `SHEET` | Required | The sheet that benchmark new or benchmark edit wrote. |
| `--next-version` | Off | Take the next free version when your library already has this one. |

### modelshot benchmark add

Add a finished benchmark that somebody sent you to your library.

```sh
modelshot benchmark add [OPTIONS] <FILE>
```

| Option | Default | What it does |
| --- | --- | --- |
| `FILE` | Required | The .modelshot-pack file, or example. |
| `--keep-both` | Off | Add it although another benchmark has the same name and version. |

### modelshot benchmark export

Write a copy of a benchmark to share. It holds every question and answer.

```sh
modelshot benchmark export --out <FILE> <BENCHMARK>
```

| Option | Default | What it does |
| --- | --- | --- |
| `BENCHMARK` | Required | NAME or NAME@VERSION of your library, example or a file. |
| `--out FILE` | Required | The new file. The ending .modelshot-pack is added when it is missing. |

### modelshot marketplace

Find, download and share benchmarks made by other people.

The list and the files are public. Reading them sends no snapshot, no benchmark and no key.

### modelshot marketplace list

List the published benchmarks.

```sh
modelshot marketplace list [OPTIONS]
```

| Option | Default | What it does |
| --- | --- | --- |
| `--search WORDS` | None | Show only benchmarks that mention every one of these words. |
| `--language LANGUAGE` | None | Show only one language, by its code or its English name, such as es or Spanish. |
| `--topic NAME` | None | Show only benchmarks about this topic. Repeat it to ask for several topics at once. |
| `--topics` | Off | Show the languages and the topics instead, with how many benchmarks each has. |
| `--offline` | Off | Read the copy of the last list and contact nobody. |
| `--json` | Off | Write JSON for programs. |
| `--from PLACE` | None | Another marketplace: a folder, an https address or an http address on this computer. Without it, the public one, or the one that MODELSHOT_MARKETPLACE names. |

### modelshot marketplace show

Describe one benchmark and show its first question.

```sh
modelshot marketplace show [OPTIONS] <NAME>
```

| Option | Default | What it does |
| --- | --- | --- |
| `NAME` | Required | The name in the list, or NAME@VERSION. |
| `--offline` | Off | Read the copy of the last list and contact nobody. |
| `--from PLACE` | None | Another marketplace: a folder, an https address or an http address on this computer. Without it, the public one, or the one that MODELSHOT_MARKETPLACE names. |

### modelshot marketplace get

Download one benchmark, verify it and add it to your library.

```sh
modelshot marketplace get [OPTIONS] <NAME>
```

| Option | Default | What it does |
| --- | --- | --- |
| `NAME` | Required | The name in the list, or NAME@VERSION. |
| `--out FILE` | None | Write the benchmark to a new file instead of the library. |
| `--from PLACE` | None | Another marketplace: a folder, an https address or an http address on this computer. Without it, the public one, or the one that MODELSHOT_MARKETPLACE names. |

### modelshot marketplace prepare

Describe one of your benchmarks and write the file that a marketplace publishes.

```sh
modelshot marketplace prepare [OPTIONS] --title <TITLE> --summary <SUMMARY> --topics <TOPICS> <BENCHMARK>
```

| Option | Default | What it does |
| --- | --- | --- |
| `BENCHMARK` | Required | Your benchmark: a file, a NAME or NAME@VERSION of your library, or example. |
| `--title TITLE` | Required | The title in the list, in 3 to 80 characters. |
| `--summary SUMMARY` | Required | What it tests, in one or two sentences. |
| `--author AUTHOR` | None | The name shown as author, public. Without it, the author that the benchmark names. |
| `--topics TOPICS` | Required | Up to five topics, such as "math, logic". |
| `--language LANGUAGE` | `en` | The language of the questions, by its code or its English name, such as es or Spanish. |
| `--terms TERMS` | None | CC-BY-4.0, CC0-1.0, CC-BY-SA-4.0, MIT or Apache-2.0. Without it, the terms of the benchmark, or CC-BY-4.0 when it has none of these. |
| `--name NAME` | None | Publish it under this name instead of its own. |
| `--out FILE` | None | The new file to write. |
| `--dry-run` | Off | Check everything and write nothing. |

### modelshot marketplace accept

Add a prepared file to a marketplace folder and update its list.

```sh
modelshot marketplace accept --catalog <FOLDER> <FILE>
```

| Option | Default | What it does |
| --- | --- | --- |
| `FILE` | Required | The file that modelshot marketplace prepare wrote. |
| `--catalog FOLDER` | Required | The folder of the marketplace, with index.json and the folder listings. |

### modelshot marketplace index

Rebuild the list of a marketplace folder from its files.

```sh
modelshot marketplace index [OPTIONS] --catalog <FOLDER>
```

| Option | Default | What it does |
| --- | --- | --- |
| `--catalog FOLDER` | Required | The folder of the marketplace, with index.json and the folder listings. |
| `--check` | Off | Only verify that every file and the list agree. |

## Ask a model

Take a snapshot of a model, repeat it later or enter answers you collected yourself.

### modelshot snapshot

Capture replay and fresh results. Defaults to a safe mock profile.

```sh
modelshot snapshot [OPTIONS]
```

| Option | Default | What it does |
| --- | --- | --- |
| `--preset SIZE` | None | quick (6+6), standard (25+25) or thorough (50+50). |
| `--seed NUMBER` | None | Reproducible baseline seed, generated if omitted. |
| `--repeats NUMBER` | None | Attempts per challenge, 1–10. |
| `--difficulty LEVEL` | None | Fix level to 1, 2 or 3 instead of cycling within families. |
| `--code` | Off | Add one Rust program per track. |
| `--no-code` | Off | Leave the Rust programs out, also when your defaults add them. |
| `--writing` | Off | Add one open-ended question per track for a human or AI review. |
| `--no-writing` | Off | Leave the open-ended questions out, also when your defaults add them. |
| `--repository` | Off | Add a synthetic, multi-file Rust repair and trace task per track. |
| `--no-repository` | Off | Leave the repair tasks out, also when your defaults add them. |
| `--pack BENCHMARK` | None | Your own benchmark: a file, a NAME or NAME@VERSION of your library, or example. |
| `--provider PROVIDER` | None | ollama, compatible, openai, openrouter, anthropic, gemini or mock<br>On this computer, where nothing else is contacted:<br>mock: scripted answers that cost nothing, to try Modelshot out<br>ollama: the Ollama server<br>compatible: any other server with an OpenAI-compatible interface<br>Cloud services, which may charge your account and need --allow-remote:<br>openai, openrouter, anthropic and gemini<br>For answers you collect by hand see prepare and import. |
| `--model MODEL` | None | Model ID. Of mock: perfect (all correct), regressed (some incorrect) or flaky (some unavailable). |
| `--saved-model NAME` | None | A model you saved, by its name or ID, instead of --provider, --model and --endpoint. |
| `--endpoint URL` | None | Address of a server on this computer, or usual: port 11434 for ollama, 8080 for compatible. |
| `--settings-profile NAME` | None | Take the limits and settings of a profile you saved. An option you type wins over it. |
| `--default-settings` | Off | Take the default limits and settings instead of those of the snapshot or your defaults. A system prompt and a spending stop stay. |
| `--system TEXT` | None | Send this text before every question. An empty one sends none. |
| `--system-file FILE` | None | Read the exact system prompt from a UTF-8 file. |
| `--temperature NUMBER` | None | How freely the model chooses its words, 0 to 2. Not every model takes it. |
| `--top-p NUMBER` | None | Choose only among the likeliest words that add up to this share, 0 to 1. |
| `--reasoning-effort LEVEL` | None | How much the model should reason, in the words of its provider, such as low or high. |
| `--max-output-tokens NUMBER` | None | The most tokens one answer may use. |
| `--timeout-seconds SECONDS` | None | How long to wait for one answer. |
| `--retries NUMBER` | None | Additional attempts after transient errors, 0–3. |
| `--max-requests NUMBER` | None | Hard count of inference requests including retries, per snapshot. |
| `--stop-at USD` | None | OpenRouter post-call USD stop threshold. Final call can exceed it. |
| `--budget USD` | None | Require a guaranteed hard USD cap. Refused before any call if unsupported. |
| `--allow-remote` | Off | Authorize sending prompts to a hosted provider, which can charge your account. |
| `--key-from WHERE` | `auto` | Where to take the key of a hosted provider from. A saved key never replaces --allow-remote.<br>`auto`: The environment variable, or else the key you saved.<br>`env`: Only the environment variable.<br>`saved`: Only the saved key, unlocking the password store if it asks for it.<br>`ask`: Type it now. It is not shown or saved.<br>`stdin`: One line of standard input. |
| `--out FILE` | None | Save to a new file instead of the personal history directory. |
| `--execute-code` | Off | Compile and run Rust submissions only with verified Docker limits. |
| `--dry-run` | Off | Show what would be asked and what is still missing, without contacting a model. |
| `--show-questions` | Off | List the system prompt and every question as they will be sent. Needs --dry-run. |

Replay questions stay the same in every recheck, so their answers can be compared one by one. Fresh questions are new each time, which shows whether a model only knows the old ones. A fixed benchmark has Replay questions only.

Your defaults decide what you leave out, see modelshot config. Ctrl+C ends the run after the current answer and saves what there is.

Examples:

```sh
modelshot snapshot --provider ollama --model MODEL
modelshot snapshot --saved-model NAME --pack example --allow-remote
modelshot snapshot --preset standard --dry-run --show-questions
```

### modelshot recheck

Repeat a baseline's replay tasks and generate matched fresh tasks.

```sh
modelshot recheck [OPTIONS] <SNAPSHOT>
```

| Option | Default | What it does |
| --- | --- | --- |
| `SNAPSHOT` | Required | The snapshot to repeat: a file, the start of an ID, latest or baseline. |
| `--fresh-seed NUMBER` | None | The number that decides the Fresh questions, generated if omitted. |
| `--keep-system-prompt` | Off | Send the system prompt of the snapshot to another provider too. |
| `--unset SETTING` | None | Do without a setting that the snapshot recorded. Repeat this for several.<br>One of `system`, `temperature`, `top-p`, `reasoning-effort`, `max-output-tokens`, `max-requests`, `stop-at`. |
| `--provider PROVIDER` | None | ollama, compatible, openai, openrouter, anthropic, gemini or mock<br>On this computer, where nothing else is contacted:<br>mock: scripted answers that cost nothing, to try Modelshot out<br>ollama: the Ollama server<br>compatible: any other server with an OpenAI-compatible interface<br>Cloud services, which may charge your account and need --allow-remote:<br>openai, openrouter, anthropic and gemini<br>For answers you collect by hand see prepare and import. |
| `--model MODEL` | None | Model ID. Of mock: perfect (all correct), regressed (some incorrect) or flaky (some unavailable). |
| `--saved-model NAME` | None | A model you saved, by its name or ID, instead of --provider, --model and --endpoint. |
| `--endpoint URL` | None | Address of a server on this computer, or usual: port 11434 for ollama, 8080 for compatible. |
| `--settings-profile NAME` | None | Take the limits and settings of a profile you saved. An option you type wins over it. |
| `--default-settings` | Off | Take the default limits and settings instead of those of the snapshot or your defaults. A system prompt and a spending stop stay. |
| `--system TEXT` | None | Send this text before every question. An empty one sends none. |
| `--system-file FILE` | None | Read the exact system prompt from a UTF-8 file. |
| `--temperature NUMBER` | None | How freely the model chooses its words, 0 to 2. Not every model takes it. |
| `--top-p NUMBER` | None | Choose only among the likeliest words that add up to this share, 0 to 1. |
| `--reasoning-effort LEVEL` | None | How much the model should reason, in the words of its provider, such as low or high. |
| `--max-output-tokens NUMBER` | None | The most tokens one answer may use. |
| `--timeout-seconds SECONDS` | None | How long to wait for one answer. |
| `--retries NUMBER` | None | Additional attempts after transient errors, 0–3. |
| `--max-requests NUMBER` | None | Hard count of inference requests including retries, per snapshot. |
| `--stop-at USD` | None | OpenRouter post-call USD stop threshold. Final call can exceed it. |
| `--budget USD` | None | Require a guaranteed hard USD cap. Refused before any call if unsupported. |
| `--allow-remote` | Off | Authorize sending prompts to a hosted provider, which can charge your account. |
| `--key-from WHERE` | `auto` | Where to take the key of a hosted provider from. A saved key never replaces --allow-remote.<br>`auto`: The environment variable, or else the key you saved.<br>`env`: Only the environment variable.<br>`saved`: Only the saved key, unlocking the password store if it asks for it.<br>`ask`: Type it now. It is not shown or saved.<br>`stdin`: One line of standard input. |
| `--out FILE` | None | Save to a new file instead of the personal history directory. |
| `--execute-code` | Off | Compile and run Rust submissions only with verified Docker limits. |
| `--dry-run` | Off | Show what would be asked and what is still missing, without contacting a model. |
| `--show-questions` | Off | List the system prompt and every question as they will be sent. Needs --dry-run. |

Replay questions stay the same in every recheck, so their answers can be compared one by one. Fresh questions are new each time, which shows whether a model only knows the old ones. A fixed benchmark has Replay questions only.

The model of the snapshot is asked with the settings it had, unless you choose others. Another provider gets the same limits, but not the system prompt. The baseline you pinned stays pinned.

Examples:

```sh
modelshot recheck latest
modelshot recheck baseline --saved-model NAME --allow-remote
modelshot recheck latest --unset max-requests --dry-run
```

### modelshot watch

Schedule foreground rechecks every 30m, 6h, 7d, etc. Ctrl+C stops.

```sh
modelshot watch [OPTIONS] --every <TIME> <SNAPSHOT>
```

| Option | Default | What it does |
| --- | --- | --- |
| `SNAPSHOT` | Required | The snapshot to repeat: a file, the start of an ID, latest or baseline. |
| `--every TIME` | Required | How long to wait between runs, such as 30m, 6h or 1d. |
| `--runs NUMBER` | None | Maximum additional snapshots. Required for remote providers. |
| `--start-now` | Off | Start with a run now, instead of after the first interval. |
| `--execute-code` | Off | Compile and run Rust submissions only with verified Docker limits. |
| `--dry-run` | Off | Show the runs, requests and dates of the whole schedule and end. |
| `--show-questions` | Off | List the system prompt and the questions that every run repeats. Needs --dry-run. |
| `--keep-system-prompt` | Off | Send the system prompt of the snapshot to another provider too. |
| `--unset SETTING` | None | Do without a setting that the snapshot recorded. Repeat this for several.<br>One of `system`, `temperature`, `top-p`, `reasoning-effort`, `max-output-tokens`, `max-requests`, `stop-at`. |
| `--provider PROVIDER` | None | ollama, compatible, openai, openrouter, anthropic, gemini or mock<br>On this computer, where nothing else is contacted:<br>mock: scripted answers that cost nothing, to try Modelshot out<br>ollama: the Ollama server<br>compatible: any other server with an OpenAI-compatible interface<br>Cloud services, which may charge your account and need --allow-remote:<br>openai, openrouter, anthropic and gemini<br>For answers you collect by hand see prepare and import. |
| `--model MODEL` | None | Model ID. Of mock: perfect (all correct), regressed (some incorrect) or flaky (some unavailable). |
| `--saved-model NAME` | None | A model you saved, by its name or ID, instead of --provider, --model and --endpoint. |
| `--endpoint URL` | None | Address of a server on this computer, or usual: port 11434 for ollama, 8080 for compatible. |
| `--settings-profile NAME` | None | Take the limits and settings of a profile you saved. An option you type wins over it. |
| `--default-settings` | Off | Take the default limits and settings instead of those of the snapshot or your defaults. A system prompt and a spending stop stay. |
| `--system TEXT` | None | Send this text before every question. An empty one sends none. |
| `--system-file FILE` | None | Read the exact system prompt from a UTF-8 file. |
| `--temperature NUMBER` | None | How freely the model chooses its words, 0 to 2. Not every model takes it. |
| `--top-p NUMBER` | None | Choose only among the likeliest words that add up to this share, 0 to 1. |
| `--reasoning-effort LEVEL` | None | How much the model should reason, in the words of its provider, such as low or high. |
| `--max-output-tokens NUMBER` | None | The most tokens one answer may use. |
| `--timeout-seconds SECONDS` | None | How long to wait for one answer. |
| `--retries NUMBER` | None | Additional attempts after transient errors, 0–3. |
| `--max-requests NUMBER` | None | Hard count of inference requests including retries, per snapshot. |
| `--stop-at USD` | None | OpenRouter post-call USD stop threshold. Final call can exceed it. |
| `--budget USD` | None | Require a guaranteed hard USD cap. Refused before any call if unsupported. |
| `--allow-remote` | Off | Authorize sending prompts to a hosted provider, which can charge your account. |
| `--key-from WHERE` | `auto` | Where to take the key of a hosted provider from. A saved key never replaces --allow-remote.<br>`auto`: The environment variable, or else the key you saved.<br>`env`: Only the environment variable.<br>`saved`: Only the saved key, unlocking the password store if it asks for it.<br>`ask`: Type it now. It is not shown or saved.<br>`stdin`: One line of standard input. |

Replay questions stay the same in every recheck, so their answers can be compared one by one. Fresh questions are new each time, which shows whether a model only knows the old ones. A fixed benchmark has Replay questions only.

Every run repeats the one before it and is compared with it. The program has to stay open, and Ctrl+C ends the schedule after saving. It ends with exit code 0 when every planned run is complete, 130 when you stop it and 1 when something else ended it.

Examples:

```sh
modelshot watch latest --every 1d --runs 7 --dry-run
modelshot watch baseline --every 6h --runs 4 --start-now --allow-remote
```

### modelshot prepare

Write an editable prompt sheet plus a private companion for manual import.

```sh
modelshot prepare [OPTIONS] --out <FILE>
```

| Option | Default | What it does |
| --- | --- | --- |
| `--preset SIZE` | None | quick (6+6), standard (25+25) or thorough (50+50). |
| `--seed NUMBER` | None | Reproducible baseline seed, generated if omitted. |
| `--repeats NUMBER` | None | Attempts per challenge, 1–10. |
| `--difficulty LEVEL` | None | Fix level to 1, 2 or 3 instead of cycling within families. |
| `--code` | Off | Add one Rust program per track. |
| `--no-code` | Off | Leave the Rust programs out, also when your defaults add them. |
| `--writing` | Off | Add one open-ended question per track for a human or AI review. |
| `--no-writing` | Off | Leave the open-ended questions out, also when your defaults add them. |
| `--repository` | Off | Add a synthetic, multi-file Rust repair and trace task per track. |
| `--no-repository` | Off | Leave the repair tasks out, also when your defaults add them. |
| `--pack BENCHMARK` | None | Your own benchmark: a file, a NAME or NAME@VERSION of your library, or example. |
| `--baseline SNAPSHOT` | None | Ask the questions of this snapshot again: a file, the start of an ID, latest or baseline. |
| `--out FILE` | Required | New file for the questions. |

### modelshot import

Import answers from a prepared sheet, leaving unanswered slots missing.

```sh
modelshot import [OPTIONS] <SHEET>
```

| Option | Default | What it does |
| --- | --- | --- |
| `SHEET` | Required | The sheet that prepare wrote, with your answers. |
| `--model MODEL` | None | The name of the model that answered. |
| `--saved-model NAME` | None | The same, by the name of a model you saved. |
| `--subject SUBJECT` | `unknown` | Where the answers come from: consumer, local, agent, api or unknown. |
| `--execute-code` | Off | Compile and run Rust submissions only with verified Docker limits. |
| `--out FILE` | None | Save to a new file instead of the personal history directory. |

### modelshot recover

Recover completed answers from an interrupted .pending file, entirely offline.

```sh
modelshot recover [OPTIONS] [FILE]
```

| Option | Default | What it does |
| --- | --- | --- |
| `FILE` | None | The .pending file of the run that was interrupted. Leave it out to list them. |
| `--keep` | Off | Leave the .pending file in the history folder instead of moving it away. |
| `--out FILE` | None | Save to a new file instead of the personal history directory. |

## Read and compare results

List what you saved, read every answer with its grade and see what changed.

### modelshot history

List personal history and descriptive trends.

```sh
modelshot history [OPTIONS]
```

| Option | Default | What it does |
| --- | --- | --- |
| `--rebuild` | Off | Read every snapshot again instead of trusting the index. |
| `--model MODEL` | None | Show one model only, by its exact name. |
| `--search WORDS` | None | Show only snapshots whose model, provider, benchmark, kind and date hold all these words. |
| `--since TIME` | None | Show only what was saved since then: an age such as 7d or 12h, or a UTC date such as 2026-12-01. |
| `--last N` | None | Show only the newest ones, this many. |
| `--json` | Off | Write one JSON array for programs, with the full ID and the path of each snapshot. |
| `--threshold NUMBER` | `0.05` | Change of the Replay score that a trend reports as abrupt (0–1). |

### modelshot baseline

Show or choose the snapshot that later runs are compared with.

```sh
modelshot baseline [OPTIONS] [SNAPSHOT]
```

| Option | Default | What it does |
| --- | --- | --- |
| `SNAPSHOT` | None | Pin this one: a file of your history, the start of an ID or latest. |
| `--clear` | Off | Pin nothing. |

### modelshot trend

Show how the score of one model moved from run to run.

```sh
modelshot trend [OPTIONS] [SNAPSHOT]
```

| Option | Default | What it does |
| --- | --- | --- |
| `SNAPSHOT` | None | Follow the runs like this one, up to it: a file, the start of an ID, latest or baseline. The newest complete run if omitted. |
| `--threshold NUMBER` | `0.05` | Change of a score that counts as abrupt (0–1). |
| `--json` | Off | Write the runs and the numbers as JSON for programs. |

### modelshot inspect

Verify a snapshot and display the complete grading evidence.

```sh
modelshot inspect [OPTIONS] <SNAPSHOT>
```

| Option | Default | What it does |
| --- | --- | --- |
| `SNAPSHOT` | Required | Snapshot: a file, the start of an ID, latest or baseline. |
| `--task ID` | None | Show one question only, by its ID. |
| `--attempt N` | None | Show one attempt of that question only, counted from 1. |
| `--only KIND` | None | Show only one kind of answer: changed (in compare), below full credit, ungraded, waiting for a person, or all. |
| `--search WORDS` | None | Show only questions with these words in their ID, category, skill or title. |
| `--list` | Off | Show one line for each answer. |
| `--text` | Off | Show the question, the expected answer and the answer with their own line breaks. |
| `--field PART` | None | Print one text exactly as recorded and nothing else: the question, the expected answer, the answer, or in compare the answer before. |
| `--skills` | Off | Show the score of every skill instead of the answers. |
| `--method METHOD` | None | Count only one kind of grade: deterministic, ai or human. |
| `--failures` | Off | Leave out the answers with full credit. |

### modelshot compare

Compare replay pairs and matched fresh groups.

```sh
modelshot compare [OPTIONS] <BASELINE> <LATEST>
```

| Option | Default | What it does |
| --- | --- | --- |
| `BASELINE` | Required | The earlier snapshot: a file, the start of an ID, latest or baseline. |
| `LATEST` | Required | The later snapshot, named the same way. |
| `--task ID` | None | Show one question only, by its ID. |
| `--attempt N` | None | Show one attempt of that question only, counted from 1. |
| `--only KIND` | None | Show only one kind of answer: changed (in compare), below full credit, ungraded, waiting for a person, or all. |
| `--search WORDS` | None | Show only questions with these words in their ID, category, skill or title. |
| `--list` | Off | Show one line for each answer. |
| `--text` | Off | Show the question, the expected answer and the answer with their own line breaks. |
| `--field PART` | None | Print one text exactly as recorded and nothing else: the question, the expected answer, the answer, or in compare the answer before. |
| `--skills` | Off | Show the score of every skill instead of the answers. |
| `--diff` | Off | Show line by line how the two answers to a question differ. |
| `--fresh` | Off | Show the Fresh answers of the later snapshot too, which have no earlier answer. |
| `--fail-on-regression` | Off | Exit nonzero for a lower mean score on any matched replay challenge. |
| `--failures` | Off | Show failed and newly ungraded replay attempts. |
| `--method METHOD` | None | Count only one kind of grade: deterministic, ai or human. |
| `--threshold NUMBER` | `0.05` | Minimum absolute effect considered practically relevant (0–1). |

### modelshot find

Look for words in the questions and answers of a snapshot.

```sh
modelshot find [OPTIONS] <SNAPSHOT> <WORDS>...
```

| Option | Default | What it does |
| --- | --- | --- |
| `SNAPSHOT` | Required | The snapshot to look in: a file, the start of an ID, latest or baseline. |
| `WORDS` | Required | The words to look for, in upper or lower case and with or without accents. An answer has to hold all of them. |
| `--baseline SNAPSHOT` | None | Look in the answers of this earlier snapshot too, to the same questions. |
| `--limit N` | `50` | Show at most this many answers. |

### modelshot verify

Check schema, content hash, prompts, cases and deterministic scores.

```sh
modelshot verify <SNAPSHOT>...
```

| Option | Default | What it does |
| --- | --- | --- |
| `SNAPSHOT` | Required | One or more snapshots: files, starts of an ID, latest or baseline. |

## Grade answers

Add or repeat a grade. The snapshot you name is never changed.

### modelshot regrade

Recompute scores locally, writing a derived v2 snapshot if a grade changed.

```sh
modelshot regrade [OPTIONS] <SNAPSHOT>
```

| Option | Default | What it does |
| --- | --- | --- |
| `SNAPSHOT` | Required | Snapshot: a file, the start of an ID, latest or baseline. |
| `--offline` | Off | Regrading is always offline. |
| `--out FILE` | None | Save to this new file, even if every grade stays the same. |

### modelshot review

List the answers that wait for a person, read one and grade it. The original never changes.

```sh
modelshot review [OPTIONS] <SNAPSHOT>
```

| Option | Default | What it does |
| --- | --- | --- |
| `SNAPSHOT` | Required | Snapshot: a file, the start of an ID, latest or baseline. |
| `--task ID` | None | The ID of the question to read or to grade. Without it you see which answers wait for a person. |
| `--attempt NUMBER` | `1` | Which answer, when the question was asked more than once. |
| `--reviewer NAME` | None | Who gives the grade. It is saved with it. |
| `--mark MARK` | None | Your mark and the reason, as pass:REASON or fail:REASON. Repeat it for each criterion, in their order. An automatic grade can be corrected too, with one mark. |
| `--verdict FILE` | None | The marks in a JSON file instead, or - for standard input. |
| `--out FILE` | None | Save to a new file instead of the personal history directory. |

Examples:

```sh
modelshot review latest
modelshot review latest --task replay-007
modelshot review latest --task replay-007 --reviewer Ana --mark "pass:cites both rules" --mark "fail:gives no total"
```

### modelshot judge

Send ONE written answer and its reference to an explicitly chosen judge.

```sh
modelshot judge [OPTIONS] --task <ID> <SNAPSHOT>
```

| Option | Default | What it does |
| --- | --- | --- |
| `SNAPSHOT` | Required | Snapshot: a file, the start of an ID, latest or baseline. |
| `--task ID` | Required | The ID of the question, as inspect shows it. |
| `--attempt NUMBER` | `1` | Which answer, when the question was asked more than once. |
| `--provider PROVIDER` | None | ollama, compatible, openai, openrouter, anthropic, gemini or mock<br>On this computer, where nothing else is contacted:<br>mock: scripted answers that cost nothing, to try Modelshot out<br>ollama: the Ollama server<br>compatible: any other server with an OpenAI-compatible interface<br>Cloud services, which may charge your account and need --allow-remote:<br>openai, openrouter, anthropic and gemini<br>For answers you collect by hand see prepare and import. |
| `--model MODEL` | None | Model ID. Of mock: perfect (all correct), regressed (some incorrect) or flaky (some unavailable). |
| `--saved-model NAME` | None | A model you saved, by its name or ID, instead of --provider, --model and --endpoint. |
| `--endpoint URL` | None | Address of a server on this computer, or usual: port 11434 for ollama, 8080 for compatible. |
| `--settings-profile NAME` | None | Take the limits and settings of a profile you saved. An option you type wins over it. |
| `--default-settings` | Off | Take the default limits and settings instead of those of the snapshot or your defaults. A system prompt and a spending stop stay. |
| `--system TEXT` | None | Send this text before every question. An empty one sends none. |
| `--system-file FILE` | None | Read the exact system prompt from a UTF-8 file. |
| `--temperature NUMBER` | None | How freely the model chooses its words, 0 to 2. Not every model takes it. |
| `--top-p NUMBER` | None | Choose only among the likeliest words that add up to this share, 0 to 1. |
| `--reasoning-effort LEVEL` | None | How much the model should reason, in the words of its provider, such as low or high. |
| `--max-output-tokens NUMBER` | None | The most tokens one answer may use. |
| `--timeout-seconds SECONDS` | None | How long to wait for one answer. |
| `--retries NUMBER` | None | Additional attempts after transient errors, 0–3. |
| `--max-requests NUMBER` | None | Hard count of inference requests including retries, per snapshot. |
| `--stop-at USD` | None | OpenRouter post-call USD stop threshold. Final call can exceed it. |
| `--budget USD` | None | Require a guaranteed hard USD cap. Refused before any call if unsupported. |
| `--allow-remote` | Off | Authorize sending prompts to a hosted provider, which can charge your account. |
| `--key-from WHERE` | `auto` | Where to take the key of a hosted provider from. A saved key never replaces --allow-remote.<br>`auto`: The environment variable, or else the key you saved.<br>`env`: Only the environment variable.<br>`saved`: Only the saved key, unlocking the password store if it asks for it.<br>`ask`: Type it now. It is not shown or saved.<br>`stdin`: One line of standard input. |
| `--out FILE` | None | Save to a new file instead of the personal history directory. |

## Share results

Write a report that others can read without Modelshot.

### modelshot export

Write a self-contained HTML or JSON report (full evidence by default).

```sh
modelshot export [OPTIONS] <SNAPSHOT>
```

| Option | Default | What it does |
| --- | --- | --- |
| `SNAPSHOT` | Required | Snapshot: a file, the start of an ID, latest or baseline. |
| `--baseline SNAPSHOT` | None | Earlier run to compare against. |
| `--format FORMAT` | `html` | html to read, or json for programs. |
| `--redact` | Off | Remove prompts, answers, reviewer records, configuration and identifiers. |
| `--with-history` | Off | Include history for this model and suite, up to this run. |
| `--method METHOD` | None | Count only one kind of grade: deterministic, ai or human. |
| `--out FILE` | None | New report file, or a folder for one with a name by the time. A name without an ending gets .html or .json (default: beside a snapshot named by its file, otherwise in the exports folder). |

## Plan a study

Estimate how many questions you need and check what this computer can run.

### modelshot calibrate

Check design difficulty against scores on distinct fresh prompts.

```sh
modelshot calibrate [OPTIONS] <FILES>...
```

| Option | Default | What it does |
| --- | --- | --- |
| `FILES` | Required | One or more verified studies of the same candidate, in priority order. |
| `--method METHOD` | `deterministic` | Which grades count: deterministic, ai or human. |
| `--json` | Off | Include per-task scores and source IDs as JSON on stdout. |

### modelshot power

Estimate exact McNemar power from design assumptions.

```sh
modelshot power --pairs <NUMBER> --discordance <NUMBER> --effect <NUMBER>
```

| Option | Default | What it does |
| --- | --- | --- |
| `--pairs NUMBER` | Required | How many pairs of answers the comparison will have, 1 to 256. |
| `--discordance NUMBER` | Required | The share of pairs you expect to differ, above 0 and up to 1. |
| `--effect NUMBER` | Required | The change of the full-credit share you want to notice, such as -0.1. |

### modelshot sandbox

Check local container readiness for isolated Rust evaluation.

```sh
modelshot sandbox
```
