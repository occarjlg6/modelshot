//! Adding a grade or repeating one. The snapshot that is read never changes.
use crate::{
    common::{Result, load, preflight_output, save, study},
    legacy,
    options::Target,
};
use clap::Args;
use modelshot_core::study::{self, Provider, Review, Verdict, now_ms, read_bounded};
use modelshot_engine::{
    billing_note,
    storage::{Document, Home},
};
use std::io::Write;
use std::path::PathBuf;

#[derive(Args)]
pub struct Verify {
    /// Snapshot: a file, the start of an ID, latest or baseline
    #[arg(value_name = "SNAPSHOT")]
    file: PathBuf,
}

impl Verify {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        let id = match load(&self.file)? {
            Document::Demo(r) => r.id().to_owned(),
            Document::Study(r) => r.id().to_owned(),
        };
        writeln!(
            out,
            "Verified SHA-256 {id} and grading evidence. Integrity does not authenticate provenance."
        )?;
        Ok(())
    }
}

#[derive(Args)]
pub struct Regrade {
    /// Snapshot: a file, the start of an ID, latest or baseline
    #[arg(value_name = "SNAPSHOT")]
    file: PathBuf,
    /// Regrading is always offline
    #[arg(long)]
    offline: bool,
    /// Save to a new file instead of the personal history directory
    #[arg(long)]
    out: Option<PathBuf>,
}

impl Regrade {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        match load(&self.file)? {
            Document::Demo(r) => {
                if self.out.is_some() {
                    return Err(
                        "v1 scores are recomputed on load. A derived output requires v2.".into(),
                    );
                }
                legacy::inspect(out, &r)
            }
            Document::Study(r) => save(out, &r.regrade()?, self.out.as_deref()),
        }
    }
}

#[derive(Args)]
pub struct ReviewAnswer {
    /// Snapshot: a file, the start of an ID, latest or baseline
    #[arg(value_name = "SNAPSHOT")]
    file: PathBuf,
    /// The ID of the question, as inspect shows it
    #[arg(long)]
    task: String,
    /// Which answer, when the question was asked more than once
    #[arg(long, default_value_t = 1)]
    attempt: u8,
    /// Who gives the grade. It is saved with it
    #[arg(long)]
    reviewer: String,
    /// JSON file with the verdict
    #[arg(long)]
    verdict: PathBuf,
    /// Save to a new file instead of the personal history directory
    #[arg(long)]
    out: Option<PathBuf>,
}

impl ReviewAnswer {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        let marks: Verdict = serde_json::from_slice(&read_bounded(&self.verdict, 65536)?)
            .map_err(|_| "invalid verdict JSON")?;
        let revised = study(&self.file)?.review(
            &self.task,
            self.attempt,
            Review {
                reviewer: self.reviewer,
                verdict: marks,
                recorded_ms: now_ms()?,
                judge: None,
            },
        )?;
        save(out, &revised, self.out.as_deref())
    }
}

#[derive(Args)]
pub struct Judge {
    /// Snapshot: a file, the start of an ID, latest or baseline
    #[arg(value_name = "SNAPSHOT")]
    file: PathBuf,
    /// The ID of the question, as inspect shows it
    #[arg(long)]
    task: String,
    /// Which answer, when the question was asked more than once
    #[arg(long, default_value_t = 1)]
    attempt: u8,
    #[command(flatten)]
    target: Target,
    /// Save to a new file instead of the personal history directory
    #[arg(long)]
    out: Option<PathBuf>,
}

impl Judge {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        let Self { task, target, .. } = self;
        preflight_output(self.out.as_deref())?;
        if target.provider.is_none() || target.model.is_none() {
            return Err("select an explicit --provider and --model for judging".into());
        }
        if target.provider == Some(Provider::Mock) {
            return Err("mock profiles simulate candidate answers only. For judge choose a local or hosted model, or use review for offline grading.".into());
        }
        let model = target.resolve(&Home::discover()?.settings()?, None)?;
        let key = target.key(out, &model)?;
        let item = study(&self.file)?;
        let (t, o) = item.run().find(&task, self.attempt)?;
        if !matches!(t.rubric, modelshot_core::bench::Rubric::Written { .. })
            || o.response.status != study::Status::Complete
        {
            return Err("judge needs a completed written response".into());
        }
        let prompt = study::judge_prompt(t, o.response.raw.as_deref().unwrap_or_default());
        writeln!(
            out,
            "Judge request includes question, rubric, reference and answer for {} / {:?} · {} bytes · up to {} requests\n{}",
            model.provider.name(),
            model.requested,
            prompt.len(),
            (1 + u32::from(model.retries)).min(model.max_requests.unwrap_or(u32::MAX)),
            billing_note(model.provider)
        )?;
        out.flush()?;
        let revised = modelshot_engine::judge(
            &item,
            &task,
            self.attempt,
            model,
            target.allow_remote,
            key.as_ref(),
        )?;
        save(out, &revised, self.out.as_deref())?;
        if revised.run().kind == study::Kind::FailedJudgment {
            return Err(
                "judge returned no usable verdict. Evidence saved and previous grade retained"
                    .into(),
            );
        }
        Ok(())
    }
}
