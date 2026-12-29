# Roadmap

The current alpha version delivers an offline-first evaluation workflow from the Rust CLI and desktop. The first public version is [`v0.3.0-alpha.1`](https://github.com/occarjlg6/modelshot/releases/tag/v0.3.0-alpha.1), and each release is a decision of the owner. See [project status](docs/PROJECT_STATUS.md) for what has been run, and [product requirements](docs/PRODUCT.md) for the commitments behind this scope.

| Milestone | Available in the checkout | Next evidence or extension |
| --- | --- | --- |
| M0 · Foundations | Rust workspace, architectural decisions, threat model, methodology, coding guidelines and multi-platform check definitions | Maintain the [native checks](docs/PROJECT_STATUS.md#verification-notes) as the target platforms evolve |
| M1 · Offline prototype | Schema 2 `demo` with 25 fixed tasks, scripted losses, gains and partial credit, and auditable deductions | Preserve the three-question `demo --legacy` reader |
| M2 · Providers | Manual, mock, Ollama, compatible loopback, OpenAI, Gemini, Anthropic and OpenRouter. BYOK, usage, actual charge evidence, retries, foreground scheduling and interruption recovery | Validate hosted responses and billing against approved, sanitized real examples as APIs evolve |
| M3 · Procedural benchmarks | Versioned generators, private packs, exact replay, fresh groups, duplicate checks, design levels, independent reference tests and offline calibration profiles | Establish empirical difficulty for named populations and evaluate semantic overlap |
| M4 · Isolated Rust evaluation | Opt-in Linux containers, fixed image, preflight and runtime limits, property checks, seeded cases, reduction probes and diagnostics | Independent security review and repeatable performance experiments before making performance claims |
| M5 · Statistical analysis | Paired effects, stratified fresh comparisons, repeated attempts, intervals, exact McNemar tests, Holm adjustment, power and descriptive trends | Study template correlation, missingness and false alarms under repeated monitoring |
| M6 · Reporting | Interactive self-contained HTML and structured JSON with configuration changes, charts, side-by-side replay answers, text diffs, assertions and aggregate-only export | Accessibility and very large report testing across browsers |
| M7 · Advanced evaluation | Generated policies, multi-hop retrieval, rubric-based writing, explicit AI judges, human overrides and a synthetic multi-file Rust repair task | Extend to more domains, larger repositories and independently validated rubrics |
| M8 · Desktop | Native Rust client sharing capture, evidence, comparisons, review, recovery, scheduling and reports with the CLI | Physical-device usability, first-launch and accessibility review on all three platforms |
| M9 · Distribution | Native desktop and CLI packaging for four OS/CPU targets, checksums, install scripts, first-run guide, manual draft staging and the AGPL 3.0 license | Learn from the first public alpha. Decide on signing and notarization |

## Review priorities

Track the [P2, P3 and P4 desktop proposals](docs/PREVIEW_BACKLOG.md) using the original review IDs. The ticked ones are implemented and await the owner's review.

The [QA review](docs/QA_REVIEW.md) records the disposition of the 0.2.0 audit and the proposed scope of the 0.2.2 preview.

1. Follow the [owner checklist](docs/RELEASE.md#owner-checklist) on personal devices. Include first launch from a downloaded ZIP, keyboard access and reopening a copied snapshot without its index.
2. Review evidence, statistical interpretation and spending boundaries with real users. Keep default tests synthetic. Review the sandbox with a security specialist before inviting hostile submissions.
3. Verify GitHub private vulnerability reporting and decide whether to distribute previews without verified publisher signatures. Follow [release preparation](docs/RELEASE.md) for any intentional distribution.

Further benchmark languages, arbitrary agent tool use, cloud sync and unattended background services have no current implementation commitment. Preserve local ownership, inspectability and consent when assessing future features.
