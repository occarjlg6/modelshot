use modelshot_core::{Change, Evaluation, Snapshot, compare, demo};
use modelshot_engine::{display::path as shown, storage::unwritable};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::common::{Result, new_pair};

fn load(path: &Path) -> Result<Snapshot> {
    let snapshot = Snapshot::load(path).map_err(|e| format!("cannot read {}: {e}", shown(path)))?;
    modelshot_engine::ensure_private(snapshot.run())?;
    Ok(snapshot)
}

pub fn demo_pair(out: &mut impl Write, seed: u64, directory: Option<PathBuf>) -> Result<()> {
    let (a, b) = demo(seed)?;
    let dir = directory
        .unwrap_or_else(|| Path::new("modelshot-runs").join(a.run().created_unix_ns.to_string()));
    modelshot_engine::ensure_private(a.run())?;
    modelshot_engine::ensure_private(b.run())?;
    let [baseline, latest] = new_pair(&dir, |[baseline, latest]| {
        for (snapshot, path) in [(&a, baseline), (&b, latest)] {
            snapshot.save(path).map_err(|e| match e {
                modelshot_core::Error::Io(e) => unwritable(path, e.into()).into(),
                e => Box::<dyn std::error::Error>::from(e),
            })?;
        }
        Ok(())
    })?;
    writeln!(
        out,
        "SIMULATED demo • mock provider • offline • no API charges"
    )?;
    writeln!(out, "Saved {}\nSaved {}", shown(&baseline), shown(&latest))?;
    let (a, b) = (load(&baseline)?, load(&latest)?);
    writeln!(
        out,
        "Reproduced all 3 questions independently with seed {seed}."
    )?;
    comparison(out, &a, &b, false)
}
pub fn inspect(out: &mut impl Write, snapshot: &Snapshot) -> Result<()> {
    let run = snapshot.run();
    writeln!(out, "SIMULATED • mock/{:?} • seed {}", run.model, run.seed)?;
    writeln!(
        out,
        "SHA-256 {} (verified)\nParent: {}",
        snapshot.id(),
        run.parent_id.as_deref().unwrap_or("none")
    )?;
    writeln!(
        out,
        "Schema {} • Modelshot {:?} • Unix time (ns) {}",
        run.schema_version, run.app_version, run.created_unix_ns
    )?;
    writeln!(
        out,
        "Generator {} • grader {} (scores checked offline)",
        run.generator, run.grader
    )?;
    let full = |e: &&Evaluation| e.score.awarded == e.score.maximum;
    writeln!(
        out,
        "\n{} of {} answers earned full credit.",
        run.evaluations.iter().filter(full).count(),
        run.evaluations.len()
    )?;
    writeln!(
        out,
        "Written by the first version of Modelshot. It can be read, compared and exported, but not repeated with recheck."
    )?;
    for e in &run.evaluations {
        writeln!(
            out,
            "\n{}  {}/{}\n{}",
            e.challenge.id, e.score.awarded, e.score.maximum, e.challenge.prompt
        )?;
        evidence(out, e)?;
    }
    Ok(())
}
fn evidence(out: &mut impl Write, e: &Evaluation) -> io::Result<()> {
    writeln!(out, "  Expected: {:?}", e.challenge.expected)?;
    // Debug quoting preserves whitespace boundaries and escapes control characters.
    writeln!(out, "  Actual:   {:?}", e.raw_response)?;
    writeln!(out, "  {}", e.score.explanation)?;
    if e.score.awarded == 0 {
        let common = e
            .challenge
            .expected
            .chars()
            .zip(e.raw_response.chars())
            .take_while(|(a, b)| a == b)
            .count();
        writeln!(out, "  First difference at character {}.", common + 1)?;
    }
    writeln!(out, "  Reference: {}", e.challenge.rationale)
}

pub fn comparison(out: &mut impl Write, a: &Snapshot, b: &Snapshot, failures: bool) -> Result<()> {
    let pairs = compare(a, b)?;
    writeln!(
        out,
        "\nSIMULATED comparison • mock/{:?} -> mock/{:?} • seed {}",
        a.run().model,
        b.run().model,
        a.run().seed
    )?;
    writeln!(
        out,
        "{} paired questions: {} regressed, {} improved, {} unchanged.",
        pairs.len(),
        pairs
            .iter()
            .filter(|p| p.change == Change::Regressed)
            .count(),
        pairs
            .iter()
            .filter(|p| p.change == Change::Improved)
            .count(),
        pairs
            .iter()
            .filter(|p| p.change == Change::Unchanged)
            .count()
    )?;
    if a.run().app_version != b.run().app_version {
        writeln!(
            out,
            "Modelshot versions differ: {:?} -> {:?}",
            a.run().app_version,
            b.run().app_version
        )?;
    }
    if a.id() == b.id() {
        writeln!(
            out,
            "Self-comparison. These files contain the same snapshot."
        )?;
    } else if a.run().parent_id.as_deref() == Some(b.id()) {
        writeln!(
            out,
            "Reversed lineage. The first snapshot is a child of the second."
        )?;
    } else if b.run().parent_id.as_deref() != Some(a.id()) {
        writeln!(
            out,
            "The first snapshot is not the recorded parent of the second."
        )?;
    }
    for p in pairs {
        let (old, new) = (p.before, p.after);
        if failures && new.score.awarded == new.score.maximum {
            continue;
        }
        writeln!(
            out,
            "\n{:?}  {}  {}/{} -> {}/{}",
            p.change,
            new.challenge.id,
            old.score.awarded,
            old.score.maximum,
            new.score.awarded,
            new.score.maximum
        )?;
        writeln!(out, "  Previous: {:?}", old.raw_response)?;
        if old.score.awarded < old.score.maximum {
            writeln!(out, "  Previous grade: {}", old.score.explanation)?;
        }
        evidence(out, new)?;
    }
    writeln!(
        out,
        "\nScripted observations only. No statistical inference or real model performance claim."
    )?;
    Ok(())
}
