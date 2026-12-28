# Languages of the interface

The desktop application speaks English, Spanish, French, German, Portuguese and Italian. English is the source. The others follow it. Spanish is that of Spain and Portuguese that of Brazil.

English is also the default. The application never takes the language of the system. A person chooses another one on the start page or in the settings, and it is kept with the other settings of the interface.

![The same result in English, Spanish, French, German, Portuguese and Italian](images/languages.png)

The command line, exported data, file names, logs and error messages on the command line stay in English. Scripts read them, and a saved check has to mean the same on every computer. They also keep the older words snapshot, baseline, recheck and benchmark. The app says check, earlier check, check again and question set. `texts/en.json` holds the messages of the other crates that the app words differently in English.

## What never changes with the language

- **What a model receives.** Prompts, system prompts, answer sheets and the line `The answer is:` are the same in every language. Another wording would measure something else.
- **What a snapshot holds.** Its notes, statuses, grades and digests are in English.
- **What a person wrote.** Benchmarks, reviews, names and profiles stay as they are.
- **What the editor puts into a benchmark file.** The credits that it suggests, such as `Local author`, are in English in its fields, because the file keeps them. Other screens show them translated.

The crates that ask models, grade answers and write files do not depend on `modelshot-lang`, so they cannot know the language. A test keeps it that way.

## Mark a text

English stays in the code and is the key of its translations.

```rust
use modelshot_lang::{plural, t};

t!("New check")
t!("Open {name}", name = model)
plural!(count, "1 question", "{n} questions")
t!("Open" as verb)
```

- One sentence is one text. Do not join pieces, because the order of words changes from one language to the next.
- Do not build a plural with an `s`. Use `plural!`.
- Give every part in braces a name that a translator understands, such as `{model}`. The compiler checks that each one has a value.
- Add `as verb`, `as noun` or the like when one English word needs two translations. The translation is then at `Open|verb`.
- The count of `plural!` is always `{n}`, and it is written with the separators of the language.
- Use `percent`, `decimal`, `figure` and `whole` for figures that a person reads, also in a field. Read what a person typed through `typed`, which takes a comma and a period. A number that a provider receives or that a file holds has a period.
- A table that is made before there is a language holds `mark!("…")` and passes it to `say` when it is drawn.
- Write `same!("…")` for a name, an address or a word that is the same in every language, or that is sent or saved. It says that nobody forgot the text.

A message of another crate goes through `say` when it is shown. It needs a line in `crates/modelshot-lang/texts/messages.txt`, with a name in braces for each part that changes. A `{detail}` is translated as well when it is itself a message. A test finds the errors that are missing there.

A name that both the program and a person can give, such as a skill, goes through `name`. It translates only a text that is known as a whole.

## Translate it

The translations are in `crates/modelshot-lang/texts/`, one file for each language, sorted by the English text.

```json
{
  "New check": "Nueva comprobación",
  "{n} questions": {
    "one": "1 pregunta",
    "other": "{n} preguntas"
  }
}
```

1. Run `cargo run -p modelshot-lang --example texts`. It lists what each language lacks, with its place in the code, and removes what the application no longer says.
2. Look at the text on its screen before you translate it. Use the words of the [glossary](glossary/README.md).
3. Run `cargo test -p modelshot-lang`. It checks that nothing is missing, that values and names survive and that a sentence ends as it does in English.
4. Run `cargo test -p modelshot-desktop`. It paints every screen in every language and finds text that is cut, covered or still in English.

To look at the screens, let a test paint them. It writes one picture for each of about 180 screens, at twice their size. The language, a part of the name of a screen and the size of the window can be chosen:

```sh
MODELSHOT_PAINT=/tmp/screens MODELSHOT_LANGUAGE=de MODELSHOT_SCREEN=results MODELSHOT_SIZE=940x640 \
  cargo test -p modelshot-desktop paint_every_screen -- --ignored
```

A text without a translation is shown in English. When the English changes, its old translation is no longer used, so an outdated sentence about money or permission cannot remain on the screen. Sentences that authorize a run or a payment need a second reader.

## Translate the manual

`docs/MANUAL.md` is the original. Its translations are `docs/manual/es.md`, `fr.md`, `de.md`, `pt.md` and `it.md`, with the same sections in the same order. The application shows the one of its language, and the sign beside a control opens it at the same section.

- Links keep their English address, such as `[Volver a comprobar](#check-again)`, in all languages.
- A bold word is a word of the screen. It has to be exactly what the application shows in that language.
- Commands, options, file names and the messages of the command line stay in English, because the program says them in English.

After a change of the English manual:

1. Run `cargo test -p modelshot-guide`. It names the sections whose English has changed since they were translated, and the parts that a translation lacks.
2. Translate them in the five files.
3. Run `cargo run -p modelshot-guide --example follows`. It notes in `docs/manual/follows.txt` that the translations follow the English of now. Do this only when they do.
4. Run `cargo test -p modelshot-desktop the_manual_names`. It compares the bold words with the screen.

## Add a language

Add it to `Language` in `crates/modelshot-lang/src/lib.rs`, with its code, its own name, its file and the way it writes numbers and plurals. The tests name what else it needs. A language with more than two plural forms, or one that Inter has no letters for, needs more than that.
