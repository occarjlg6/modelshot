//! What the library holds, and what is in one benchmark. Nothing here saves,
//! adds or runs anything.
use super::{day, line, place, short, size};
use crate::{
    common::{self, Result, plain},
    options::{count, no_key},
};
use clap::{Args, ValueEnum};
use modelshot_core::bench::{Example, Pack, Plan, Preset, Rubric, Settings};
use modelshot_engine::{
    display::{counted, path as shown, typed, typed_path},
    library::{self, Apart, BUILT_IN_NOTE, EXAMPLE, EXAMPLE_NOTE, Saved},
    names::{self, readable},
    search, sheet,
    storage::Home,
};
use serde_json::json;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};

const PRESETS: [Preset; 3] = [Preset::Quick, Preset::Standard, Preset::Thorough];

/// The built-in sizes, each with its name.
fn sizes() -> impl Iterator<Item = (&'static str, Preset)> {
    library::SIZES.into_iter().zip(PRESETS)
}

/// The built-in size with this name.
pub fn size_of(name: &Path) -> Option<(&'static str, Preset)> {
    sizes().find(|(key, _)| name.as_os_str() == *key)
}

#[derive(Args)]
pub struct List {
    /// Show only those that mention every one of these words in their name, version or size
    #[arg(long, value_name = "WORDS")]
    search: Option<String>,
    /// Write the list as JSON on standard output
    #[arg(long)]
    json: bool,
}

impl List {
    pub fn run(self, out: &mut impl Write, home: &Home) -> Result<()> {
        let saved = home.benchmarks()?;
        let query = self.search.unwrap_or_default();
        no_key("--search", &query)?;
        let wanted = |text: &str| query.split_whitespace().all(|w| search::contains(text, w));
        let sizes: Vec<_> = sizes()
            .map(|(name, preset)| (name, 2 * preset.per_track()))
            .filter(|(name, n)| wanted(&format!("{name} built in {}", counted(*n, "question"))))
            .collect();
        let example = library::example()?;
        let public = wanted(&format!("example {EXAMPLE} {}", line(&example)));
        let kept: Vec<&Saved> = saved.iter().filter(|s| wanted(&described(s))).collect();
        if self.json {
            let mut all: Vec<_> = sizes
                .iter()
                .map(|(name, n)| json!({"kind": "built-in", "preset": name, "questions": n}))
                .collect();
            if public {
                all.push(json!({
                    "kind": "example", "pack": "example", "name": example.name,
                    "version": example.version, "questions": example.families.len(),
                    "fixed": example.fixed(),
                }));
            }
            all.extend(kept.iter().map(|s| entry(&saved, s)));
            writeln!(out, "{}", common::json(&all.into())?)?;
            return Ok(());
        }
        if !sizes.is_empty() {
            writeln!(out, "Built in · use a name after --preset")?;
            for (name, n) in &sizes {
                writeln!(out, "  {name} · {}", counted(*n, "question"))?;
            }
        }
        if public {
            writeln!(out, "Public example · use its name after --pack")?;
            writeln!(
                out,
                "  example · {EXAMPLE} · {} · fixed",
                counted(example.families.len(), "question")
            )?;
        }
        if !kept.is_empty() {
            writeln!(out, "Your library · use a name after --pack")?;
        }
        for s in &kept {
            match &s.problem {
                None => writeln!(
                    out,
                    "  {} · {} · {}",
                    library::typed(&saved, s),
                    detail(s),
                    day(s.changed_ms)
                )?,
                Some(why) => writeln!(
                    out,
                    "  {} cannot be used · {}",
                    shown(Path::new(&s.name)),
                    plain(why)
                )?,
            }
        }
        if saved.is_empty() && query.trim().is_empty() {
            writeln!(
                out,
                "Your library is empty. Write a benchmark with modelshot benchmark new --out quiz.json, or add a file that somebody sent you with modelshot benchmark add FILE"
            )?;
        } else if sizes.is_empty() && !public && kept.is_empty() {
            writeln!(out, "No benchmark matches {query:?}.")?;
        }
        writeln!(out, "Folder {}", shown(&home.0.join("benchmarks")))?;
        Ok(())
    }
}

/// Everything that a search looks at.
fn described(s: &Saved) -> String {
    match s.questions {
        Some(n) => size(&s.name, &s.version, n, s.fixed),
        None => s.name.clone(),
    }
}

fn detail(s: &Saved) -> String {
    let whole = described(s);
    let detail = whole.trim_start_matches(&s.name).trim_start();
    match &s.apart {
        None => detail.to_owned(),
        Some(Apart::Author(own) | Apart::Terms(own)) => format!("{own} · {detail}"),
        Some(Apart::File(mark)) => format!("file {mark} · {detail}"),
    }
}

fn entry(saved: &[Saved], s: &Saved) -> serde_json::Value {
    // A file name can hold bytes that are no text.
    let path = s.path.to_string_lossy();
    let mut entry = json!({"kind": "library", "path": path, "changed_ms": s.changed_ms});
    let facts = match (&s.problem, s.questions) {
        (None, Some(n)) => json!({
            "pack": if library::typed(saved, s) == typed(&s.path) {
                json!(path)
            } else {
                json!(library::typed(saved, s))
            },
            "name": s.name, "version": s.version, "questions": n, "fixed": s.fixed,
            "sha256": s.fingerprint,
        }),
        (problem, _) => json!({"problem": problem}),
    };
    if let (Some(entry), serde_json::Value::Object(facts)) = (entry.as_object_mut(), facts) {
        entry.extend(facts);
    }
    entry
}

/// One text of a question.
#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Field {
    /// The prompt
    Question,
    /// The correct answer
    Answer,
    /// Why it is right
    Explanation,
}

#[derive(Args)]
pub struct Show {
    /// A file, NAME or NAME@VERSION of your library, example, quick, standard or thorough
    #[arg(value_name = "BENCHMARK")]
    benchmark: PathBuf,
    /// Print every question in full, with its answer
    #[arg(long, conflicts_with = "question")]
    questions: bool,
    /// Print one question in full, by its number or its ID
    #[arg(long, value_name = "NUMBER")]
    question: Option<String>,
    /// Leave out answers, explanations and what a good answer must do
    #[arg(long, conflicts_with = "field")]
    hide_answers: bool,
    /// Print this text of the question and nothing else, for a file or another program
    #[arg(long, value_enum, requires = "question", value_name = "PART")]
    field: Option<Field>,
    /// Only this version of a question that has several, counted from 1
    #[arg(long, value_parser = count::<usize>, value_name = "NUMBER", requires = "question")]
    version_of_question: Option<usize>,
    /// Which questions a built-in size shows. A snapshot with the same seed asks them
    #[arg(long, value_parser = count::<u64>, value_name = "NUMBER")]
    seed: Option<u64>,
}

/// A question as both kinds of benchmark have it.
pub struct Question {
    id: Option<String>,
    topic: String,
    skill: String,
    level: u8,
    rubric: Rubric,
    versions: Vec<Example>,
}

pub fn of_pack(pack: &Pack) -> Vec<Question> {
    let ids = pack.manifest.as_ref().map(|m| &m.ids);
    let families = pack.families.iter().enumerate();
    families
        .map(|(i, f)| Question {
            id: ids.and_then(|ids| ids.get(i)).cloned(),
            topic: f.category.clone(),
            skill: f.skill.clone(),
            level: f.difficulty,
            rubric: f.rubric.clone(),
            versions: f.variants.clone(),
        })
        .collect()
}

fn of_plan(plan: Plan) -> Vec<Question> {
    let tasks = plan.tasks.into_iter();
    tasks
        .map(|t| Question {
            id: Some(t.id),
            topic: t.category,
            skill: t.skill,
            level: t.difficulty,
            rubric: t.rubric,
            versions: vec![Example {
                prompt: t.prompt,
                reference: t.reference,
                rationale: t.rationale,
            }],
        })
        .collect()
}

impl Show {
    pub fn run(self, out: &mut impl Write, home: &Home) -> Result<()> {
        // A file goes first and the library does not, as with the example.
        let size = size_of(&self.benchmark).filter(|_| !self.benchmark.is_file());
        if let Some((name, preset)) = size {
            let seed = self.seed.unwrap_or(1);
            let settings = Settings {
                preset,
                ..Settings::default()
            };
            let questions = of_plan(Plan::new(settings, seed, 1)?);
            if self.question.is_none() {
                built_in(out, name, preset, seed)?;
                grading(out, &questions)?;
            }
            return self.read(out, &questions);
        }
        if self.seed.is_some() {
            return Err(
                "--seed is for quick, standard and thorough, whose questions are generated".into(),
            );
        }
        let public = home.benchmark_file(&self.benchmark)?.is_none();
        let pack = home.benchmark(&self.benchmark)?;
        let questions = of_pack(&pack);
        if self.question.is_none() {
            self.header(out, home, &pack, public, &questions)?;
        }
        self.read(out, &questions)
    }

    fn header(
        &self,
        out: &mut impl Write,
        home: &Home,
        pack: &Pack,
        public: bool,
        questions: &[Question],
    ) -> Result<()> {
        writeln!(out, "{}", line(pack))?;
        if public {
            writeln!(out, "{EXAMPLE_NOTE}")?;
        }
        writeln!(
            out,
            "{}\n",
            if pack.fixed() {
                "Each snapshot asks the same questions."
            } else {
                "Each snapshot repeats one version of every question and adds another that changes. All versions should be equally difficult."
            }
        )?;
        // Reading a file has nothing to do with a library that cannot be read.
        let saved = home.benchmarks().unwrap_or_default();
        if let Some(m) = &pack.manifest {
            fact(out, "Author", &m.author)?;
            fact(out, "Terms", &m.license)?;
            fact(out, "Source", &m.source)?;
            let seed = m.seed.map_or("unspecified".into(), |n| n.to_string());
            let selection = format!("{} · sampling seed {seed}", m.selection);
            fact(out, "Selection", &selection)?;
            let origin = saved
                .iter()
                .find(|s| !s.fingerprint.is_empty() && m.selection.ends_with(&s.fingerprint));
            if let Some(origin) = origin {
                let name = format!("{} {}", origin.name, names::version(&origin.version));
                fact(out, "Made from", &format!("{name} of your library"))?;
            }
            grading(out, questions)?;
            fact(out, "SHA-256", &format!("{} (verified)", m.sha256))?;
        } else {
            grading(out, questions)?;
            writeln!(
                out,
                "This file has no checksum of its own. Check the author and the license."
            )?;
            fact(
                out,
                "SHA-256",
                &format!("{} (calculated)", pack.fingerprint()?),
            )?;
        }
        match library::same(&saved, pack) {
            Some(kept) => fact(out, "Library", &format!("Saved as {}", shown(&kept.path)))?,
            None if public => {}
            None => {
                let add = format!(
                    "Not in your library. Add it with modelshot benchmark add {}",
                    typed_path(&self.benchmark)
                );
                fact(out, "Library", &add)?;
            }
        }
        Ok(())
    }

    fn read(&self, out: &mut impl Write, questions: &[Question]) -> Result<()> {
        let Some(typed) = &self.question else {
            if self.questions {
                return every(out, questions, self.hide_answers);
            }
            writeln!(out, "\nQuestions")?;
            for (i, q) in questions.iter().enumerate() {
                brief(out, i, q)?;
            }
            return Ok(());
        };
        let ids: Vec<&str> = questions
            .iter()
            .map(|q| q.id.as_deref().unwrap_or_default())
            .collect();
        let at = place(&ids, typed)?;
        let q = &questions[at];
        let version = self
            .version_of_question
            .map(|n| version(n, q.versions.len()))
            .transpose()?;
        let Some(field) = self.field else {
            full(out, at, q, version, self.hide_answers)?;
            if let Some((_, accepts)) = sheet::rule(&q.rubric) {
                writeln!(out, "  How it is checked\n    {accepts}")?;
            }
            return Ok(());
        };
        if version.is_none() && q.versions.len() > 1 {
            return Err(format!(
                "question {} has {}. Choose one with --version-of-question",
                at + 1,
                counted(q.versions.len(), "version")
            )
            .into());
        }
        let example = &q.versions[version.unwrap_or(0)];
        exactly(
            out,
            match field {
                Field::Question => &example.prompt,
                Field::Answer => &example.reference,
                Field::Explanation => &example.rationale,
            },
        )
    }
}

/// The place of version `n` of a question that has `count`.
pub fn version(n: usize, count: usize) -> Result<usize> {
    match n.checked_sub(1).filter(|i| *i < count) {
        Some(i) => Ok(i),
        None => Err(format!("this question has {}", counted(count, "version")).into()),
    }
}

/// A text as it is, for a file or another program. A terminal obeys some
/// signs, so there it gets the same as everything else that is read.
fn exactly(out: &mut impl Write, text: &str) -> Result<()> {
    if !io::stdout().is_terminal() {
        write!(out, "{text}")?;
        return Ok(());
    }
    let safe = plain(text);
    writeln!(out, "{safe}")?;
    if safe != text {
        writeln!(
            io::stderr(),
            "Some signs that a terminal would obey were replaced. Send the output to a file to get the exact text."
        )?;
    }
    Ok(())
}

fn fact(out: &mut impl Write, name: &str, text: &str) -> Result<()> {
    writeln!(out, "{name:<10} {}", plain(text).replace('\n', " "))?;
    Ok(())
}

fn built_in(out: &mut impl Write, name: &str, preset: Preset, seed: u64) -> Result<()> {
    writeln!(out, "{} · built in", names::preset(preset))?;
    writeln!(out, "{BUILT_IN_NOTE}")?;
    writeln!(
        out,
        "Half of them are Replay questions, which a later snapshot repeats. The other half are Fresh ones, which change."
    )?;
    writeln!(
        out,
        "Every snapshot has its own seed and asks others like these. To ask exactly these: modelshot snapshot --preset {name} --seed {seed}\n"
    )?;
    Ok(())
}

/// How hard the questions are and who checks them.
fn grading(out: &mut impl Write, questions: &[Question]) -> Result<()> {
    let levels = [1, 2, 3].map(|n| questions.iter().filter(|q| q.level == n).count());
    fact(
        out,
        "Levels",
        &format!(
            "{} of level 1 · {} of level 2 · {} of level 3",
            levels[0], levels[1], levels[2]
        ),
    )?;
    let mut rules: Vec<(&str, usize)> = Vec::new();
    for q in questions {
        let name = rule_name(&q.rubric);
        match rules.iter_mut().find(|(n, _)| *n == name) {
            Some((_, count)) => *count += 1,
            None => rules.push((name, 1)),
        }
    }
    let rules = rules.iter().map(|(name, n)| format!("{name} {n}"));
    fact(out, "Checked by", &rules.collect::<Vec<_>>().join(" · "))
}

pub(super) fn rule_name(rubric: &Rubric) -> &'static str {
    sheet::rule(rubric).map_or("Rust program", |(name, _)| name)
}

fn brief(out: &mut impl Write, i: usize, q: &Question) -> Result<()> {
    let first = q.versions.first().map_or("", |v| &v.prompt);
    let mut facts = vec![short(first, 80), rule_name(&q.rubric).into()];
    if q.versions.len() > 1 {
        facts.push(counted(q.versions.len(), "version"));
    }
    facts.extend(q.id.clone());
    writeln!(out, "{:>4} · {}", i + 1, facts.join(" · "))?;
    Ok(())
}

/// Every question in full, one after the other.
pub fn every(out: &mut impl Write, questions: &[Question], hide_answers: bool) -> Result<()> {
    for (i, q) in questions.iter().enumerate() {
        writeln!(out)?;
        full(out, i, q, None, hide_answers)?;
    }
    Ok(())
}

fn full(
    out: &mut impl Write,
    i: usize,
    q: &Question,
    version: Option<usize>,
    hide_answers: bool,
) -> Result<()> {
    let mut facts = vec![
        readable(&q.topic),
        readable(&q.skill),
        format!("level {}", q.level),
    ];
    facts.dedup();
    facts.push(rule_name(&q.rubric).into());
    facts.extend(q.id.clone());
    // The names come from whoever wrote the file.
    writeln!(out, "Question {} · {}", i + 1, plain(&facts.join(" · ")))?;
    if let Rubric::Written { criteria } = &q.rubric
        && !hide_answers
    {
        writeln!(out, "  Criteria")?;
        for criterion in criteria {
            passage(out, &format!("• {criterion}"))?;
        }
    }
    for (j, example) in q.versions.iter().enumerate() {
        if version.is_some_and(|wanted| wanted != j) {
            continue;
        }
        if q.versions.len() > 1 {
            writeln!(out, "  Version {}", j + 1)?;
        } else {
            writeln!(out, "  Prompt")?;
        }
        passage(out, &example.prompt)?;
        if hide_answers {
            continue;
        }
        let written = matches!(q.rubric, Rubric::Written { .. });
        writeln!(
            out,
            "  {}",
            if written {
                "A good answer to compare with"
            } else {
                "Correct answer"
            }
        )?;
        passage(out, &example.reference)?;
        if q.rubric == Rubric::Exact && example.reference.trim() != example.reference {
            writeln!(
                out,
                "  This answer starts or ends with a space or an empty line."
            )?;
        }
        writeln!(out, "  Why it is right")?;
        passage(out, &example.rationale)?;
    }
    Ok(())
}

/// Text that somebody wrote, set in so that it cannot pass for a heading.
fn passage(out: &mut impl Write, text: &str) -> Result<()> {
    for line in plain(text).split('\n') {
        writeln!(out, "{}", format!("    {line}").trim_end())?;
    }
    Ok(())
}
