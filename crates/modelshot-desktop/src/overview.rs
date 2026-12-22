//! The first thing a result shows: the finding in one sentence, the scores
//! beside how sure they are, and the map that leads to every answer.
use super::*;
use crate::charts::{chance_scale, meter};
use crate::guide::{self, Anchor};
use crate::icons::{self, Icon};
use crate::map;
use eframe::egui::{self, Color32, Ui, vec2};
use modelshot_core::{
    analysis::{Coverage, Delta},
    bench::Track,
};
use modelshot_engine::{
    display,
    names::benchmark,
    view::{Certainty, Filter, Moves, Row, View},
};

const SIMULATED: &str =
    "Simulated data illustrates the method only. It says nothing about a real model.";

/// A score with its coverage, and the baseline's when there is one.
struct Score {
    track: Track,
    now: (Option<f64>, Coverage),
    earlier: Option<Earlier>,
}

/// What a score is compared with. Both values of a comparison use only the
/// questions with a grade in both runs.
struct Earlier {
    value: Option<f64>,
    coverage: Coverage,
    effect: Option<f64>,
    /// Questions behind both values, out of all that were planned.
    shared: (usize, usize),
    /// The scores of both whole runs, as their own pages show them.
    whole: [Option<f64>; 2],
}

impl Score {
    fn partial(&self) -> bool {
        self.now.1.partial()
            || self
                .earlier
                .as_ref()
                .is_some_and(|e| e.coverage.partial() || e.shared.0 < e.shared.1)
    }
}

/// How the paired questions moved, in words.
trait Told {
    fn headline(&self) -> String;
    fn sentence(&self) -> String;
    fn outcome(&self) -> String;
}

impl Told for Moves {
    fn headline(&self) -> String {
        let n = self.matched;
        match (self.lower, self.higher) {
            _ if n == 0 => "No comparable Replay scores".into(),
            (0, 0) if n == 1 => "The one comparable question kept its score".into(),
            (0, 0) => format!("All {n} comparable questions kept their score"),
            (0, _) if n == 1 => "The one comparable question scored higher".into(),
            _ if n == 1 => "The one comparable question scored lower".into(),
            (0, up) => format!("{up} of {n} Replay questions scored higher"),
            (down, _) => format!("{down} of {n} Replay questions scored lower"),
        }
    }

    fn sentence(&self) -> String {
        let lost = match self.lost {
            0 => None,
            1 => Some("1 answer lost its grade and is left out.".to_owned()),
            n => Some(format!("{n} answers lost their grade and are left out.")),
        };
        let waiting = match self.waiting {
            0 => None,
            1 => Some("1 answer waits for your judgment and is left out.".to_owned()),
            n => Some(format!(
                "{n} answers wait for your judgment and are left out."
            )),
        };
        let regraded = match self.regraded {
            0 => None,
            1 => Some("1 answer was graded in another way and is left out.".to_owned()),
            n => Some(format!(
                "{n} answers were graded in another way and are left out."
            )),
        };
        let quiet = self.matched > 0 && self.lower + self.higher == 0;
        // The headline has said all about a single question that moved.
        let alone = self.matched == 1 && !quiet;
        let left = self.lost + self.waiting + self.regraded;
        let outcome = !alone && (!quiet || left == 0);
        let outcome = outcome.then(|| self.outcome());
        let parts: Vec<String> = [outcome, waiting, lost, regraded]
            .into_iter()
            .flatten()
            .collect();
        parts.join(" ")
    }

    fn outcome(&self) -> String {
        let rest = |n: usize| match n {
            0 => String::new(),
            1 => "The other one kept its score.".into(),
            _ => format!("The other {n} kept their score."),
        };
        match (self.lower, self.higher) {
            _ if self.matched == 0 => {
                "No repeated question was graded the same way in both snapshots.".into()
            }
            (0, 0) => {
                "The wording of the answers may still differ. Open any of them to compare the text."
                    .into()
            }
            (0, _) | (_, 0) => {
                let rest = rest(self.same);
                if rest.is_empty() {
                    "No repeated question kept its score.".into()
                } else {
                    rest
                }
            }
            (_, up) => match self.same {
                0 => format!("{up} scored higher."),
                1 => format!("{up} scored higher and 1 kept its score."),
                same => format!("{up} scored higher and {same} kept their score."),
            },
        }
    }
}

impl App {
    pub(super) fn overview(&mut self, ui: &mut Ui, view: &View) {
        ui.spacing_mut().item_spacing.y = 14.;
        if view.pair() {
            self.pair_overview(ui, view);
        } else {
            self.single_overview(ui, view);
        }
    }

    fn pair_overview(&mut self, ui: &mut Ui, view: &View) {
        let (Some(a), Some(b)) = (self.baseline.clone(), self.current.clone()) else {
            return;
        };
        let Some(cmp) = self.comparison.take() else {
            return;
        };
        let moves = Moves::count(&cmp, view);
        let changed = view.count(Filter::Changed);
        let next = match changed {
            0 => "Read the answers".to_owned(),
            1 => "Read the changed answer".to_owned(),
            n => format!("Read {n} changed answers"),
        };
        let read = guide::around(ui, Anchor::Headline, |ui| {
            verdict(ui, &moves.headline(), &moves.sentence(), &next)
        });
        if read {
            let filter = (changed > 0).then_some(Filter::Changed);
            self.read(filter, None);
        }
        let mut warnings = Vec::new();
        if a.entry.id == b.entry.id {
            warnings.push("Both selections are the same snapshot.".to_owned());
        }
        if a.entry.gaps() || b.entry.gaps() {
            warnings.push(
                "Partial coverage. Scores and changes use only what both runs have graded. Missing answers may bias them."
                    .into(),
            );
        }
        if !warnings.is_empty() {
            callout(ui, Tone::Warn, &warnings.join(" "));
        }

        let simulated = a.entry.simulated || b.entry.simulated;
        let scores: Vec<Score> = cmp
            .groups
            .iter()
            .filter(|d| d.category.is_none() && d.before_coverage.total > 0)
            .map(|d| Score {
                track: d.track,
                now: (d.after, d.after_coverage),
                earlier: Some(Earlier {
                    value: d.before,
                    coverage: d.before_coverage,
                    effect: d.effect,
                    shared: (d.usable, d.tasks),
                    whole: [&a, &b].map(|run| match d.track {
                        Track::Replay => run.entry.replay,
                        Track::Fresh => run.entry.fresh,
                    }),
                }),
            })
            .collect();
        let replay = cmp
            .groups
            .iter()
            .find(|d| d.category.is_none() && d.track == Track::Replay);
        panel(ui, &scores, |ui| {
            if let Some(delta) = replay {
                help::about(ui, Topic::Certainty, |ui| {
                    certainty(ui, delta, view.repeats);
                });
            }
        });

        let answers = |ui: &mut Ui| {
            guide::around(ui, Anchor::Answers, |ui| {
                map_card(ui, view, &map::compared(&cmp))
            })
        };
        let mut opened = None;
        let mut settings = false;
        let room = ui.available_width();
        if room >= WITH_NOTES {
            const GAP: f32 = 32.;
            let notes = (room * 0.3).clamp(380., 520.);
            arranged(ui, &[room - notes - GAP, notes], GAP, |ui, i| match i {
                0 => opened = answers(ui),
                _ => {
                    ui.add_space(space::L);
                    settings = cautions(ui, &cmp, simulated);
                }
            });
        } else {
            opened = answers(ui);
            settings = cautions(ui, &cmp, simulated);
        }
        if let Some(row) = opened {
            // Fresh answers have no counterpart, so they open on their own.
            if row.track == Track::Fresh {
                self.page = Page::Inspect;
            }
            let key = (row.id.clone(), row.attempt);
            self.read((!row.changed).then_some(Filter::All), Some(key));
        }
        if settings {
            self.reading.tab = results::Tab::Details;
        }
        self.comparison = Some(cmp);
    }

    fn single_overview(&mut self, ui: &mut Ui, view: &View) {
        let Some(opened) = self.current.clone() else {
            return;
        };
        let (Some(record), Some(summary)) = (opened.study(), &opened.summary) else {
            return;
        };
        let coverage = summary.coverage();
        let below = view.count(Filter::Below);
        let ungraded = view.count(Filter::Ungraded);
        let waiting = view.waiting().count();
        let judge = match waiting {
            1 => "1 answer waits for your judgment".to_owned(),
            n => format!("{n} answers wait for your judgment"),
        };
        let headline = if coverage.graded == 0 && waiting > 0 {
            judge.clone()
        } else if coverage.graded == 0 {
            "No answer has a score yet".to_owned()
        } else if below > 0 {
            match coverage.graded {
                1 => "The only graded answer fell below full credit".into(),
                n => format!("{below} of {n} answers fell below full credit"),
            }
        } else if coverage.partial() {
            match coverage.graded {
                1 => "The only graded answer earned full credit".into(),
                n => format!("All {n} graded answers earned full credit"),
            }
        } else {
            match coverage.total {
                1 => "The only answer earned full credit".into(),
                n => format!("All {n} answers earned full credit"),
            }
        };
        let sentence = if waiting == 1 && coverage.graded == 0 {
            "Read it and say whether it does what you asked for. Then it has a score.".into()
        } else if waiting > 0 && coverage.graded == 0 {
            "Read each one and say whether it does what you asked for. Then it has a score.".into()
        } else if waiting > 0 {
            let them = if waiting == 1 { "it" } else { "them" };
            format!("{judge}. Scores leave {them} out until then.")
        } else if ungraded > 0 {
            format!(
                "{ungraded} of {} {} no grade. Scores exclude missing and ungraded answers.",
                coverage.total,
                if ungraded == 1 { "has" } else { "have" }
            )
        } else if below > 0 {
            "Open one to see the question, the expected answer and the reason for every lost point."
                .into()
        } else {
            "Recheck later to see whether that still holds.".into()
        };
        // Without a judgment the scores are not final, so it comes first.
        let next = match below {
            _ if waiting > 0 => format!("Judge {}", counted(waiting, "answer")),
            0 if ungraded > 0 => format!("See {}", counted(ungraded, "ungraded answer")),
            0 => "Show answers".into(),
            1 => "Read the answer".into(),
            n => format!("Read {n} answers"),
        };
        if verdict(ui, &headline, &sentence, &next) {
            match view.waiting().next() {
                Some(row) => {
                    let key = (row.id.clone(), row.attempt);
                    self.read(Some(Filter::Ungraded), Some(key));
                }
                None => self.read(None, None),
            }
        }
        let row = &opened.entry;
        let mut scores = vec![Score {
            track: Track::Replay,
            now: (row.replay, row.replay_coverage),
            earlier: None,
        }];
        if row.fresh_coverage.total > 0 {
            scores.push(Score {
                track: Track::Fresh,
                now: (row.fresh, row.fresh_coverage),
                earlier: None,
            });
        }
        panel(ui, &scores, |ui| {
            help::about(ui, Topic::Record, |ui| {
                run_summary(ui, record, summary, row.simulated)
            });
        });
        if let Some(row) = map_card(ui, view, &map::single(summary)) {
            let key = (row.id.clone(), row.attempt);
            self.read(Some(Filter::All), Some(key));
        }
        if row.simulated {
            bullet(ui, SIMULATED);
        }
    }
}

/// The finding and the one next step. True when the step was taken.
fn verdict(ui: &mut Ui, title: &str, sentence: &str, next: &str) -> bool {
    let c = colors(ui);
    let mut taken = false;
    ui.add_space(2.);
    egui::Sides::new().height(50.).shrink_left().show(
        ui,
        |ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 3.;
                headline(ui, title);
                ui.label(words(sentence, Weight::Regular, size::BODY, c.secondary));
            });
        },
        |ui| {
            taken = primary(ui, next).about(ui, Topic::Answers).clicked();
        },
    );
    taken
}

/// One surface with a column for each track and one for certainty. The two
/// scores stay apart, because they answer different questions.
fn panel(ui: &mut Ui, scores: &[Score], aside: impl FnOnce(&mut Ui)) {
    card(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 6.;
        let beside = ui.available_width() >= 760.;
        let mut aside = Some(aside);
        let mut drawn = egui::Rect::NOTHING;
        columns(ui, scores.len() + usize::from(beside), 36., |ui, i| {
            if let Some(score) = scores.get(i) {
                let topic = if score.track == Track::Replay {
                    Topic::ReplayScore
                } else {
                    Topic::FreshScore
                };
                help::about(ui, topic, |ui| score_column(ui, score, topic));
                drawn |= ui.min_rect();
            } else if let Some(aside) = aside.take() {
                guide::around(ui, Anchor::Certainty, aside);
            }
        });
        guide::mark(ui, Anchor::Scores, drawn);
        if let Some(aside) = aside {
            ui.add_space(6.);
            divider(ui);
            ui.add_space(6.);
            guide::around(ui, Anchor::Certainty, aside);
        }
    });
}

fn score_column(ui: &mut Ui, score: &Score, topic: Topic) {
    let c = colors(ui);
    ui.spacing_mut().item_spacing.y = 5.;
    let (name, detail) = if score.track == Track::Replay {
        ("Replay", "same questions")
    } else {
        ("Fresh", "new questions")
    };
    line(ui, 20., |ui| {
        ui.spacing_mut().item_spacing.x = 6.;
        ui.label(words(name, Weight::Semibold, size::BODY, c.ink));
        small(ui, detail);
        help::sign(ui, topic);
    });
    let (value, coverage) = score.now;
    match (&score.earlier, score.partial()) {
        (Some(earlier), true) => partial_change(ui, score, earlier),
        (Some(earlier), false) => {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = space::S;
                ui.label(words(pct(value), Weight::Display, size::DISPLAY, c.ink));
                if let Some(effect) = earlier.effect {
                    ui.add_space(2.);
                    mark_sized(ui, direction(effect), 18.);
                    ui.label(words(
                        points(effect),
                        Weight::Semibold,
                        size::BODY,
                        direction(effect).tone().ink(c),
                    ));
                }
            });
            meter(ui, ui.available_width(), value, earlier.value, 1.);
            small(ui, format!("Was {}", pct(earlier.value)));
            small(
                ui,
                format!("{}/{} graded in each run", coverage.graded, coverage.total),
            );
        }
        (None, true) => {
            // The count comes first. A score on some of the answers must not
            // be taken for the score of the whole run.
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = space::S;
                ui.label(words(
                    format!("{}/{}", coverage.graded, coverage.total),
                    Weight::Display,
                    size::DISPLAY,
                    c.ink,
                ));
                ui.label(words("graded", Weight::Medium, size::BODY, c.secondary));
            });
            meter(ui, ui.available_width(), value, None, known(coverage));
            graded(
                ui,
                &match value {
                    Some(_) => format!(
                        "{} on the graded answers{}",
                        pct(value),
                        format_only(coverage.format_only)
                    ),
                    None => "No score without a graded answer".into(),
                },
                true,
            );
        }
        (None, false) => {
            ui.label(words(pct(value), Weight::Display, size::DISPLAY, c.ink));
            meter(ui, ui.available_width(), value, None, 1.);
            graded(ui, &graded_of(coverage), false);
        }
    }
}

/// A comparison with gaps leads with the change, which is measured on the same
/// questions. Neither level is the score of a whole run.
fn partial_change(ui: &mut Ui, score: &Score, earlier: &Earlier) {
    let c = colors(ui);
    let (value, coverage) = score.now;
    let (shared, planned) = earlier.shared;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = space::S;
        let Some(effect) = earlier.effect else {
            ui.label(words("—", Weight::Display, size::DISPLAY, c.ink));
            return;
        };
        let sign = direction(effect);
        ui.label(words(
            points(effect),
            Weight::Display,
            size::DISPLAY,
            sign.tone().ink(c),
        ));
        ui.add_space(2.);
        mark_sized(ui, sign, 18.);
    });
    let known = shared as f64 / planned.max(1) as f64;
    meter(ui, ui.available_width(), value, earlier.value, known);
    let missing = coverage.partial() || earlier.coverage.partial();
    let how = if missing {
        "graded in both runs"
    } else {
        "graded the same way in both runs"
    };
    // Fresh asks other questions of the same skills, so those are what match.
    let basis = match (score.track, shared) {
        (Track::Replay, 0) => format!("No question is {how}"),
        (Track::Fresh, 0) => format!("No skill is {how}"),
        (track, _) => format!(
            "{} → {} on the {} {how}",
            pct(earlier.value),
            pct(value),
            if track == Track::Replay {
                counted(shared, "question")
            } else {
                "skills".into()
            }
        ),
    };
    small(ui, basis);
    let text = format!(
        "{}/{} graded before, {}/{} after",
        earlier.coverage.graded, earlier.coverage.total, coverage.graded, coverage.total
    );
    graded(ui, &text, missing);
    // The page of each run shows its own score, so name the difference.
    let whole = earlier.whole.map(pct);
    if whole != [pct(earlier.value), pct(value)] {
        let [before, after] = whole;
        small(ui, format!("Every graded answer: {before} → {after}"));
    }
}

fn direction(effect: f64) -> Sign {
    if effect < -1e-12 {
        Sign::Lower
    } else if effect > 1e-12 {
        Sign::Higher
    } else {
        Sign::Same
    }
}

/// The share of planned answers that have a grade.
fn known(coverage: Coverage) -> f64 {
    coverage.graded as f64 / coverage.total.max(1) as f64
}

/// Coverage always sits beside its score. Missing answers add a warning sign.
fn graded(ui: &mut Ui, text: &str, partial: bool) {
    let c = colors(ui);
    if !partial {
        small(ui, text).about(ui, Topic::Coverage);
        return;
    }
    let shown = ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 5.;
        // As tall as a line of the text, which can take two in a narrow column.
        let (rect, _) = ui.allocate_exact_size(vec2(13., 15.), egui::Sense::hover());
        icons::paint_at(ui.painter(), rect.center(), 13., Icon::Warning, c.warn);
        ui.add(egui::Label::new(words(text, Weight::Medium, size::SMALL, c.warn)).wrap());
    });
    shown.response.about(ui, Topic::Coverage);
}

/// How far the Replay result can be trusted, in plain words. An observed
/// difference, an exact test and an interval are kept apart.
fn certainty(ui: &mut Ui, d: &Delta, repeats: u8) {
    let c = colors(ui);
    ui.spacing_mut().item_spacing.y = 5.;
    line(ui, 20., |ui| {
        ui.spacing_mut().item_spacing.x = 6.;
        ui.label(words(
            "How sure is this?",
            Weight::Semibold,
            size::BODY,
            c.ink,
        ));
        help::sign(ui, Topic::Certainty);
    });
    let certainty = Certainty::of(d, repeats);
    let (verdict, reason) = match certainty {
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
            p,
            clear,
        } => (
            if clear {
                "Unlikely if nothing changed"
            } else {
                "Inconclusive"
            },
            format!(
                "{} By chance alone, a split at least this uneven appears {} of the time ({}).",
                moved(lost, gained),
                share(p),
                // Kept on one line.
                p_value(p).replace(' ', "\u{a0}")
            ),
        ),
    };
    ui.label(words(verdict, Weight::Semibold, size::TITLE, c.ink));
    if let Certainty::Tested { p, .. } = certainty {
        ui.add_space(1.);
        chance_scale(ui, p);
    }
    small(ui, reason);
    small(
        ui,
        match d.interval {
            Some(interval) => format!(
                "Exploratory 95% interval: {} to {}.",
                points(interval.low),
                points(interval.high)
            ),
            None => format!(
                "No 95% interval: {}.",
                d.interval_reason.unwrap_or("insufficient information")
            ),
        },
    );
}

/// How many answers crossed full credit, and which way.
fn moved(lost: usize, gained: usize) -> String {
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

/// A probability in words a reader can picture, never rounded to certainty.
fn share(p: f64) -> String {
    if p >= 0.9995 {
        "all".into()
    } else if p < 0.0001 {
        "less than 0.01%".into()
    } else if p < 0.01 {
        format!("{:.2}%", p * 100.)
    } else if p < 0.1 {
        format!("{:.1}%", p * 100.)
    } else {
        format!("{:.0}%", p * 100.)
    }
}

pub(super) fn p_value(p: f64) -> String {
    if p < 0.0001 {
        "p < 0.0001".into()
    } else {
        format!("p = {p:.4}")
    }
}

/// What this run was, for a snapshot shown on its own.
fn run_summary(ui: &mut Ui, record: &Record, summary: &Summary, simulated: bool) {
    let c = colors(ui);
    ui.spacing_mut().item_spacing.y = 6.;
    line(ui, 20., |ui| {
        ui.spacing_mut().item_spacing.x = 6.;
        ui.label(words("This run", Weight::Semibold, size::BODY, c.ink));
        help::sign(ui, Topic::Record);
    });
    let plan = &record.run().plan;
    let mut rows = vec![
        ("Benchmark", benchmark(plan)),
        (
            "Questions",
            if plan.repeats > 1 {
                format!("{}, {} attempts each", plan.tasks.len(), plan.repeats)
            } else {
                plan.tasks.len().to_string()
            },
        ),
    ];
    rows.push((
        "Spending",
        if simulated {
            "None, simulated".into()
        } else {
            display::amount(&summary.operations)
        },
    ));
    for (name, value) in rows {
        ui.horizontal_top(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(74., 15.), egui::Sense::hover());
            ui.painter().text(
                rect.left_center(),
                egui::Align2::LEFT_CENTER,
                name,
                regular(size::SMALL),
                c.muted,
            );
            ui.add(egui::Label::new(words(value, Weight::Regular, size::SMALL, c.ink)).wrap());
        });
    }
}

fn map_card<'a>(ui: &mut Ui, view: &'a View, scores: &map::Scores) -> Option<&'a Row> {
    let every = |ui: &mut Ui| {
        ui.spacing_mut().item_spacing.y = 6.;
        line(ui, 22., |ui| {
            heading(ui, "Every answer");
            help::sign(ui, Topic::AnswerMap);
            small(
                ui,
                if view.pair() {
                    "Solid signs differ from the baseline. Select one to read it."
                } else {
                    "Select one to read it."
                },
            );
        });
        map::legend(ui, view);
        ui.add_space(6.);
        map::show(ui, view, scores)
    };
    help::about(ui, Topic::AnswerMap, |ui| card(ui, every))
}

/// What the numbers above do not show. True to see the settings that differ.
fn cautions(ui: &mut Ui, cmp: &Comparison, simulated: bool) -> bool {
    let mut notes = Vec::new();
    if simulated {
        notes.push(SIMULATED.to_owned());
    }
    // The rest of the engine's warnings already have a place above.
    notes.extend(
        cmp.warnings
            .iter()
            .filter(|w| {
                !["SIMULATED", "PARTIAL", "Self-comparison"]
                    .iter()
                    .any(|known| w.starts_with(known))
            })
            .cloned(),
    );
    notes.push(
        "One comparison cannot establish a lasting change in a model. Recheck again to see whether it holds."
            .into(),
    );
    headed(ui, "Before you conclude", Topic::Conclude);
    let mut follow = false;
    let shown = ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 7.;
        ui.add_space(-6.);
        for note in &notes {
            bullet(ui, note);
        }
        let text = match cmp.configuration_changes.len() {
            0 => return,
            1 => "1 setting differs between the two runs.".to_owned(),
            n => format!("{n} settings differ between the two runs."),
        };
        line(ui, 18., |ui| {
            bullet(ui, &text);
            follow = link(ui, "See which").clicked();
        });
    });
    shown.response.about(ui, Topic::Conclude);
    follow
}

/// One caveat in a short list.
pub(super) fn bullet(ui: &mut Ui, text: &str) {
    let c = colors(ui);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 9.;
        let (rect, _) = ui.allocate_exact_size(vec2(6., 18.), egui::Sense::hover());
        ui.painter().circle_filled(rect.center(), 2., c.muted);
        ui.add(egui::Label::new(words(text, Weight::Regular, size::BODY, c.secondary)).wrap());
    });
}

/// A text link in the accent color.
pub(super) fn link(ui: &mut Ui, text: &str) -> egui::Response {
    let accent: Color32 = colors(ui).accent;
    ui.link(words(text, Weight::Medium, size::BODY, accent))
}

#[cfg(test)]
mod tests {
    use super::*;
    use modelshot_engine::told;

    /// The terminal prints the sentences of `told`. The window has its own,
    /// because they are translated and lead to its buttons.
    #[test]
    fn the_window_and_the_terminal_say_the_same_about_a_comparison() {
        let few = || 0..3_usize;
        for (lower, higher, same) in
            few().flat_map(|a| few().flat_map(move |b| few().map(move |c| (a, b, c))))
        {
            for (lost, waiting, regraded) in
                few().flat_map(|a| few().flat_map(move |b| few().map(move |c| (a, b, c))))
            {
                let moves = Moves {
                    lower,
                    higher,
                    same,
                    matched: lower + higher + same,
                    lost,
                    waiting,
                    regraded,
                };
                let told = told::comparison(&moves);
                assert_eq!(moves.headline(), told.title, "{moves:?}");
                assert!(moves.sentence().starts_with(&told.detail), "{moves:?}");
                assert_eq!(moved(lower, higher), told::crossed(lower, higher));
            }
        }
    }
}
