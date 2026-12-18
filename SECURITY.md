# Security

This prototype handles local, simulated evaluations. Use a directory you control. Files are plain JSON with ordinary filesystem permissions. Keep them private and inspect their contents before sharing. A valid digest supplies no assurance about who made a snapshot.

Use `inspect` and `compare` for untrusted evidence. Never compile, run or paste embedded source or answers into a shell. There is no sandbox or submitted-code evaluator in this version. No command needs an API key.

For a suspected vulnerability, report privately to the maintainer through an established private channel. Include the version, platform, impact and minimal synthetic reproduction. Do not attach real credentials, raw private snapshots or a public exploit. A dedicated disclosure channel and supported-version policy are pending release decisions.

See the [threat model](docs/THREAT_MODEL.md) for boundaries and limitations.
