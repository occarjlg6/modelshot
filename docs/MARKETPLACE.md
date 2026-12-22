# Benchmark marketplace

The marketplace is a public list of benchmarks that people share. Open **Marketplace** in the desktop sidebar to look for one, see what it tests and add it to your library. The command line offers the same with `modelshot marketplace`.

## Find and download a benchmark

1. Open **Marketplace** or press Ctrl+4 (⌘4). Search by any word, or filter by language and topic. The search ignores accents.
2. Choose a benchmark. The page shows how many questions it has, their level and language, how answers are graded, the author, the reuse terms and the first question.
3. **Read all questions** opens every question and answer without keeping anything. **Download** verifies the file and adds it to your library.
4. **Use in new snapshot** puts it in the form. It never chooses a model, gives a permission or sends a request to a provider.

```sh
modelshot marketplace list --search sql
modelshot marketplace show read-sql
modelshot marketplace get read-sql
```

`get` adds the benchmark to the same library as the desktop. Use `--out FILE` to write a separate copy. `--version` selects an earlier version.

## What is sent and what is kept

Modelshot reads the list when you open the page, at most once a day, and when you press **Refresh**. It reads one file when you download or read a benchmark. Both are plain downloads from GitHub, which sees your network address like any website. The requests carry no account, identifier, program version, snapshot, benchmark or key. Nothing is read before you open the page.

The last list is kept in `marketplace/index.json` inside your data folder, so it stays readable without a connection. Delete that folder at any time.

Set `MODELSHOT_MARKETPLACE` to use another list, for example one that a team keeps to itself. It accepts an `https` address or a folder. The commands accept the same in `--from`.

## What is verified

Each entry of the list has the SHA-256 of its file. A download is refused when the file differs from it, exceeds 4 MiB, fails the checks of an imported pack, or does not match its own description. Titles, summaries and author names cannot contain control characters or marks that reverse the reading order.

A benchmark contains questions, answers and grading rules. It cannot contain a program. The checks do not tell whether an answer is right, a question is fair or an author owns the text. Read the questions before you rely on a score. Text in a benchmark is sent to the model you choose.

## The starter benchmarks

Eight original benchmarks and the unofficial BBEH subset are in [`catalog/listings`](../catalog/listings). The scripts in [`catalog/authoring`](../catalog/authoring) write the original ones and compute or check their answers. A second solver answered every question without seeing the references and found no difference. The level of each question is the judgment of its author and has not been calibrated with models.

| Name | Questions | Language |
| --- | --- | --- |
| `comprension-lectora` | 16 | Spanish |
| `dates-and-calendars` | 21 | English |
| `follow-the-format` | 18 | English |
| `problemas-cotidianos` | 20 | Spanish |
| `read-python` | 19 | English |
| `read-sql` | 18 | English |
| `seating-and-schedules` | 18 | English |
| `text-to-json` | 15 | English |
| `BBEH-Modelshot-30` | 30 | English |

## Keep a marketplace folder

A marketplace is a folder with `index.json` and `listings/NAME@VERSION.json`. Any static web server can publish it. A listing holds one benchmark pack with a title, a summary, a language, up to five topics and reuse terms.

```sh
modelshot marketplace prepare my-pack.modelshot-pack \
  --title "Dates and calendars" \
  --summary "Counts days, finds weekdays and compares time zones." \
  --author "Your name" --topics "dates, planning" --out dates.json
modelshot marketplace accept dates.json --catalog catalog
modelshot marketplace index --catalog catalog --check
```

`prepare` writes the author and the terms into the pack. It refuses text that looks like an API key and points out email addresses and personal paths. `accept` checks the file again, adds it and updates the list. It refuses a version that is already published, a name that belongs to another author and a copy under another name. `index` writes the list again from the files. With `--check` it changes nothing and fails when a file or the list does not match.

To remove a benchmark, delete its file and run `index`. Copies that people have already downloaded stay with them.
