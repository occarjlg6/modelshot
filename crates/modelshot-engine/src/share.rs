//! What a picture of a result may say. Both clients draw the same one.
//!
//! A shared picture leaves the computer, so this is an allowlist: only what is
//! written here goes into it. It never holds a question, an answer, a system
//! prompt, an address, a folder, a seed or an amount of money. The picture is
//! in English in every language of the application, like the reports, because
//! it is read by others.
use crate::{
    catalog,
    display::counted,
    keys::holds_key,
    library, names,
    storage::Home,
    told::{self, Finding},
    view::{Certainty, Moves, Row, Sign, View, moved},
};
use modelshot_card::{self as card, Card, Change, Column, Range, Way};
use modelshot_core::{
    analysis::{Aggregate, Coverage, Delta, Identity, compare, summarize},
    bench::{Plan, Task, Track},
    listing::unseen,
    study::{Kind, Method, Model, Observation, Provider, Record, Run, Subject},
};
use std::{cmp::Ordering, collections::BTreeSet};

/// Why there is no picture. Each says what to do instead.
#[derive(Clone, Copy, PartialEq, Eq, Debug, thiserror::Error)]
pub enum Refusal {
    #[error("no answer of this snapshot has a score yet, so an image would show nothing")]
    NoScore,
    #[error("both snapshots are the same one. Choose an earlier one to compare with")]
    Same,
    #[error("both snapshots hold the same answers, graded again. Share one of them on its own")]
    Regraded,
    #[error("no question was graded the same way in both snapshots. Share one of them on its own")]
    NoPairs,
    #[error(
        "a name or a setting in this result looks like an API key, and an image is made to be shared"
    )]
    Key,
    #[error("these snapshots cannot be compared: {0}")]
    Incompatible(&'static str),
}

/// Whether the benchmark has a name that somebody chose for it. The built-in
/// ones are the same for everybody.
pub fn named(plan: &Plan) -> bool {
    plan.settings.pack.is_some()
}

/// Whether everybody can know this exact benchmark: a built-in one, the example
/// or one that the marketplace offers. The file itself does not tell, because
/// terms and notes are typed by hand, so the name of any other one is a secret
/// until somebody says otherwise.
pub fn published(plan: &Plan, home: &Home) -> bool {
    let Some(pack) = &plan.settings.pack else {
        return true;
    };
    let same = |known: &str| pack.fingerprint().is_ok_and(|own| own == known);
    library::example()
        .and_then(|example| Ok(example.fingerprint()?))
        .is_ok_and(|example| same(&example))
        || catalog::public(home).is_some_and(|list| list.entries.iter().any(|e| same(&e.digest)))
}

/// One snapshot, or the change from an earlier one. `name` puts the name of a
/// benchmark into the picture that somebody wrote.
pub fn picture(before: Option<&Record>, latest: &Record, name: bool) -> Result<Card, Refusal> {
    let card = match before {
        None => single(latest, name),
        Some(before) => pair(before, latest, name),
    }?;
    // The names in it were typed by somebody.
    if holds_key(&text(&card)) {
        return Err(Refusal::Key);
    }
    Ok(card)
}

fn single(record: &Record, name: bool) -> Result<Card, Refusal> {
    let run = record.run();
    let summary = summarize(record, None);
    let coverage = summary.coverage();
    if coverage.graded == 0 {
        return Err(Refusal::NoScore);
    }
    let view = View::new(None, record);
    let rows: Vec<&Row> = view.rows.iter().collect();
    let full = rows.iter().filter(|row| row.sign == Sign::Full).count();
    let own = named(&run.plan);
    let asked = |track| {
        let group = summary.track(track);
        group.filter(|group| group.responses > 0)
    };
    let groups = [Track::Replay, Track::Fresh].map(|track| (track, asked(track)));
    let alone = groups.iter().filter(|(_, group)| group.is_some()).count() == 1;
    let mut columns = Vec::new();
    for (track, group) in groups {
        let Some(group) = group else {
            continue;
        };
        let (score, detail) = known(group, &rows);
        columns.push(Column {
            name: match track {
                _ if alone => "Average score",
                Track::Replay => "Fixed questions",
                Track::Fresh => "New questions",
            }
            .into(),
            score,
            detail,
        });
    }
    let missing = coverage.total - coverage.graded;
    Ok(Card {
        names: vec![model(&run.model)],
        simulated: run.simulated,
        title: title(full, coverage),
        detail: match missing {
            0 => String::new(),
            1 => "1 answer has no grade.".into(),
            n => format!("{n} answers have no grade."),
        },
        columns,
        change: None,
        rows: squares(&rows, own, false),
        legend: legend(&rows, None),
        facts: [Some(benchmark(&[record], name)), setup(record)]
            .into_iter()
            .flatten()
            .collect(),
        date: dated(run),
        version: version(run),
    })
}

fn title(full: usize, coverage: Coverage) -> String {
    match (full, coverage.total) {
        (1, 1) => "The only answer earned full credit".into(),
        (0, 1) => "The only answer fell below full credit".into(),
        (0, n) => format!("None of {n} answers earned full credit"),
        (full, n) if full == n => format!("All {n} answers earned full credit"),
        (full, n) => format!("{full} of {n} answers earned full credit"),
    }
}

/// The score of one set of questions. What has no grade could have been right
/// or wrong, and a picture is read at a glance, so an incomplete score is not
/// shown as one number but as the two that it lies between.
fn known(group: &Aggregate, rows: &[&Row]) -> (String, String) {
    let coverage = group.coverage();
    let (graded, total) = (coverage.graded, coverage.total);
    let missing = total - graded;
    let Some(mean) = group.mean else {
        return (
            "No score".into(),
            format!("None of {total} answers has a grade"),
        );
    };
    if missing == 0 {
        return (
            percent(mean),
            format!("{} graded", counted(total, "answer")),
        );
    }
    // Every question has the same number of attempts and counts once, so all
    // answers weigh the same.
    let mine = rows.iter().filter(|row| row.track == group.track);
    let sum: f64 = mine.filter_map(|row| row.after).sum();
    let (low, high) = (sum / total as f64, (sum + missing as f64) / total as f64);
    let (low, mean) = (percent(low), percent(sum / graded as f64));
    let graded = match graded {
        1 => format!("The only graded answer scored {mean}."),
        n => format!("The {n} graded answers average {mean}."),
    };
    let missing = match missing {
        1 => "The other one".to_owned(),
        n => format!("The other {n}"),
    };
    (
        format!("{}–{}", low.trim_end_matches('%'), percent(high)),
        format!("{graded} {missing} could be right or wrong."),
    )
}

fn pair(before: &Record, latest: &Record, name: bool) -> Result<Card, Refusal> {
    if before.id() == latest.id() {
        return Err(Refusal::Same);
    }
    if summarize(latest, None).coverage().graded == 0 {
        return Err(Refusal::NoScore);
    }
    let (first, run) = (before.run(), latest.run());
    // Any difference is then one of the grades, and not one of the model.
    let mut answers = first.observations.iter().zip(&run.observations);
    if (graded_later(first) || graded_later(run))
        && (&first.model, &first.plan) == (&run.model, &run.plan)
        && answers.all(|(a, b)| a.response == b.response)
    {
        return Err(Refusal::Regraded);
    }
    let comparison = compare(before, latest, None, 0.05).map_err(|e| Refusal::Incompatible(e.0))?;
    let view = View::new(Some(before), latest);
    let moves = Moves::count(&comparison, &view);
    let overall = |track| {
        let whole = |d: &&Delta| d.category.is_none() && d.track == track;
        comparison.groups.iter().find(whole)
    };
    let replay = overall(Track::Replay).filter(|_| moves.matched > 0);
    let replay = replay.ok_or(Refusal::NoPairs)?;
    let (Some(old), Some(new), Some(effect)) = (replay.before, replay.after, replay.effect) else {
        return Err(Refusal::NoPairs);
    };
    let certainty = Certainty::of(replay, run.plan.repeats);
    let way = match moved(old, new) {
        Ordering::Less => Way::Lower,
        Ordering::Greater => Way::Higher,
        Ordering::Equal => Way::Same,
    };
    let Finding { title, detail } = verdict(way, &moves, certainty, run.plan.repeats);
    let rows: Vec<&Row> = view
        .rows
        .iter()
        .filter(|r| r.track == Track::Replay)
        .collect();
    let own = named(&run.plan);
    let mut names = [model(&first.model), model(&run.model)];
    if names[0] == names[1] && first.model.requested != run.model.requested {
        // Files in different folders can have the same name. They can also be
        // the same file, so this says no more than what is known.
        names[1] += " (another model ID)";
    }
    let mut facts: Vec<String> = fresh(before, latest).into_iter().collect();
    facts.push(benchmark(&[before, latest], name));
    match (setup(before), setup(latest)) {
        (a, b) if a == b => facts.extend(a),
        (a, b) => {
            let said = |role, told: Option<String>| told.map(|told| format!("{role}: {told}"));
            facts.extend([said("Before", a), said("After", b)].into_iter().flatten());
        }
    }
    facts.extend(changed(before, latest));
    Ok(Card {
        names: once(names),
        simulated: run.simulated,
        title,
        detail,
        columns: vec![Column {
            name: "Average score".into(),
            score: match way {
                Way::Same => percent(new),
                _ => format!("{} → {}", percent(old), percent(new)),
            },
            detail: alike(replay, run.plan.repeats),
        }],
        change: Some(Change {
            text: match way {
                Way::Same => "No change".into(),
                _ => points(effect.abs()),
            },
            way,
            clear: matches!(certainty, Certainty::Tested { clear: true, .. })
                && agrees(way, certainty),
            range: replay.interval.map(|interval| {
                let (low, high) = (signed(interval.low), signed(interval.high));
                let range = Range {
                    change: effect * 100.,
                    low: interval.low * 100.,
                    high: interval.high * 100.,
                };
                (range, format!("95% interval: {low} to {high} points"))
            }),
        }),
        rows: squares(&rows, own, true),
        legend: legend(&rows, Some(run.plan.repeats)),
        facts,
        date: once([dated(first), dated(run)]).join(" → "),
        version: once([version(first), version(run)]).join(" → "),
    })
}

/// Two values that say the same are said once.
fn once([before, after]: [String; 2]) -> Vec<String> {
    if before == after {
        vec![after]
    } else {
        vec![before, after]
    }
}

/// What the scores of both runs are taken from. Only answers with the same
/// kind of grade in both of them count.
fn alike(replay: &Delta, repeats: u8) -> String {
    let all = replay.tasks * usize::from(repeats);
    match replay.matched_attempts {
        Some(n) if n < all => {
            let what = if repeats > 1 { "answers" } else { "questions" };
            format!("{n} of {all} {what} graded alike in both runs")
        }
        _ => format!("{} in both runs", counted(replay.tasks, "question")),
    }
}

/// What is different in the second run besides the settings that the picture
/// shows. Without it a reader puts the whole change down to the model.
fn changed(before: &Record, latest: &Record) -> Option<String> {
    let (old, new) = (&before.run().model, &latest.run().model);
    let mut changes = Vec::new();
    if old.system_prompt.is_some()
        && new.system_prompt.is_some()
        && old.system_prompt != new.system_prompt
    {
        changes.push("the system prompt");
    }
    // A run without an address went to the usual one.
    let address = |model: &Model| {
        let usual = names::usual_address(model.provider);
        let written = model.endpoint.as_deref().unwrap_or(usual);
        written.trim_end_matches('/').to_owned()
    };
    if (old.provider, model(old)) == (new.provider, model(new)) && address(old) != address(new) {
        changes.push("the server address");
    }
    let [a, b] = [before, latest].map(|record| hosts(record.run()));
    // The settings name one or two hosts and count more of them.
    if a != b && a.len() == b.len() && a.len() > NAMED_HOSTS {
        changes.push("the hosts that OpenRouter used");
    }
    if (old.provider, &old.requested) == (new.provider, &new.requested) {
        let [a, b] = [before, latest].map(|record| summarize(record, None).operations.identities);
        let differs = |field: fn(&Identity) -> &Option<String>| {
            let known = |ids: &BTreeSet<Identity>| -> BTreeSet<String> {
                let said = ids.iter().filter_map(|id| field(id).clone());
                said.filter(|said| !said.trim().is_empty()).collect()
            };
            let (a, b) = (known(&a), known(&b));
            !a.is_empty() && !b.is_empty() && a != b
        };
        if differs(|id| &id.returned) || differs(|id| &id.version) || differs(|id| &id.local_digest)
        {
            changes.push("the version of the model that the server reports");
        }
    }
    let answers = before
        .run()
        .observations
        .iter()
        .zip(&latest.run().observations);
    let graders: BTreeSet<&str> = answers.filter_map(|(a, b)| regrader(a, b)).collect();
    changes.extend(graders);
    let (last, others) = changes.split_last()?;
    Some(match others {
        [] => format!("Changed between the runs: {last}"),
        _ => format!("Changed between the runs: {} and {last}", others.join(", ")),
    })
}

/// Who graded one position of both runs, when it was the same kind of grader
/// and still not the same one. A score can move with the strictness of a judge
/// alone. The name of a person stays out.
fn regrader(before: &Observation, latest: &Observation) -> Option<&'static str> {
    // The last review is the one that counts.
    let (a, b) = (before.reviews.last()?, latest.reviews.last()?);
    match (&a.judge, &b.judge) {
        (Some(a), Some(b)) => ((a.model.provider, &a.model.requested)
            != (b.model.provider, &b.model.requested))
            .then_some("the AI judge"),
        (None, None) => {
            let name = |name: &str| name.trim().to_lowercase();
            (name(&a.reviewer) != name(&b.reviewer)).then_some("the person who graded")
        }
        _ => None,
    }
}

/// Whether the answers that crossed full credit went the way of the score.
/// With partial credit the two can part, and then no direction is clear.
fn agrees(way: Way, certainty: Certainty) -> bool {
    match certainty {
        Certainty::Tested { lost, gained, .. } => match way {
            Way::Lower => lost > gained,
            Way::Higher => gained > lost,
            Way::Same => false,
        },
        _ => false,
    }
}

/// The sentence that people remember, so it carries what the test found and
/// not only which number is larger.
fn verdict(way: Way, moves: &Moves, certainty: Certainty, repeats: u8) -> Finding {
    let questions = match moves.matched {
        1 => "the same question".to_owned(),
        n => format!("the same {n} questions"),
    };
    let went = match way {
        Way::Lower => "lower",
        _ => "higher",
    };
    let title = match certainty {
        _ if moves.lower + moves.higher == 0 => format!("Same score on {questions}"),
        Certainty::Tested { clear: true, .. } if agrees(way, certainty) => {
            format!("Scored {went} on {questions}")
        }
        // The changes of single questions can cancel each other out.
        Certainty::SeveralAttempts | Certainty::NoPairs => match way {
            Way::Same => format!("Same average on {questions}, not tested"),
            _ => format!("Change on {questions}, not tested"),
        },
        _ => format!("No clear difference on {questions}"),
    };
    // With several attempts the legend counts answers, so the unit is said.
    let moved = match (moves.lower, moves.higher) {
        (0, n) => format!("{} scored higher and none lower", counted(n, "question")),
        (n, 0) => format!("{} scored lower and none higher", counted(n, "question")),
        (n, m) => format!("{} scored lower and {m} higher", counted(n, "question")),
    };
    let detail = match certainty {
        _ if moves.lower + moves.higher == 0 => "No question gained or lost credit.".into(),
        Certainty::Tested { .. } => told::certainty(certainty).detail,
        Certainty::SeveralAttempts => format!(
            "{moved}. The exact test needs one attempt per question, and here are {repeats}."
        ),
        _ => format!("{moved}, but none crossed full credit, which is what the exact test counts."),
    };
    Finding {
        title,
        detail: names::capital(&detail),
    }
}

/// New questions differ from run to run, so nothing about them is tested. The
/// scores are those that a picture of each run alone shows.
fn fresh(before: &Record, latest: &Record) -> Option<String> {
    let told = |record: &Record| {
        let summary = summarize(record, None);
        let group = summary.track(Track::Fresh).filter(|g| g.responses > 0)?;
        let view = View::new(None, record);
        let (score, _) = known(group, &view.rows.iter().collect::<Vec<_>>());
        let coverage = group.coverage();
        Some((group.mean.map(|_| score), coverage.total - coverage.graded))
    };
    let ((old, lost), (new, open)) = (told(before)?, told(latest)?);
    let asked = |record: &Record| -> BTreeSet<String> {
        let tasks = record.run().plan.tasks.iter();
        let fresh = tasks.filter(|task| task.track == Track::Fresh);
        fresh.map(|task| task.prompt.clone()).collect()
    };
    let tasks = &latest.run().plan.tasks;
    let n = tasks.iter().filter(|t| t.track == Track::Fresh).count();
    // Two models can answer one set of questions, and a benchmark with few
    // versions of each comes back to them.
    let (a, b) = (asked(before), asked(latest));
    let questions = if a == b {
        let more = counted(n, "more question");
        format!("{more}, the same in both runs")
    } else if a.is_disjoint(&b) {
        format!("{} in each run", counted(n, "new question"))
    } else {
        format!("{n} changing questions in each run, some of them the same")
    };
    let missing = match lost + open {
        0 => String::new(),
        1 => ". 1 answer has no grade".into(),
        n => format!(". {n} answers have no grade"),
    };
    // The same answer can have another score from another kind of grader.
    let methods = [before, latest].map(|record| {
        let rows = record.run().rows();
        rows.map(|(task, answer)| (task.track == Track::Fresh).then(|| graded(task, answer))?)
    });
    let [a, b] = methods;
    let regraded = a
        .zip(b)
        .any(|pair| matches!(pair, (Some((a, _)), Some((b, _))) if a != b));
    let scores = match (old, new) {
        (None, None) => return Some(format!("Also asked: {questions}, not graded")),
        _ if regraded => {
            return Some(format!(
                "Also asked: {questions}, graded in different ways, not compared{missing}"
            ));
        }
        (old, new) => [old, new]
            .map(|score| score.unwrap_or_else(|| "no score".into()))
            .join(" → "),
    };
    Some(format!(
        "Also asked: {questions}, {scores}, not tested{missing}"
    ))
}

/// The kinds of a built-in benchmark are the same for everybody. Those of
/// another one could say what it is about, so its answers stand together.
fn squares(rows: &[&Row], own: bool, pair: bool) -> Vec<card::Row> {
    let mut kinds: Vec<&str> = Vec::new();
    for row in rows {
        if !own && !kinds.contains(&row.category.as_str()) {
            kinds.push(&row.category);
        }
    }
    let tracks = |of: &dyn Fn(&Row) -> bool| -> Vec<Vec<card::Sign>> {
        [Track::Replay, Track::Fresh]
            .into_iter()
            .filter(|track| rows.iter().any(|row| row.track == *track))
            .map(|track| {
                let mine = rows.iter().filter(|row| row.track == track && of(row));
                let mut signs: Vec<_> = mine.map(|row| mark(row, pair)).collect();
                signs.sort();
                signs
            })
            .collect()
    };
    if own {
        return vec![card::Row {
            name: String::new(),
            cells: tracks(&|_| true),
        }];
    }
    let row = |kind: &&str| card::Row {
        name: names::readable(kind),
        cells: tracks(&|row| row.category == **kind),
    };
    kinds.iter().map(row).collect()
}

/// The sign of one answer in the picture. What the comparison leaves out is
/// drawn as open, because no change was measured there.
fn mark(row: &Row, pair: bool) -> card::Sign {
    match row.sign {
        _ if pair && row.regraded => card::Sign::Open,
        Sign::Lower => card::Sign::Lower,
        Sign::Higher => card::Sign::Higher,
        Sign::Full | Sign::Same => card::Sign::Full,
        Sign::Below => card::Sign::Below,
        Sign::Format => card::Sign::Format,
        Sign::Ungraded | Sign::Lost | Sign::Gained => card::Sign::Open,
    }
}

/// A comparison says how many attempts each question had, because its title
/// counts questions and every sign is one answer.
fn legend(rows: &[&Row], pair: Option<u8>) -> Vec<(card::Sign, String)> {
    use card::Sign::*;
    let several = pair.is_some_and(|repeats| repeats > 1);
    let pair = pair.is_some();
    let words = |sign| match (sign, pair) {
        (Lower, _) => "scored lower",
        (Higher, _) => "scored higher",
        (Full, false) => "full credit",
        (Full, true) => "unchanged, full credit",
        (Below, false) => "below full credit",
        (Below, true) => "unchanged, below full credit",
        (Format, false) => "right content, wrong format",
        (Format, true) => "unchanged, wrong format",
        (Open, false) => "without a grade",
        (Open, true) => "left out, not graded alike",
    };
    [Lower, Higher, Full, Format, Below, Open]
        .into_iter()
        .filter_map(|sign| {
            let n = rows.iter().filter(|row| mark(row, pair) == sign).count();
            let what = match sign {
                Lower | Higher if several => format!("{} ", counted(n, "answer")),
                _ => format!("{n} "),
            };
            (n > 0).then(|| (sign, what + words(sign)))
        })
        .collect()
}

/// How an answer was graded and its share of full credit, when it has a grade.
fn graded(task: &Task, answer: &Observation) -> Option<(Method, f64)> {
    let grade = answer.effective(task, None)?;
    Some((grade.method, grade.fraction()?))
}

/// What was asked, how often and who graded it.
fn benchmark(records: &[&Record], name: bool) -> String {
    let latest = records[records.len() - 1];
    let plan = &latest.run().plan;
    let mut parts = vec![match &plan.settings.pack {
        Some(_) if name => Some(clean(&names::benchmark(plan)))
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| "A custom benchmark".into()),
        Some(_) => "A custom benchmark, name not shown".into(),
        None => format!(
            "Modelshot {} benchmark",
            names::preset(plan.settings.preset)
        ),
    }];
    if let Some(level) = plan.settings.difficulty {
        parts.push(format!("level {level}"));
    }
    if records.len() == 1 {
        parts.push(counted(plan.tasks.len(), "question"));
    }
    parts.push(match plan.repeats {
        1 => "1 attempt each".into(),
        n => format!("{n} attempts each"),
    });
    let grades: Vec<(Method, f64)> = records
        .iter()
        .flat_map(|record| record.run().rows())
        .filter_map(|(task, answer)| graded(task, answer))
        .collect();
    let methods = grades.iter().map(|(method, _)| match method {
        Method::Deterministic => "automatically",
        Method::Ai => "by an AI judge",
        Method::Human => "by a person",
    });
    let methods = Vec::from_iter(BTreeSet::from_iter(methods));
    parts.push(format!("graded {}", methods.join(" and ")));
    if grades.iter().any(|(_, score)| *score > 0. && *score < 1.) {
        parts.push("partial credit counts".into());
    }
    parts.join(" · ")
}

/// How many hosts are named before they are only counted.
const NAMED_HOSTS: usize = 2;

/// The companies that OpenRouter sent the questions to. The same weights score
/// differently from host to host, so they belong to the result.
fn hosts(run: &Run) -> BTreeSet<String> {
    run.observations
        .iter()
        .filter(|_| run.model.provider == Provider::Openrouter)
        .filter_map(|answer| answer.response.serving_provider.as_deref())
        .map(clean)
        .filter(|host| !host.is_empty())
        .collect()
}

/// Who served the model and with which settings. A server address, the system
/// prompt and every limit on spending stay out.
fn setup(record: &Record) -> Option<String> {
    let run = record.run();
    let model = &run.model;
    if run.simulated || model.provider == Provider::Mock {
        return None;
    }
    if model.provider == Provider::Manual {
        let from = match model.subject {
            Subject::Consumer => " from a chat application,",
            Subject::Agent => " from an agent,",
            Subject::Local => " from a local model,",
            Subject::Api => " from an API,",
            Subject::Simulation | Subject::Unknown => "",
        };
        return Some(format!("Answers{from} typed in by hand"));
    }
    let hosts = hosts(run);
    let provider = names::provider(model.provider);
    let mut parts = vec![match hosts.len() {
        0 => provider.to_owned(),
        1..=NAMED_HOSTS => format!("{provider} ({})", Vec::from_iter(hosts).join(", ")),
        n => format!("{provider} ({n} hosts)"),
    }];
    parts.push(match model.temperature {
        Some(t) => format!("temperature {t}"),
        None => "default temperature".into(),
    });
    if let Some(p) = model.top_p {
        parts.push(format!("top-p {p}"));
    }
    if let Some(effort) = &model.reasoning_effort {
        parts.push(format!("reasoning {}", clean(effort)));
    }
    if let Some(n) = model.max_output_tokens {
        parts.push(format!("up to {} tokens", names::grouped(n.into())));
    }
    if model.system_prompt.is_some() {
        parts.push("own system prompt".into());
    }
    if model.tools_enabled == Some(true) {
        parts.push("tools on".into());
    }
    Some(parts.join(" · "))
}

/// What a model is called in public. Some servers name it by the file it was
/// loaded from, and the folders of a computer are nobody's business.
fn model(model: &Model) -> String {
    if model.provider == Provider::Mock {
        let script = names::simulation(&model.requested);
        return format!("Simulation: {}", clean(script).to_lowercase());
    }
    let name = clean(&model.requested);
    let letter = |drive: &str| drive.len() == 1 && drive.chars().all(|c| c.is_ascii_alphabetic());
    // A tag can follow the name of the file.
    let file = match name.rsplit_once(':') {
        Some((file, tag)) if !tag.contains('/') => file,
        _ => &name,
    }
    .to_lowercase();
    let weights = [".gguf", ".safetensors", ".bin", ".onnx", ".llamafile"]
        .iter()
        .any(|ending| file.ends_with(ending));
    let folder = name.starts_with(['/', '~', '.'])
        || name.contains('\\')
        || name.contains("://")
        || name
            .split_once(":/")
            .is_some_and(|(drive, _)| letter(drive))
        || (name.contains('/') && weights);
    let name = match name
        .trim_end_matches(['/', '\\'])
        .rsplit(['/', '\\'])
        .next()
    {
        Some(file) if folder => file.to_owned(),
        _ => name,
    };
    if name.is_empty() {
        // The fonts of the picture cannot draw every script.
        let written = model.requested.chars().any(char::is_alphanumeric);
        let missing = if written {
            "Model name not displayable"
        } else {
            "Unnamed model"
        };
        return missing.into();
    }
    name
}

/// One line without characters that nobody sees or that turn text around.
/// Letters that the picture cannot draw become a sign that something is
/// missing, because an empty box says less.
fn clean(text: &str) -> String {
    let mut seen = String::new();
    for c in text.chars() {
        match c {
            c if c.is_whitespace() => seen.push(' '),
            c if unseen(c) => {}
            c if card::known(c) => seen.push(c),
            c if c.is_alphanumeric() && !seen.ends_with('…') => seen.push('…'),
            _ => {}
        }
    }
    let words: Vec<&str> = seen.split(' ').filter(|w| !w.is_empty()).collect();
    if !seen.contains(char::is_alphanumeric) {
        return String::new();
    }
    words.join(" ")
}

/// A share with one decimal at most. Only a full score reads as 100%.
fn percent(share: f64) -> String {
    let value = share * 100.;
    let value = if value >= 100. - 1e-9 || value <= 1e-9 {
        value.round()
    } else {
        value.clamp(0.1, 99.9)
    };
    format!("{}%", decimal(value))
}

fn decimal(value: f64) -> String {
    let text = format!("{value:.1}");
    text.strip_suffix(".0").unwrap_or(&text).to_owned()
}

fn points(change: f64) -> String {
    match decimal((change * 100.).max(0.1)).as_str() {
        "1" => "1 point".into(),
        n => format!("{n} points"),
    }
}

fn signed(change: f64) -> String {
    match decimal(change.abs() * 100.).as_str() {
        "0" => "0".into(),
        n if change < 0. => format!("−{n}"),
        n => format!("+{n}"),
    }
}

/// The version that wrote the snapshot. Another one may have other questions
/// behind the same name.
fn version(run: &Run) -> String {
    clean(&run.app_version)
}

/// Whether the snapshot holds the answers of an earlier one with other grades.
/// It has the time and the version of the grading and not those of the answers.
fn graded_later(run: &Run) -> bool {
    matches!(
        run.kind,
        Kind::Review | Kind::Regrade | Kind::FailedJudgment
    )
}

/// The day of the answers, or what else the day of the snapshot stands for.
fn dated(run: &Run) -> String {
    let day = day(run.created_ms);
    if graded_later(run) {
        format!("graded {day}")
    } else {
        day
    }
}

/// The day in UTC, as in `22 Dec 2026`.
fn day(ms: u64) -> String {
    time::OffsetDateTime::from_unix_timestamp_nanos(i128::from(ms) * 1_000_000).map_or_else(
        |_| String::new(),
        |time| {
            let month = time.month().to_string();
            format!("{} {} {}", time.day(), &month[..3], time.year())
        },
    )
}

/// The same result as text, to put beside the picture. It serves those who
/// cannot see it, and it reads well with and without Markdown.
pub fn text(card: &Card) -> String {
    let mut text = card.names.join(" → ");
    if card.simulated {
        text.push_str(" (SIMULATED, no real model)");
    }
    text.push('\n');
    text.push_str(&card.title);
    text.push('.');
    if !card.detail.is_empty() {
        text.push(' ');
        text.push_str(&card.detail);
    }
    text.push_str("\n\n");
    let mut line = |said: &str| {
        text.push_str("- ");
        text.push_str(said);
        text.push('\n');
    };
    for column in &card.columns {
        let mut said = format!("{}: {}", column.name, column.score);
        if let Some(change) = &card.change {
            said += match change.way {
                Way::Lower => ", down ",
                Way::Higher => ", up ",
                Way::Same => ", ",
            };
            said += &change.text.to_lowercase();
            if let Some((_, range)) = &change.range {
                said += &format!(" ({range})");
            }
        }
        line(&format!("{said}. {}", column.detail));
    }
    let signs: Vec<&str> = card.legend.iter().map(|(_, said)| said.as_str()).collect();
    line(&format!("Answers: {}", signs.join(", ")));
    for fact in &card.facts {
        line(fact);
    }
    line(&format!(
        "{} · Modelshot {}, https://modelshot.dev",
        card.date, card.version
    ));
    text
}

#[cfg(test)]
mod tests;
