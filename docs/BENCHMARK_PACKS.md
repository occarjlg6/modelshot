# Create, share and replay benchmarks

## Desktop library

1. Open **Benchmarks → New collection**. Enter a short name and version. Open **Credits and reuse terms** to identify the author, source and permissions. Add one or more problems. Fill in the prompt, private reference, explanation, category, skill, level and grading rule. For a written answer, specify each review criterion. Fixed collections run every selected problem in order on Replay. Fresh is unavailable.
2. Alternatively choose **New rotating collection**. Prepare at least three equivalent variants per family. Review the difficulty yourself. Each snapshot uses one fixed Replay variant and one Fresh variant per family. A small pool may repeat across a longer history.
3. Use the checkbox beside each problem, **Select all**, **Clear selection** and **Move up** to select a single problem, a subset or the entire set. Choose **Validate and preview**. Review all references and any redistribution conditions. **Add to library** saves a local immutable copy in `benchmarks/`. **Share a copy → Export pack…** saves the selected data to a new file. Deliver it separately by a channel you choose.
4. On another machine use **Import pack…** to validate and inspect it offline. Use **Edit or select subset** to derive a collection, update its version and credit any sources. A modified hash identifies a separate collection. Choose **Use in new snapshot** and review the outgoing prompts. Choose your own provider and permissions. Start with **Simulation** and **All correct** to check the workflow without spending money.
5. The bundled [BBEH selection](../examples/BBEH.md) exercises 30 fixed tasks. Its results describe this sample only. See the [reproduction script](../examples/build_bbeh.py) and separate upstream terms.

Saving a pack includes its solutions. Keep test secrets and restricted content private. The application cannot determine whether you have redistribution rights. A newly authored collection defaults to private. Opening files does not run generators, contact providers or start a capture. Community files contain no account, permission, endpoint, model response or history fields. Review text for secrets before sharing.

## Marketplace

**Marketplace** lists benchmarks that other people share, with a description and the first question of each. Downloads are verified and saved in the same library. See the [marketplace guide](MARKETPLACE.md).

## Community format

A `.modelshot-pack` is bounded UTF-8 JSON. Its optional schema 1 `manifest` adds a fixed/rotating switch, author, source, license, selection description, optional unsigned sampling seed, stable unique IDs aligned with the families, and lowercase SHA-256. Hash the compact UTF-8 Serde JSON array `[name,version,families,[schema,fixed,author,source,license,selection,seed,ids]]` in declaration order. The IDs and order are authoritative even if a seed is unknown. A digest detects content changes. It cannot certify authorship, safety or quality. Fixed families have exactly one variant. Only manifest packs can opt into `bbeh_v1`. Its reference rules are documented in the [pilot notes](../examples/BBEH.md).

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
- The replay choice stays fixed. Fresh choices exclude the replay prompt and the previous run's fresh prompts. A small pack will repeat older variants. Inspect overlap warnings and use larger, independently validated pools for substantive work.

The loader rejects malformed packs before inference. A mock capture proves that a pack is mechanically usable. A profile that returns the key by construction supplies no evidence about the validity of that key.
