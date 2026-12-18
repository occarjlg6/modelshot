# Modelshot roadmap

The [product requirements](docs/PRODUCT.md) describe the long-term goals. [Project status](docs/PROJECT_STATUS.md) records current progress and outstanding decisions.

## M0 — Foundations

- Establish a stable Rust workspace with a CLI-independent engine and a thin command-line client.
- Document architecture, consequential decisions, evidence format, methodology, threat model, contribution workflow and instructions for future development.
- Provide repeatable formatting, lint and automated test commands. Keep development independent of model credentials and hosted services.

## M1 — Offline prototype

Acceptance requires an end-to-end demonstration and automated checks.

- Run `modelshot demo` offline, without credentials or execution of untrusted code.
- Recreate identical challenge instances from the same seed and generator version. Include two generated ordering puzzles and a trusted Rust code-reading fixture.
- Record a mock baseline and a deliberately worse mock run on those same instances. Clearly identify all results as simulated.
- Save both snapshots locally without silently replacing historical evidence. Reopen either with `modelshot inspect` and compare the pair with `modelshot compare`.
- Show exactly which answers lost points, including expected answers, actual responses and the reason for every deduction. Preserve a correct answer as a control.
- Test reproducibility, scoring, persistence, invalid input handling and the full CLI workflow.

**Review gate.** Stop after M0 and M1 for owner review. Everything below is planned work. Do not begin it until these milestones are complete and reviewed.

## Later milestones

| Milestone | Intended outcome |
| --- | --- |
| M2 — Model integrations | Introduce a provider boundary with manual import, Ollama, OpenAI-compatible endpoints, OpenAI, Anthropic, Gemini and OpenRouter. Record normalized settings, usage, latency and failures. Address retry and spending policies before paid runs. |
| M3 — Procedural benchmarks | Validate varied, versioned generators with reference solutions, difficulty calibration and duplicate checks. Support private packs. Preserve exact replay tasks and sample fresh tasks from comparable groups. Report tracks separately, pairing only exact repeats. |
| M4 — Isolated programming evaluation | Start with Rust. Require a disposable sandbox with network, filesystem, credential and resource isolation before compiling or running submissions. Retain deterministic and property tests, minimized counterexamples and diagnostics. Apply additional tests equally to both answers. |
| M5 — Statistical analysis | Estimate effects and uncertainty with methods appropriate to the sampling unit and pairing. Address dependence, multiple comparisons, power, practical thresholds and trends. Allow inconclusive outcomes. |
| M6 — Offline reports | Provide self-contained interactive HTML with history, configuration differences, operational metrics and drill-down to answers, diffs and individual assertions. Escape untrusted content and support intentional redaction. |
| M7 — Advanced evaluation | Generate synthetic knowledge domains from structured facts and rules. Add long-context tasks, auditable judge rubrics and human review with preserved history. |
| M8 — Desktop client | Reuse the engine for model configuration, benchmark selection, snapshot management and visual comparison. Evaluate Tauri against cross-platform requirements. |
| M9 — Open-source release | Confirm licensing, package cross-platform binaries, document installation and benchmark authoring, review security and methodology, and automate releases. |
