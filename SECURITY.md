# Security

Modelshot is a development build. There is no independent security audit or supported release series yet. For a suspected vulnerability, contact the owner through an established private channel. Include the version, platform, impact and a minimal synthetic example. Keep exploit details, raw snapshots, private packs and keys out of public issues. A dedicated disclosure channel remains a release decision.

## Handling private data

- Choose a private local directory. Snapshots, answer sheets, checkpoints, logs you redirect, reports and the SQLite history index can reveal sensitive information. Files are plaintext. Protect your account, disk and backups.
- Keep credentials in the process environment. Never supply a key in a prompt, model ID, URL, command argument, report or pack. Modelshot checks bound provider keys for exact echoes. This check cannot find every secret or transformation. Revoke exposed keys with the provider.
- Only grant hosted access for a run you intend to pay for. Review model settings and the public prompt. An AI judge also receives the reference, rubric and answer. Local model servers can independently forward requests. Review [provider limitations](docs/PROVIDERS.md).
- Open unknown snapshots through `modelshot verify` and `modelshot inspect`. Checksums cannot prove who submitted an answer. Do not open an unknown author's executable or HTML attachment. Generate your own offline report from the checked snapshot. Review aggregate exports before sharing.
- Treat code from a model, benchmark pack or answer sheet as hostile. Never compile or run it on the host. Execution is optional, disabled by default and restricted to a pinned disposable Docker image. Containers share a kernel. Use a dedicated machine or disposable VM for additional separation. Do not enable execution for untrusted workloads on a sensitive host.

Read [the threat model](docs/THREAT_MODEL.md) for precise controls, residual risks and sandbox prerequisites.
