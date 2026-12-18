# Modelshot product requirements

> Reproducible AI performance snapshots. Every score explained. Every regression inspectable.

Modelshot helps developers, researchers and teams answer a specific question. When a model appears to have changed, **which tasks, responses and grading decisions explain the difference?** A user should be able to revisit that evidence years later, even after the model disappears.

## What users need

- **Capture** the exact benchmark, model settings, prompts, responses and evidence from a run. Distinguish the requested model from the identifier returned by the provider. Identify whether the subject was an API, consumer application, agent or local model. Leave unavailable fields unknown.
- **Inspect** one capability at a time. Follow a result from category to subcategory, challenge and individual criterion. Show the reference, observed answer, weight, awarded and possible points, and reason for each deduction. Distinguish deterministic, AI-assisted and human judgments. Preserve original judgments when adding reviews or overrides.
- **Reproduce** challenge generation with a seed and versioned generator. Preserve the actual instances and grader versions so historical answers can be rescored offline. Repeating a model request can produce a different answer even with identical inputs.
- **Compare** matched tasks side by side. Keep programming, mathematics, general reasoning, instruction following, long-context comprehension and written answers separately visible. Report cost, latency, throughput, usage, availability, refusals and truncation separately from correctness.
- **Control** which data leaves the machine and how much a run may cost. Before paid runs, show usage estimates, price assumptions, uncertainty and enforceable spending limits. Explain any limits the provider cannot guarantee.

## Non-negotiable constraints

1. Keep snapshots and reports local by default. Require explicit actions for sharing or export. Never persist credentials in evidence, logs, reports or exported configuration. A remote evaluation sends only the intended model input, excluding hidden tests, references and evaluation seeds.
2. Require no hosted Modelshot service, account, telemetry, mandatory Docker installation or maintainer-funded inference. Development and automated tests must work without paid calls. Support user-supplied credentials and local inference in later milestones.
3. Keep the engine, benchmark definitions, reference implementations and scoring rules inspectable and independently verifiable. The project targets open-source distribution. The owner must select a license before distribution.
4. Treat model responses, imported snapshots and third-party packs as untrusted. Never execute submitted code on the host. Report a missing safe evaluator explicitly. Keep inspection and comparison inert.
5. Separate missing data and infrastructure errors from wrong answers. Report configuration changes, uncertainty and limitations. A score change alone cannot establish permanence, a change in weights, contamination or provider intent.
6. Design for Windows, Linux and macOS. Keep the engine reusable by a future desktop interface. The CLI is the first client.

## First usable slice

M1 demonstrates the evidence workflow with simulated data only. Two seeded ordering puzzles and a fixed Rust code-reading question form a small benchmark. A scripted change in mock responses demonstrates how to locate a lost point. This exercise cannot measure a real model's capabilities or the correctness of generated programs.

The [roadmap](../ROADMAP.md) defines acceptance checks and future scope. See [project status](PROJECT_STATUS.md) for what has actually been verified.
