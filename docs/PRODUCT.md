# Product requirements

Modelshot helps a person answer “What changed in the responses I get from this model, and how confident can I be?” A developer can inspect a failing Rust answer, a researcher can audit a comparison, and a team can keep private tasks and outputs on its own machines.

## What users need

| Question | Required evidence |
| --- | --- |
| Which capabilities changed? | Separate category, skill and track scores with coverage, repetitions and the contributing responses |
| What failed? | Identical replay prompts, old and new answers, reference, criteria, weights, explanations and diagnostics |
| Did the evaluation conditions change? | The requested and returned model, endpoint type, provider metadata, sampling settings, prompts, versions and seeds |
| Would the answer receive the same grade today? | Offline deterministic regrading from recorded answers and execution evidence with a preserved original judgment |
| Is the difference convincing? | Effects, uncertainty, sample unit, assumptions, missing data and practical thresholds |
| Are calls slower or more expensive? | Measured latency, retries, token counters, failure statuses and provider-reported per-request charges where available |

## Design commitments

1. **Local ownership.** Default to personal storage with no mandatory service, centralized account, telemetry or paid dependency. Keep the candidate provider replaceable. Sharing is a deliberate action.
2. **Inspectability.** Keep benchmarks, reference generation, grading and inference available in source. Preserve prompts and raw responses. A reviewer can follow each point down to a criterion. The source is under the [GNU AGPL 3.0](../LICENSE).
3. **Reproducibility.** Freeze task content, generator, track, rubric and grading contracts. A deterministic evaluation can be repeated offline. A future stochastic response may differ even when the prompt and requested settings match.
4. **Spending accuracy.** Never guess money from tokens. Count attempted requests and report the exact charges the selected provider supplies. Treat missing amounts and separately billed accounts explicitly. Reject unsupported hard guarantees.
5. **Safety.** Treat model text, packs and imported records as untrusted. Never execute submitted code on the host. A missing safe backend leaves a visible gap. Never use provider credentials as part of a benchmark definition.
6. **Scientific restraint.** Report observed differences, uncertainty and practical importance separately. Show graded coverage beside scores, preserve infrastructure failures and configuration changes, and exclude incomplete runs from trends. Neither intent, causation, contamination nor weight changes follow from a score difference.

## Resolving competing goals

- A fixed demo can show an exact deduction in seconds. Evidence about generalization needs diverse new problems. The default demo shows a typical fixed benchmark and can be rechecked. The built-in benchmarks add fresh tasks. Version 1 remains a compatibility example.
- Private generators and independently auditable history can coexist when snapshots retain the generated data. The runner consumes data, never third-party generator binaries.
- A public API model ID may identify a moving alias. Preserve the observed identity fields and unknowns. A request to pin a model can succeed only when the provider supports it.
- Repeating tests of one answer improves diagnosis. It does not create more model responses. Statistical inference uses tasks as the main sampling unit.
- An open source license lets anyone sell or host a copy. Under the AGPL such a copy has to stay open: whoever receives it, or uses a changed version over a network, can get its source. The marketplace server stays private. See [ADR 068](DECISIONS.md#adr-068--license-the-repository-under-agpl-30).
- Desktop convenience and autonomy must preserve explicit permission for remote charges, sandbox execution and exporting private material. Automatic snapshots stop when the app or foreground command stops.

See [current scope](../ROADMAP.md) and [implementation status](PROJECT_STATUS.md). Broader language coverage, tool-using agents, empirical difficulty calibration and long-term statistical surveillance require additional evidence and separate safety decisions.

## Community workflows

A desktop author can select one problem, a subset or a full collection. Recipients can inspect it offline, store a version locally and make their own snapshot. Model choices, secrets and responses stay separate from the shared file. Fixed collections evaluate the same tasks on each run. Rotating families offer both tracks. Public benchmark subsets must identify the selection, source, terms and scoring protocol.
