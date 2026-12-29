# Security

Modelshot is an alpha version. Security fixes go into the newest release only. No independent security audit has been made.

## Reporting a vulnerability

Please keep suspected vulnerabilities private. Check the [repository security page](https://github.com/occarjlg6/modelshot/security). When **Report a vulnerability** is available, use [GitHub’s private form](https://github.com/occarjlg6/modelshot/security/advisories/new). If the button is missing or the form is inaccessible, write to [hello@modelshot.dev](mailto:hello@modelshot.dev). Never post vulnerability details to the public bug tracker.

Include the version, platform, observed impact and a minimal synthetic example. Leave out credentials, raw snapshots, private packs and identifying paths. Avoid running untrusted code or spending money to confirm the issue.

## Handling private data

- Choose a private local directory. Snapshots, answer sheets, checkpoints, logs you redirect, reports and the SQLite history index can reveal sensitive information. Files are plaintext. Protect your account, disk and backups.
- Use the key field of the desktop application or a process environment variable. The field forgets the key when the application closes. If you tick **Save this key securely in …**, the password store that it names keeps the key encrypted. That does not hide it from a program that runs with your account. See [what it protects](docs/PROVIDERS.md#remember-a-key-on-this-computer). Check your clipboard sync settings. Never supply a key in a prompt, model ID, URL, command argument, report or pack. Modelshot checks bound provider keys for exact echoes. This check cannot find every secret or transformation. Revoke exposed keys with the provider.
- Only grant hosted access for a run you intend to pay for. Review model settings and the public prompt. An AI judge also receives the reference, rubric and answer. Local model servers can independently forward requests. Review [provider limitations](docs/PROVIDERS.md).
- Open unknown snapshots through `modelshot verify` and `modelshot inspect`. Checksums cannot prove who submitted an answer. Do not open an unknown author's executable or HTML attachment. Generate your own offline report from the checked snapshot. Review aggregate exports before sharing.
- Treat code from a model, benchmark pack or answer sheet as hostile. Never compile or run it on the host. Execution is optional, disabled by default and restricted to a pinned disposable Docker image. Containers share a kernel. Use a dedicated machine or disposable VM for additional separation. Do not enable execution for untrusted workloads on a sensitive host.

Read [the threat model](docs/THREAT_MODEL.md) for precise controls, residual risks and sandbox prerequisites.
