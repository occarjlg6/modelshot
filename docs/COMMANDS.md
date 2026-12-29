# Commands of Modelshot

<!-- The program writes this page: cargo run -- reference > docs/COMMANDS.md -->

This page lists every command of the terminal program and every option. The manual explains the same commands with examples under [Command line basics](MANUAL.md#command-line-basics).

- [Set up](#set-up): [init](#modelshot-init), [config](#modelshot-config), [paths](#modelshot-paths), [demo](#modelshot-demo), [manual](#modelshot-manual)
- [Keys, models and settings](#keys-models-and-settings): [key list](#modelshot-key-list), [key save](#modelshot-key-save), [key check](#modelshot-key-check), [key unlock](#modelshot-key-unlock), [key forget](#modelshot-key-forget), [models](#modelshot-models), [saved model list](#modelshot-saved-model-list), [saved model add](#modelshot-saved-model-add), [saved model edit](#modelshot-saved-model-edit), [saved model delete](#modelshot-saved-model-delete), [saved profile list](#modelshot-saved-profile-list), [saved profile show](#modelshot-saved-profile-show), [saved profile add](#modelshot-saved-profile-add), [saved profile edit](#modelshot-saved-profile-edit), [saved profile copy](#modelshot-saved-profile-copy), [saved profile delete](#modelshot-saved-profile-delete), [saved reset](#modelshot-saved-reset)
- [Benchmarks](#benchmarks): [benchmark list](#modelshot-benchmark-list), [benchmark show](#modelshot-benchmark-show), [benchmark check](#modelshot-benchmark-check), [benchmark new](#modelshot-benchmark-new), [benchmark edit](#modelshot-benchmark-edit), [benchmark try](#modelshot-benchmark-try), [benchmark save](#modelshot-benchmark-save), [benchmark add](#modelshot-benchmark-add), [benchmark export](#modelshot-benchmark-export), [marketplace list](#modelshot-marketplace-list), [marketplace show](#modelshot-marketplace-show), [marketplace get](#modelshot-marketplace-get), [marketplace prepare](#modelshot-marketplace-prepare), [marketplace login](#modelshot-marketplace-login), [marketplace logout](#modelshot-marketplace-logout), [marketplace account](#modelshot-marketplace-account), [marketplace publish](#modelshot-marketplace-publish), [marketplace withdraw](#modelshot-marketplace-withdraw), [marketplace ratings](#modelshot-marketplace-ratings), [marketplace rate](#modelshot-marketplace-rate), [marketplace unrate](#modelshot-marketplace-unrate), [marketplace report](#modelshot-marketplace-report), [marketplace unreport](#modelshot-marketplace-unreport), [marketplace delete-account](#modelshot-marketplace-delete-account), [marketplace moderate list](#modelshot-marketplace-moderate-list), [marketplace moderate read](#modelshot-marketplace-moderate-read), [marketplace moderate approve](#modelshot-marketplace-moderate-approve), [marketplace moderate hide](#modelshot-marketplace-moderate-hide), [marketplace moderate ratings](#modelshot-marketplace-moderate-ratings), [marketplace moderate hide-rating](#modelshot-marketplace-moderate-hide-rating), [marketplace moderate close-reports](#modelshot-marketplace-moderate-close-reports), [marketplace moderate close-account](#modelshot-marketplace-moderate-close-account), [marketplace accept](#modelshot-marketplace-accept), [marketplace index](#modelshot-marketplace-index)
- [Ask a model](#ask-a-model): [snapshot](#modelshot-snapshot), [recheck](#modelshot-recheck), [watch](#modelshot-watch), [prepare](#modelshot-prepare), [import](#modelshot-import), [recover](#modelshot-recover)
- [Read and compare results](#read-and-compare-results): [history](#modelshot-history), [baseline](#modelshot-baseline), [trend](#modelshot-trend), [inspect](#modelshot-inspect), [compare](#modelshot-compare), [find](#modelshot-find), [verify](#modelshot-verify), [delete](#modelshot-delete)
- [Grade answers](#grade-answers): [regrade](#modelshot-regrade), [review](#modelshot-review), [judge](#modelshot-judge)
- [Share results](#share-results): [share](#modelshot-share), [export](#modelshot-export)
- [Plan a study](#plan-a-study): [calibrate](#modelshot-calibrate), [power](#modelshot-power), [sandbox](#modelshot-sandbox)
- [Options for the model](#options-for-the-model)
- [Environment variables](#environment-variables)
- [Exit codes](#exit-codes)

## Set up

Prepare this computer, keep your defaults and find the manual.

### modelshot init

Create your data folder and show where it is.

```sh
modelshot init
```

### modelshot config

Show or change the defaults that a new snapshot starts from.

```sh
modelshot config [OPTIONS]
```

| Option | Default | What it does |
| --- | --- | --- |
| `--reset` | Off | Put the old file aside and go back to the offline defaults. |
| `--provider PROVIDER` |  | Ask this provider unless a command names another. |
| `--model MODEL` |  | Ask this model unless a command names another. It takes the exact ID. |
| `--saved-model NAME` |  | Take the provider, the ID and the address of a model you saved, by its name or ID. |
| `--endpoint URL` |  | Where Ollama or your local server listens, or usual for its usual address. |
| `--preset SIZE` |  | How many built-in questions: quick has 12, standard 50 and thorough 100. |
| `--repeats NUMBER` |  | Attempts per question, 1 to 10. |
| `--code BOOL` |  | Whether to add the Rust programs: true or false. |
| `--writing BOOL` |  | Whether to add the open questions that a person grades: true or false. |
| `--repository BOOL` |  | Whether to add the repair of a small repository: true or false. |

It also takes these [options for the model](#options-for-the-model): `--max-output-tokens`.

### modelshot paths

Show where Modelshot keeps its files on this computer.

```sh
modelshot paths [OPTIONS]
```

| Option | Default | What it does |
| --- | --- | --- |
| `--only NAME` |  | Print one path and nothing else, for scripts.<br>`data`: The data folder, which holds all the others.<br>`preferences`: The file with your defaults.<br>`snapshots`: The folder of your snapshots.<br>`index`: The file that makes the history fast. It can be deleted.<br>`benchmarks`: The folder of your benchmarks.<br>`saved`: The file with your saved models and profiles.<br>`exports`: The folder of your reports. |

### modelshot demo

Make a simulated pair of snapshots and compare them. Nothing is sent.

```sh
modelshot demo [OPTIONS]
```

| Option | Default | What it does |
| --- | --- | --- |
| `--legacy` | Off | Make the example of the first version, with three questions. |
| `--seed NUMBER` |  | The number that decides the questions of --legacy (default: 42). |
| `--out FOLDER` |  | New folder for the pair (default: one named by the time, inside modelshot-runs). |

### modelshot manual

Read the manual, or save it as a PDF.

```sh
modelshot manual [OPTIONS] [TOPIC]...
```

| Option | Default | What it does |
| --- | --- | --- |
| `TOPIC` |  | Name of a section or a chapter, or words to look for (default: the contents). |
| `--search` | Off | List the sections with these words, even if one has them as its name. |
| `--all` | Off | Print the whole manual. |
| `--out FILE` |  | New PDF file with the whole manual. Its name ends in .pdf. |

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
| `--key-from WHERE` | `auto` | Where to take the key from.<br>`auto`: The environment variable, such as OPENAI_API_KEY, or else the key you saved.<br>`env`: Only the environment variable.<br>`saved`: Only the saved key, unlocking the password store if it asks for it.<br>`ask`: Type it now. It is not shown or saved.<br>`stdin`: One line of standard input. |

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
| `--provider PROVIDER` |  | ollama, compatible, openai, openrouter, anthropic or gemini (default: the saved one). |
| `--endpoint URL` |  | Where your local server listens, e.g. http://127.0.0.1:8080. |
| `--search WORDS` |  | Show only the models whose ID or name holds all of these words. |
| `--model ID` |  | Say whether this exact ID is in the list. The exit code is 1 when it is not. |
| `--json` | Off | Print the list as JSON. |
| `--allow-remote` | Off | Allow sending your key to a hosted provider. No question goes with it. |
| `--key-from WHERE` | `auto` | Where to take the key of a hosted provider from.<br>`auto`: The environment variable, such as OPENAI_API_KEY, or else the key you saved.<br>`env`: Only the environment variable.<br>`saved`: Only the saved key, unlocking the password store if it asks for it.<br>`ask`: Type it now. It is not shown or saved.<br>`stdin`: One line of standard input. |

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
| `--provider PROVIDER` |  | Only the models of this provider. |
| `--json` | Off | Print them as JSON. |

### modelshot saved model add

Save a model. Nothing is asked of its provider.

```sh
modelshot saved model add [OPTIONS] [PROVIDER] [ID]
```

| Option | Default | What it does |
| --- | --- | --- |
| `PROVIDER` |  | ollama, compatible, openai, openrouter, anthropic or gemini. Needed unless you give --from. |
| `ID` |  | The exact ID of the model at that provider. Needed unless you give --from. |
| `--name ALIAS` |  | A short name of your own. |
| `--endpoint URL` |  | Where your local server listens, when that is not its usual address. |
| `--from SNAPSHOT` |  | Save the model of this snapshot: a file, the start of an ID, latest or baseline. |

### modelshot saved model edit

Change what you give and leave the rest of a saved model alone.

```sh
modelshot saved model edit [OPTIONS] <NAME>
```

| Option | Default | What it does |
| --- | --- | --- |
| `NAME` | Required | Its name, its ID, or PROVIDER:NAME. |
| `--name ALIAS` |  | The new short name. |
| `--id ID` |  | The new exact ID. |
| `--endpoint URL` |  | Where your local server listens now, or usual for its usual address. |
| `--unset SETTING` |  | Take something away from the saved model. Repeat this for both.<br>`name`: The short name.<br>`endpoint`: The address, so that the usual one counts again. |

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
| `--provider PROVIDER` |  | Show what a run would ask of this provider. |
| `--model ID` |  | The ID of the model to ask. |
| `--saved-model NAME` |  | Show what a run would ask of this saved model. |

### modelshot saved profile add

Save settings under a name. What you leave out keeps its default.

```sh
modelshot saved profile add [OPTIONS] <NAME>
```

| Option | Default | What it does |
| --- | --- | --- |
| `NAME` | Required | The name of the new profile. |
| `--from SNAPSHOT` |  | Start with the settings of this snapshot: a file, the start of an ID, latest or baseline. |
| `--with-system-prompt` | Off | Keep the system prompt of that snapshot too. Every run with this profile sends it. |

It also takes these [options for the model](#options-for-the-model): `--temperature`, `--top-p`, `--reasoning-effort`, `--max-output-tokens`, `--timeout-seconds`, `--retries`, `--max-requests`, `--system`, `--system-file`.

### modelshot saved profile edit

Change what you give and leave the rest of a profile alone.

```sh
modelshot saved profile edit [OPTIONS] <NAME>
```

| Option | Default | What it does |
| --- | --- | --- |
| `NAME` | Required | The profile to change. |
| `--name NEW` |  | The new name. |
| `--unset SETTING` |  | Let a setting go back to its default. Repeat this for several.<br>`temperature`: The provider decides.<br>`top-p`: The provider decides.<br>`reasoning-effort`: The provider decides.<br>`max-output-tokens`: 4,096 tokens for each answer.<br>`timeout-seconds`: 90 seconds for each answer.<br>`retries`: No request is repeated.<br>`max-requests`: No limit.<br>`system`: The profile brings no system prompt. |

It also takes these [options for the model](#options-for-the-model): `--temperature`, `--top-p`, `--reasoning-effort`, `--max-output-tokens`, `--timeout-seconds`, `--retries`, `--max-requests`, `--system`, `--system-file`.

### modelshot saved profile copy

Save a second profile with the same settings.

```sh
modelshot saved profile copy <NAME> [NEW]
```

| Option | Default | What it does |
| --- | --- | --- |
| `NAME` | Required | The profile to copy. |
| `NEW` |  | The name of the copy, chosen for you if omitted. |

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
| `--search WORDS` |  | Show only those that mention every one of these words in their name, version or size. |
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
| `--question NUMBER` |  | Print one question in full, by its number or its ID. |
| `--hide-answers` | Off | Leave out answers, explanations and what a good answer must do. |
| `--field PART` |  | Print this text of the question and nothing else, for a file or another program.<br>`question`: The prompt.<br>`answer`: The correct answer.<br>`explanation`: Why it is right. |
| `--version-of-question NUMBER` |  | Only this version of a question that has several, counted from 1. |
| `--seed NUMBER` |  | Which questions a built-in size shows. A snapshot with the same seed asks them. |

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

With --out it writes a sheet, a .json file that any text editor opens. Fill it in, then run benchmark check and benchmark save on that file. Without --out it saves the questions to your library at once, which needs --from or --example.

Rows have two columns, the question and its correct answer, and maybe a third that says why. With --rule written, the second column is a criterion for the answer.

A benchmark holds up to 50 questions. A question can have 96 KiB, an answer 8 KiB, an explanation 4 KiB, and the whole benchmark 4 MiB.

```sh
modelshot benchmark new [OPTIONS]
```

| Option | Default | What it does |
| --- | --- | --- |
| `--name TEXT` |  | What the benchmark is called. Without it, the name of the file of --from. |
| `--from ROWS` |  | Take the questions from a CSV or TSV file, or from standard input with -. |
| `--example` | Off | Start from three finished questions. |
| `--rule RULE` | `short` | How replies are checked: short, exact, json or written<br>short reads the final answer of the reply. exact wants the whole reply letter by letter. json wants an object with the same fields and values. written is for a person, who scores each reply afterwards. In a sheet every question has a rule of its own. |
| `--rotating` | Off | Give each question several versions, so that a snapshot also asks one that changes. It needs --out, because you write the other versions in the sheet. |
| `--no-finish` | Off | Do not add the line that asks the model to end with "The answer is: …". |
| `--out SHEET` |  | Write a sheet to this new .json file instead of saving to your library. |
| `--dry-run` | Off | Show what would be made and what is missing, and write nothing. |
| `--next-version` | Off | Take the next free version when your library already has this one. |

### modelshot benchmark edit

Make a new version of a benchmark, whole or in part. The earlier one stays.

With --out it writes a sheet, a .json file to change with any text editor. Without --out it saves the new version to your library at once.

```sh
modelshot benchmark edit [OPTIONS] <BENCHMARK>
```

| Option | Default | What it does |
| --- | --- | --- |
| `BENCHMARK` | Required | NAME or NAME@VERSION of your library, example or a file. |
| `--out SHEET` |  | Write a sheet to this new .json file instead of saving to your library. |
| `--only QUESTIONS` |  | Keep only these questions, by number or ID, such as 1-10,15. |
| `--from ROWS` |  | Add the rows of a CSV or TSV file, or of standard input with -, as further questions. They are checked like the last one. |
| `--no-finish` | Off | Do not add the line that asks the model to end with "The answer is: …" to those rows. |
| `--name TEXT` |  | Give the new version another name. |
| `--rotating` | Off | Give each question several versions, so that a snapshot also asks one that changes. A benchmark with one version of each needs --out, because you write the others in the sheet. |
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
| `--answer TEXT` |  | The reply to try. Needed unless you give --answer-file. |
| `--answer-file FILE` |  | Read the reply from a file, or from standard input with -. Needed unless you give --answer. One line break at its end is dropped. |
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
| `--out FILE` | Required | The new file. The ending .modelshot-pack is added when it is missing. In a folder, the file gets the name and the version of the benchmark. |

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
| `--search WORDS` |  | Show only benchmarks that mention every one of these words. |
| `--language LANGUAGE` |  | Show only one language, by its code or its English name, such as es or Spanish. |
| `--topic NAME` |  | Show only benchmarks about this topic. Repeat it to ask for several topics at once. |
| `--topics` | Off | Show the languages and the topics instead, with how many benchmarks each has. |
| `--sort ORDER` | `newest` | What comes first. Only a marketplace with accounts knows downloads and ratings.<br>`newest`: The latest additions first.<br>`recent-downloads`: The most downloaded in the last 30 days first.<br>`downloads`: The most downloaded of all time first.<br>`rating`: The best rated first. Those with fewer than 5 ratings come last. |
| `--offline` | Off | Read the copy of the last list and contact nobody. |
| `--json` | Off | Write JSON for programs. |
| `--from PLACE` |  | Another marketplace: a folder, an https address or an http address on this computer. Without it, the public one, or the one that MODELSHOT_MARKETPLACE names. |

### modelshot marketplace show

Describe one benchmark and show its first question.

```sh
modelshot marketplace show [OPTIONS] <NAME>
```

| Option | Default | What it does |
| --- | --- | --- |
| `NAME` | Required | The name in the list, or NAME@VERSION. |
| `--version VERSION` |  | An earlier version instead of the newest one. |
| `--questions` | Off | Print every question with its answer. It downloads the benchmark and saves nothing. |
| `--offline` | Off | Read the copy of the last list and contact nobody. |
| `--from PLACE` |  | Another marketplace: a folder, an https address or an http address on this computer. Without it, the public one, or the one that MODELSHOT_MARKETPLACE names. |

### modelshot marketplace get

Download one benchmark, verify it and add it to your library.

```sh
modelshot marketplace get [OPTIONS] <NAME>
```

| Option | Default | What it does |
| --- | --- | --- |
| `NAME` | Required | The name in the list, or NAME@VERSION. |
| `--version VERSION` |  | An earlier version instead of the newest one. |
| `--out FILE` |  | Write the benchmark to a new file instead of the library. |
| `--keep-both` | Off | Add it although another benchmark has the same name and version. |
| `--from PLACE` |  | Another marketplace: a folder, an https address or an http address on this computer. Without it, the public one, or the one that MODELSHOT_MARKETPLACE names. |

### modelshot marketplace prepare

Describe one of your benchmarks and write the file that a marketplace publishes.

```sh
modelshot marketplace prepare [OPTIONS] --title <TITLE> --summary <SUMMARY> --topics <TOPICS> <BENCHMARK>
```

| Option | Default | What it does |
| --- | --- | --- |
| `BENCHMARK` | Required | Your benchmark: a file, a NAME or NAME@VERSION of your library, or example. |
| `--title TITLE` | Required | The title in the list, in 3 to 80 characters. |
| `--summary SUMMARY` | Required | A description in one or two sentences. |
| `--author AUTHOR` |  | The name shown as author, public. Without it, the author that the benchmark names. |
| `--topics TOPICS` | Required | Up to five topics, such as "math, logic". |
| `--language LANGUAGE` | `en` | The language of the questions, by its code or its English name, such as es or Spanish. |
| `--terms TERMS` |  | CC-BY-4.0, CC0-1.0, CC-BY-SA-4.0, MIT or Apache-2.0. Without it, the terms of the benchmark, or CC-BY-4.0 when it has none of these. |
| `--name NAME` |  | Publish it under this name instead of its own. |
| `--version VERSION` |  | Publish it as this version, for example for a correction. |
| `--own-work` | Off | It is your own work, so leave out the earlier author that the benchmark names. |
| `--out FILE` |  | The new .json file to write. Needed unless you give --dry-run. |
| `--dry-run` | Off | Check everything and write nothing. |

### modelshot marketplace login

Sign in with GitHub, to publish, rate and see your reports.

```sh
modelshot marketplace login [OPTIONS]
```

| Option | Default | What it does |
| --- | --- | --- |
| `--from ADDRESS` |  | Another marketplace with accounts, by its https address. Without it, the public one, or the one that MODELSHOT_MARKETPLACE names. |

### modelshot marketplace logout

End the session on this computer and in the marketplace.

```sh
modelshot marketplace logout [OPTIONS]
```

| Option | Default | What it does |
| --- | --- | --- |
| `--everywhere` | Off | End the sessions on all your computers. |
| `--from ADDRESS` |  | Another marketplace with accounts, by its https address. Without it, the public one, or the one that MODELSHOT_MARKETPLACE names. |

### modelshot marketplace account

Show everything that the marketplace keeps about your account.

```sh
modelshot marketplace account [OPTIONS]
```

| Option | Default | What it does |
| --- | --- | --- |
| `--from ADDRESS` |  | Another marketplace with accounts, by its https address. Without it, the public one, or the one that MODELSHOT_MARKETPLACE names. |

### modelshot marketplace publish

Publish a prepared file, with every question and answer in it.

```sh
modelshot marketplace publish [OPTIONS] <FILE>
```

| Option | Default | What it does |
| --- | --- | --- |
| `FILE` | Required | What `prepare` has written. |
| `--accept-terms DATE` |  | Accept the terms of this date, and confirm that you may share the file. |
| `--accept-remarks` | Off | Publish it with the email addresses or personal paths that were found. |
| `--from ADDRESS` |  | Another marketplace with accounts, by its https address. Without it, the public one, or the one that MODELSHOT_MARKETPLACE names. |

### modelshot marketplace withdraw

Take back a version that you have published.

```sh
modelshot marketplace withdraw [OPTIONS] <NAME> <VERSION>
```

| Option | Default | What it does |
| --- | --- | --- |
| `NAME` | Required | The name in the list. |
| `VERSION` | Required | Its version. |
| `--yes` | Off | Withdraw it now. The version number of a public benchmark cannot be reused. |
| `--from ADDRESS` |  | Another marketplace with accounts, by its https address. Without it, the public one, or the one that MODELSHOT_MARKETPLACE names. |

### modelshot marketplace ratings

Read what people say about a benchmark.

```sh
modelshot marketplace ratings [OPTIONS] <NAME>
```

| Option | Default | What it does |
| --- | --- | --- |
| `NAME` | Required | The name in the list. Every version has the same ratings. |
| `--from ADDRESS` |  | Another marketplace with accounts, by its https address. Without it, the public one, or the one that MODELSHOT_MARKETPLACE names. |

### modelshot marketplace rate

Rate a benchmark, or change your rating. Your GitHub name appears beside it.

```sh
modelshot marketplace rate [OPTIONS] --stars <STARS> <NAME>
```

| Option | Default | What it does |
| --- | --- | --- |
| `NAME` | Required | The name in the list. A rating is for every version. |
| `--stars STARS` | Required | From 1 to 5. |
| `--text TEXT` |  | What was good or wrong. Without this an earlier comment stays, and "" deletes it. |
| `--from ADDRESS` |  | Another marketplace with accounts, by its https address. Without it, the public one, or the one that MODELSHOT_MARKETPLACE names. |

### modelshot marketplace unrate

Delete your rating of a benchmark.

```sh
modelshot marketplace unrate [OPTIONS] <NAME>
```

| Option | Default | What it does |
| --- | --- | --- |
| `NAME` | Required | The name in the list. |
| `--from ADDRESS` |  | Another marketplace with accounts, by its https address. Without it, the public one, or the one that MODELSHOT_MARKETPLACE names. |

### modelshot marketplace report

Tell the moderators that something is wrong. It works without an account.

```sh
modelshot marketplace report [OPTIONS] --reason <REASON> --detail <DETAIL> <NAME>
```

| Option | Default | What it does |
| --- | --- | --- |
| `NAME` | Required | The name in the list, or NAME@VERSION. |
| `--version VERSION` |  | An earlier version instead of the newest one. |
| `--reason REASON` | Required | What is wrong.<br>`wrong`: A question or an answer is wrong.<br>`copied`: It copies work without permission.<br>`private`: It contains private or personal data.<br>`harmful`: It is harmful, misleading or spam.<br>`other`: Something else. |
| `--detail DETAIL` | Required | What the moderators should know. |
| `--nameless` | Off | Send it without your GitHub name. You cannot delete it later. |
| `--from ADDRESS` |  | Another marketplace with accounts, by its https address. Without it, the public one, or the one that MODELSHOT_MARKETPLACE names. |

### modelshot marketplace unreport

Delete a report that you have sent, by its number.

```sh
modelshot marketplace unreport [OPTIONS] <NUMBER>
```

| Option | Default | What it does |
| --- | --- | --- |
| `NUMBER` | Required | The number that `account` shows. |
| `--from ADDRESS` |  | Another marketplace with accounts, by its https address. Without it, the public one, or the one that MODELSHOT_MARKETPLACE names. |

### modelshot marketplace delete-account

Delete your account and everything it has published there.

```sh
modelshot marketplace delete-account [OPTIONS]
```

| Option | Default | What it does |
| --- | --- | --- |
| `--yes` | Off | Delete it now. This cannot be undone. |
| `--from ADDRESS` |  | Another marketplace with accounts, by its https address. Without it, the public one, or the one that MODELSHOT_MARKETPLACE names. |

### modelshot marketplace moderate

Approve, hide and answer reports. Only for moderators.

### modelshot marketplace moderate list

List what waits for approval and what people have reported.

```sh
modelshot marketplace moderate list [OPTIONS]
```

| Option | Default | What it does |
| --- | --- | --- |
| `--from ADDRESS` |  | Another marketplace with accounts, by its https address. Without it, the public one, or the one that MODELSHOT_MARKETPLACE names. |

### modelshot marketplace moderate read

Read every question of a benchmark that waits for approval.

```sh
modelshot marketplace moderate read [OPTIONS] <NAME> <VERSION>
```

| Option | Default | What it does |
| --- | --- | --- |
| `NAME` | Required | The name in the list. |
| `VERSION` | Required | Its version. |
| `--from ADDRESS` |  | Another marketplace with accounts, by its https address. Without it, the public one, or the one that MODELSHOT_MARKETPLACE names. |

### modelshot marketplace moderate approve

Publish exactly the file that you have read.

```sh
modelshot marketplace moderate approve [OPTIONS] --sha256 <SHA256> <NAME> <VERSION>
```

| Option | Default | What it does |
| --- | --- | --- |
| `NAME` | Required | The name in the list. |
| `VERSION` | Required | Its version. |
| `--sha256 SHA256` | Required | The digest that `read` prints at the end. |
| `--from ADDRESS` |  | Another marketplace with accounts, by its https address. Without it, the public one, or the one that MODELSHOT_MARKETPLACE names. |

### modelshot marketplace moderate hide

Hide or refuse a benchmark and close its open reports. Modelshot cannot undo it. It comes back only as a new version from its publisher.

```sh
modelshot marketplace moderate hide [OPTIONS] --note <NOTE> <NAME>
```

| Option | Default | What it does |
| --- | --- | --- |
| `NAME` | Required | The name in the list. |
| `--version VERSION` |  | Hide only this version. |
| `--every-version` | Off | Hide all of them. |
| `--note NOTE` | Required | The reason. Its publisher reads it. |
| `--from ADDRESS` |  | Another marketplace with accounts, by its https address. Without it, the public one, or the one that MODELSHOT_MARKETPLACE names. |

### modelshot marketplace moderate ratings

List the ratings of a benchmark with the numbers of their accounts.

```sh
modelshot marketplace moderate ratings [OPTIONS] <NAME>
```

| Option | Default | What it does |
| --- | --- | --- |
| `NAME` | Required | The name in the list. Every version has the same ratings. |
| `--from ADDRESS` |  | Another marketplace with accounts, by its https address. Without it, the public one, or the one that MODELSHOT_MARKETPLACE names. |

### modelshot marketplace moderate hide-rating

Hide one rating. Modelshot cannot undo it.

```sh
modelshot marketplace moderate hide-rating [OPTIONS] --account <ACCOUNT> --note <NOTE> <NAME>
```

| Option | Default | What it does |
| --- | --- | --- |
| `NAME` | Required | The name in the list. |
| `--account ACCOUNT` | Required | The number that `ratings` shows. |
| `--note NOTE` | Required | The reason. Its author reads it. |
| `--from ADDRESS` |  | Another marketplace with accounts, by its https address. Without it, the public one, or the one that MODELSHOT_MARKETPLACE names. |

### modelshot marketplace moderate close-reports

Close every report about a version, up to the number that you have read.

```sh
modelshot marketplace moderate close-reports [OPTIONS] --report <REPORT> <NAME> <VERSION>
```

| Option | Default | What it does |
| --- | --- | --- |
| `NAME` | Required | The name in the list. |
| `VERSION` | Required | Its version. |
| `--report REPORT` | Required | The highest number that `list` shows for it. |
| `--from ADDRESS` |  | Another marketplace with accounts, by its https address. Without it, the public one, or the one that MODELSHOT_MARKETPLACE names. |

### modelshot marketplace moderate close-account

Close an account and hide everything it has published and rated.

```sh
modelshot marketplace moderate close-account [OPTIONS] <NUMBER>
```

| Option | Default | What it does |
| --- | --- | --- |
| `NUMBER` | Required | The number that `list` and `ratings` show. |
| `--yes` | Off | Close it now. |
| `--from ADDRESS` |  | Another marketplace with accounts, by its https address. Without it, the public one, or the one that MODELSHOT_MARKETPLACE names. |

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

Ask a model the questions of a benchmark and save its answers.

```sh
modelshot snapshot [OPTIONS]
```

| Option | Default | What it does |
| --- | --- | --- |
| `--preset SIZE` |  | How many built-in questions: quick has 12, standard 50 and thorough 100. |
| `--seed NUMBER` |  | The number that decides the questions, chosen for you if omitted. |
| `--repeats NUMBER` |  | How often to ask each question, 1 to 10. |
| `--difficulty LEVEL` |  | Ask only questions of level 1, 2 or 3 instead of a mix. |
| `--code` | Off | Add two Rust programs to write, one Replay and one Fresh. |
| `--no-code` | Off | Leave the Rust programs out, also when your defaults add them. |
| `--writing` | Off | Add two open questions, which a person or a judge grades. |
| `--no-writing` | Off | Leave the open-ended questions out, also when your defaults add them. |
| `--repository` | Off | Add two tasks that repair and trace a small repository in Rust. |
| `--no-repository` | Off | Leave the repair tasks out, also when your defaults add them. |
| `--pack BENCHMARK` |  | Your own benchmark: a file, a NAME or NAME@VERSION of your library, or example.<br>`--benchmark` is the same. |
| `--out FILE` |  | Save to a new file instead of your snapshots. |
| `--execute-code` | Off | Run the Rust programs of the answers in a closed Docker container. |
| `--dry-run` | Off | Show what would be asked and what is still missing, without contacting a model. |
| `--show-questions` | Off | List the system prompt and every question as they will be sent. Needs --dry-run. |

It also takes these [options for the model](#options-for-the-model): `--provider`, `--model`, `--saved-model`, `--endpoint`, `--saved-profile`, `--default-settings`, `--system`, `--system-file`, `--temperature`, `--top-p`, `--reasoning-effort`, `--max-output-tokens`, `--timeout-seconds`, `--retries`, `--max-requests`, `--stop-at`, `--budget`, `--allow-remote`, `--key-from`.

Replay questions stay the same in every recheck, so their answers can be compared one by one. Fresh questions are new each time, which shows whether a model only knows the old ones. A fixed benchmark has Replay questions only.

Your defaults decide what you leave out, see modelshot config. Ctrl+C ends the run after the current answer and saves what there is.

Examples:

```sh
modelshot snapshot --provider ollama --model MODEL
modelshot snapshot --saved-model NAME --pack example --allow-remote
modelshot snapshot --preset standard --dry-run --show-questions
```

### modelshot recheck

Ask the questions of a snapshot again and compare the answers.

```sh
modelshot recheck [OPTIONS] <SNAPSHOT>
```

| Option | Default | What it does |
| --- | --- | --- |
| `SNAPSHOT` | Required | The snapshot to repeat: a file, the start of an ID, latest or baseline. |
| `--fresh-seed NUMBER` |  | The number that decides the Fresh questions, generated if omitted. |
| `--keep-system-prompt` | Off | Send the system prompt of the snapshot to another provider too. |
| `--unset SETTING` |  | Do without a setting that the snapshot recorded. Repeat this for several.<br>`system`: Send no system prompt.<br>`temperature`: The provider decides.<br>`top-p`: The provider decides.<br>`reasoning-effort`: The provider decides.<br>`max-output-tokens`: Take the number of your defaults.<br>`max-requests`: No limit.<br>`stop-at`: No stop at an amount of USD. |
| `--out FILE` |  | Save to a new file instead of your snapshots. |
| `--execute-code` | Off | Run the Rust programs of the answers in a closed Docker container. |
| `--dry-run` | Off | Show what would be asked and what is still missing, without contacting a model. |
| `--show-questions` | Off | List the system prompt and every question as they will be sent. Needs --dry-run. |

It also takes these [options for the model](#options-for-the-model): `--provider`, `--model`, `--saved-model`, `--endpoint`, `--saved-profile`, `--default-settings`, `--system`, `--system-file`, `--temperature`, `--top-p`, `--reasoning-effort`, `--max-output-tokens`, `--timeout-seconds`, `--retries`, `--max-requests`, `--stop-at`, `--budget`, `--allow-remote`, `--key-from`.

Replay questions stay the same in every recheck, so their answers can be compared one by one. Fresh questions are new each time, which shows whether a model only knows the old ones. A fixed benchmark has Replay questions only.

The model of the snapshot is asked with the settings it had, unless you choose others. Another provider gets the same limits, but not the system prompt. The baseline you pinned stays pinned.

Examples:

```sh
modelshot recheck latest
modelshot recheck baseline --saved-model NAME --allow-remote
modelshot recheck latest --unset max-requests --dry-run
```

### modelshot watch

Repeat a snapshot at a set interval, such as every 6h, while this stays open.

```sh
modelshot watch [OPTIONS] --every <TIME> <SNAPSHOT>
```

| Option | Default | What it does |
| --- | --- | --- |
| `SNAPSHOT` | Required | The snapshot to repeat: a file, the start of an ID, latest or baseline. |
| `--every TIME` | Required | How long to wait between runs, such as 30m, 6h or 1d. |
| `--runs NUMBER` |  | End after this many runs. Required for a cloud service. |
| `--start-now` | Off | Start with a run now, instead of after the first interval. |
| `--execute-code` | Off | Run the Rust programs of the answers in a closed Docker container. |
| `--dry-run` | Off | Show the runs, requests and dates of the whole schedule and end. |
| `--show-questions` | Off | List the system prompt and the questions that every run repeats. Needs --dry-run. |
| `--keep-system-prompt` | Off | Send the system prompt of the snapshot to another provider too. |
| `--unset SETTING` |  | Do without a setting that the snapshot recorded. Repeat this for several.<br>`system`: Send no system prompt.<br>`temperature`: The provider decides.<br>`top-p`: The provider decides.<br>`reasoning-effort`: The provider decides.<br>`max-output-tokens`: Take the number of your defaults.<br>`max-requests`: No limit.<br>`stop-at`: No stop at an amount of USD. |

It also takes these [options for the model](#options-for-the-model): `--provider`, `--model`, `--saved-model`, `--endpoint`, `--saved-profile`, `--default-settings`, `--system`, `--system-file`, `--temperature`, `--top-p`, `--reasoning-effort`, `--max-output-tokens`, `--timeout-seconds`, `--retries`, `--max-requests`, `--stop-at`, `--budget`, `--allow-remote`, `--key-from`.

Replay questions stay the same in every recheck, so their answers can be compared one by one. Fresh questions are new each time, which shows whether a model only knows the old ones. A fixed benchmark has Replay questions only.

Every run repeats the named snapshot and is compared with it, not with the run before. The program has to stay open, and Ctrl+C ends the schedule after saving. It ends with exit code 0 when every planned run is complete, 130 when you stop it and 1 when something else ended it.

Examples:

```sh
modelshot watch latest --every 1d --runs 7 --dry-run
modelshot watch baseline --every 6h --runs 4 --start-now --allow-remote
```

### modelshot prepare

Write the questions into a sheet, to ask a model by hand.

```sh
modelshot prepare [OPTIONS] --out <FILE>
```

| Option | Default | What it does |
| --- | --- | --- |
| `--preset SIZE` |  | How many built-in questions: quick has 12, standard 50 and thorough 100. |
| `--seed NUMBER` |  | The number that decides the questions, chosen for you if omitted. |
| `--repeats NUMBER` |  | How often to ask each question, 1 to 10. |
| `--difficulty LEVEL` |  | Ask only questions of level 1, 2 or 3 instead of a mix. |
| `--code` | Off | Add two Rust programs to write, one Replay and one Fresh. |
| `--no-code` | Off | Leave the Rust programs out, also when your defaults add them. |
| `--writing` | Off | Add two open questions, which a person or a judge grades. |
| `--no-writing` | Off | Leave the open-ended questions out, also when your defaults add them. |
| `--repository` | Off | Add two tasks that repair and trace a small repository in Rust. |
| `--no-repository` | Off | Leave the repair tasks out, also when your defaults add them. |
| `--pack BENCHMARK` |  | Your own benchmark: a file, a NAME or NAME@VERSION of your library, or example.<br>`--benchmark` is the same. |
| `--baseline SNAPSHOT` |  | Ask the questions of this snapshot again: a file, the start of an ID, latest or baseline. |
| `--out FILE` | Required | New file for the questions. |

### modelshot import

Read the answers you put into a sheet and save them as a snapshot.

```sh
modelshot import [OPTIONS] <SHEET>
```

| Option | Default | What it does |
| --- | --- | --- |
| `SHEET` | Required | The sheet that prepare wrote, with your answers. |
| `--model MODEL` |  | The name of the model that answered. Needed unless you give --saved-model. |
| `--saved-model NAME` |  | The same, by the name of a model you saved. |
| `--subject SUBJECT` | `unknown` | Where the answers come from: consumer (a chat application), local (a model on your computer), agent (a program that works in several steps), api (a direct connection) or unknown. |
| `--execute-code` | Off | Run the Rust programs of the answers in a closed Docker container. |
| `--out FILE` |  | Save to a new file instead of your snapshots. |

### modelshot recover

Save the answers of a run that was interrupted. Nothing is sent.

```sh
modelshot recover [OPTIONS] [FILE]
```

| Option | Default | What it does |
| --- | --- | --- |
| `FILE` |  | The .pending file of the run that was interrupted: its path, its name among your snapshots, or the name you gave to --out. Leave it out to list them. |
| `--keep` | Off | Leave the .pending file in the history folder instead of moving it away. |
| `--out FILE` |  | Save to a new file instead of your snapshots. |

## Read and compare results

List what you saved, read every answer with its grade and see what changed.

### modelshot history

List your snapshots, and how the scores of each model moved.

```sh
modelshot history [OPTIONS]
```

| Option | Default | What it does |
| --- | --- | --- |
| `--rebuild` | Off | Read every snapshot again instead of trusting the index. |
| `--model MODEL` |  | Show one model only, by its exact name. |
| `--search WORDS` |  | Show only snapshots whose model, provider, benchmark, kind and date hold all these words. |
| `--since TIME` |  | Show only what was saved since then: an age such as 7d or 12h, or a UTC date such as 2026-12-01. |
| `--last NUMBER` |  | Show only the newest ones, this many. |
| `--json` | Off | Write one JSON array for programs, with the full ID and the path of each snapshot. |

### modelshot baseline

Show or choose the snapshot that later runs are compared with.

```sh
modelshot baseline [OPTIONS] [SNAPSHOT]
```

| Option | Default | What it does |
| --- | --- | --- |
| `SNAPSHOT` |  | Pin this one: a file of your history, the start of an ID or latest. |
| `--clear` | Off | Pin nothing. |

### modelshot trend

Show how the score of one model moved from run to run.

```sh
modelshot trend [OPTIONS] [SNAPSHOT]
```

| Option | Default | What it does |
| --- | --- | --- |
| `SNAPSHOT` |  | Follow the runs like this one, up to it: a file, the start of an ID, latest or baseline. The newest complete run if omitted. |
| `--json` | Off | Write the runs and the numbers as JSON for programs. |

### modelshot inspect

Show the settings, scores, questions and graded answers of a snapshot.

```sh
modelshot inspect [OPTIONS] <SNAPSHOT>
```

| Option | Default | What it does |
| --- | --- | --- |
| `SNAPSHOT` | Required | Snapshot: a file, the start of an ID, latest or baseline. |
| `--task ID` |  | Show one question only, by the ID that --list shows, or by its ID or number in the benchmark.<br>`--question` is the same. |
| `--attempt NUMBER` |  | Show one attempt of that question only, counted from 1. |
| `--only KIND` |  | Show only one kind of answer.<br>`changed`: Answers whose score or kind of grade changed. Only for compare.<br>`below`: Answers below full credit.<br>`ungraded`: Answers without a grade.<br>`waiting`: Answers that wait for a person to grade them.<br>`all`: Every answer. |
| `--search WORDS` |  | Show only questions with these words in their ID, category, skill or title. |
| `--list` | Off | Show one line for each answer. |
| `--text` | Off | Show the question, the expected answer and the answer with their own line breaks. |
| `--field PART` |  | Print one text exactly as recorded and nothing else.<br>`question`: What the model was asked.<br>`expected`: The expected answer.<br>`answer`: What the model answered, in compare the later time.<br>`before`: What the model answered the time before. Only for compare. |
| `--skills` | Off | Show the score of every skill instead of the answers. |
| `--method METHOD` |  | Count only one kind of grade: deterministic (by a rule), ai (by a judge) or human (by a person). |
| `--failures` | Off | Leave out the answers with full credit. |

### modelshot compare

Show what changed between two snapshots.

```sh
modelshot compare [OPTIONS] <BASELINE> <LATEST>
```

| Option | Default | What it does |
| --- | --- | --- |
| `BASELINE` | Required | The earlier snapshot: a file, the start of an ID, latest or baseline. |
| `LATEST` | Required | The later snapshot, named the same way. |
| `--task ID` |  | Show one question only, by the ID that --list shows, or by its ID or number in the benchmark.<br>`--question` is the same. |
| `--attempt NUMBER` |  | Show one attempt of that question only, counted from 1. |
| `--only KIND` |  | Show only one kind of answer.<br>`changed`: Answers whose score or kind of grade changed. Only for compare.<br>`below`: Answers below full credit.<br>`ungraded`: Answers without a grade.<br>`waiting`: Answers that wait for a person to grade them.<br>`all`: Every answer. |
| `--search WORDS` |  | Show only questions with these words in their ID, category, skill or title. |
| `--list` | Off | Show one line for each answer. |
| `--text` | Off | Show the question, the expected answer and the answer with their own line breaks. |
| `--field PART` |  | Print one text exactly as recorded and nothing else.<br>`question`: What the model was asked.<br>`expected`: The expected answer.<br>`answer`: What the model answered, in compare the later time.<br>`before`: What the model answered the time before. Only for compare. |
| `--skills` | Off | Show the score of every skill instead of the answers. |
| `--diff` | Off | Show line by line how the two answers to a question differ. |
| `--details` | Off | Show everything: the scores of every category, how each run went, the settings that differ and the answers that did not change. |
| `--fresh` | Off | Show the Fresh answers of the later snapshot too, which have no earlier answer. |
| `--fail-on-regression` | Off | End with exit code 1 if the exact test finds a drop, or if it cannot: with several attempts per question, fewer than 6 comparable Replay questions or a regraded copy. |
| `--failures` | Off | Show only Replay answers below full credit, and those that lost their grade. |
| `--method METHOD` |  | Count only one kind of grade: deterministic (by a rule), ai (by a judge) or human (by a person). |
| `--threshold NUMBER` | `0.05` | The smallest change of the score that matters to you, 0 to 1. Larger ones are marked. |

### modelshot find

Look for words in the questions and answers of a snapshot.

```sh
modelshot find [OPTIONS] <SNAPSHOT> <WORDS>...
```

| Option | Default | What it does |
| --- | --- | --- |
| `SNAPSHOT` | Required | The snapshot to look in: a file, the start of an ID, latest or baseline. |
| `WORDS` | Required | The words to look for, in upper or lower case and with or without accents. An answer has to hold all of them. |
| `--baseline SNAPSHOT` |  | Look in the answers of this earlier snapshot too, to the same questions. |
| `--limit NUMBER` | `50` | Show at most this many answers. |

### modelshot verify

Check that a snapshot is intact and its automatic grades are right.

```sh
modelshot verify <SNAPSHOT>...
```

| Option | Default | What it does |
| --- | --- | --- |
| `SNAPSHOT` | Required | One or more snapshots: files, starts of an ID, latest or baseline. |

### modelshot delete

Delete the snapshots of a model for good.

```sh
modelshot delete [OPTIONS] <MODEL>
```

| Option | Default | What it does |
| --- | --- | --- |
| `MODEL` | Required | The exact name of the model, as modelshot history lists it. |
| `--provider PROVIDER` |  | Delete only what came from this provider, such as openrouter. |
| `--benchmark NAME` |  | Delete only the snapshots with this benchmark, by its exact name. |
| `--yes` | Off | Delete them now. This cannot be undone. |

## Grade answers

Add or repeat a grade. The snapshot you name is never changed.

### modelshot regrade

Run the automatic rules again on the saved answers. Nothing is sent.

```sh
modelshot regrade [OPTIONS] <SNAPSHOT>
```

| Option | Default | What it does |
| --- | --- | --- |
| `SNAPSHOT` | Required | Snapshot: a file, the start of an ID, latest or baseline. |
| `--offline` | Off | Changes nothing, because regrading is always offline. |
| `--out FILE` |  | Save to this new file, even if every grade stays the same. |

### modelshot review

List the answers that wait for a person, read one and grade it. The original never changes.

```sh
modelshot review [OPTIONS] <SNAPSHOT>
```

| Option | Default | What it does |
| --- | --- | --- |
| `SNAPSHOT` | Required | Snapshot: a file, the start of an ID, latest or baseline. |
| `--task ID` |  | The question to read or to grade, by the ID that inspect shows, or by its ID or number in the benchmark. Without it you see which answers wait for a person.<br>`--question` is the same. |
| `--attempt NUMBER` | `1` | Which answer, when the question was asked more than once. |
| `--reviewer NAME` |  | Who gives the grade, which is saved with it. Needed with --mark and --verdict. |
| `--mark MARK` |  | Your mark and the reason, as pass:REASON or fail:REASON. Repeat it for each criterion, in their order. An automatic grade can be corrected too, with one mark. |
| `--verdict FILE` |  | The marks in a JSON file instead, or - for standard input. |
| `--out FILE` |  | Save to a new file instead of your snapshots. |

Examples:

```sh
modelshot review latest
modelshot review latest --task replay-007
modelshot review latest --task replay-007 --reviewer Ana --mark "pass:cites both rules" --mark "fail:gives no total"
```

### modelshot judge

Send one written answer to a model that you choose as its judge.

```sh
modelshot judge [OPTIONS] --task <ID> <SNAPSHOT>
```

| Option | Default | What it does |
| --- | --- | --- |
| `SNAPSHOT` | Required | Snapshot: a file, the start of an ID, latest or baseline. |
| `--task ID` | Required | The question, by the ID that inspect shows, or by its ID or number in the benchmark.<br>`--question` is the same. |
| `--attempt NUMBER` | `1` | Which answer, when the question was asked more than once. |
| `--out FILE` |  | Save to a new file instead of your snapshots. |
| `--dry-run` | Off | Show what would be sent and what is still missing, without contacting the judge. |

It also takes these [options for the model](#options-for-the-model): `--provider`, `--model`, `--saved-model`, `--endpoint`, `--saved-profile`, `--default-settings`, `--system`, `--system-file`, `--temperature`, `--top-p`, `--reasoning-effort`, `--max-output-tokens`, `--timeout-seconds`, `--retries`, `--max-requests`, `--stop-at`, `--budget`, `--allow-remote`, `--key-from`.

## Share results

Make an image for a post, or write a report that others can read without Modelshot.

### modelshot share

Make an image of a result for a post, or copy it to paste.

```sh
modelshot share [OPTIONS] <SNAPSHOT>
```

| Option | Default | What it does |
| --- | --- | --- |
| `SNAPSHOT` | Required | Snapshot: a file, the start of an ID, latest or baseline. |
| `--baseline SNAPSHOT` |  | Earlier run to show the change from. |
| `--copy` | Off | Copy the image, ready to paste into a post. |
| `--text` | Off | Print the same result as text, to go beside the image. |
| `--dark` | Off | Draw the image on a dark page. |
| `--benchmark-name WHEN` |  | Whether the image names a benchmark that is not built in (default: show it for the example and for what the marketplace offers, as far as its list was read here, and hide any other).<br>`show`: Its name and version.<br>`hide`: "A custom benchmark, name not shown". |
| `--out FILE` |  | New PNG file, or a folder for one with a name by the time (default without --copy and --text: beside a snapshot named by its file, otherwise in the exports folder). |

### modelshot export

Write a report to read in a browser, or as JSON for programs.

```sh
modelshot export [OPTIONS] <SNAPSHOT>
```

| Option | Default | What it does |
| --- | --- | --- |
| `SNAPSHOT` | Required | Snapshot: a file, the start of an ID, latest or baseline. |
| `--baseline SNAPSHOT` |  | Earlier run to compare against. |
| `--format FORMAT` |  | html to read, or json for programs. Without it the ending of --out decides, and html is the default. |
| `--redact` | Off | Leave out questions, answers, names and settings, and keep the totals. |
| `--with-history` | Off | Add the scores of your earlier snapshots of the same model and questions. |
| `--method METHOD` |  | Count only one kind of grade: deterministic (by a rule), ai (by a judge) or human (by a person). |
| `--out FILE` |  | New report file, or a folder for one with a name by the time. A name without the ending .html or .json gets it (default: beside a snapshot named by its file, otherwise in the exports folder). |

## Plan a study

Estimate how many questions you need and check what this computer can run.

### modelshot calibrate

See whether the harder questions really were harder for a model.

```sh
modelshot calibrate [OPTIONS] <SNAPSHOT>...
```

| Option | Default | What it does |
| --- | --- | --- |
| `SNAPSHOT` | Required | One or more snapshots of the same model: files, starts of an ID, latest or baseline. Of a question that appears twice, the first counts. |
| `--method METHOD` | `deterministic` | Which grades count: deterministic (by a rule), ai (by a judge) or human (by a person). |
| `--json` | Off | Print the score of every question as JSON, without its text. |

### modelshot power

Estimate how often a comparison would notice a change of a given size.

```sh
modelshot power --pairs <NUMBER> --discordance <NUMBER> --effect <NUMBER>
```

| Option | Default | What it does |
| --- | --- | --- |
| `--pairs NUMBER` | Required | How many pairs of answers the comparison will have, 1 to 256. |
| `--discordance NUMBER` | Required | The share of pairs you expect to differ, above 0 and up to 1. |
| `--effect NUMBER` | Required | The change of the full-credit share you want to notice, such as -0.1. |

### modelshot sandbox

Say whether this computer can run Rust programs in a closed container.

```sh
modelshot sandbox
```

## Options for the model

These options say which model is asked, with which settings and up to which limits. [snapshot](#modelshot-snapshot), [recheck](#modelshot-recheck), [watch](#modelshot-watch) and [judge](#modelshot-judge) take all of them. [saved profile add](#modelshot-saved-profile-add) keeps some of them under a name, and [saved profile edit](#modelshot-saved-profile-edit) changes them. What you leave out comes from your defaults, or from the snapshot that you repeat. A judge has no default, so it needs `--provider` and `--model`, or `--saved-model`.

| Option | Default | What it does |
| --- | --- | --- |
| `--provider PROVIDER` |  | ollama, compatible, openai, openrouter, anthropic, gemini or mock<br>On this computer, where nothing else is contacted:<br>mock: scripted answers that cost nothing, to try Modelshot out<br>ollama: the Ollama server<br>compatible: any other server with an OpenAI-compatible interface<br>Cloud services, which may charge your account and need --allow-remote:<br>openai, openrouter, anthropic and gemini<br>For answers you collect by hand see prepare and import. |
| `--model MODEL` |  | Model ID. Of mock: perfect (all correct), regressed (some incorrect) or flaky (some unavailable). |
| `--saved-model NAME` |  | A model you saved, by its name or ID, instead of --provider, --model and --endpoint. |
| `--endpoint URL` |  | Address of a server on this computer, or usual: port 11434 for ollama, 8080 for compatible. |
| `--saved-profile NAME` |  | Take the limits and settings of a profile you saved. An option you type wins over it. |
| `--default-settings` | Off | Take the default limits and settings instead of those of the snapshot or your defaults. A system prompt and a spending stop stay. |
| `--system TEXT` |  | The system prompt: a text that is sent before every question. An empty one sends none. |
| `--system-file FILE` |  | Read the system prompt from a UTF-8 file of up to 16 KiB. |
| `--temperature NUMBER` |  | How freely the model chooses its words, 0 to 2. Not every model takes it. |
| `--top-p NUMBER` |  | Choose only among the likeliest words that add up to this share, 0 to 1. |
| `--reasoning-effort LEVEL` |  | How much the model should reason: none, minimal, low, medium, high or xhigh. Ollama and Anthropic take only none. |
| `--max-output-tokens NUMBER` |  | The most tokens one answer may use, 1 to 32768. |
| `--timeout-seconds SECONDS` |  | How long to wait for one answer, 1 to 900. |
| `--retries NUMBER` |  | How often to repeat a request that failed for a passing reason, 0 to 3. |
| `--max-requests NUMBER` |  | The most requests of one run, retries included. |
| `--stop-at USD` |  | Stop once OpenRouter has reported this many USD. The last request can go over it. |
| `--budget USD` |  | A guaranteed limit in USD. No provider offers one, so this is refused and nothing is sent. |
| `--allow-remote` | Off | Allow sending the questions to a cloud service, which can charge your account. |
| `--key-from WHERE` | `auto` | Where to take the key of a hosted provider from. A saved key never replaces --allow-remote.<br>`auto`: The environment variable, such as OPENAI_API_KEY, or else the key you saved.<br>`env`: Only the environment variable.<br>`saved`: Only the saved key, unlocking the password store if it asks for it.<br>`ask`: Type it now. It is not shown or saved.<br>`stdin`: One line of standard input. |

## Environment variables

Set a variable before you start Modelshot. The application reads the same ones. [key list](#modelshot-key-list) says which key a run would use, and [paths](#modelshot-paths) shows your folders.

| Variable | Default | What it does |
| --- | --- | --- |
| `MODELSHOT_HOME` | The usual folder of your system | Where Modelshot keeps your snapshots, benchmarks and defaults. It needs a full path. |
| `MODELSHOT_MARKETPLACE` | The public marketplace | Another marketplace: a folder, an https address or an http address on this computer. |
| `ANTHROPIC_API_KEY` | The key you saved | Your key for Anthropic. A run takes it before a saved one. |
| `OPENAI_API_KEY` | The key you saved | Your key for OpenAI. A run takes it before a saved one. |
| `GEMINI_API_KEY` | The key you saved | Your key for Google Gemini. A run takes it before a saved one. |
| `OPENROUTER_API_KEY` | The key you saved | Your key for OpenRouter. A run takes it before a saved one. |

## Exit codes

A script can read from the exit code how a command ended. The reason goes to standard error.

| Exit code | What it means | For example |
| --- | --- | --- |
| `0` | The command did its work. | A snapshot is saved, also when some of its answers are missing. |
| `1` | The command failed, or a check that you asked for did not pass. | [compare](#modelshot-compare) with `--fail-on-regression` found a drop, or a run got no answer. |
| `2` | The command was not understood, and nothing was done. | An option is misspelled or missing. |
| `101` | Modelshot stopped by its own mistake. | Please report what you typed and what you saw. |
| `130` | You stopped a run with Ctrl+C. | The answers that arrived are saved, and the message says how to go on. |
