# Author a private benchmark pack

A pack is a UTF-8 JSON file containing families of alternative prompts. The file is read as data. Modelshot never imports a module, spawns a generator supplied by a pack or runs code from one. The complete pack is embedded in the resulting private snapshot for replay.

## Try the routing benchmark

```sh
modelshot snapshot --pack examples/dispatch.json --model mock:perfect --seed 19 --out routes.modelshot
modelshot recheck routes.modelshot --model mock:regressed --fresh-seed 20 --out routes-next.modelshot
modelshot compare routes.modelshot routes-next.modelshot
```

The [dispatch pack](../examples/dispatch.json) evaluates the fastest open route. Closures, a conditional rush-hour penalty and a permit exception change which route wins. Inspect [the Rust authoring example](../crates/modelshot-bench/examples/dispatch.rs). It constructs the facts, solves each case, then renders prompts, references and rationales. From the repository root, produce a new copy with `cargo run --frozen -q -p modelshot-bench --example dispatch > my-pack.json`. Only run authoring tools you trust. To keep a generator private, generate the pack locally outside Modelshot and supply only the JSON file to the evaluator.

## File contract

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
- The replay choice stays fixed. Fresh choices exclude the replay prompt and the previous run's fresh prompts. A small pack will repeat older variants. Inspect overlap warnings and use larger, independently validated pools for substantive work.

The loader rejects malformed packs before inference. A mock capture proves that a pack is mechanically usable. A profile that returns the key by construction supplies no evidence about the validity of that key.
