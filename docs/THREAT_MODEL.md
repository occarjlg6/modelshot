# Threat model

Modelshot protects the user's machine, credentials, private evaluation material, recorded answers and ability to reconstruct a score. Treat every model answer, pack, manual sheet, judgment and imported snapshot as adversarial, even with a valid digest. Trust the installed binaries, dependencies, OS account, private working directory and selected local services. A hostile administrator, compromised toolchain or malicious Docker daemon can defeat these controls.

## Boundaries and failure modes

| Boundary | Controls | Residual risk |
| --- | --- | --- |
| Snapshot and manual inputs | Regular-file checks, bounded reads, typed JSON, schema and digest checks, regenerated plans and recalculated grades. Checkpoint rows form a SHA-256 chain. No shell, generator plug-in or code invocation during inspection, comparison, recovery or regrading. | A forger can invent responses, execution results, billing metadata and timestamps. A chain can be truncated to a complete prefix. Large or pathological inputs can consume resources. |
| Filesystem | Exclusive evidence creation, separate child records for reviews, restricted creation modes on Unix, synced checkpoints. A local SQLite cache uses parameterized SQL with trusted schema disabled. Rebuild from files on demand. | Directories and permissions are user-controlled. Crashes can leave partial files. The local cache is trusted only for navigation. Each scan hashes the actual bytes and rebuilds changed entries. Deliberate cache manipulation can still mislead a listing. Verify the source before acting. Shared folders, cloud sync and symlink races can expose data. Use a private local path and backups. |
| Credentials and network | No credential fields in records. Sensitive HTTP headers, fixed hosted HTTPS origins, no redirects and loopback-only custom origins without proxies. Verbatim echoes of plausible provider keys are blocked. Values shorter than eight bytes after trimming are rejected for authentication and ignored by the scan. API failures omit raw HTTP error bodies. Candidate inputs exclude oracles, hidden tests and evaluation seeds. | A provider can retain requests. Proxy and OS configuration matter. Local services may forward data. An exact match check cannot discover unknown secrets, fragments or encoded values. A malicious pack can ask for confidential information. Redacted summaries can still disclose results on a small or distinctive benchmark. Review the exported file before sharing it. |
| Saved models and profiles | A versioned file of choices with no field for a key, a permission or a result. Bounded reads, strict fields and values checked like any request. Texts that contain a credential known to the session are refused. Applying an entry only fills a form and shows every limit it raises. | The file is plaintext and unsigned. Someone who can edit it can change a local server address, a limit or a system prompt. The review before a run shows the destination and the settings. An unknown credential typed into a name or prompt is not detected. |
| Spending | Hosted calls require explicit runtime consent. Request counts include retries. Hosted schedules have finite run limits. Post-call stop thresholds require per-request OpenRouter evidence. Unsupported hard budgets fail before dispatch. | A timed-out call may be billable. A threshold can overshoot. Local endpoints can incur upstream charges. See [provider accounting](PROVIDERS.md). |
| Grading | Status and score are separate. A missing backend or incomplete response cannot imply an incorrect answer. AI verdicts need an explicit request and structured evidence. The original decision survives every review. | Untrusted prose can influence an AI judge or human reviewer. Judges see the reference and answer. Pairing controls task identity, never service identity. |
| Display and export | Terminal quoting for raw data. Inert JSON with HTML-sensitive characters escaped, DOM text insertion, hashed script policy and no external assets in generated reports. Aggregate export omits raw evidence and private group names. | Unicode lookalikes and misleading text remain possible. A malicious author can edit an HTML attachment. Aggregate statistics can disclose business information. |
| Extensions | The application loads versioned data packs. Third-party generator code stays outside the process. | Building a community tool or executing pasted code requires a separate trust decision. Inspect data before disclosing it to a provider. |

Version 1 accepts up to 1 MiB. Version 2 and checkpoint readers cap input at 64 MiB. Private packs are limited to 4 MiB on input. HTTP bodies are bounded at 2 MiB, and each page of a model list at 8 MiB and 60 seconds. Limits constrain serialized data. In-memory copies and validation may require more space.

## Optional Rust execution

Keep execution off unless the machine and data can tolerate container risk. Use a dedicated disposable Linux VM for stronger separation. A Docker socket confers substantial privileges. Install a supported local Linux container runtime with cgroup v2, CPU quota, memory and swap limits, PID limits and default seccomp. Use a trusted Docker CLI and local socket. Remote TCP daemons are rejected.

The program never pulls an image. An administrator can obtain the pinned multi-platform image deliberately. This step requires network access. The ordinary offline commands work without it.

```sh
docker pull rust@sha256:996ea1f6b13cbc7c6af06cca5e109a178aadc9717bfcd58ca64240f9bbc15e7c
modelshot sandbox
modelshot snapshot --model mock:perfect --seed 42 --code --execute-code --out code.modelshot
modelshot inspect code.modelshot --task replay-007
```

The last task ID assumes the quick preset. In a source checkout, `cargo run --frozen --release -p modelshot-engine --example check_sandbox` exercises a trusted reference, isolation assertions, a deliberate wrong answer, compiler and process failure, timeout and excessive output. This opt-in test requires the same daemon and image. This simulation uses the project's trusted reference. Docker archives can lose the registry digest during an offline transfer. For Linux amd64 only, the pinned image configuration ID `sha256:bec52fbde938488546f305a43ec70cac665ac8c057c681038cbf1934af3d8fb2` is also accepted. Check the original registry reference and image ID on a trusted machine before transfer. Use only a trusted archive. A full reference or immutable image ID is recorded in execution evidence.

1. Preflight checks the daemon, image and available resource controls. Every submission gets a fresh container with no network, no host bind mounts or sockets, a read-only image, private namespaces, all capabilities dropped, no new privileges and the numeric user 65534. Proxy variables are cleared. Provider keys are removed from the Docker CLI environment.
2. Docker caps the container at one CPU, 768 MiB memory, zero swap, 64 tasks and a 128 MiB disposable work directory. File size, descriptors and core dumps are limited. Inside the image, `runner.sh` checks actual cgroup values, seccomp and no-new-privileges before reading the submission.
3. Compilation and execution have separate deadlines of 15 and 3 seconds, plus one second of kill grace. Modelshot applies an outer 30-second limit to each run, bounds stdout and stderr separately at 16 KiB, and requests container removal. An unavailable backend or excessive output leaves a gap. Review Docker state after forced termination.
4. Only numeric inputs enter the program. The external oracle checks its output. A second disposable run tests fixed reductions after successful execution. Review [the methodology](METHODOLOGY.md) for what affects points. Logged elapsed times include container and compiler overhead.

A container shares the host kernel. Runtime vulnerabilities, side channels and resource contention remain possible. A malicious binary may disrupt its own test harness. These controls have no independent security certification. Never fall back to host execution. A successful trusted test confirms a working path under the tested conditions only.

See [security guidance](../SECURITY.md) for reporting and [format limits](SNAPSHOT_FORMAT.md) for validation details.

## Community exchange and provider keys

Treat authorship and license text as user claims. Inspect every variant before remote scheduling. A valid digest cannot prevent a malicious prompt, a leaked reference or an incorrect answer key. Imported packs never select a model, authorize a request, install software or carry executable rubrics. Local versions are written exclusively under `benchmarks/`. Avoid sharing private files even when their names look harmless.

A key entered in the desktop application overrides the environment for its provider only and stays in memory until it is removed or the application closes. This is longer than before, when leaving a page cleared it. Permissions still clear on every page. The gain is that a model list and the run that follows need one paste instead of several, each of which would leave the key on the clipboard again. The engine checks outgoing records, model settings and the plan for accidental verbatim echoes before opening a checkpoint. It rejects returned credential echoes before recording a response. These checks cannot reliably detect transformed secrets. Zeroizing the owned buffer cannot erase copies in the clipboard, operating system, HTTP stack, transient UI memory or swap. Use scoped, revocable provider keys.

A key outlives the application only after its box is ticked, and then in the password store of the system.

| Threat | Control | Residual risk |
| --- | --- | --- |
| Someone reads the disk, a backup or a synced folder | The Secret Service or Credential Manager encrypts the key. `kept-keys.json` holds provider names only. | A weak password of the store or the account. A Windows account without a password, which Modelshot cannot detect. The form names the condition. |
| A store on Linux writes plain text, as GNOME Keyring does without a password | A made-up value goes first. The key follows only if a file in the encrypted format of GNOME Keyring has just changed and no file shows the value. Any other store, and a keyring whose files are not in the usual folders, is refused. The files are searched again after saving and on every read. | A person who removes the password of the keyring later exposes a key that is already there. Modelshot warns at the next start. |
| Another program with the same account asks the store | None. The operating systems allow it. The form and the guide say so. | The key is exposed to malware of the same user, as it is in the environment, in the clipboard and in memory. |
| Another account or another computer | The store belongs to the account. The Windows entry has local persistence and does not roam. | An administrator of the computer. |
| The key crosses the session bus on Linux | An encrypted session of the Secret Service. | A program with the same account can take the place of the service. |
| Modelshot opens passwords unasked | The store is only opened for a provider named in `kept-keys.json` or after a press. A locked store is never unlocked on its own. | |

**Load models** sends the key to the fixed origin of its provider, or nothing but the request to a server on this computer. It follows no redirect and no address in an answer, and it bounds the size, the pages and the time. Identifiers with control or invisible characters are left out. A provider or a local server can still offer a misleading name. The identifier is shown in full on the review page.
