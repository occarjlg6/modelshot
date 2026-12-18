# Modelshot session guide

- Start with docs/PROJECT_STATUS.md, ROADMAP.md and git status. M0/M1 await owner review. Do not start later milestones without that review.
- Use the existing checkout. Cloud tasks are isolated. Do not create worktrees unless requested. Keep changes local unless the owner explicitly requests publication.
- Read docs/ARCHITECTURE.md and docs/DECISIONS.md before moving boundaries. Keep modelshot-core independent of CLI, UI, network and credentials. Use stable Rust, explicit errors and small dependencies.
- Keep the demo offline, simulated and deterministic. Never run model or imported code on the host. Never store credentials, overwrite snapshots or treat a checksum as provenance. Read docs/THREAT_MODEL.md before touching input handling.
- Preserve historical evidence. Review docs/SNAPSHOT_FORMAT.md and docs/METHODOLOGY.md before changing prompts, fixtures, grades or serialization.
- Check from the root with cargo fmt --all --check, cargo clippy --workspace --all-targets --frozen -- -D warnings and cargo test --workspace --frozen. If needed, populate the cache with cargo fetch --locked. Exercise cargo run --frozen -- demo after workflow changes.
- Explain consequential Rust and design tradeoffs to the owner. Update relevant docs and docs/PROJECT_STATUS.md with results and outstanding decisions. Distinguish tested behavior from plans.
