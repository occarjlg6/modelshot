//! What a result says in the terminal, in words for people: what was found in
//! one sentence, how sure that is, what happened to each answer, why it lost a
//! point and why two snapshots cannot be compared. The numbers come from the
//! analysis and the view. The window has sentences of its own, because they
//! are translated.
use crate::{
    display::{counted, outcome},
    names,
    sheet::rule,
    view::{Certainty, Filter, Moves, Note, Sign, View},
};
use modelshot_core::{
    analysis::{Content, Coverage, OtherModel, Reasoning, Shift, too_easy},
    bench::{Plan, Rubric},
    study::{Criterion, EFFORTS, Method, Record},
};
use std::collections::BTreeSet;

/// A sentence that says it, and what it rests on or leaves out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    pub title: String,
    pub detail: String,
}

/// What happened to one answer.
pub fn sign(sign: Sign) -> &'static str {
    match sign {
        Sign::Lower => "Scored lower",
        Sign::Higher => "Scored higher",
        Sign::Full => "Full credit",
        Sign::Below => "Below full credit",
        Sign::Format => "Format-only",
        Sign::Ungraded => "Ungraded",
        Sign::Lost => "Lost its grade",
        Sign::Gained => "Newly graded",
        Sign::Regraded => note(Note::MethodChanged),
        Sign::Same => "Unchanged score",
    }
}

/// How many answers carry a sign, such as `2 scored lower`.
pub fn tallied((of, count): (Sign, usize)) -> String {
    let name = match of {
        Sign::Format => "right content, wrong format",
        Sign::Lost if count > 1 => "lost their grade",
        Sign::Regraded => "graded in another way",
        of => sign(of),
    };
    format!("{count} {}", name.to_lowercase())
}

/// Why there is no score, or what is unusual about it.
pub fn note(note: Note) -> &'static str {
    match note {
        Note::Unanswered(status) => outcome(status).0,
        Note::ToJudge => "To judge",
        Note::Ungraded => "Ungraded",
        Note::FormatOnly => "Format-only",
        Note::Unclear => "Unclear",
        Note::NewlyUngraded => "Newly ungraded",
        Note::NewlyGraded => "Newly graded",
        Note::MethodChanged => "Grading method changed",
    }
}

/// The name and the reason of a grade for people. Records keep the wording of
/// the grader, which names its method.
pub fn criterion(rule: &Criterion) -> (&str, &str) {
    if rule.name != "BBEH v1 final answer" {
        return (&rule.name, &rule.explanation);
    }
    let reason = if rule.awarded == rule.maximum {
        "The final answer is the expected one."
    } else {
        "The final answer is not the expected one."
    };
    ("Final answer", reason)
}

/// Who gave a grade.
pub fn grade_by(method: Method) -> &'static str {
    match method {
        Method::Deterministic => "an automatic grade",
        Method::Ai => "a grade by an AI judge",
        Method::Human => "a grade by a person",
    }
}

/// Why nothing is left when only one kind of grade counts.
pub fn no_grade(method: Option<Method>) -> String {
    method.map_or("No answer matches.".into(), |method| {
        format!("No answer here has {}.", grade_by(method))
    })
}

/// What one snapshot shows. The command that opens the answers stands below.
pub fn snapshot(view: &View, coverage: Coverage) -> Finding {
    let below = view.count(Filter::Below);
    let ungraded = view.count(Filter::Ungraded);
    let waiting = view.count(Filter::Waiting);
    let judge = match waiting {
        1 => "1 answer waits for your judgment".to_owned(),
        n => format!("{n} answers wait for your judgment"),
    };
    let graded = coverage.graded;
    let title = match (graded, below) {
        (0, _) if waiting > 0 => judge.clone(),
        (0, _) => "No answer has a score yet".into(),
        (1, 1..) => "The only graded answer fell below full credit".into(),
        (n, 1..) => format!("{below} of {n} answers fell below full credit"),
        (1, 0) if coverage.partial() => "The only graded answer earned full credit".into(),
        (1, 0) => "The only answer earned full credit".into(),
        (n, 0) if coverage.partial() => format!("All {n} graded answers earned full credit"),
        (n, 0) => format!("All {n} answers earned full credit"),
    };
    let detail = if waiting > 0 && graded == 0 {
        let (answers, their, them) = match waiting {
            1 => ("answer", "its", "it"),
            _ => ("answers", "their", "them"),
        };
        format!("Judge the {answers} against {their} criteria to score {them}.")
    } else if waiting > 0 {
        let them = if waiting == 1 { "it" } else { "them" };
        format!("{judge}. Scores leave {them} out until then.")
    } else if ungraded > 0 {
        let have = if ungraded == 1 { "has" } else { "have" };
        format!(
            "{ungraded} of {} {have} no grade. Scores exclude missing and ungraded answers.",
            coverage.total
        )
    } else if below > 0 {
        "Every lost point is saved with its reason.".into()
    } else {
        "Recheck later to see whether the result holds.".into()
    };
    Finding { title, detail }
}

/// What a comparison shows.
pub fn comparison(moves: &Moves) -> Finding {
    let n = moves.matched;
    let form = match moves.format {
        0 => String::new(),
        format if format < moves.lower => format!(", {format} only for the format"),
        _ => ", only for the format".into(),
    };
    // Fresh questions are new in each snapshot, so the title does not count them.
    let questions = match moves.fresh {
        true => "repeated questions",
        false => "questions",
    };
    let title = match (moves.lower, moves.higher) {
        _ if n == 0 => "No comparable Replay scores".into(),
        (0, 0) if n == 1 => "The one comparable question kept its score".into(),
        (0, 0) => format!("All {n} comparable questions kept their score"),
        (0, _) if n == 1 => "The one comparable question scored higher than in the baseline".into(),
        _ if n == 1 => {
            format!("The one comparable question scored lower than in the baseline{form}")
        }
        (0, up) => format!("{up} of {n} {questions} scored higher than in the baseline"),
        (down, _) => format!("{down} of {n} {questions} scored lower than in the baseline{form}"),
    };
    let out = |n: usize, one: &str, many: &str| match n {
        0 => None,
        1 => Some(format!("1 answer {one}.")),
        n => Some(format!("{n} answers {many}.")),
    };
    let lost = out(
        moves.lost,
        "lost its grade and is left out",
        "lost their grade and are left out",
    );
    let waiting = out(
        moves.waiting,
        "waits for your judgment and is left out",
        "wait for your judgment and are left out",
    );
    let regraded = out(
        moves.regraded,
        "was graded in another way and is left out",
        "were graded in another way and are left out",
    );
    let quiet = n > 0 && moves.lower + moves.higher == 0;
    let alone = n == 1 && !quiet;
    let left = moves.lost + moves.waiting + moves.regraded;
    let rest = !alone && (!quiet || left == 0 && !moves.regraded_copy);
    let rest = rest.then(|| others(moves));
    // What moved is then the work of a grader, and the title is what people
    // remember.
    let (title, moved) = match moves.regraded_copy {
        true => (REGRADED.into(), Some(format!("{title}."))),
        false => (title, None),
    };
    let content = moves.content.map(content);
    let parts: Vec<String> = [moved, rest, content, waiting, lost, regraded]
        .into_iter()
        .flatten()
        .collect();
    Finding {
        title,
        detail: parts.join(" "),
    }
}

/// How many answers were right, whatever their format.
fn content(of: Content) -> String {
    let Content {
        before,
        after,
        matched,
        ..
    } = of;
    match matched {
        1 => format!("Right content, in any format: {before} → {after} of 1 answer."),
        n => format!("Right content, in any format: {before} → {after} of {n} answers."),
    }
}

const REGRADED: &str = "The same answers, graded again";

/// What happened to the questions that the title does not count.
fn others(moves: &Moves) -> String {
    match (moves.lower, moves.higher, moves.same) {
        _ if moves.matched == 0 => {
            "No repeated question was graded the same way in both snapshots.".into()
        }
        (0, 0, _) => "The wording of the answers may still differ.".into(),
        (0, _, 0) | (_, 0, 0) => "No repeated question kept its score.".into(),
        (0, _, 1) | (_, 0, 1) => "The other one kept its score.".into(),
        (0, _, same) | (_, 0, same) => format!("The other {same} kept their score."),
        (_, up, 0) => format!("{up} scored higher."),
        (_, up, 1) => format!("{up} scored higher and 1 kept its score."),
        (_, up, same) => format!("{up} scored higher and {same} kept their score."),
    }
}

/// How sure a difference is. The title has no period.
pub fn certainty(certainty: Certainty) -> Finding {
    let (title, detail) = match certainty {
        Certainty::SameAnswers => (
            "No exact test",
            "Both snapshots hold the same answers, so a test would say nothing about the model."
                .to_owned(),
        ),
        Certainty::SeveralAttempts => (
            "No exact test",
            "It needs a single attempt per question, and these runs have several.".to_owned(),
        ),
        Certainty::NoPairs => (
            "No exact test",
            "No question was graded the same way in both runs.".to_owned(),
        ),
        Certainty::NoMoves => (
            "Nothing to test",
            "No answer moved between full credit and less.".to_owned(),
        ),
        Certainty::Tested {
            lost,
            gained,
            format,
            p,
            clear,
        } => (
            if clear {
                "Change detected"
            } else {
                "No clear change"
            },
            format!(
                "{}{} If the model performed the same as before, a difference at least this large would appear in {} ({}).",
                crossed(lost, gained),
                by_format(format),
                odds(p),
                p_value(p)
            ),
        ),
    };
    Finding {
        title: title.into(),
        detail,
    }
}

/// How many answers crossed full credit, and which way.
pub fn crossed(lost: usize, gained: usize) -> String {
    match (lost, gained) {
        (0, _) => format!(
            "{} gained full credit, none lost it.",
            counted(gained, "answer")
        ),
        (_, 0) => format!(
            "{} lost full credit, none gained it.",
            counted(lost, "answer")
        ),
        _ => format!(
            "{} lost full credit, {gained} gained it.",
            counted(lost, "answer")
        ),
    }
}

/// How many of the answers that lost full credit are right in another form.
fn by_format(format: usize) -> String {
    match format {
        0 => String::new(),
        1 => " 1 of those that lost it has the right content.".into(),
        n => format!(" {n} of those that lost it have the right content."),
    }
}

/// Why a high score is no good news for somebody who looks for changes, and
/// what leaves more room.
pub fn easy(record: &Record, method: Option<Method>) -> Option<&'static str> {
    let model = &record.run().model;
    let none = EFFORTS[0];
    let silent = model.reasoning_effort.as_deref() == Some(none);
    let offered = model.provider.efforts().contains(&none);
    too_easy(record, method).then_some(match offered && !silent {
        true => {
            "More than 85% of the answers are right, whatever their format. A weaker model could score the same, so a change can go unnoticed. Use harder questions, or the reasoning effort none if the model takes it."
        }
        false => {
            "More than 85% of the answers are right, whatever their format. A weaker model could score the same, so a change can go unnoticed. Use harder questions."
        }
    })
}

/// How much more or less the model reasoned, when that is worth a note. No
/// score shows it.
pub fn reasoning(of: &Reasoning) -> Option<String> {
    let how = match of.shift? {
        Shift::Less => "less",
        Shift::More => "more",
    };
    let much = match of.change() {
        Some(change) => format!("reasoned {:.0}% {how} than in the baseline", change * 100.),
        None => "did not reason in the baseline and does now".into(),
    };
    Some(format!(
        "The model {much}: {} → {} tokens. {} of {} questions took fewer and {} took more. The score and the exact test do not count this.",
        of.before, of.after, of.less, of.questions, of.more
    ))
}

/// Which model answered, when the server named another one.
pub fn other_model(of: &OtherModel) -> String {
    format!(
        "The server named another model than in the baseline for {} of {}. Baseline: {}. This snapshot: {}.",
        of.answers,
        counted(of.known, "answer"),
        listed(&of.before),
        listed(&of.after)
    )
}

/// The first names of a set, in quotes because they come from a file. A server
/// that changes often would fill the page.
pub fn listed(names: &BTreeSet<String>) -> String {
    const MOST: usize = 3;
    let mut shown: Vec<_> = names.iter().take(MOST).map(|n| format!("{n:?}")).collect();
    if names.len() > MOST {
        shown.push("…".into());
    }
    shown.join(", ")
}

/// A probability as a count that a reader can picture, never rounded to
/// certainty.
fn odds(p: f64) -> String {
    match p {
        _ if p >= 0.9995 => "every comparison".into(),
        _ if p < 0.001 => "fewer than 1 of 1,000 comparisons".into(),
        _ if p < 0.01 => "fewer than 1 of 100 comparisons".into(),
        _ => format!("about {} of 100 comparisons", hundredths(p)),
    }
}

/// A probability in whole hundredths, below 100.
pub fn hundredths(p: f64) -> u8 {
    (p * 100.).round().min(99.) as u8
}

fn p_value(p: f64) -> String {
    if p < 0.0001 {
        "p < 0.0001".into()
    } else {
        format!("p = {p:.4}")
    }
}

/// One thing that two snapshots must share to be compared, with its value in
/// both.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Requirement {
    pub name: &'static str,
    pub before: String,
    pub after: String,
    pub same: bool,
}

/// The rules for the answers that the questions of a plan use, each one once.
pub fn rubrics(plan: &Plan) -> Vec<&Rubric> {
    let mut found: Vec<&Rubric> = Vec::new();
    for task in &plan.tasks {
        let kind = std::mem::discriminant(&task.rubric);
        if found.iter().all(|r| std::mem::discriminant(*r) != kind) {
            found.push(&task.rubric);
        }
    }
    found
}

/// What two snapshots must share. The analysis decides whether they can be
/// compared. This only shows the recorded facts it reads.
pub fn requirements(a: &Record, b: &Record) -> [Requirement; 5] {
    let (left, right) = (a.run(), b.run());
    let (p, q) = (&left.plan, &right.plan);
    let requirement = |name, before: String, after: String, same| Requirement {
        name,
        before,
        after,
        same,
    };
    let origin = |simulated: bool| if simulated { "Simulated" } else { "Real" }.to_owned();
    // The version of the rules, and which ones the questions use when that differs.
    let rules = [p, q].map(|plan| {
        let name = |rubric: &Rubric| rule(rubric).map_or("Rust submission", |(name, _)| name);
        let mut names: Vec<_> = rubrics(plan).into_iter().map(name).collect();
        names.sort_unstable();
        names.join(", ")
    });
    let alike = rules[0] == rules[1];
    let graded = |grader: &str, rules: &str| match alike {
        true => grader.to_owned(),
        false => format!("{grader} · {rules}"),
    };
    let questions = |plan: &Plan| {
        let level = plan.settings.difficulty;
        let level = level.map_or(String::new(), |level| format!(", level {level}"));
        let count = counted(plan.tasks.len(), "question");
        format!("{}, {count}{level}", names::benchmark(plan))
    };
    [
        requirement(
            "Answers",
            origin(left.simulated),
            origin(right.simulated),
            left.simulated == right.simulated,
        ),
        requirement(
            "Benchmark",
            questions(p),
            questions(q),
            p.settings == q.settings && p.generator == q.generator,
        ),
        requirement(
            "Replay seed",
            p.replay_seed.to_string(),
            q.replay_seed.to_string(),
            p.replay_seed == q.replay_seed,
        ),
        requirement(
            "Attempts",
            p.repeats.to_string(),
            q.repeats.to_string(),
            p.repeats == q.repeats,
        ),
        requirement(
            "Grader",
            graded(&left.grader, &rules[0]),
            graded(&right.grader, &rules[1]),
            left.grader == right.grader && alike,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Capture, Permissions, simulated, view::tally};
    use modelshot_core::{
        analysis::{compare, summarize},
        study::{Mark, Method, Model, Provider, Review, Verdict},
    };

    #[test]
    fn a_clue_about_the_model_is_a_sentence_of_its_own() {
        let of = |less, more, before, after, shift| Reasoning {
            questions: 50,
            less,
            more,
            before,
            after,
            p: 0.001,
            shift,
        };
        let end = "The score and the exact test do not count this.";
        for (found, text) in [
            (
                of(45, 5, 13_518, 6_058, Some(Shift::Less)),
                "The model reasoned 55% less than in the baseline: 13518 → 6058 tokens. 45 of 50 questions took fewer and 5 took more.",
            ),
            (
                of(0, 50, 0, 900, Some(Shift::More)),
                "The model did not reason in the baseline and does now: 0 → 900 tokens. 0 of 50 questions took fewer and 50 took more.",
            ),
        ] {
            assert_eq!(reasoning(&found), Some(format!("{text} {end}")));
        }
        assert_eq!(reasoning(&of(26, 24, 13_518, 6_058, None)), None);

        let names = |n: usize| (0..n).map(|i| format!("m{i}")).collect::<BTreeSet<_>>();
        let found = OtherModel {
            answers: 1,
            known: 50,
            before: names(1),
            after: names(4),
        };
        assert_eq!(
            other_model(&found),
            r#"The server named another model than in the baseline for 1 of 50 answers. Baseline: "m0". This snapshot: "m0", "m1", "m2", …."#
        );
    }

    #[test]
    fn a_comparison_says_what_moved_and_what_is_left_out() {
        let none = Moves {
            regraded_copy: false,
            fresh: false,
            waiting: 0,
            lower: 0,
            higher: 0,
            same: 6,
            matched: 6,
            lost: 0,
            regraded: 0,
            format: 0,
            content: None,
        };
        let content = |before, after, matched| {
            Some(Content {
                before,
                after,
                matched,
                differs: true,
            })
        };
        for (moves, title, detail) in [
            (
                none,
                "All 6 comparable questions kept their score",
                "The wording of the answers may still differ.",
            ),
            (
                Moves {
                    lower: 2,
                    same: 4,
                    ..none
                },
                "2 of 6 questions scored lower than in the baseline",
                "The other 4 kept their score.",
            ),
            (
                Moves {
                    lower: 3,
                    same: 3,
                    format: 2,
                    content: content(6, 5, 6),
                    ..none
                },
                "3 of 6 questions scored lower than in the baseline, 2 only for the format",
                "The other 3 kept their score. Right content, in any format: 6 → 5 of 6 answers.",
            ),
            (
                Moves {
                    lower: 2,
                    same: 4,
                    format: 2,
                    content: content(6, 6, 6),
                    ..none
                },
                "2 of 6 questions scored lower than in the baseline, only for the format",
                "The other 4 kept their score. Right content, in any format: 6 → 6 of 6 answers.",
            ),
            // The strict score stands still, and the content does not.
            (
                Moves {
                    content: content(5, 1, 6),
                    ..none
                },
                "All 6 comparable questions kept their score",
                "The wording of the answers may still differ. Right content, in any format: 5 → 1 of 6 answers.",
            ),
            (
                Moves {
                    higher: 5,
                    same: 1,
                    lost: 1,
                    ..none
                },
                "5 of 6 questions scored higher than in the baseline",
                "The other one kept its score. 1 answer lost its grade and is left out.",
            ),
            (
                Moves {
                    fresh: true,
                    lower: 1,
                    higher: 5,
                    same: 0,
                    ..none
                },
                "1 of 6 repeated questions scored lower than in the baseline",
                "5 scored higher.",
            ),
            (
                Moves {
                    lower: 1,
                    same: 0,
                    matched: 1,
                    lost: 1,
                    ..none
                },
                "The one comparable question scored lower than in the baseline",
                "1 answer lost its grade and is left out.",
            ),
            (
                Moves {
                    same: 0,
                    matched: 0,
                    regraded: 2,
                    ..none
                },
                "No comparable Replay scores",
                "No repeated question was graded the same way in both snapshots. 2 answers were graded in another way and are left out.",
            ),
            // The model said the same, so what moved must not be the title.
            (
                Moves {
                    regraded_copy: true,
                    lower: 2,
                    same: 4,
                    ..none
                },
                "The same answers, graded again",
                "2 of 6 questions scored lower than in the baseline. The other 4 kept their score.",
            ),
            (
                Moves {
                    regraded_copy: true,
                    ..none
                },
                "The same answers, graded again",
                "All 6 comparable questions kept their score.",
            ),
        ] {
            let told = comparison(&moves);
            assert_eq!((told.title.as_str(), told.detail.as_str()), (title, detail));
        }
    }

    #[test]
    fn nothing_that_moved_is_never_called_unclear() {
        let told = certainty(Certainty::NoMoves);
        assert_eq!(told.title, "Nothing to test");
        let split = |lost, gained, format, p, clear| {
            certainty(Certainty::Tested {
                lost,
                gained,
                format,
                p,
                clear,
            })
            .detail
        };
        assert_eq!(
            split(9, 0, 0, 0.0039, true),
            "9 answers lost full credit, none gained it. If the model performed the same as before, a difference at least this large would appear in fewer than 1 of 100 comparisons (p = 0.0039)."
        );
        for (p, told) in [
            (1., "in every comparison (p = 1.0000)"),
            (0.997, "in about 99 of 100 comparisons (p = 0.9970)"),
            (0.0391, "in about 4 of 100 comparisons (p = 0.0391)"),
            (0.0002, "in fewer than 1 of 1,000 comparisons (p = 0.0002)"),
            (0.00001, "in fewer than 1 of 1,000 comparisons (p < 0.0001)"),
        ] {
            assert!(split(1, 1, 0, p, false).contains(told), "{told}");
        }
        let text = split(9, 0, 7, 0.0039, true);
        let form = "none gained it. 7 of those that lost it have the right content. If";
        assert!(text.contains(form), "{text}");
    }

    #[test]
    fn a_grade_of_one_method_counts_only_the_answers_that_have_it() {
        let (a, b) = simulated(42).unwrap();
        let by = |method| {
            let view = View::graded(Some(&a), &b, method);
            (view.rows.len(), view.count(Filter::Changed))
        };
        assert_eq!(by(None), (12, 2));
        assert_eq!(by(Some(Method::Deterministic)), (12, 2));
        // Nobody reviewed anything, so there is nothing to call a failure.
        assert_eq!(by(Some(Method::Human)), (0, 0));
        // A review of one of the two is a change, whichever comes first.
        let review = Review {
            reviewer: "Ana".into(),
            verdict: Verdict {
                marks: vec![Mark {
                    pass: true,
                    evidence: "right".into(),
                }],
            },
            recorded_ms: 1,
            judge: None,
        };
        let reviewed = b.review("replay-001", 1, review).unwrap();
        for (a, b, sign) in [(&a, &reviewed, Sign::Gained), (&reviewed, &a, Sign::Lost)] {
            let view = View::graded(Some(a), b, Some(Method::Human));
            let signs: Vec<_> = view.rows.iter().map(|row| row.sign).collect();
            assert_eq!((signs, view.count(Filter::Changed)), (vec![sign], 1));
        }
        let view = View::new(None, &b);
        let told = snapshot(&view, summarize(&b, None).coverage());
        assert_eq!(told.title, "4 of 12 answers fell below full credit");
        assert_eq!(
            tally(&view.listed(Filter::All, ""))
                .into_iter()
                .map(tallied)
                .collect::<Vec<_>>(),
            ["8 full credit", "4 below full credit"]
        );
    }

    #[test]
    fn a_question_is_found_by_its_words_in_any_order_and_without_accents() {
        let (_, b) = simulated(42).unwrap();
        let mut view = View::new(None, &b);
        view.rows[0].title = "¿Qué número sigue?".into();
        view.rows[0].skill = "time_sum".into();
        for typed in ["sum time", "NUMERO que", "replay-001 time_sum", ""] {
            assert!(view.rows[0].named(typed), "{typed}");
        }
        assert!(!view.rows[0].named("sum zebra"));
    }

    #[test]
    fn a_reason_does_not_name_the_method_of_the_grader() {
        let mut rule = Criterion {
            name: "BBEH v1 final answer".into(),
            expected: "4".into(),
            actual: "5".into(),
            awarded: 0,
            maximum: 1,
            explanation: "differs under BBEH v1".into(),
        };
        let wrong = "The final answer is not the expected one.";
        assert_eq!(criterion(&rule), ("Final answer", wrong));
        rule.name = "Exact answer".into();
        assert_eq!(criterion(&rule), ("Exact answer", "differs under BBEH v1"));
    }

    #[test]
    fn what_keeps_two_snapshots_apart_is_named() {
        let (a, _) = simulated(42).unwrap();
        let take = |seed| {
            let plan = modelshot_core::bench::Plan::new(Default::default(), seed, 2).unwrap();
            Capture {
                model: Model::new(Provider::Mock, "perfect".into()),
                plan,
                parent_id: None,
                answers: None,
            }
            .run(Permissions::default(), |_, _, _| {})
            .unwrap()
        };
        let b = take(7);
        assert!(compare(&a, &b, None, 0.05).is_err());
        let differ: Vec<_> = requirements(&a, &b)
            .into_iter()
            .filter(|r| !r.same)
            .collect();
        let named: Vec<_> = differ
            .iter()
            .map(|r| (r.name, r.before.as_str(), r.after.as_str()))
            .collect();
        assert_eq!(named, [("Replay seed", "42", "7"), ("Attempts", "1", "2")]);
        assert!(requirements(&b, &take(7)).iter().all(|r| r.same));
    }
}
