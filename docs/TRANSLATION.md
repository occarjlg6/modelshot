# Languages of the interface

The desktop application speaks English, Spanish, French, German, Portuguese and Italian. English is the source. The others follow it. Spanish is that of Spain and Portuguese that of Brazil.

The command line, exported data, file names, logs and error messages on the command line stay in English. Scripts read them, and a snapshot has to mean the same on every computer.

## What never changes with the language

- **What a model receives.** Prompts, system prompts, answer sheets and the line `The answer is:` are the same in every language. Another wording would measure something else.
- **What a snapshot holds.** Its notes, statuses, grades and digests are in English.
- **What a person wrote.** Benchmarks, reviews, names and profiles stay as they are.

The crates that ask models, grade answers and write files do not depend on `modelshot-lang`, so they cannot know the language. A test keeps it that way.

## Mark a text

English stays in the code and is the key of its translations.

```rust
use modelshot_lang::{plural, t};

t!("New snapshot")
t!("Open {name}", name = model)
plural!(count, "1 run is left.", "{n} runs are left.")
t!("Open" as verb)
```

- One sentence is one text. Do not join pieces, because the order of words changes from one language to the next.
- Do not build a plural with an `s`. Use `plural!`.
- Give every part in braces a name that a translator understands, such as `{model}`. The compiler checks that each one has a value.
- Add `as verb`, `as noun` or the like when one English word needs two translations. The translation is then at `Open|verb`.
- Use `percent`, `decimal` and `whole` for figures that are read. A number that a person types or that a provider receives keeps its period.
- A table that is made before there is a language holds `mark!("…")` and passes it to `say` when it is drawn.

A message of another crate goes through `say` when it is shown. If a part of it changes, it needs a line in `crates/modelshot-lang/texts/messages.txt`.

## Translate it

The translations are in `crates/modelshot-lang/texts/`, one file for each language, sorted by the English text.

```json
{
  "New snapshot": "Nueva instantánea",
  "{n} runs are left.": {
    "one": "Queda 1 ejecución.",
    "other": "Quedan {n} ejecuciones."
  }
}
```

1. Run `cargo run -p modelshot-lang --example texts`. It lists what each language lacks, with its place in the code, and removes what the application no longer says.
2. Look at the text on its screen before you translate it. Use the words of the [glossary](glossary/README.md).
3. Run `cargo test -p modelshot-lang`. It checks that nothing is missing, that values and names survive and that a sentence ends as it does in English.
4. Run `cargo test -p modelshot-desktop`. It paints every screen in every language and finds text that does not fit or was not marked.

A text without a translation is shown in English. When the English changes, its old translation is no longer used, so an outdated sentence about money or permission cannot remain on the screen. Sentences that authorize a run or a payment need a second reader.

## Add a language

Add it to `Language` in `crates/modelshot-lang/src/lib.rs`, with its code, its own name, its file and the way it writes numbers and plurals. A language with more than two plural forms, or one that Inter has no letters for, needs more than that.
