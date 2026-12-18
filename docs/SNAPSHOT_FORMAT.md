# The .modelshot format, schema 1

A snapshot is a single UTF-8 JSON document up to 1 MiB. The writer emits two top-level fields, `sha256` and `run`. One file contains all prompts, reference answers, responses and grading evidence required for offline review. The paired file is needed only for comparison.

## Fields in writer order

| Location | Value |
| --- | --- |
| `sha256` | Lowercase hexadecimal SHA-256 of the compact typed run. Also the snapshot ID. |
| `run.schema_version`, `app_version` | Integer 1 and a nonempty application version string |
| `created_unix_ns`, `parent_id` | Unsigned Unix timestamp in nanoseconds and either null for baseline or the baseline's 64-character ID for the second run |
| `simulated`, `provider`, `model` | `true`, `"mock"`, and either `"baseline"` or `"regressed"` |
| `seed`, `generator`, `grader` | Unsigned 64-bit integer, `"demo-v1"`, `"deterministic/exact-v1"` |
| `evaluations` | Exactly three records in order, `reasoning/order-3`, `reasoning/order-4`, `rust/checked-add` |
| Each evaluation | `challenge`, `raw_response` (unaltered string), `score` |
| Each challenge | Strings `id`, `prompt`, `expected`, `rationale` |
| Each score | Integer `awarded` (0 or 1), integer `maximum` (1), string `explanation` |

The Rust prompt embeds the trusted function, input and answer format. No execution logs or token estimates exist in v1. The CLI derives summaries from individual records. Use a parser that preserves integer precision for timestamps and seeds.

## Verification

The writer hashes `serde_json::to_vec(&run)` before wrapping the run. The reader parses the envelope into typed records, reconstructs the fixed field order, and checks that digest. File indentation and key order do not affect it. Unknown fields, unsupported versions, malformed records and inconsistent evidence fail loading. The reader regenerates the expected challenges from the recorded seed and recomputes the grade and explanation for each raw answer. It does not need the parent file or invoke the mock provider. A matching digest proves neither authorship nor model provenance.

For an independent check of an **unmodified writer output** in its original field order, run this Python 3 snippet from the root after creating a pair. Set the path to your run directory. This example checks the digest and point totals only. Use `modelshot inspect` for full format validation.

```python
import hashlib
import json
from pathlib import Path

path = Path("modelshot-runs/my-first-run/latest.modelshot")
doc = json.loads(path.read_text(encoding="utf-8"))
run = doc["run"]
payload = json.dumps(run, separators=(",", ":"), ensure_ascii=False).encode("utf-8")
assert hashlib.sha256(payload).hexdigest() == doc["sha256"]
for item in run["evaluations"]:
    points = int(item["raw_response"] == item["challenge"]["expected"])
    assert item["score"]["awarded"] == points
    assert item["score"]["maximum"] == 1
    print(item["challenge"]["id"], points)
```

## Evolution

The original v1 generator, prompts, explanations and grading semantics must remain available for validation. A fixed digest test guards against accidental drift. Retain the old reader when adding a schema. If migration becomes necessary, write a new file, preserve the original and record lineage. There is no migration or redaction command in M1.
