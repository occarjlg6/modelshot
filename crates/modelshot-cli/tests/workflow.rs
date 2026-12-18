use modelshot_core::Snapshot;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

struct Workspace(PathBuf);

impl Workspace {
    fn new() -> Self {
        let ns = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("modelshot-{}-{ns}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }

    fn cli(&self, args: &[&str], success: bool) -> String {
        let output = Command::new(env!("CARGO_BIN_EXE_modelshot"))
            .current_dir(&self.0)
            .args(args)
            .output()
            .unwrap();
        assert_eq!(output.status.success(), success, "{args:?}: {output:?}");
        String::from_utf8(if success {
            output.stdout
        } else {
            output.stderr
        })
        .unwrap()
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn default_demo_persists_a_pair_and_repeats_safely() {
    let dir = Workspace::new();
    for _ in 0..2 {
        let demo = dir.cli(&["demo"], true);
        assert!(demo.contains("SIMULATED"));
        assert!(demo.contains("Reproduced all 3 challenges independently with seed 42"));
        assert!(demo.contains("2 regressed, 0 improved, 1 unchanged"));
        assert!(demo.contains("Unchanged  reasoning/order-3  1/1 -> 1/1"));
        assert!(demo.contains("Regressed  reasoning/order-4  1/1 -> 0/1"));
        assert!(demo.contains("Regressed  rust/checked-add  1/1 -> 0/1"));
        assert_eq!(demo.matches("Deducted 1 point").count(), 2);
    }
    let runs: Vec<_> = fs::read_dir(dir.0.join("modelshot-runs"))
        .unwrap()
        .map(|r| r.unwrap().path())
        .collect();
    assert_eq!(runs.len(), 2);
    let load = |i: usize, name: &str| Snapshot::load(&runs[i].join(name)).unwrap();
    let first = load(0, "baseline.modelshot");
    let latest = load(0, "latest.modelshot");
    assert_eq!(latest.run().parent_id.as_deref(), Some(first.id()));
    assert_eq!(
        first.run().evaluations,
        load(1, "baseline.modelshot").run().evaluations
    );
    assert_eq!(
        latest.run().evaluations,
        load(1, "latest.modelshot").run().evaluations
    );
}

#[test]
fn independent_commands_show_answers_and_deductions() {
    let dir = Workspace::new();
    dir.cli(&["demo", "--seed", "42", "--out", "pair"], true);
    let a = "pair/baseline.modelshot";
    let b = "pair/latest.modelshot";
    let baseline = dir.cli(&["inspect", a], true);
    assert!(baseline.contains("SIMULATED"));
    assert_eq!(baseline.matches("Exact match.").count(), 3);
    let inspection = dir.cli(&["inspect", b], true);
    assert!(inspection.contains("Arrange ABCD"));
    assert!(inspection.contains("fn increment"));
    let comparison = dir.cli(&["compare", a, b, "--failures"], true);
    assert!(!comparison.contains("reasoning/order-3"));
    for report in [inspection, comparison] {
        assert!(report.contains("SIMULATED"));
        assert!(report.contains("Expected: \"BACD\""));
        assert!(report.contains("Actual:   \"DCAB\""));
        assert!(report.contains("Expected: \"[2, 1]\""));
        assert!(report.contains("Actual:   \"[2, 0, 1]\""));
        assert!(report.contains("filter_map skips"));
        assert_eq!(report.matches("Deducted 1 point").count(), 2);
    }
}

#[test]
fn refuses_overwrites_corruption_and_incompatible_pairs() {
    let dir = Workspace::new();
    dir.cli(&["demo", "--out", "a"], true);
    let path = dir.0.join("a/baseline.modelshot");
    let original = fs::read_to_string(&path).unwrap();
    dir.cli(&["demo", "--out", "a"], false);
    assert!(Snapshot::load(&path).unwrap().save(&path).is_err());
    assert_eq!(fs::read_to_string(&path).unwrap(), original);
    dir.cli(&["demo", "--seed", "17", "--out", "b"], true);
    assert!(
        dir.cli(
            &["compare", "a/baseline.modelshot", "b/latest.modelshot"],
            false
        )
        .contains("cannot pair different benchmarks")
    );
    fs::write(&path, original.replace("CAB", "ABC")).unwrap();
    assert!(
        dir.cli(&["inspect", "a/baseline.modelshot"], false)
            .contains("SHA-256 mismatch")
    );
}
