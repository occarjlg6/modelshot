# Write and share question sets

A question set is a list of questions with their right answers, saved under a name. The terminal and the files call it a benchmark or a pack. For a first check you do not need one: type the questions in the [second step of a check](MANUAL.md#your-questions), and Modelshot saves them as a set.

## Desktop library

1. Open **Menu → Question sets → New question set**. The first page asks how most answers are graded:
   - **Short answers.** A word, a number or a letter, graded automatically. Modelshot reads the final answer of the reply, as in “The answer is: 42”, also in bold or LaTeX. Capital letters, a final dot and the format of a number do not matter. Accents and extra words do. A unit that the question names can be left out, and an option can be given by its letter or its text.
   - **Written answers.** You write the criteria, and you or a judge model score each reply afterwards.
   - **JSON answers.** Every field is graded automatically.

   You can also edit an example or import questions from a spreadsheet.

   ![The first page of a new question set asks how answers are graded and offers five ways to begin](images/new-benchmark.png)

2. Write the questions. Only a name, each question and its answer, or its criteria, are required. **Test an answer** shows what a reply would score. **Save question set** lists what is missing, and **Go to problem** goes to each gap. **Undo** brings back questions that were removed. The name can have spaces and accents, and the page shows the shorter name under which the lists show it.

   ![A question set being written, with its name, the first question, the grading method, the correct answer and a field to test an answer](images/editor.png)

3. **More options** holds the version, the credits and license, and **Write several versions of each question**. With several versions, a check repeats one and also asks another one, which Fresh reports. Prepare at least three equally hard versions of every question. A small number may repeat across a longer history. Without this option a question set has Replay only. Each question has its own options for topic, skill, difficulty and grading.
4. Saving writes an immutable copy to `benchmarks/`. **Edit** starts a new version and leaves the earlier one. Its checkboxes take only some of the questions. **Use in a new check** starts a check with these questions. Its second step can also choose another set of your library. Start with **Simulation** and **All correct** to try the workflow without spending money.
5. **Share a copy → Export question set…** saves one file. Deliver it by a channel you choose. On another computer, **Import question set…** or dropping the file on the window (not in a Wayland session) checks it offline and shows every question before anything is added. A changed copy has another digest and counts as another question set.

### Import from a spreadsheet

Copy two columns, the question and its correct answer, and paste them, or save the sheet as CSV and import that file. A third column can say why the answer is right. Tabs, semicolons and commas separate the columns. A cell in double quotes can hold any of them and more than one line. A first line with words such as Question and Answer says which column is which, and is left out itself. A first column that only numbers the questions is left out too, and the page and the terminal say so. The page shows what it understood before you add it, and names the first line that lacks a question or an answer. Leaving the page without adding them keeps your text, and the question set is not saved until you add or discard it. It reads UTF-8, UTF-16 and Windows-1252 files of up to 1 MiB. A question set holds up to 50 questions.

### Write one in a terminal

The editor of the window has its counterpart in a sheet, a `.json` file with one entry per question that you fill in with your own editor. The same rules check both, and the terminal names the line of everything that is missing.

```sh
modelshot benchmark new --rule short --out quiz.json
modelshot benchmark check quiz.json
modelshot benchmark try quiz.json --question 1 --answer "The answer is: 3"
modelshot benchmark save quiz.json
modelshot benchmark new --from questions.csv --name Quiz --rule short
modelshot benchmark edit Quiz --out quiz-2.json
modelshot benchmark list
modelshot snapshot --pack Quiz --model mock:perfect
```

`--from` reads the same files as **Choose a CSV file…**, and `--from -` reads what you paste. `edit` writes a sheet of a saved benchmark and keeps the IDs of its questions, so the next version can be compared question by question. A saved version never changes. `modelshot benchmark export Quiz --out quiz.modelshot-pack` writes the file to share, and `modelshot benchmark add FILE` takes one from somebody else.

### Public example and private data

The bundled [BIG-Bench Extra Hard selection](../examples/BBEH.md) exercises 30 fixed tasks. Its results describe this sample only. See the [reproduction script](../examples/build_bbeh.py) and separate upstream terms.

Saving a pack includes its solutions. Keep test secrets and restricted content private. The application cannot determine whether you have redistribution rights. A new question set defaults to private. Opening files does not run generators, contact providers or start a check. Community files contain no account, permission, endpoint, model response or history fields. Review text for secrets before sharing.

## Marketplace

**Menu → Marketplace** lists question sets that other people share, with a description and the first question of each. Downloads are verified and saved in the same library. See the [marketplace guide](MARKETPLACE.md).

## Community format

A `.modelshot-pack` is bounded UTF-8 JSON. Its optional schema 1 `manifest` adds a fixed/rotating switch, author, source, license, selection description, optional unsigned sampling seed, stable unique IDs aligned with the families, and lowercase SHA-256. Hash the compact UTF-8 Serde JSON array `[name,version,families,[schema,fixed,author,source,license,selection,seed,ids]]` in declaration order. The IDs and order are authoritative even if a seed is unknown. A digest detects content changes. It cannot certify authorship, safety or quality. Fixed families have exactly one variant. `short_v1` grades the final answer of a reply, as [the manual](MANUAL.md#grading-method) describes. A pack is refused when no reply could match one of its short answers, and for a reference such as `1,234`, which can mean two numbers. `bbeh_v1` is the older rule for short answers. Only manifest packs can use it, and its reference rules are documented in the [pilot notes](../examples/BBEH.md).

## Legacy private packs

A pack is a UTF-8 JSON file containing families of alternative prompts. The file is read as data. Modelshot never imports a module, spawns a generator supplied by a pack or runs code from one. The complete pack is embedded in the resulting private snapshot for replay.

## Try the routing benchmark

```sh
modelshot snapshot --pack examples/dispatch.json --model mock:perfect --seed 19 --out routes.modelshot
modelshot recheck routes.modelshot --model mock:regressed --fresh-seed 20 --out routes-next.modelshot
modelshot compare routes.modelshot routes-next.modelshot
```

The [dispatch pack](../examples/dispatch.json) evaluates the fastest open route. Closures, a conditional rush-hour penalty and a permit exception change which route wins. Inspect [the Rust authoring example](../crates/modelshot-bench/examples/dispatch.rs). It constructs the facts, solves each case, then renders prompts, references and rationales. From the repository root, produce a new copy with `cargo run --frozen -q -p modelshot-bench --example dispatch > my-pack.json`. Only run authoring tools you trust. To keep a generator private, generate the pack locally outside Modelshot and supply only the JSON file to the evaluator.

## Rotating pack contract

| Field | Constraints |
| --- | --- |
| `name` and `version` | Labels of 1–64 ASCII letters, digits, hyphens, underscores or periods |
| `families` | 1–50 groups. Each contributes one replay and one fresh task |
| `category` and `skill` | Same label rules. Families sharing a label pair and difficulty may be pooled |
| `difficulty` | 1, 2 or 3. Use a common design difficulty within each family |
| `rubric` | `{"type":"exact"}`, `{"type":"json_fields"}` or `{"type":"written","criteria":[...]}` |
| `variants` | 3–128 alternatives per family. Prompts must be distinct across the pack after trimming |
| `prompt` | Nonblank public text up to 96 KiB |
| `reference` | Nonblank string up to 8,192 bytes, including serialized JSON when applicable |
| `rationale` | Nonblank explanation up to 4,096 bytes |

Input files are limited to 4 MiB. Unknown fields and executable rubrics fail validation. A JSON reference must describe one object with 1–12 labeled fields. Duplicate top-level names are rejected. For a new JSON-fields family every variant must use exactly the same top-level keys, regardless of order. Create a separate family for a different answer shape. The historical reader preserves the earlier pack contract for existing evidence. A written rubric requires 1–12 nonempty rules of at most 1,024 bytes each. A model sees only the prompt and any operator-provided system text. Keep references, seeds and unpublished variants out of prompts.

## Designing defensible variants

- Spell out ties, units, rounding, authorization precedence, ambiguous inputs and the exact output shape. Reject contradictions and multiple acceptable answers unless the rubric handles them.
- Use an independent solver or reviewer. The loader can check structure and duplicates, but cannot verify that a free-form problem has one true answer.
- Vary constraints and decision rules. Avoid superficial substitutions. Label variants with comparable difficulty and document the calibration population before treating those levels as validated.
- Keep a version immutable. Increment it for any change to task meaning, prompt, reference or rubric. Start a new series after changing a pack.
- The replay choice stays fixed. Fresh choices exclude the replay prompt and the fresh prompts of the snapshot that is repeated. A small pack will repeat older variants. Inspect overlap warnings and use larger, independently validated pools for substantive work.

The loader rejects malformed packs before inference. A mock capture proves that a pack is mechanically usable. A profile that returns the key by construction supplies no evidence about the validity of that key.
