# Threat model

## Boundaries

Protect local benchmark evidence, user files, secrets and the developer's machine. Trust the installed program, reviewed repository code, build toolchain and a user-controlled output directory. Treat every imported document and every model answer as adversarial, even if its digest verifies. A hostile local administrator or compromised build chain is outside the prototype's protection.

| Threat | M1 controls | Residual risk |
| --- | --- | --- |
| Code execution via model text or snapshots | Read bounded JSON as data. No shell, compiler, plug-in or code runner in the application. Only a trusted repository fixture compiles in tests. | Building arbitrary forks or executing copied text is outside this boundary. |
| Misleading scores, altered prompts or damaged files | Validate schema, versions, simulated status, content ID, challenge equality and recalculated scores. Check pairing before reporting changes. | A forger can invent answers, timestamps and parent IDs and recompute the hash. No signature or trusted provenance. |
| Parser and output abuse | Check regular file metadata, bound reads to 1 MiB plus one sentinel byte, use typed records and fixed counts. Quote raw responses and application versions using Rust debug formatting. Show plain prompts and rationales only after matching the built-in generator. | Unicode lookalikes can mislead readers. A size limit cannot prevent all filesystem delays or races. |
| Overwriting historical data | New directory per run, exclusive file creation, no mutation on load. | Files are editable by the owner. A crash or full disk can leave a partial pair. The naming clock can collide. Avoid untrusted shared directories and symlink races. |
| Secret or prompt disclosure | No network calls, telemetry, credential inputs, environment dumps or automatic sharing in the demo. Only explicit mock metadata is written. Snapshots are ignored by Git. | Plaintext files and terminal logs are visible to anyone with access. Imported answers can contain sensitive text. Git ignore rules are convenience only. |

## Gates for later work

- **Providers** must separate transport secrets from serializable configuration. Limit requests to intended prompts and public context. Handle provider errors without retaining authorization headers, secrets or unexpected sensitive payloads. Review cost and retry bounds first.
- **Execution** requires disposable isolation for compilation and testing, no network or credentials, a confined filesystem and explicit time, CPU, memory, process and output limits. Fail closed when unavailable. Never run submissions directly on the host.
- **Extensions and reporting** must treat executable generators as untrusted software. Prefer data definitions. Prevent path traversal, decompression abuse, active HTML and unwanted external fetches. Redaction and export require user intent and new artifacts.
