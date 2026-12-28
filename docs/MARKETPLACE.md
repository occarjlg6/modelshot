# Marketplace

The marketplace is a public list of question sets that people share, at `api.modelshot.dev`. Open **Menu → Marketplace** in the desktop app to look for one, see what it tests and add it to your library. The command line offers the same with `modelshot marketplace`, and calls a question set a benchmark. [One table](#the-same-in-the-app-and-in-the-terminal) lists both ways side by side.

## Find and download a question set

1. Open **Marketplace** or press Ctrl+5 (⌘5). Search by any word, or filter by language and topic. The search ignores accents.
2. Choose a question set. The page shows the author, the dates, how many questions it has, their level and language, how answers are graded, the license and a sample question. In a marketplace with accounts it also shows the downloads of the last 30 days and the ratings.
3. **View all questions** opens every question and answer without keeping anything. **Download** verifies the file and adds it to your library.
4. **Use in a new check** starts a check with it. It never chooses a model, gives a permission or sends a request to a provider.

```sh
modelshot marketplace list --search sql
modelshot marketplace show read-sql
modelshot marketplace get read-sql
```

`get` adds the question set to the same library as the desktop. Use `--out FILE` to write a separate copy. When your library has another one with the same name and version, `get` saves nothing until you add `--out FILE` or `--keep-both`. With both in the library, only the path of a file says which one you mean, and `benchmark list` shows it. `show` lists the versions on offer and `--version` selects one of them. It names an earlier author or earlier terms when the file has them. `show NAME --questions` prints the credits of the file and every question and answer, without keeping anything. `list --sort downloads` and `list --sort rating` change the order, which is otherwise the newest first.

## What is sent and what is kept

The desktop reads the list when you open the page and the last one is a day old, and when you press **Refresh**. It reads one file when you download or read a question set. Nothing is read before you open the page. In the terminal every `list`, `show` and `get` reads the list again. With `--offline`, `list` and `show` use the last one and contact nobody. All of them are plain downloads. They come from `api.modelshot.dev`, which sees your network address like any website and counts how often each question set is downloaded, but not by whom. The requests carry no account, identifier, program version, saved check, question set or key.

A request carries your session only for what needs it: your account page, publishing, rating, a report while you are signed in, and moderating. Opening a question set also reads its ratings, without your session. The first one you open while you are signed in reads your account too, to show your own rating. Your GitHub name and what you publish or write reach the server when you press the button that sends them. Checks, results and provider keys never do.

The desktop keeps the last list in the `marketplace` folder inside your data folder, so the page stays readable without a connection. Delete that folder at any time. This also signs you out on this computer.

Set `MODELSHOT_MARKETPLACE` to use another list, for example one that a team keeps to itself. It accepts an `https` address or a folder. The commands accept the same in `--from`.

## Take part with an account

The page has the buttons **Sign in** and **Publish a question set**, and each question set shows who published it, its downloads and its ratings. Reading and downloading never need an account. A folder or a static web server that a team keeps has no accounts, so these buttons do not appear there. The server is a separate program, and any other server that answers the same way can take its place.

### Sign in

1. Press **Sign in**. The program shows a short code.
2. **Copy the code and open GitHub** takes you to `https://github.com/login/device`. Enter the code there.
3. Go on only if GitHub names **Modelshot Marketplace** and you started the sign-in yourself. It asks for no permission, so the marketplace can only read your public profile.

In the terminal, `modelshot marketplace login` prints the code and waits. The desktop and the terminal share the session. It is kept in a private file in the `marketplace` folder inside your data folder and is sent only to the address that gave it. It ends after 90 days.

**Sign out** and `modelshot marketplace logout` delete it here even without a connection. If the marketplace does not answer, its own copy ends within those 90 days. `logout --everywhere` ends the sessions of all your computers and needs a connection.

### Publish

Press **Publish a question set**, choose one from your library and describe it. The page lists what stops it and what to look at. Text that looks like a key stops it, and so does a key that you entered in this session. Email addresses and personal paths are pointed out, and you decide. Everyone can read every question and answer once it is published. You choose the license, confirm that you may share the text and accept the terms of the marketplace.

Until a moderator has approved one of your question sets, everything you send waits, at most three versions at a time. Your account page shows the state, and the reason if one was refused. A published version never changes. To correct it, publish a higher version number, such as 1.1 after 1.0. You can withdraw a version, but the copies that others have downloaded stay with them.

```sh
modelshot marketplace prepare my-pack.modelshot-pack --title "Dates and calendars" \
  --summary "Counts days, finds weekdays and compares time zones." \
  --author "Your name" --topics "dates, planning" --out dates.json
modelshot marketplace publish dates.json
modelshot marketplace publish dates.json --accept-terms 2026-12-22
```

`prepare` writes nothing outside your computer. The first `publish` uploads nothing either. It names the page with the terms and their date. Add that date to say that you accept them and may share the file. When the terms change, the date changes and the command asks again. `--accept-remarks` publishes a file with the email addresses or paths that were pointed out.

If the pack names another author, `prepare` keeps that name beside yours and says so. It does the same with earlier terms, which still apply. `Private` and `Check original terms` allow nothing, so your terms take their place, and `prepare` reminds you of them. Add `--own-work` when it is your own work and the name is only an earlier one of yours. `--name` and `--version` publish it under another name or version than the pack has.

### Rate and report

Open a question set to give it one to five stars, with a comment if you like. Ratings are public together with your GitHub name. You cannot rate your own question sets. In the terminal, `rate` without `--text` keeps the comment you wrote before, and `--text ""` deletes it. The list shows a new rating within about ten minutes.

**Report a problem** goes to the moderators and also works without an account. If you are signed in, they see your GitHub name unless you send it without a name. The publisher never sees it. You can delete a report that carries your name, but not one without it, because nobody can tell that it is yours.

### Your account

The account page lists your question sets, ratings and reports, and the number of computers where you are signed in. You can take back single items there, sign out everywhere or delete the account. A withdrawn version that was public and a rating that a moderator hid stay in the lists. The privacy page of the marketplace says what else it keeps, and what remains after you delete the account.

### Moderate

Moderators also have a **Moderation** page with the question sets that wait and the open reports. In the terminal the same is under `modelshot marketplace moderate`.

- **Approve** publishes exactly the file that the moderator has read. In the terminal, `moderate read` prints the author, the source, the terms and every question, and then the digest that `moderate approve` needs. A question set whose title or questions are already public cannot be approved.
- **Hide** needs a written reason, and the author reads it. It hides one version, or every version when a question set cannot stay in any form, and closes the open reports about them. Modelshot cannot undo it: the question set comes back only as a new version that its publisher sends and a moderator approves.
- A moderator can also hide a rating, close the reports about a version and close an account. Closing an account hides what it published and rated, and closes the open reports about that. Nobody can close their own account there.

## The same in the app and in the terminal

Each command begins with `modelshot marketplace`. Add `--from ADDRESS` to use another marketplace, and `--help` to see every option.

| In the app | In the terminal |
| --- | --- |
| Open **Marketplace** and search | `list --search WORDS --language en` |
| Sort by downloads or rating | `list --sort recent-downloads`, `list --sort downloads`, `list --sort rating` |
| Choose a question set | `show NAME` |
| **View all questions** | `show NAME --questions` |
| **Download** | `get NAME` |
| **Sign in**, **Sign out** | `login`, `logout` |
| Sign out everywhere | `logout --everywhere` |
| Your account | `account` |
| **Publish a question set** | `prepare PACK …`, then `publish FILE --accept-terms DATE` |
| Withdraw a version | `withdraw NAME VERSION --yes` |
| Read the ratings | `ratings NAME` |
| Rate, delete your rating | `rate NAME --stars 4 --text "…"`, where the comment stays without `--text`, and `unrate NAME` |
| **Report a problem** | `report NAME --reason wrong --detail "…"`, with `--nameless` to leave out your name |
| Delete a report | `unreport NUMBER`, with the number that `account` shows |
| Delete the account | `delete-account --yes` |
| **Moderation** | `moderate list` |
| Read and approve | `moderate read NAME VERSION`, then `moderate approve NAME VERSION --sha256 DIGEST` |
| Hide a question set | `moderate hide NAME --version VERSION --note "…"`, or `--every-version` |
| Hide a rating | `moderate ratings NAME`, then `moderate hide-rating NAME --account NUMBER --note "…"` |
| Close the reports | `moderate close-reports NAME VERSION --report NUMBER` |
| Close an account | `moderate close-account NUMBER --yes` |

`withdraw`, `delete-account` and `moderate close-account` do nothing without `--yes`. They say first what would happen.

## Downloads and ratings

A marketplace with accounts adds `community` to each question set of its `index.json`:

| Field | What it holds |
| --- | --- |
| `publisher` | The GitHub account that published it |
| `downloads` | All downloads of all versions |
| `ratings`, `stars` | How many ratings there are, and the sum of their stars |
| `since` | The day of the first version, in UTC |
| `until` | The last day that `days` counts |
| `days` | The downloads of each day, the oldest first. The server sends at most 30 and none from before `since`. |

The last three can be missing. The app and the terminal then show only the total. `GET ratings/NAME` also gives `counts`, which is how many people gave one star, two stars and so on up to five.

- The bars of the list show the last 30 days. So does the number, except in the order **Most downloaded, all time**, where it counts all downloads. The bars of all rows have the same scale, in the app and in the terminal, so they can be compared.
- An average needs at least 5 ratings. With fewer, only the number of ratings is shown.
- The server counts downloads by question set and day. It does not store who downloaded. A download count is not a measure of quality.

## What is verified

Each entry of the list has the SHA-256 of its file. A download is refused when the file differs from it, exceeds 4 MiB, fails the checks of an imported pack, or does not match its own description. Titles, summaries and author names cannot contain control characters, invisible characters or marks that change the reading order.

A question set contains questions, answers and grading rules. It cannot contain a program. The checks do not tell whether an answer is right, a question is fair or an author owns the text. Read the questions before you rely on a score. Text in a question set is sent to the model you choose.

## The starter question sets

Eight original question sets and the unofficial BBEH subset are in [`catalog/listings`](../catalog/listings). The scripts in [`catalog/authoring`](../catalog/authoring) write the original ones and compute or check their answers. A second solver answered every question without seeing the references and found no difference. The level of each question is the judgment of its author and has not been calibrated with models. The original ones are under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), credited to Modelshot. The BBEH subset has [terms of its own](../examples/BBEH.md).

The six original question sets with short answers are at version 2. It has the questions and answers of version 1 and the grading method [**Short answer**](MANUAL.md#grading) in place of BBEH v1, which gives no credit to `**The answer is:** 42`. Two checks can be compared only if both used the same version, so version 1 stays available.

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

A marketplace is a folder with `index.json` and `listings/NAME@VERSION.json`. Any static web server can publish it. A listing holds one question set with a title, a summary, a language, up to five topics and a license. The [`catalog`](../catalog) folder of the source repository is one, with the original question sets of this project and the BBEH subset.

```sh
mkdir my-marketplace
modelshot marketplace prepare my-pack.modelshot-pack \
  --title "Dates and calendars" \
  --summary "Counts days, finds weekdays and compares time zones." \
  --author "Your name" --topics "dates, planning" --out dates.json
modelshot marketplace accept dates.json --catalog my-marketplace
modelshot marketplace index --catalog my-marketplace --check
modelshot marketplace list --from my-marketplace
```

`prepare` writes the author and the terms into the pack and keeps earlier ones beside them. They still apply, so it says what the file named before, and the list has them in `earlier_author` and `earlier_terms`. It refuses text that looks like an API key and points out email addresses and personal paths. `accept` checks the file again, adds it and updates the list. It refuses a version that is already published, a name that belongs to another author, a title that is taken and the same questions under another name. `index` writes the list again from the files and applies the same rules. It refuses a published file that has changed. With `--check` it changes nothing and fails when a file or the list does not match.

In a Git repository, add these lines to `.gitattributes`. Otherwise Windows can change the files and their digests.

```text
listings/*.json -text
index.json text eol=lf
```

To remove a question set, delete its file and run `index`. Copies that people have already downloaded stay with them, and Git keeps the file in its history. Private data or a key in a public repository also needs [its history rewritten](https://docs.github.com/en/authentication/keeping-your-account-and-data-secure/removing-sensitive-data-from-a-repository). Replace the key in any case.
