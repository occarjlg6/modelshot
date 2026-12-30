//! Adding a grade or repeating one. The snapshot that is read never changes.
use crate::{
    capture::{nothing_sent, terms},
    common::{Result, load, not_text, plain, preflight_kind, save, saved_as, study},
    legacy,
    options::{Target, no_key, no_key_inside},
    reading::answers::chosen,
    render, stop,
};
use clap::{ArgGroup, Args};
use modelshot_core::{
    bench::{Rubric, Task},
    study::{
        self, Mark, Observation, Provider, Record, Review, Status, Verdict, now_ms, read_bounded,
        review_criteria,
    },
};
use modelshot_engine::{
    Control, Error, asking, billing_note,
    display::{counted, path as shown, typed, typed_path, unfinished},
    keys, library, sendable,
    storage::{Document, Home},
    unanswered,
    view::{Row, View},
};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Args)]
pub struct Verify {
    /// One or more snapshots: files, starts of an ID, latest or baseline
    #[arg(value_name = "SNAPSHOT", required = true)]
    files: Vec<PathBuf>,
}

impl Verify {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        let checked = |file: &Path| -> Result<String> {
            let id = match load(file)? {
                Document::Demo(r) => r.id().to_owned(),
                Document::Study(r) => r.id().to_owned(),
            };
            Ok(format!(
                "Verified SHA-256 {id} and grading evidence. Integrity does not authenticate provenance."
            ))
        };
        if let [file] = &self.files[..] {
            writeln!(out, "{}", checked(file)?)?;
            return Ok(());
        }
        // One damaged file must not hide what the others are.
        let mut damaged = 0;
        for file in &self.files {
            match checked(file) {
                Ok(done) => writeln!(out, "{} · {done}", typed(file))?,
                Err(why) => {
                    damaged += 1;
                    writeln!(out, "{} · NOT VERIFIED · {why}", typed(file))?;
                }
            }
        }
        if damaged > 0 {
            let all = counted(self.files.len(), "snapshot");
            return Err(format!("{damaged} of {all} could not be verified").into());
        }
        Ok(())
    }
}

#[derive(Args)]
pub struct Regrade {
    /// Snapshot: a file, the start of an ID, latest or baseline
    #[arg(value_name = "SNAPSHOT")]
    file: PathBuf,
    /// Changes nothing, because regrading is always offline
    #[arg(long)]
    offline: bool,
    /// Save to this new file, even if every grade stays the same
    #[arg(long, value_name = "FILE")]
    out: Option<PathBuf>,
}

impl Regrade {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        preflight_kind(self.out.as_deref(), "modelshot")?;
        match load(&self.file)? {
            Document::Demo(r) => {
                if self.out.is_some() {
                    return Err(
                        "v1 scores are recomputed on load. A derived output requires v2.".into(),
                    );
                }
                legacy::inspect(out, &r)
            }
            Document::Study(r) => {
                let again = r.regrade()?;
                let same = again.run().observations == r.run().observations;
                if same {
                    writeln!(out, "Graded every answer again. Every grade is the same.")?;
                }
                if same && self.out.is_none() {
                    writeln!(
                        out,
                        "Nothing was saved. Add --out FILE for a graded copy anyway."
                    )?;
                    return Ok(());
                }
                save(out, &again, self.out.as_deref())
            }
        }
    }
}

const VERDICT: &str = r#"{"marks":[{"pass":true,"evidence":"why"}]}"#;

const EXAMPLES: &str = r#"Examples:
  modelshot review latest
  modelshot review latest --task replay-007
  modelshot review latest --task replay-007 --reviewer Ana --mark "pass:cites both rules" --mark "fail:gives no total""#;

#[derive(Args)]
#[command(after_help = EXAMPLES, group(ArgGroup::new("grade").args(["mark", "verdict"])))]
pub struct ReviewAnswer {
    /// Snapshot: a file, the start of an ID, latest or baseline
    #[arg(value_name = "SNAPSHOT")]
    file: PathBuf,
    /// The question to read or to grade, by the ID that inspect shows, or by its ID or number in the
    /// benchmark. Without it you see which answers wait for a person
    #[arg(long, visible_alias = "question", value_name = "ID")]
    task: Option<String>,
    /// Which answer, when the question was asked more than once
    #[arg(long, default_value_t = 1, requires = "task", value_name = "NUMBER")]
    attempt: u8,
    /// Who gives the grade, which is saved with it. Needed with --mark and --verdict
    #[arg(long, value_name = "NAME")]
    reviewer: Option<String>,
    /// Your mark and the reason, as pass:REASON or fail:REASON. Repeat it for each criterion, in their order.
    /// An automatic grade can be corrected too, with one mark
    #[arg(long, value_name = "MARK", value_parser = mark, requires_all = ["task", "reviewer"])]
    mark: Vec<Mark>,
    /// The marks in a JSON file instead, or - for standard input
    #[arg(long, value_name = "FILE", requires_all = ["task", "reviewer"])]
    verdict: Option<PathBuf>,
    /// Save to a new file instead of your snapshots
    #[arg(long, requires = "grade", value_name = "FILE")]
    out: Option<PathBuf>,
}

fn mark(text: &str) -> std::result::Result<Mark, String> {
    let (word, reason) = text.split_once(':').unwrap_or_default();
    let pass = match word.trim().to_ascii_lowercase().as_str() {
        "pass" => true,
        "fail" => false,
        _ => {
            return Err(
                "write pass: or fail: and then the reason, such as \"pass:cites both rules\""
                    .into(),
            );
        }
    };
    Ok(Mark {
        pass,
        evidence: reason.trim().into(),
    })
}

impl ReviewAnswer {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        preflight_kind(self.out.as_deref(), "modelshot")?;
        no_key("--reviewer", self.reviewer.as_deref().unwrap_or_default())?;
        for mark in &self.mark {
            no_key("--mark", &mark.evidence)?;
        }
        let record = study(&self.file)?;
        let name = typed_path(&self.file);
        let Some(id) = &self.task else {
            return waiting(out, &record, &name);
        };
        let (task, answer) = find(&record, id, self.attempt, &name)?;
        let id = &task.id;
        let verdict = match &self.verdict {
            Some(file) => {
                let verdict = read_verdict(file)?;
                for mark in &verdict.marks {
                    no_key_inside("the verdict", &mark.evidence)?;
                }
                verdict
            }
            None if self.mark.is_empty() => return question(out, task, answer, &name),
            None => Verdict { marks: self.mark },
        };
        let review = Review {
            reviewer: self.reviewer.unwrap_or_default(),
            verdict,
            recorded_ms: now_ms()?,
            judge: None,
        };
        if let Some(flaw) = review.flaw(task, &answer.response) {
            let attempt = attempt(self.attempt);
            return Err(format!(
                "{flaw}. To read the answer and its criteria, run modelshot review {name} --task {id}{attempt}"
            )
            .into());
        }
        let revised = record.review(id, self.attempt, review)?;
        save(out, &revised, self.out.as_deref())?;
        left(out, &revised, self.out.as_deref())
    }
}

/// The option that names an attempt, when it is not the first.
fn attempt(number: u8) -> String {
    match number {
        1 => String::new(),
        n => format!(" --attempt {n}"),
    }
}

/// A complete answer, or why there is none to grade.
fn find<'a>(
    record: &'a Record,
    typed: &str,
    attempt: u8,
    name: &str,
) -> Result<(&'a Task, &'a Observation)> {
    let run = record.run();
    let id = &chosen(record, typed, &format!("modelshot inspect {name} --list"))?.id;
    let (task, answer) = run.find(id, attempt).map_err(|_| {
        let asked = match run.plan.repeats {
            1 => "once".into(),
            n => format!("{n} times"),
        };
        format!("{id} was asked {asked}, so there is no attempt {attempt}")
    })?;
    if answer.response.status != Status::Complete {
        return Err(format!(
            "{id} #{attempt} has no complete answer to grade. {}",
            unfinished(&answer.response)
        )
        .into());
    }
    Ok((task, answer))
}

fn read_verdict(file: &Path) -> Result<Verdict> {
    const MOST: u64 = 65536;
    let (name, bytes) = if file.as_os_str() == "-" {
        let mut bytes = Vec::new();
        let read = io::stdin().lock().take(MOST + 1).read_to_end(&mut bytes);
        let read = read.map_err(study::Error::from).and_then(|n| match n {
            n if n as u64 > MOST => Err(study::Error::TooLarge),
            _ => Ok(bytes),
        });
        ("standard input".to_owned(), read)
    } else {
        (shown(file), read_bounded(file, MOST))
    };
    let bytes = bytes.map_err(|e| {
        let why = match e {
            study::Error::Io(e) => e.to_string(),
            _ => "It is larger than 64 KiB".into(),
        };
        format!("cannot read the verdict from {name}. {why}")
    })?;
    let text = library::exact(bytes).ok_or_else(|| not_text(&name))?;
    serde_json::from_str(&text).map_err(|e| {
        let why = plain(&e.to_string());
        format!("invalid verdict JSON in {name}: {why}. Write it as {VERDICT} with one mark for each criterion").into()
    })
}

/// The answers of a snapshot that wait for a person.
fn waiting(out: &mut impl Write, record: &Record, name: &str) -> Result<()> {
    let view = View::new(None, record);
    let rows: Vec<_> = view.waiting().collect();
    let Some(first) = rows.first() else {
        writeln!(
            out,
            "No answer of this snapshot waits for a person. To correct a grade, name its question with --task ID."
        )?;
        return Ok(());
    };
    writeln!(out, "{}:", wait(rows.len()))?;
    for row in &rows {
        writeln!(out, "  {} #{} · {:?}", row.id, row.attempt, row.title)?;
    }
    writeln!(
        out,
        "To read one and its criteria, run {}",
        command(name, first)
    )?;
    Ok(())
}

fn wait(count: usize) -> String {
    match count {
        1 => "1 answer waits for a person".into(),
        n => format!("{n} answers wait for a person"),
    }
}

fn command(name: &str, row: &Row) -> String {
    let attempt = attempt(row.attempt);
    format!("modelshot review {name} --task {}{attempt}", row.id)
}

/// After a grade: what still waits, in the new snapshot.
fn left(out: &mut impl Write, record: &Record, custom: Option<&Path>) -> Result<()> {
    let name = saved_as(record, custom);
    let view = View::new(None, record);
    match view.waiting().next() {
        Some(next) => writeln!(
            out,
            "{} in the new snapshot. Next: {}",
            wait(view.waiting().count()),
            command(&name, next)
        )?,
        None => writeln!(out, "No answer of the new snapshot waits for a person.")?,
    }
    Ok(())
}

/// Everything a person needs to grade one answer.
fn question(out: &mut impl Write, task: &Task, answer: &Observation, name: &str) -> Result<()> {
    let grade = answer.effective(task, None);
    let grade = grade.as_ref().and_then(|g| Some((g.method, g.points()?)));
    let state = match grade {
        Some((method, (points, most))) => format!("{} · {points}/{most}", method.label()),
        None => "no grade yet".into(),
    };
    writeln!(
        out,
        "{} #{} · {}/{} · {state}",
        task.id, answer.attempt, task.category, task.skill
    )?;
    // Every line of a text is moved in, so that none passes for a heading.
    let raw = answer.response.raw.as_deref().unwrap_or_default();
    for (title, text) in [
        ("Question", task.prompt.as_str()),
        ("Expected answer", &task.reference),
        ("Answer", raw),
    ] {
        let empty = if text.is_empty() { " · empty" } else { "" };
        writeln!(out, "\n{title}{empty}")?;
        for line in plain(text).lines() {
            writeln!(out, "  {line}")?;
        }
    }
    let criteria = review_criteria(task);
    writeln!(out, "\nCriteria")?;
    for (i, criterion) in criteria.iter().enumerate() {
        writeln!(out, "  {}. {}", i + 1, plain(criterion).replace('\n', " "))?;
    }
    // Copied without a choice, this is refused.
    let marks = " --mark \"pass|fail:REASON\"".repeat(criteria.len());
    writeln!(
        out,
        "\n{}\n  modelshot review {name} --task {}{} --reviewer NAME{marks}",
        match criteria.len() {
            1 => "To grade it, write pass or fail and the reason:".into(),
            n => format!(
                "To grade it, write pass or fail and the reason for each of the {n} criteria, in this order:"
            ),
        },
        task.id,
        attempt(answer.attempt)
    )?;
    Ok(())
}

#[derive(Args)]
pub struct Judge {
    /// Snapshot: a file, the start of an ID, latest or baseline
    #[arg(value_name = "SNAPSHOT")]
    file: PathBuf,
    /// The question, by the ID that inspect shows, or by its ID or number in the benchmark
    #[arg(long, visible_alias = "question", value_name = "ID")]
    task: String,
    /// Which answer, when the question was asked more than once
    #[arg(long, default_value_t = 1, value_name = "NUMBER")]
    attempt: u8,
    #[command(flatten)]
    target: Target,
    /// Save to a new file instead of your snapshots
    #[arg(long, value_name = "FILE")]
    out: Option<PathBuf>,
    /// Show what would be sent and what is still missing, without contacting the judge
    #[arg(long)]
    dry_run: bool,
}

/// What a judge said and no file could take. Its request was sent, and nobody
/// should have to guess that. One place that failed is no loss.
fn lost(e: Error, failed: bool) -> Box<dyn std::error::Error> {
    if matches!(e, Error::Elsewhere(..)) {
        return e.into();
    }
    let what = if failed {
        "The judge gave no verdict, and the record of that could not be kept"
    } else {
        "The judge answered, but its verdict could not be kept"
    };
    format!("{e}. {what}. The request can have cost money").into()
}

/// What the terminal tells and hears while a judge is asked.
struct Waiting;

impl Control for Waiting {
    fn stopped(&self) -> bool {
        stop::before_request()
    }

    fn waits(&self, time: Duration) {
        stop::pause(time);
    }
}

impl Judge {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        let Self { task, target, .. } = self;
        preflight_kind(self.out.as_deref(), "modelshot")?;
        if !target.chosen() {
            return Err("select an explicit --provider and --model for judging".into());
        }
        if target.provider == Some(Provider::Mock) {
            return Err("a simulation cannot judge an answer. Choose a real model with --provider and --model, or with --saved-model NAME. To grade it yourself, use modelshot review".into());
        }
        let home = Home::discover()?;
        let choice = target.resolve(&home.settings()?)?;
        let model = choice.model;
        sendable(&model)?;
        let item = study(&self.file)?;
        let name = typed_path(&self.file);
        let (t, o) = find(&item, &task, self.attempt, &name)?;
        let task = &t.id;
        if !matches!(t.rubric, Rubric::Written { .. }) {
            let attempt = attempt(self.attempt);
            return Err(format!(
                "judge grades only written answers, and {task} is graded automatically. To correct its grade yourself, run modelshot review {name} --task {task}{attempt}"
            )
            .into());
        }
        let prompt = study::judge_prompt(t, o.response.raw.as_deref().unwrap_or_default());
        let most = 1 + u32::from(asking::retries(&model));
        let most = most.min(model.max_requests.unwrap_or(u32::MAX));
        writeln!(
            out,
            "Judge request includes question, rubric, reference and answer for {} / {:?} · {} bytes · up to {}",
            model.provider.name(),
            model.requested,
            prompt.len(),
            counted(most as usize, "request")
        )?;
        terms(out, &model, &choice.notes)?;
        writeln!(out, "{}", billing_note(model.provider))?;
        if self.dry_run {
            return nothing_sent(out, &home, &target, &model);
        }
        // Nobody should pay for a verdict that has no room. The new snapshot
        // holds the old one, the request and a reply of roughly this size.
        let reply = 8 * model.max_output_tokens.unwrap_or_default() as usize;
        let bytes = item.encode()?.len() + prompt.len() + reply.max(64 * 1024);
        home.writable(self.out.as_deref(), bytes)?;
        keys::none_saved_in(&(&model, &prompt))?;
        // Last, because it can ask a person.
        let key = target.key(out, &model)?;
        out.flush()?;
        let ending = stop::listen();
        let _ = writeln!(io::stderr(), "  Waiting for the judge. {ending}");
        if stop::before_request() {
            return Err(stop::Stopped("stopped before anything was sent".into()).into());
        }
        stop::judging();
        let revised = modelshot_engine::judge(
            &item,
            task,
            self.attempt,
            model,
            target.allow_remote,
            key.as_ref(),
            &Waiting,
        )?;
        let failed = revised.run().kind == study::Kind::FailedJudgment;
        let path = home
            .keep(&revised, self.out.as_deref())
            .map_err(|e| lost(e, failed))?;
        stop::saved(&path);
        writeln!(out, "Saved {}", shown(&path))?;
        render::summary(out, &revised, &saved_as(&revised, self.out.as_deref()))?;
        let (_, judged) = revised.run().find(task, self.attempt)?;
        if let Some(failed) = judged.failed_judgments.last().filter(|_| failed) {
            let judge = &failed.judge;
            let why = match judge.response.status {
                Status::Complete => {
                    "It answered, but not with one mark and a reason for each criterion.".into()
                }
                _ => unanswered(&judge.model, &judge.response, false),
            };
            let why = format!(
                "the judge gave no verdict, so the grade stays as it was. {why} Evidence saved at {}",
                shown(&path)
            );
            return Err(if stop::asked() {
                stop::Stopped(why).into()
            } else {
                why.into()
            });
        }
        left(out, &revised, self.out.as_deref())
    }
}
