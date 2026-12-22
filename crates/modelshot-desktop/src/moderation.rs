//! What only the moderators of a marketplace see: what waits for approval,
//! what people have reported and the reason that hides something.
use super::*;
use crate::community::{File, Reply, Task, View, confirm, written};
use crate::marketplace::WIDTH;
use crate::shell::{Edges, page_bar_back, scroll_page};
use egui::Ui;
use modelshot_engine::account::{Candidate, Decision, REASONS, Report, State};
use modelshot_lang::{plural, say, t};

/// Something that a moderator can hide.
#[derive(Clone, PartialEq)]
pub(super) enum Target {
    Version {
        name: String,
        version: String,
        /// The last report about it, to close them with the same decision.
        report: Option<u64>,
    },
    Rating {
        name: String,
        account: u64,
    },
}

/// The reason to hide it, while it is written.
pub(super) struct Refusal {
    target: Target,
    login: String,
    note: String,
}

impl Refusal {
    pub fn new(target: Target, login: &str) -> Self {
        Self {
            target,
            login: login.into(),
            note: String::new(),
        }
    }

    #[cfg(test)]
    pub fn explain(&mut self, note: &str) {
        self.note = note.into();
    }

    /// The form under the thing it is about.
    pub fn show(
        open: &mut Option<Self>,
        ui: &mut Ui,
        target: &Target,
        decisions: &mut Vec<Decision>,
    ) {
        let Some(this) = open.as_mut().filter(|r| r.target == *target) else {
            return;
        };
        let mut close = false;
        ui.add_space(space::XS);
        help::about(ui, Topic::Moderation, |ui| {
            let label = match this.login.as_str() {
                "" => t!("Why?").into(),
                account => t!("Why? {account} reads this", account),
            };
            field(ui, &label, |ui| ui.add(text_area(&mut this.note, 2)));
            ui.horizontal_wrapped(|ui| {
                let ready = this.note.trim().chars().count() >= 10;
                let press = |ui: &mut Ui, text: &str| {
                    ui.add_enabled_ui(ready, |ui| secondary(ui, text))
                        .inner
                        .on_disabled_hover_text(t!(
                            "Write at least {least} characters.",
                            least = 10
                        ))
                        .clicked()
                };
                // What is wrong in one version is often in the others as well.
                let (one, all) = match target {
                    Target::Version {
                        version,
                        report: Some(_),
                        ..
                    } => (
                        press(ui, &t!("Hide version {version}", version)),
                        press(ui, t!("Hide every version")),
                    ),
                    Target::Version { .. } => (press(ui, t!("Hide it" as benchmark)), false),
                    Target::Rating { .. } => (press(ui, t!("Hide it" as rating)), false),
                };
                if one || all {
                    let note = this.note.clone();
                    match target.clone() {
                        Target::Rating { name, account } => {
                            decisions.push(Decision::HideRating {
                                name,
                                account,
                                note,
                            });
                        }
                        Target::Version {
                            name,
                            version,
                            report,
                        } => {
                            decisions.push(Decision::Hide {
                                name: name.clone(),
                                version: one.then(|| version.clone()),
                                note,
                            });
                            decisions.extend(report.map(|report| Decision::Close {
                                name,
                                version,
                                report,
                            }));
                        }
                    }
                }
                close = quiet(ui, t!("Cancel")).clicked();
            });
        });
        if close {
            *open = None;
        }
    }
}

/// The open reports about one version, which one decision answers.
fn grouped(reports: &[Report]) -> Vec<Vec<&Report>> {
    let mut groups: Vec<Vec<&Report>> = Vec::new();
    for report in reports {
        let same = |g: &&mut Vec<&Report>| {
            g.first()
                .is_some_and(|r| r.name == report.name && r.version == report.version)
        };
        match groups.iter_mut().find(same) {
            Some(group) => group.push(report),
            None => groups.push(vec![report]),
        }
    }
    groups
}

/// What a moderator has pressed on this page.
#[derive(Default)]
struct Pressed {
    /// The account of the moderator, which nobody closes from here. Missing
    /// until it is known.
    me: Option<u64>,
    /// What this moderator has opened, and may approve.
    opened: Vec<File>,
    decisions: Vec<Decision>,
    read: Option<modelshot_core::listing::Entry>,
    refusal: Option<Refusal>,
    /// The account to close, with its name.
    ban: Option<(u64, String)>,
}

impl Pressed {
    /// Close the account of whoever published it, after a second click.
    fn close_account(&mut self, ui: &mut Ui, account: u64, login: &str) {
        if self.me.is_none_or(|me| me == account) {
            return;
        }
        if self.ban.as_ref().is_none_or(|(id, _)| *id != account) {
            if quiet(ui, t!("Close the account…")).clicked() {
                self.ban = Some((account, login.into()));
            }
            return;
        }
        let text = match login {
            "" => t!(
                "Close this account? Everything it has published and rated is hidden, and it can no longer take part."
            )
            .into(),
            account => t!(
                "Close the account of {account}? Everything it has published and rated is hidden, and it can no longer take part.",
                account
            ),
        };
        let answers = (t!("Close the account"), t!("Cancel"));
        match confirm(ui, Topic::Moderation, &text, answers) {
            Some(true) => self.decisions.push(Decision::Ban { account }),
            Some(false) => self.ban = None,
            None => {}
        }
    }

    fn candidate(&mut self, ui: &mut Ui, new: &Candidate) {
        let e = &new.entry;
        heading(ui, &e.title);
        written(ui, &e.summary);
        let facts = [
            format!("{} {}", e.name, e.version),
            plural!(e.questions, "1 question", "{n} questions"),
            e.author.clone(),
            e.license.clone(),
            t!("sent by {account}" as benchmark, account = new.login),
        ];
        hint(ui, facts.join("  ·  "));
        let target = Target::Version {
            name: e.name.clone(),
            version: e.version.clone(),
            report: None,
        };
        let mut opened = self
            .opened
            .iter()
            .filter(|[name, version, _]| *name == e.name && *version == e.version);
        // Its publisher can replace the file until it is approved.
        let before = opened.clone().next().is_some();
        let read = opened.any(|[.., sha256]| *sha256 == e.sha256);
        if before && !read {
            callout(
                ui,
                Tone::Warn,
                t!("Its publisher has changed it since you read it."),
            );
        }
        ui.horizontal_wrapped(|ui| {
            if secondary(ui, t!("Read all questions")).clicked() {
                self.read = Some(e.clone());
            }
            let approve = ui
                .add_enabled_ui(read, |ui| secondary(ui, t!("Approve")))
                .inner
                .on_disabled_hover_text(t!("Read all questions first."));
            if approve.clicked() {
                self.decisions.push(Decision::Approve {
                    name: e.name.clone(),
                    version: e.version.clone(),
                    sha256: e.sha256.clone(),
                });
            }
            if quiet(ui, t!("Refuse…")).clicked() {
                self.refusal = Some(Refusal::new(target.clone(), &new.login));
            }
        });
        Refusal::show(&mut self.refusal, ui, &target, &mut self.decisions);
        self.close_account(ui, new.account, &new.login);
    }

    fn reports(&mut self, ui: &mut Ui, group: &[&Report]) {
        let Some(first) = group.first() else {
            return;
        };
        heading(ui, format!("{} {}", first.name, first.version));
        hint(
            ui,
            match first.publisher.as_deref() {
                Some(publisher) => t!("Published by {publisher}" as benchmark, publisher),
                None => t!("Published by a deleted account" as benchmark).into(),
            },
        );
        for report in group {
            let reason = REASONS.iter().find(|(key, _)| *key == report.reason);
            let reason = say(reason.map_or(mark!("Something else"), |(_, text)| text));
            selectable(ui, |ui| {
                written(ui, &format!("{reason}. {}", report.detail));
                small(
                    ui,
                    match report.login.as_deref() {
                        Some(account) => t!("Sent by {account}" as report, account),
                        None => t!("Sent by someone without an account" as report).into(),
                    },
                );
            });
        }
        let last = group.iter().map(|r| r.id).max();
        let target = Target::Version {
            name: first.name.clone(),
            version: first.version.clone(),
            report: last,
        };
        // Without a name the texts below speak of the account.
        let publisher = first.publisher.as_deref().unwrap_or_default();
        ui.horizontal_wrapped(|ui| {
            if first.state == State::Public {
                if secondary(ui, t!("Hide it…" as benchmark)).clicked() {
                    self.refusal = Some(Refusal::new(target.clone(), publisher));
                }
            } else {
                tag(ui, t!("No longer public" as benchmark), Tone::Neutral);
            }
            let text = if group.len() == 1 {
                t!("Close the report")
            } else {
                t!("Close the reports")
            };
            if let Some(report) = last.filter(|_| quiet(ui, text).clicked()) {
                self.decisions.push(Decision::Close {
                    name: first.name.clone(),
                    version: first.version.clone(),
                    report,
                });
            }
        });
        Refusal::show(&mut self.refusal, ui, &target, &mut self.decisions);
        if let Some(account) = first.publisher_id {
            self.close_account(ui, account, publisher);
        }
    }
}

impl App {
    pub(super) fn moderation_page(&mut self, ui: &mut Ui) {
        let desk = &mut self.market.desk;
        desk.read_profile();
        let deciding = desk.busy(&Task::Decide);
        if (desk.pending.is_none() || desk.old_pending) && desk.problem.is_none() && !deciding {
            desk.signed(Task::Pending, |service, session| {
                service.pending(&session).map(Reply::Pending)
            });
        }
        let mut refresh = false;
        let back = page_bar_back(
            ui,
            Edges::column(ui, WIDTH),
            (t!("Moderation"), Topic::Moderation),
            |ui| {
                refresh = companion(ui, t!("Refresh" as action))
                    .about(ui, Topic::Moderation)
                    .clicked();
            },
        );
        let deciding = deciding || desk.old_pending;
        let mut again = false;
        let mut pressed = Pressed {
            me: desk.profile.as_ref().map(|p| p.id),
            opened: std::mem::take(&mut desk.read),
            refusal: desk.refusal.take(),
            ban: desk.ban.take(),
            ..Default::default()
        };
        scroll_page(ui, "moderation", WIDTH, |ui| {
            ui.spacing_mut().item_spacing.y = space::S;
            let Some(pending) = &desk.pending else {
                again = Self::desk_reading(ui, Topic::Moderation, desk.problem.as_ref());
                return;
            };
            ui.add_enabled_ui(!deciding, |ui| {
                section(ui, t!("Waiting for approval"));
                if pending.waiting.is_empty() {
                    hint(ui, t!("Nothing is waiting."));
                }
                for (i, new) in pending.waiting.iter().enumerate() {
                    ui.push_id(("waiting", i), |ui| {
                        help::about(ui, Topic::Moderation, |ui| {
                            card(ui, |ui| pressed.candidate(ui, new));
                        });
                    });
                }
                section(ui, t!("Reports"));
                if pending.reports.is_empty() {
                    hint(ui, t!("Nothing is reported."));
                }
                for (i, group) in grouped(&pending.reports).iter().enumerate() {
                    ui.push_id(("reports", i), |ui| {
                        help::about(ui, Topic::Moderation, |ui| {
                            card(ui, |ui| pressed.reports(ui, group));
                        });
                    });
                }
            });
        });
        desk.refusal = pressed.refusal;
        desk.ban = pressed.ban;
        desk.read = pressed.opened;
        if !pressed.decisions.is_empty() || pressed.read.is_some() {
            self.status = None;
        }
        desk.decide(pressed.decisions);
        if let Some(entry) = pressed.read {
            let file = [&entry.name, &entry.version, &entry.sha256].map(Clone::clone);
            desk.signed(Task::Preview(file), move |service, session| {
                let listing = service.preview(&session, &entry)?;
                Ok(Reply::Listing(Box::new(listing)))
            });
        }
        if refresh || again {
            desk.problem = None;
            desk.old_pending = true;
        }
        if back {
            desk.open(View::Account);
        }
    }
}
