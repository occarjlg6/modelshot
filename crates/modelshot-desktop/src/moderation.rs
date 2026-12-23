//! What only the moderators of a marketplace see: what waits for approval,
//! what people have reported and the reason that hides something.
use super::*;
use crate::community::{File, Reply, Task, View, confirm, written};
use crate::marketplace::WIDTH;
use crate::shell::{Edges, page_bar_back, scroll_page};
use egui::Ui;
use modelshot_engine::account::{Candidate, Decision, Pending, REASONS, Rating, Report, State};
use modelshot_lang::{plural, say, t};

/// Something that a moderator can hide.
#[derive(Clone, PartialEq)]
pub(super) enum Target {
    Version {
        name: String,
        version: String,
        /// What is wrong in it may be in its other versions as well.
        reported: bool,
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
    /// The moderator who writes it.
    pub author: String,
    /// It is on its way to the marketplace.
    pub sent: bool,
}

impl Refusal {
    /// Ask for the reason. The words of one that is open already stay.
    pub fn open(open: &mut Vec<Self>, target: &Target, login: &str) {
        if open.iter().all(|r| r.target != *target) {
            open.push(Self {
                target: target.clone(),
                login: login.into(),
                note: String::new(),
                author: String::new(),
                sent: false,
            });
        }
    }

    pub fn begun(&self) -> bool {
        !self.note.trim().is_empty()
    }

    /// Whether what it is about still waits for a decision.
    pub fn listed(&self, pending: &Pending) -> bool {
        let Target::Version {
            name,
            version,
            reported,
        } = &self.target
        else {
            return true;
        };
        if *reported {
            let same = |r: &Report| (&r.name, &r.version) == (name, version);
            pending.reports.iter().any(same)
        } else {
            let same = |c: &Candidate| (&c.entry.name, &c.entry.version) == (name, version);
            pending.waiting.iter().any(same)
        }
    }

    /// Whether the rating it is about is still there. Only moderators see the
    /// numbers of the accounts.
    pub fn rated(&self, about: &str, found: &[Rating]) -> bool {
        let Target::Rating { name, account } = &self.target else {
            return true;
        };
        let numbered = found.is_empty() || found.iter().any(|r| r.account.is_some());
        name != about || !numbered || found.iter().any(|r| r.account == Some(*account))
    }

    #[cfg(test)]
    pub fn explain(&mut self, note: &str) {
        self.note = note.into();
    }

    /// The form under the thing it is about.
    pub fn show(open: &mut Vec<Self>, ui: &mut Ui, target: &Target, decisions: &mut Vec<Decision>) {
        let Some(this) = open.iter_mut().find(|r| r.target == *target) else {
            return;
        };
        let mut close = false;
        ui.add_space(space::XS);
        help::about(ui, Topic::Moderation, |ui| {
            let label = match this.login.as_str() {
                "" => t!("Reason").into(),
                account => t!("Reason, shown to {account}", account),
            };
            field(ui, &label, |ui| ui.add(text_area(&mut this.note, 2)));
            hint(
                ui,
                match target {
                    Target::Version { .. } => t!(
                        "Modelshot cannot undo this. A hidden benchmark comes back only as a new version from its publisher."
                    ),
                    Target::Rating { .. } => t!("Modelshot cannot undo this."),
                },
            );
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
                let (one, all) = match target {
                    Target::Version {
                        version,
                        reported: true,
                        ..
                    } => (
                        press(ui, &t!("Hide version {version}", version)),
                        press(ui, t!("Hide every version")),
                    ),
                    Target::Version { .. } => (press(ui, t!("Reject" as benchmark)), false),
                    Target::Rating { .. } => (press(ui, t!("Hide it" as rating)), false),
                };
                if one || all {
                    this.sent = true;
                    let note = this.note.clone();
                    decisions.push(match target.clone() {
                        Target::Rating { name, account } => Decision::HideRating {
                            name,
                            account,
                            note,
                        },
                        // The marketplace closes the reports about it as well.
                        Target::Version { name, version, .. } => Decision::Hide {
                            name,
                            version: one.then_some(version),
                            note,
                        },
                    });
                }
                close = quiet(ui, t!("Cancel")).clicked();
            });
        });
        if close {
            open.retain(|r| r.target != *target);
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
    /// The list has just changed under the pointer.
    settling: bool,
    read: Option<modelshot_core::listing::Entry>,
    refusals: Vec<Refusal>,
    /// The account to close, and the entry where that was asked.
    ban: Option<(u64, Target)>,
}

impl Pressed {
    /// Close the account of whoever published it, after a second click.
    fn close_account(&mut self, ui: &mut Ui, at: &Target, account: u64, login: &str) {
        if self.me.is_none_or(|me| me == account) {
            return;
        }
        if self.ban.as_ref().is_none_or(|(_, place)| place != at) {
            if quiet(ui, t!("Close the account…")).clicked() {
                self.ban = Some((account, at.clone()));
            }
            return;
        }
        let text = t!(
            "Close the account of {login}? Everything it has published and rated is hidden, and it can no longer take part. Modelshot cannot undo this.",
            login
        );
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
            reported: false,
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
            if secondary(ui, t!("View all questions")).clicked() {
                self.read = Some(e.clone());
            }
            let approve = ui
                .add_enabled_ui(read, |ui| secondary(ui, t!("Approve")))
                .inner
                .on_disabled_hover_text(t!("Review all questions first."));
            if approve.clicked() && !self.settling {
                self.decisions.push(Decision::Approve {
                    name: e.name.clone(),
                    version: e.version.clone(),
                    sha256: e.sha256.clone(),
                });
            }
            if quiet(ui, t!("Reject…")).clicked() {
                Refusal::open(&mut self.refusals, &target, &new.login);
            }
        });
        Refusal::show(&mut self.refusals, ui, &target, &mut self.decisions);
        self.close_account(ui, &target, new.account, &new.login);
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
            reported: true,
        };
        // Without a name the texts below speak of the account.
        let publisher = first.publisher.as_deref().unwrap_or_default();
        ui.horizontal_wrapped(|ui| {
            if first.state == State::Public {
                if secondary(ui, t!("Hide it…" as benchmark)).clicked() {
                    Refusal::open(&mut self.refusals, &target, publisher);
                }
            } else {
                tag(ui, t!("No longer public" as benchmark), Tone::Neutral);
            }
            let text = if group.len() == 1 {
                t!("Close the report")
            } else {
                t!("Close the reports")
            };
            let close = quiet(ui, text).clicked() && !self.settling;
            if let Some(report) = last.filter(|_| close) {
                self.decisions.push(Decision::Close {
                    name: first.name.clone(),
                    version: first.version.clone(),
                    report,
                });
            }
        });
        Refusal::show(&mut self.refusals, ui, &target, &mut self.decisions);
        if let Some(account) = first.publisher_id {
            self.close_account(ui, &target, account, publisher);
        }
    }
}

impl App {
    pub(super) fn moderation_page(&mut self, ui: &mut Ui) {
        let desk = &mut self.market.desk;
        if desk.profile.as_ref().is_some_and(|p| !p.moderator) {
            // A moderator's session ended here, and somebody else signed in.
            desk.open(View::Account, &self.home);
            return self.account_page(ui);
        }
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
            refusals: std::mem::take(&mut desk.refusals),
            ban: desk.ban.take(),
            settling: desk.settling(),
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
                for new in &pending.waiting {
                    ui.push_id(("waiting", &new.entry.name, &new.entry.version), |ui| {
                        help::about(ui, Topic::Moderation, |ui| {
                            card(ui, |ui| pressed.candidate(ui, new));
                        });
                    });
                }
                section(ui, t!("Reports"));
                if pending.reports.is_empty() {
                    hint(ui, t!("Nothing is reported."));
                }
                for group in &grouped(&pending.reports) {
                    ui.push_id(("reports", &group[0].name, &group[0].version), |ui| {
                        help::about(ui, Topic::Moderation, |ui| {
                            card(ui, |ui| pressed.reports(ui, group));
                        });
                    });
                }
            });
        });
        desk.keep_refusals(pressed.refusals);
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
            desk.open(View::Account, &self.home);
        }
    }
}
