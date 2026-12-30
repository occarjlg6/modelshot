//! The first thing a result shows: the finding in one sentence, the scores
//! beside how sure they are, and the map that leads to every answer.
use super::*;
use crate::charts::{chance_scale, meter};
use crate::guide::{self, Anchor};
use crate::icons::{self, Icon};
use crate::map;
use eframe::egui::{self, Color32, Ui, vec2};
use modelshot_core::{
    analysis::{Coverage, Delta, Operations, OtherModel, Reasoning, Shift},
    bench::Track,
};
use modelshot_engine::{
    told,
    view::{Certainty, Filter, Moves, Row, View},
};

const SIMULATED: &str =
    mark!("Simulated data illustrates the method only. It does not measure a real model.");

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
    /// Whether both values rest on every planned answer.
    complete: bool,
    /// Whether each question was asked several times.
    several: bool,
    /// Questions behind both values, or attempts when there are several, out
    /// of all that were planned.
    shared: (usize, usize),
    /// The scores of both whole runs, as their own pages show them.
    whole: [Option<f64>; 2],
}

impl Score {
    fn partial(&self) -> bool {
        match &self.earlier {
            Some(earlier) => !earlier.complete,
            None => self.now.1.partial(),
        }
    }
}

/// How the paired questions moved, in words.
trait Told {
    fn headline(&self) -> String;
    /// How the scores of the questions moved.
    fn scored(&self) -> String;
    /// The same with a word for the questions that both snapshots have.
    fn repeated(&self) -> String;
    fn sentence(&self) -> String;
    fn outcome(&self) -> String;
}

impl Told for Moves {
    fn headline(&self) -> String {
        // What moved is then the work of a grader, and the headline is what
        // people remember.
        if self.regraded_copy {
            return t!("The same answers, graded again").into();
        }
        self.scored()
    }

    fn scored(&self) -> String {
        let n = self.matched;
        let format = self.format;
        match (self.lower, self.higher) {
            _ if n == 0 => t!("No comparable Replay scores").into(),
            (0, 0) => plural!(
                n,
                "The one comparable question kept its score",
                "All {n} comparable questions kept their score"
            ),
            (0, _) if n == 1 => t!("The one comparable question scored higher than before").into(),
            _ if n == 1 && format > 0 => {
                t!("The one comparable question scored lower than before, only for the format")
                    .into()
            }
            _ if n == 1 => t!("The one comparable question scored lower than before").into(),
            // Fresh questions are new in each snapshot and not counted here.
            _ if self.fresh => self.repeated(),
            (0, up) => plural!(
                up,
                "1 of {total} questions scored higher than before",
                "{n} of {total} questions scored higher than before",
                total = n
            ),
            (down, _) if format == down => plural!(
                down,
                "1 of {total} questions scored lower than before, only for the format",
                "{n} of {total} questions scored lower than before, only for the format",
                total = n
            ),
            (down, _) if format > 0 => t!(
                "{down} of {total} questions scored lower than before, {format} only for the format",
                down,
                total = n,
                format
            ),
            (down, _) => plural!(
                down,
                "1 of {total} questions scored lower than before",
                "{n} of {total} questions scored lower than before",
                total = n
            ),
        }
    }

    fn repeated(&self) -> String {
        let (total, format) = (self.matched, self.format);
        match self.lower {
            0 => plural!(
                self.higher,
                "1 of {total} repeated questions scored higher than before",
                "{n} of {total} repeated questions scored higher than before",
                total
            ),
            down if format == down => plural!(
                down,
                "1 of {total} repeated questions scored lower than before, only for the format",
                "{n} of {total} repeated questions scored lower than before, only for the format",
                total
            ),
            down if format > 0 => t!(
                "{down} of {total} repeated questions scored lower than before, {format} only for the format",
                down,
                total,
                format
            ),
            down => plural!(
                down,
                "1 of {total} repeated questions scored lower than before",
                "{n} of {total} repeated questions scored lower than before",
                total
            ),
        }
    }

    fn sentence(&self) -> String {
        let lost = match self.lost {
            0 => None,
            n => Some(plural!(
                n,
                "1 answer lost its grade and is left out.",
                "{n} answers lost their grade and are left out."
            )),
        };
        let waiting = match self.waiting {
            0 => None,
            n => Some(plural!(
                n,
                "1 answer waits for your judgment and is left out.",
                "{n} answers wait for your judgment and are left out."
            )),
        };
        let regraded = match self.regraded {
            0 => None,
            n => Some(plural!(
                n,
                "1 answer was graded in another way and is left out.",
                "{n} answers were graded in another way and are left out."
            )),
        };
        let quiet = self.matched > 0 && self.lower + self.higher == 0;
        // The headline has said all about a single question that moved.
        let alone = self.matched == 1 && !quiet;
        let left = self.lost + self.waiting + self.regraded;
        let outcome = !alone && (!quiet || left == 0 && !self.regraded_copy);
        let outcome = outcome.then(|| self.outcome());
        let scored = self.regraded_copy.then(|| format!("{}.", self.scored()));
        let content = self.content.map(|of| {
            plural!(
                of.matched,
                "Right content, in any format: {before} → {after} of 1 answer.",
                "Right content, in any format: {before} → {after} of {n} answers.",
                before = of.before,
                after = of.after
            )
        });
        let parts: Vec<String> = [scored, outcome, content, waiting, lost, regraded]
            .into_iter()
            .flatten()
            .collect();
        parts.join(" ")
    }

    fn outcome(&self) -> String {
        match (self.lower, self.higher) {
            _ if self.matched == 0 => {
                t!("No repeated question was graded the same way in both checks.").into()
            }
            (0, 0) => t!(
                "The wording of the answers may still differ. Open any of them to compare the text."
            )
            .into(),
            (0, _) | (_, 0) => match self.same {
                0 => t!("No repeated question kept its score.").into(),
                same => plural!(
                    same,
                    "The other one kept its score.",
                    "The other {n} kept their score."
                ),
            },
            (_, up) => match self.same {
                0 => plural!(up, "1 scored higher.", "{n} scored higher."),
                1 => plural!(
                    up,
                    "1 scored higher and 1 kept its score.",
                    "{n} scored higher and 1 kept its score."
                ),
                same => plural!(
                    up,
                    "1 scored higher and {same} kept their score.",
                    "{n} scored higher and {same} kept their score.",
                    same
                ),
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
            0 => t!("View answers").to_owned(),
            n => plural!(n, "View the changed answer", "View {n} changed answers"),
        };
        let read = guide::around(ui, Anchor::Headline, |ui| {
            if !self.reading.both_named {
                small(
                    ui,
                    t!(
                        "Comparing two checks · Before: {baseline}  →  Now: {this}",
                        baseline = when(a.entry.time_ms),
                        this = when(b.entry.time_ms)
                    ),
                );
            }
            verdict(ui, &moves.headline(), &moves.sentence(), &next)
        });
        if read {
            let filter = (changed > 0).then_some(Filter::Changed);
            self.read(filter, None);
        }
        let mut warnings = Vec::new();
        if a.entry.id == b.entry.id {
            warnings.push(t!("Both selections are the same check."));
        }
        if a.entry.gaps() || b.entry.gaps() {
            warnings.push(t!(
                "Partial coverage. Scores and changes use only what both checks have graded. Missing answers may bias them."
            ));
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
                    complete: d.complete(),
                    several: d.several_attempts(),
                    shared: match d.matched_attempts {
                        Some(matched) => (matched, d.before_coverage.total),
                        None => (d.usable, d.tasks),
                    },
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
                help::about(ui, Topic::Certainty, |ui| certainty(ui, &cmp, delta));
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
        let headline = if coverage.graded == 0 && waiting > 0 {
            plural!(
                waiting,
                "1 answer waits for your judgment",
                "{n} answers wait for your judgment"
            )
        } else if coverage.graded == 0 {
            t!("No answer has a score yet").to_owned()
        } else if below > 0 {
            match coverage.graded {
                1 => t!("The only graded answer is wrong").into(),
                graded => plural!(
                    below,
                    "1 of {graded} answers is wrong",
                    "{n} of {graded} answers are wrong",
                    graded
                ),
            }
        } else if coverage.partial() {
            plural!(
                coverage.graded,
                "The only graded answer is right",
                "All {n} graded answers are right"
            )
        } else {
            plural!(
                coverage.total,
                "The only answer is right",
                "All {n} answers are right"
            )
        };
        let sentence = if waiting > 0 && coverage.graded == 0 {
            // The number is in the headline.
            if waiting == 1 {
                t!("Judge the answer against its criteria to score it.")
            } else {
                t!("Judge the answers against their criteria to score them.")
            }
            .into()
        } else if waiting > 0 {
            plural!(
                waiting,
                "1 answer waits for your judgment. Scores leave it out until then.",
                "{n} answers wait for your judgment. Scores leave them out until then."
            )
        } else if ungraded > 0 {
            plural!(
                ungraded,
                "1 of {total} has no grade. Scores exclude missing and ungraded answers.",
                "{n} of {total} have no grade. Scores exclude missing and ungraded answers.",
                total = coverage.total
            )
        } else if below > 0 {
            t!("Open one to see the question, the expected answer and the reason for every lost point.")
                .into()
        } else {
            t!("Check again later to see whether the result holds.").into()
        };
        // Without a judgment the scores are not final, so it comes first.
        let next = match below {
            _ if waiting > 0 => plural!(waiting, "Judge 1 answer", "Judge {n} answers"),
            0 if ungraded > 0 => {
                plural!(
                    ungraded,
                    "View 1 ungraded answer",
                    "View {n} ungraded answers"
                )
            }
            0 => t!("View answers").into(),
            n => plural!(n, "View the answer", "View {n} answers"),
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
            bullet(ui, &say(SIMULATED));
        }
        if let Some(easy) = told::easy(record, None) {
            bullet(ui, &say(easy));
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

/// The size for the number that leads a column. It gets smaller where a
/// language writes more beside or behind it than the column has room for.
fn leading(ui: &Ui, number: &str, beside: f32) -> f32 {
    let room = ui.available_width() - beside;
    let ink = Color32::PLACEHOLDER;
    let fits = |size: &f32| {
        let font = crate::style::font(Weight::Display, *size);
        truncated(ui, number, font, ink, f32::INFINITY).size().x <= room
    };
    let sizes = [size::DISPLAY, size::HEADLINE];
    sizes.into_iter().find(fits).unwrap_or(size::TITLE)
}

fn score_column(ui: &mut Ui, score: &Score, topic: Topic) {
    let c = colors(ui);
    ui.spacing_mut().item_spacing.y = 5.;
    let detail = if score.track == Track::Replay {
        t!("same questions")
    } else {
        t!("new questions")
    };
    flowing(ui, 20., |ui| {
        ui.spacing_mut().item_spacing.x = 6.;
        let name = track_name(score.track);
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
                let change = earlier.effect.map_or(0., |effect| {
                    let font = semibold(size::BODY);
                    let whole = truncated(ui, &points(effect), font, c.ink, f32::INFINITY);
                    whole.size().x + 18. + 2. + 2. * space::S
                });
                let size = leading(ui, &pct(value), change);
                ui.label(words(pct(value), Weight::Display, size, c.ink));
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
            small(ui, t!("Was {score}", score = pct(earlier.value)));
            small(
                ui,
                t!(
                    "{graded}/{total} graded in each check",
                    graded = coverage.graded,
                    total = coverage.total
                ),
            );
            second_look(ui, Some(earlier.coverage), coverage);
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
                let graded = t!("graded" as answers);
                ui.label(words(graded, Weight::Medium, size::BODY, c.secondary));
            });
            meter(ui, ui.available_width(), value, None, known(coverage));
            let measured = match value {
                None => t!("No score without a graded answer").into(),
                _ => t!("{score} on the graded answers", score = pct(value)),
            };
            graded(ui, &measured, true);
            second_look(ui, None, coverage);
        }
        (None, false) => {
            ui.label(words(pct(value), Weight::Display, size::DISPLAY, c.ink));
            meter(ui, ui.available_width(), value, None, 1.);
            let measured = t!(
                "{graded}/{total} graded",
                graded = coverage.graded,
                total = coverage.total
            );
            graded(ui, &measured, false);
            second_look(ui, None, coverage);
        }
    }
}

/// What the score does not say: how many answers were right in another form,
/// and how many gave no clear answer. The score stays the strict one.
fn second_look(ui: &mut Ui, earlier: Option<Coverage>, now: Coverage) {
    let counted = |of: fn(Coverage) -> usize| {
        let before = earlier.map(of);
        let shown = of(now) + before.unwrap_or(0) > 0;
        let count = before.map_or_else(
            || of(now).to_string(),
            |before| format!("{before} → {}", of(now)),
        );
        shown.then_some(count)
    };
    if let Some(count) = counted(|c| c.format_only) {
        let shown = ui.horizontal_top(|ui| {
            // The text starts where the one beside a warning sign does.
            ui.spacing_mut().item_spacing.x = 3.;
            mark_sized(ui, Sign::Format, 15.);
            let ink = colors(ui).ink;
            let text = t!("Right answers in the wrong format: {count}", count);
            ui.add(egui::Label::new(words(text, Weight::Medium, size::SMALL, ink)).wrap());
        });
        shown.response.about(ui, Topic::WrongFormat);
    }
    if let Some(count) = counted(|c| c.unclear) {
        small(ui, t!("Unclear answers: {count}", count)).about(ui, Topic::WrongFormat);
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
        let size = leading(ui, &points(effect), 18. + 2. + 2. * space::S);
        ui.label(words(
            points(effect),
            Weight::Display,
            size,
            sign.tone().ink(c),
        ));
        ui.add_space(2.);
        mark_sized(ui, sign, 18.);
    });
    let known = shared as f64 / planned.max(1) as f64;
    meter(ui, ui.available_width(), value, earlier.value, known);
    let missing = coverage.partial() || earlier.coverage.partial();
    let [before, after] = [earlier.value, value].map(pct);
    // Fresh asks other questions of the same skills, so those are what match.
    let basis = match (score.track, shared) {
        (Track::Replay, 0) => t!("No question is graded the same way in both checks").into(),
        (Track::Replay, _) if earlier.several => plural!(
            shared,
            "{before} → {after} on the 1 attempt graded the same way in both checks",
            "{before} → {after} on the {n} attempts graded the same way in both checks",
            before,
            after
        ),
        (Track::Replay, _) => plural!(
            shared,
            "{before} → {after} on the 1 question graded the same way in both checks",
            "{before} → {after} on the {n} questions graded the same way in both checks",
            before,
            after
        ),
        (Track::Fresh, 0) => t!("No skill is graded the same way in both checks").into(),
        (Track::Fresh, _) => t!(
            "{before} → {after} on the skills graded the same way in both checks",
            before,
            after
        ),
    };
    small(ui, basis);
    let text = t!(
        "{graded_before}/{total_before} graded before, {graded_after}/{total_after} after",
        graded_before = earlier.coverage.graded,
        total_before = earlier.coverage.total,
        graded_after = coverage.graded,
        total_after = coverage.total
    );
    graded(ui, &text, missing);
    second_look(ui, Some(earlier.coverage), coverage);
    // The page of each run shows its own score, so name the difference.
    let whole = earlier.whole.map(pct);
    if whole != [before, after] {
        let [before, after] = whole;
        small(
            ui,
            t!("Every graded answer: {before} → {after}", before, after),
        );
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
fn certainty(ui: &mut Ui, cmp: &Comparison, d: &Delta) {
    let c = colors(ui);
    ui.spacing_mut().item_spacing.y = 5.;
    line(ui, 20., |ui| {
        ui.spacing_mut().item_spacing.x = 6.;
        ui.label(words(t!("Exact test"), Weight::Semibold, size::BODY, c.ink));
        help::sign(ui, Topic::Certainty);
    });
    let certainty = Certainty::of(cmp, d);
    let (verdict, reason) = match certainty {
        Certainty::SameAnswers => (
            t!("No exact test"),
            t!("Both checks hold the same answers, so a test would say nothing about the model.")
                .to_owned(),
        ),
        Certainty::SeveralAttempts => (
            t!("No exact test"),
            t!("It needs a single attempt per question, and these checks have several.").to_owned(),
        ),
        Certainty::NoPairs => (
            t!("No exact test"),
            t!("No question was graded the same way in both checks.").to_owned(),
        ),
        Certainty::NoMoves => (
            t!("Nothing to test"),
            t!("No answer changed between right and wrong.").to_owned(),
        ),
        Certainty::Tested {
            lost,
            gained,
            format,
            p,
            clear,
        } => (
            if clear {
                t!("Change detected")
            } else {
                t!("No clear change")
            },
            format!(
                "{}{} {}",
                moved(lost, gained),
                by_format(format),
                by_chance(p)
            ),
        ),
    };
    ui.label(words(verdict, Weight::Semibold, size::TITLE, c.ink));
    if let Certainty::Tested { p, .. } = certainty {
        ui.add_space(1.);
        chance_scale(ui, p);
    }
    small(ui, reason);
    let interval = match d.interval {
        Some(interval) => t!(
            "Exploratory 95% interval: {low} to {high} percentage points",
            low = signed(interval.low),
            high = signed(interval.high)
        ),
        None => t!(
            "No 95% interval: {reason}",
            reason = say(d
                .interval_reason
                .unwrap_or(mark!("insufficient information")))
        ),
    };
    let figures = match certainty {
        // Kept on one line.
        Certainty::Tested { p, .. } => {
            format!("{} · {interval}", p_value(p).replace(' ', "\u{a0}"))
        }
        _ => interval,
    };
    small(ui, figures);
}

/// How many answers went from right to wrong, and the other way. An answer is
/// right with every point, which the engine calls full credit.
fn moved(lost: usize, gained: usize) -> String {
    match (lost, gained) {
        (0, _) => plural!(
            gained,
            "1 answer was wrong before and is right now, none the other way.",
            "{n} answers were wrong before and are right now, none the other way."
        ),
        (_, 0) => plural!(
            lost,
            "1 answer was right before and is wrong now, none the other way.",
            "{n} answers were right before and are wrong now, none the other way."
        ),
        (_, 1) => plural!(
            lost,
            "1 answer was right before and is wrong now, 1 the other way.",
            "{n} answers were right before and are wrong now, 1 the other way."
        ),
        _ => plural!(
            lost,
            "1 answer was right before and is wrong now, {gained} the other way.",
            "{n} answers were right before and are wrong now, {gained} the other way.",
            gained
        ),
    }
}

/// How many of the answers that lost full credit are right in another form.
fn by_format(format: usize) -> String {
    match format {
        0 => String::new(),
        n => format!(
            " {}",
            plural!(
                n,
                "1 of those has the right content in another format.",
                "{n} of those have the right content in another format."
            )
        ),
    }
}

/// A probability as a count that a reader can picture, never rounded to
/// certainty.
pub(super) fn by_chance(p: f64) -> String {
    match p {
        _ if p >= 0.9995 => t!(
            "If the model performed the same as before, a difference at least this large would appear in every comparison."
        )
        .into(),
        _ if p < 0.001 => t!(
            "If the model performed the same as before, a difference at least this large would appear in fewer than 1 of 1,000 comparisons."
        )
        .into(),
        _ if p < 0.01 => t!(
            "If the model performed the same as before, a difference at least this large would appear in fewer than 1 of 100 comparisons."
        )
        .into(),
        _ => t!(
            "If the model performed the same as before, a difference at least this large would appear in about {count} of 100 comparisons.",
            count = told::hundredths(p)
        ),
    }
}

pub(super) fn p_value(p: f64) -> String {
    if p < 0.0001 {
        format!("p < {}", decimal(0.0001, 4))
    } else {
        format!("p = {}", decimal(p, 4))
    }
}

/// What this run was, for a snapshot shown on its own.
fn run_summary(ui: &mut Ui, record: &Record, summary: &Summary, simulated: bool) {
    let c = colors(ui);
    ui.spacing_mut().item_spacing.y = 6.;
    line(ui, 20., |ui| {
        ui.spacing_mut().item_spacing.x = 6.;
        ui.label(words(t!("This check"), Weight::Semibold, size::BODY, c.ink));
        help::sign(ui, Topic::Record);
    });
    let plan = &record.run().plan;
    let rows = [
        (t!("Question set"), stats::benchmark(plan)),
        (
            t!("Questions"),
            if plan.repeats > 1 {
                t!(
                    "{questions}, {attempts} attempts each",
                    questions = plan.tasks.len(),
                    attempts = plan.repeats
                )
            } else {
                plan.tasks.len().to_string()
            },
        ),
        (
            t!("Spending"),
            if simulated {
                t!("None, simulated").into()
            } else {
                spending(&summary.operations, record.run().model.provider)
            },
        ),
    ];
    let rows = rows.map(|(name, value)| {
        let name = ui
            .painter()
            .layout_no_wrap(name.into(), regular(size::SMALL), c.muted);
        (name, value)
    });
    let widest = rows.iter().map(|(name, _)| name.size().x);
    let widest = widest.fold(74., f32::max);
    for (name, value) in rows {
        ui.horizontal_top(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(widest, 15.), egui::Sense::hover());
            let at = rect.left_center() - vec2(0., name.size().y / 2.);
            ui.painter().galley(at, name, c.muted);
            ui.add(egui::Label::new(words(value, Weight::Regular, size::SMALL, c.ink)).wrap());
        });
    }
}

/// What the answers cost, as `modelshot_engine::display::amount` says it in
/// English. It is a total only when nothing else can have been billed.
pub(super) fn spending(op: &Operations, provider: Provider) -> String {
    let Some(usd) = op.known_usd else {
        return if provider.local() {
            t!("The local server reports no charge")
        } else {
            t!("Exact spending unavailable")
        }
        .into();
    };
    let amount = figure(&usd.to_string());
    match (op.unreported, op.linked_billing) {
        (0, false) => plural!(
            op.charges,
            "USD {amount} reported by OpenRouter for 1 response",
            "USD {amount} reported by OpenRouter for {n} responses",
            amount
        ),
        (0, true) => t!(
            "USD {amount} reported only (linked accounts may bill separately · total unavailable)",
            amount
        ),
        (unreported, false) => plural!(
            unreported,
            "USD {amount} reported only (1 unreported attempt · total unavailable)",
            "USD {amount} reported only ({n} unreported attempts · total unavailable)",
            amount
        ),
        (unreported, true) => plural!(
            unreported,
            "USD {amount} reported only (1 unreported attempt · linked accounts may bill separately · total unavailable)",
            "USD {amount} reported only ({n} unreported attempts · linked accounts may bill separately · total unavailable)",
            amount
        ),
    }
}

fn map_card<'a>(ui: &mut Ui, view: &'a View, scores: &map::Scores) -> Option<&'a Row> {
    let every = |ui: &mut Ui| {
        ui.spacing_mut().item_spacing.y = 6.;
        let several = view.rows.iter().any(|row| row.attempt > 1);
        let (title, how) = match view.pair() {
            true if several => (
                t!("Changes by question"),
                t!(
                    "Each square is one answer. Arrows show whether it scored higher or lower than before. Select a square to open the answer."
                ),
            ),
            true => (
                t!("Changes by question"),
                t!(
                    "Each square is one question. Arrows show whether it scored higher or lower than before. Select a square to open the answer."
                ),
            ),
            false => (t!("Every answer"), t!("Select one to open the answer.")),
        };
        let beside = line(ui, 22., |ui| {
            heading(ui, title);
            help::sign(ui, Topic::AnswerMap);
            let muted = colors(ui).muted;
            let whole = truncated(ui, how, regular(size::SMALL), muted, f32::INFINITY);
            let fits = whole.size().x <= ui.available_width();
            if fits {
                small(ui, how);
            }
            fits
        });
        if !beside {
            small(ui, how);
        }
        map::legend(ui, view);
        ui.add_space(6.);
        map::show(ui, view, scores)
    };
    help::about(ui, Topic::AnswerMap, |ui| card(ui, every))
}

/// What two checks say about the model besides the grades: who answered, and
/// how much it reasoned.
pub(super) fn clues(cmp: &Comparison) -> Vec<String> {
    let other = cmp.other_model.as_ref().map(answered_by);
    let reasoned = cmp.reasoning.as_ref().and_then(reasoned);
    other.into_iter().chain(reasoned).collect()
}

fn answered_by(of: &OtherModel) -> String {
    plural!(
        of.answers,
        "The server named another model than before in 1 of {total} answers. Before: {before}. Now: {after}.",
        "The server named another model than before in {n} of {total} answers. Before: {before}. Now: {after}.",
        total = of.known,
        before = told::listed(&of.before),
        after = told::listed(&of.after)
    )
}

fn reasoned(of: &Reasoning) -> Option<String> {
    let shift = of.shift?;
    let (before, after) = (whole(of.before), whole(of.after));
    let Some(change) = of.change() else {
        return Some(t!(
            "The model did not reason before and does now, with {after} tokens. This does not count in the result.",
            after
        ));
    };
    let change = percent(change, 0);
    Some(match shift {
        Shift::Less => t!(
            "The model reasoned {change} less than before: {after} tokens instead of {before}. This does not count in the result.",
            change,
            before,
            after
        ),
        Shift::More => t!(
            "The model reasoned {change} more than before: {after} tokens instead of {before}. This does not count in the result.",
            change,
            before,
            after
        ),
    })
}

/// What the numbers above do not show. True to see the settings that differ.
fn cautions(ui: &mut Ui, cmp: &Comparison, simulated: bool) -> bool {
    let mut notes = Vec::new();
    if simulated {
        notes.push(say(SIMULATED));
    }
    notes.extend(clues(cmp).into_iter().map(Into::into));
    // The rest of the engine's warnings already have a place above.
    notes.extend(
        cmp.warnings
            .iter()
            .filter(|w| {
                ![
                    same!("SIMULATED"),
                    same!("PARTIAL"),
                    same!("Self-comparison"),
                ]
                .iter()
                .any(|known| w.starts_with(known) || w.contains(same!("with a format violation")))
            })
            .map(|w| say(w)),
    );
    notes.push(
        t!("One comparison cannot establish a lasting change in a model. Check again to see whether it holds.")
            .into(),
    );
    headed(ui, t!("Caveats"), Topic::Conclude);
    let mut follow = false;
    let shown = ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 7.;
        ui.add_space(-6.);
        for note in &notes {
            bullet(ui, note);
        }
        let text = match cmp.other_changes {
            0 => return,
            n => plural!(
                n,
                "1 setting differs between the two checks.",
                "{n} settings differ between the two checks."
            ),
        };
        bulleted(ui, |ui| {
            flowing(ui, 18., |ui| {
                ui.label(words(
                    text,
                    Weight::Regular,
                    size::BODY,
                    colors(ui).secondary,
                ));
                follow = link(ui, t!("View settings")).clicked();
            });
        });
    });
    shown.response.about(ui, Topic::Conclude);
    follow
}

/// One caveat in a short list.
pub(super) fn bullet(ui: &mut Ui, text: &str) {
    let ink = colors(ui).secondary;
    bulleted(ui, |ui| {
        ui.add(egui::Label::new(words(text, Weight::Regular, size::BODY, ink)).wrap());
    });
}

fn bulleted(ui: &mut Ui, contents: impl FnOnce(&mut Ui)) {
    let muted = colors(ui).muted;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 9.;
        let (rect, _) = ui.allocate_exact_size(vec2(6., 18.), egui::Sense::hover());
        ui.painter().circle_filled(rect.center(), 2., muted);
        contents(ui);
    });
}

/// A `line` that goes on below when its words are too long for the room.
pub(super) fn flowing<R>(ui: &mut Ui, height: f32, contents: impl FnOnce(&mut Ui) -> R) -> R {
    ui.scope(|ui| {
        ui.spacing_mut().interact_size.y = height;
        ui.horizontal_wrapped(contents).inner
    })
    .inner
}

/// A text link in the accent color.
pub(super) fn link(ui: &mut Ui, text: &str) -> egui::Response {
    let accent: Color32 = colors(ui).accent;
    let link = ui.link(words(text, Weight::Medium, size::BODY, accent));
    ringed(ui, link)
}

#[cfg(test)]
mod tests {
    use super::*;
    use modelshot_core::analysis::Content;

    /// A sentence of the terminal in the words of the window.
    fn ours(text: &str) -> String {
        [
            (" than in the baseline", " than before"),
            ("both snapshots", "both checks"),
            (
                "1 answer lost full credit",
                "1 answer was right before and is wrong now",
            ),
            ("lost full credit", "were right before and are wrong now"),
            (
                "1 answer gained full credit",
                "1 answer was wrong before and is right now",
            ),
            ("gained full credit", "were wrong before and are right now"),
            (" gained it", " the other way"),
            ("none lost it", "none the other way"),
            (
                "moved between full credit and less",
                "changed between right and wrong",
            ),
        ]
        .iter()
        .fold(text.to_owned(), |text, (theirs, ours)| {
            text.replace(theirs, ours)
        })
    }

    /// The terminal prints the sentences of `told`. The window has its own,
    /// because they are translated and lead to its buttons.
    #[test]
    fn the_window_and_the_terminal_say_the_same_about_a_comparison() {
        let few = || 0..3_usize;
        for (lower, higher, same) in
            few().flat_map(|a| few().flat_map(move |b| few().map(move |c| (a, b, c))))
        {
            for (lost, waiting, regraded, regraded_copy) in few()
                .flat_map(|a| few().flat_map(move |b| few().map(move |c| (a, b, c))))
                .flat_map(|(a, b, c)| [false, true].map(|copy| (a, b, c, copy)))
            {
                let moves = Moves {
                    regraded_copy,
                    fresh: higher == 2,
                    lower,
                    higher,
                    same,
                    matched: lower + higher + same,
                    lost,
                    waiting,
                    regraded,
                    format: lower.min(lost),
                    content: (lost > 0).then_some(Content {
                        before: lower,
                        after: higher,
                        matched: same,
                        differs: true,
                    }),
                };
                let told = told::comparison(&moves);
                assert_eq!(moves.headline(), ours(&told.title), "{moves:?}");
                let detail = ours(&told.detail);
                assert!(moves.sentence().starts_with(&detail), "{moves:?}");
                assert_eq!(moved(lower, higher), ours(&told::crossed(lower, higher)));
            }
        }
    }
}
