# The .modelshot format

Each snapshot is one UTF-8 JSON document with `sha256` and `run` fields. No external files, SQLite database, key, model or network are needed for verification. The content ID is a lowercase SHA-256 digest of the compact **typed run**. Indentation and input key ordering are irrelevant after a successful typed decode. The digest includes the timestamp. Equal benchmark instances can produce different snapshot IDs.

A valid digest establishes internal consistency with the supplied content. Anyone can edit data and recompute a digest. It does not authenticate the author, model, date, charge or execution backend.

## Schema 2

The CLI's `demo` and `snapshot` commands and the desktop capture workflow write version 2. A document is bounded to 64 MiB. The Rust types in `crates/modelshot-core/src/study/` and `crates/modelshot-bench/src/` are the authoritative field definitions. The writer emits the following run fields in order.

| Field | Meaning |
| --- | --- |
| `schema_version`, `app_version` | Integer 2 and the application version that created the record |
| `created_ms`, `parent_id` | Unix time in milliseconds and an optional 64-character parent ID. Recovery retains the checkpoint start time |
| `kind` | Baseline, recheck, review, failed judgment, regrade or recovery |
| `simulated` | True for a mock candidate. A separately requested AI judge can still involve a real call |
| `model` | Provider and requested ID, subject, optional loopback origin, system prompt, sampling parameters, token cap, reasoning effort, tool status, timeout, retries and request or post-call limits |
| `plan` | Generator ID, settings including an optional full pack, replay and fresh seeds, repetitions, ordered tasks |
| `grader` | Version of the original deterministic grading rules |
| `observations` | One row per task and attempt, in task-major order. Attempt indices start at one |

Ordinary plans use the `modelshot/3` generator. Snapshots from previews of 0.3.0 can name `modelshot/2`, whose `inventory-flow` questions do not say that the reply has only the number, and those from before name `modelshot/1`. The optional multi-file extension has ID `modelshot/3+repository/1`. Its `repository` setting is omitted when false to preserve earlier content IDs.

Each task has a slot ID, track, category, skill, difficulty, exact prompt, reference, rationale and tagged rubric. The same fresh slot ID in two runs does **not** identify an identical challenge. Match replay content before pairing. Seeds are unsigned 64-bit integers. Use an integer-preserving parser. The HTML renderer writes integers beyond JavaScript’s safe range as decimal strings, so even large execution seeds survive a browser round trip. The original snapshots and JSON execution records retain their integer values.

Each observation stores the slot ID, attempt number, normalized response, optional execution, original grade, chronological reviews and any failed judgments. Empty optional extensions such as `failed_judgments` are omitted to preserve older content IDs.

- `response.raw` preserves the returned answer text, not an entire HTTP exchange. Authentication headers and private reasoning are excluded. The response retains completion status, request ID, reported model identity, finish information, retries, latency and available usage. For Ollama it can hold `local_digest` and `quantization`, how the weights with that digest are compressed, in up to 32 letters, digits, `_`, `-` and `.`. The second is omitted when unknown, to preserve older content IDs. Unknown fields in a provider's response are never guessed. The raw answer limit is 32 KiB. Oversized responses are invalid and cannot be scored.
- `usage.charge` records a decimal USD string, the provider field used as evidence and any available linked-account flag. `null` amount evidence differs from an explicitly reported `"0"`. See [accounting](PROVIDERS.md).
- `execution` stores backend ID, execution status, diagnostics, stdout, elapsed time, probe seed and cases with inputs, oracle outputs and tested properties. `stdout` and `diagnostics` hold up to 16 KiB each. When a text was longer, the diagnostics begin with a sentence that says so. A second optional batch stores reductions and diagnostics. Missing or disabled execution leaves explicit evidence. The verifier regenerates cases and grades the saved output without invoking a compiler.
- `original` has a method, criteria and an optional unscored reason. Each criterion has a name, expected and actual excerpts, awarded points, maximum points and explanation. Values over 512 bytes use an excerpt. Full answers and references stay in their source fields.
- A review contains a reviewer, timestamp, verdict with explained marks and optionally the judge settings, exact prompt and response. `failed_judgments` cannot override the last valid grade. The [methodology](METHODOLOGY.md) defines effective grade selection.

Version 0.2.1 adds three response statuses. `not_sent` records work omitted after dispatch was halted. `credential_blocked` records a discarded reply without keeping the offending text. `unknown_finish` preserves the answer when the compatible local server does not establish completion. All three are ungraded. A stored Rust backend suffix `single-fence/1` identifies fenced program extraction. Regrading trusts only the saved execution evidence and never recompiles.

Failed judge records may include `accept_fence: true` to identify the verdict parser used. Absent or false preserves the old raw-JSON contract. The serializer omits the default. Old schema 2 checksums and grades remain verifiable, including earlier packs that used inconsistent field names. Older clients may reject files using new fields or statuses. Use a current reader for those files. The format-only annotation and coverage counts are derived when viewing the record.

The reader checks size, schema, supported generator and grader versions, typed content ID, subject and model settings, regenerated plan, row order, status constraints, evaluation cases, deterministic grades, rubric marks and AI judge evidence. A child remains independently readable without its parent. A parent ID alone cannot establish that the referenced file exists. Aggregate statistics are derived so they cannot silently disagree with the individual grades.

## Independent verification

```sh
modelshot verify latest.modelshot
modelshot inspect latest.modelshot --task replay-001
modelshot regrade latest.modelshot --offline --out new-grade.modelshot
```

An independent Rust verifier can decode the typed run, serialize it with `serde_json::to_writer` in declaration order without pretty-printing, hash those bytes with SHA-256 and compare them to the enclosing ID. Decimal USD is serialized as a string. Float round-tripping matters for sampling controls. The format does not claim general-purpose canonical JSON.

A newer version can add a grading rule, a provider or a field that an older one cannot decode. The older one then hashes the text of `run` without the spaces between its parts. If that is the enclosing ID, the file is as it was saved, and the message is that a newer version wrote it. Otherwise the file counts as damaged.

For the two synthetic files from the [user guide](USAGE.md#first-captures), a [standalone checker](../examples/check_pair.py) uses the Python 3.11+ standard library.

```sh
python3 examples/check_pair.py baseline.modelshot latest.modelshot
```

It checks both original writer content IDs, the parent link, replay identity and fresh group matching. It computes exact and typed JSON points from the recorded references, checks each awarded mark, averages task fractions within each track, and recomputes the two-sided paired full-credit test using integer arithmetic. For seeds 42 and 43 with the standard preset it checks 180 marks and finds nine scripted losses, no gains and an exact p value of 0.00390625. It accepts a direct mock recheck with one completed, unreviewed attempt per task, a built-in generator (`modelshot/1` or `modelshot/2`) and those two rubrics only. It stops on unsupported evidence. Use the Rust verifier for full schema checks, regenerated references and other run types.

To check completed exact-answer rows of a schema 2 file using only Python 3, run the following against an unmodified CLI output. This example tests a subset of assertions. It does not validate item generation, the full schema or provenance.

```python
import json
from pathlib import Path

run = json.loads(Path("latest.modelshot").read_text(encoding="utf-8"))["run"]
tasks = {t["id"]: t for t in run["plan"]["tasks"]}
for row in run["observations"]:
    task = tasks[row["id"]]
    if task["rubric"]["type"] == "exact" and row["response"]["status"] == "complete":
        expected = int(row["response"]["raw"] == task["reference"])
        criterion, = row["original"]["criteria"]
        assert criterion["awarded"] == expected and criterion["maximum"] == 1
        print(row["id"], row["attempt"], expected)
```

## Schema 1 compatibility

`modelshot demo --legacy` writes a legacy three-question simulation up to 1 MiB per file. The run holds `schema_version`, `app_version`, `created_unix_ns` (unsigned 128-bit), `parent_id`, `simulated`, `provider`, `model`, `seed`, `generator`, `grader` and `evaluations`. Only `demo-v1`, `deterministic/exact-v1` and the mock profiles `baseline` and `regressed` are supported. Each evaluation holds the generated challenge, raw response and checked exact grade.

On an unmodified writer output in its original field order the demo hash and points are independently checkable as follows.

```python
import hashlib, json
from pathlib import Path

doc = json.loads(Path("pair/latest.modelshot").read_text(encoding="utf-8"))
run = doc["run"]
payload = json.dumps(run, separators=(",", ":"), ensure_ascii=False).encode()
assert hashlib.sha256(payload).hexdigest() == doc["sha256"]
for item in run["evaluations"]:
    assert item["score"]["awarded"] == int(item["raw_response"] == item["challenge"]["expected"])
```

Loading a legacy file already verifies its scores. It can be inspected, compared with a compatible demo and exported. Creating fresh data or silently inventing missing metadata during migration would invalidate its meaning. No cross-schema comparisons or automatic rewrites are performed.

## Other local artifacts

- A manual answer sheet is paired with `.private.json` containing plan and parent ID. Its plan digest prevents accidental substitution. Keep it private.
- A `.pending` file begins with a versioned header, followed by completed observation rows. Each line contains a 64-character SHA-256 chain value, a space, compact JSON and a newline. The digest input is the previous 32 raw digest bytes followed by the JSON bytes, starting from 32 zero bytes. Incomplete final lines are ignored, and any damaged complete row causes rejection. Truncation to an earlier complete prefix remains possible. Recovery creates a separate validated record. A repeat with the default destination may reuse the same verified result. Desktop recovery then archives the original checkpoint under `recovered/`. CLI recovery preserves the source beside the destination it protected.
- HTML and JSON exports are review views. Redacted exports retain aggregate groups, response counts, statuses, generic comparison warnings and the names of what changed between two runs, such as `the system prompt`. They omit the values of a change, answers, IDs, timestamps, model and provider data, private category names, charges, judge details and history. This makes independent regrading impossible. Aggregates may still be sensitive. Preserve the original.
- Preferences and SQLite are described in the [user guide](USAGE.md#local-storage). Neither belongs inside a portable snapshot.

## Evolution

Keep historical parsers, generator versions and grade semantics when changing a contract. Pin representative digests in tests. Unknown versions fail closed. Add a migration only when there is a faithful mapping. It must create a new record with explicit lineage and preserve the original bytes. There is no general migration command or signature scheme.

## 0.3.0 additions

Schema 2 retains the old generator strings and omits absent manifests. Current built-ins use `modelshot/3` and `modelshot/3+repository/1`. Recheck always regenerates with the stored version. A [community manifest](BENCHMARK_PACKS.md#community-format) selects `community/1`. Fixed packs contain only Replay, with both generation seeds zero. Selection seeds are separate optional metadata. Even a single fixed problem is valid. The position in the manifest identifies the source problem behind each task slot. `bbeh_v1` is an explicit opt-in benchmark criterion. `short_v1`, which grades [short answers since then](DECISIONS.md#adr-061--read-the-final-answer-of-a-reply-and-do-not-guess), records one criterion with the name `Final answer`. Its `expected` is the reference and its `actual` is what was read from the reply, or `<missing>`. Historical exact and JSON field grading are unchanged. Older clients may reject the new generator or rubric.
