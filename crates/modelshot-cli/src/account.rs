//! What needs an account in a marketplace, from the terminal. The desktop
//! offers the same, and a test below stops either of them from falling behind.
use crate::common::{Result, plain};
use crate::marketplace::{Place, Reading, questions};
use crate::options::count;
use clap::{Args, Subcommand, builder::PossibleValue};
use modelshot_engine::{
    Error,
    account::{DEVICE_PAGE, Decision, Given, Opinions, Profile, REASONS, Service, Session, State},
    catalog,
    display::{counted, typed},
    keys,
    storage::{Home, utc},
};
use std::convert::Infallible;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

/// Where the account is. A folder has none, so the help does not offer one.
#[derive(Args)]
pub struct Address {
    /// Another marketplace with accounts, by its https address. Without it, the public one,
    /// or the one that MODELSHOT_MARKETPLACE names
    #[arg(long, value_name = "ADDRESS")]
    from: Option<String>,
}

impl From<Address> for Place {
    fn from(address: Address) -> Self {
        Self { from: address.from }
    }
}

/// The name of a benchmark whose ratings somebody wants. They belong to all of
/// its versions, so the version that other commands print is left out.
fn any_version(name: &str) -> std::result::Result<String, Infallible> {
    Ok(name.split('@').next().unwrap_or_default().into())
}

#[derive(Subcommand)]
pub enum Account {
    /// Sign in with GitHub, to publish, rate and see your reports
    Login {
        #[command(flatten)]
        place: Address,
    },
    /// End the session on this computer and in the marketplace
    Logout {
        /// End the sessions on all your computers
        #[arg(long)]
        everywhere: bool,
        #[command(flatten)]
        place: Address,
    },
    /// Show everything that the marketplace keeps about your account
    #[command(name = "account")]
    Show {
        #[command(flatten)]
        place: Address,
    },
    /// Publish a prepared file, with every question and answer in it
    Publish {
        /// What `prepare` has written
        file: PathBuf,
        /// Accept the terms of this date, and confirm that you may share the file
        #[arg(long, value_name = "DATE")]
        accept_terms: Option<String>,
        /// Publish it with the email addresses or personal paths that were found
        #[arg(long)]
        accept_remarks: bool,
        #[command(flatten)]
        place: Address,
    },
    /// Take back a version that you have published
    Withdraw {
        /// The name in the list
        name: String,
        /// Its version
        version: String,
        /// Withdraw it now. The version number of a public benchmark cannot be reused
        #[arg(long)]
        yes: bool,
        #[command(flatten)]
        place: Address,
    },
    /// Read what people say about a benchmark
    Ratings {
        /// The name in the list. Every version has the same ratings
        #[arg(value_parser = any_version)]
        name: String,
        #[command(flatten)]
        place: Address,
    },
    /// Rate a benchmark, or change your rating. Your GitHub name appears beside it
    Rate {
        /// The name in the list. A rating is for every version
        #[arg(value_parser = any_version)]
        name: String,
        /// From 1 to 5
        #[arg(long, value_parser = clap::value_parser!(u8).range(1..=5))]
        stars: u8,
        /// What was good or wrong. Without this an earlier comment stays, and "" deletes it
        #[arg(long)]
        text: Option<String>,
        #[command(flatten)]
        place: Address,
    },
    /// Delete your rating of a benchmark
    Unrate {
        /// The name in the list
        #[arg(value_parser = any_version)]
        name: String,
        #[command(flatten)]
        place: Address,
    },
    /// Tell the moderators that something is wrong. It works without an account
    Report {
        /// The name in the list, or NAME@VERSION
        name: String,
        /// An earlier version instead of the newest one
        #[arg(long)]
        version: Option<String>,
        /// What is wrong
        #[arg(long, value_parser = REASONS.map(|(key, text)| PossibleValue::new(key).help(text)))]
        reason: String,
        /// What the moderators should know
        #[arg(long)]
        detail: String,
        /// Send it without your GitHub name. You cannot delete it later
        #[arg(long)]
        nameless: bool,
        #[command(flatten)]
        place: Address,
    },
    /// Delete a report that you have sent, by its number
    Unreport {
        /// The number that `account` shows
        #[arg(value_name = "NUMBER", value_parser = count::<u64>)]
        id: u64,
        #[command(flatten)]
        place: Address,
    },
    /// Delete your account and everything it has published there
    #[command(name = "delete-account")]
    Delete {
        /// Delete it now. This cannot be undone
        #[arg(long)]
        yes: bool,
        #[command(flatten)]
        place: Address,
    },
    /// Approve, hide and answer reports. Only for moderators
    Moderate {
        #[command(subcommand)]
        command: Moderate,
    },
}

#[derive(Subcommand)]
pub enum Moderate {
    /// List what waits for approval and what people have reported
    List {
        #[command(flatten)]
        place: Address,
    },
    /// Read every question of a benchmark that waits for approval
    Read {
        /// The name in the list
        name: String,
        /// Its version
        version: String,
        #[command(flatten)]
        place: Address,
    },
    /// Publish exactly the file that you have read
    Approve {
        /// The name in the list
        name: String,
        /// Its version
        version: String,
        /// The digest that `read` prints at the end
        #[arg(long)]
        sha256: String,
        #[command(flatten)]
        place: Address,
    },
    /// Hide or refuse a benchmark and close its open reports. Modelshot cannot
    /// undo it. It comes back only as a new version from its publisher
    Hide {
        /// The name in the list
        name: String,
        /// Hide only this version
        #[arg(
            long,
            required_unless_present = "every_version",
            conflicts_with = "every_version"
        )]
        version: Option<String>,
        /// Hide all of them
        #[arg(long)]
        every_version: bool,
        /// The reason. Its publisher reads it
        #[arg(long)]
        note: String,
        #[command(flatten)]
        place: Address,
    },
    /// List the ratings of a benchmark with the numbers of their accounts
    Ratings {
        /// The name in the list. Every version has the same ratings
        #[arg(value_parser = any_version)]
        name: String,
        #[command(flatten)]
        place: Address,
    },
    /// Hide one rating. Modelshot cannot undo it
    HideRating {
        /// The name in the list
        #[arg(value_parser = any_version)]
        name: String,
        /// The number that `ratings` shows
        #[arg(long, value_parser = count::<u64>)]
        account: u64,
        /// The reason. Its author reads it
        #[arg(long)]
        note: String,
        #[command(flatten)]
        place: Address,
    },
    /// Close every report about a version, up to the number that you have read
    CloseReports {
        /// The name in the list
        name: String,
        /// Its version
        version: String,
        /// The highest number that `list` shows for it
        #[arg(long, value_parser = count::<u64>)]
        report: u64,
        #[command(flatten)]
        place: Address,
    },
    /// Close an account and hide everything it has published and rated
    CloseAccount {
        /// The number that `list` and `ratings` show
        #[arg(value_name = "NUMBER", value_parser = count::<u64>)]
        account: u64,
        /// Close it now
        #[arg(long)]
        yes: bool,
        #[command(flatten)]
        place: Address,
    },
}

/// A marketplace with accounts, and the files of whoever uses it.
struct Desk {
    home: Home,
    service: Service,
    /// What another command has to repeat to go to the same marketplace.
    again: String,
}

impl Desk {
    fn open(place: Address) -> Result<Self> {
        let place = Place::from(place);
        let home = Home::discover()?;
        let source = place.source()?;
        if source.list(&home)?.accounts
            && let Some(service) = source.service()
        {
            return Ok(Self {
                home,
                service,
                again: place.again(),
            });
        }
        Err("this marketplace has no accounts".into())
    }

    /// Another command for the same marketplace.
    fn command(&self, what: &str) -> String {
        format!("modelshot marketplace {what}{}", self.again)
    }

    fn session(&self) -> Result<Session> {
        let session = self.service.session(&self.home);
        Ok(session.ok_or_else(|| format!("sign in first with {}", self.command("login")))?)
    }

    /// Ask with the session of this computer, and forget one that has ended.
    fn signed<T>(
        &self,
        ask: impl FnOnce(&Service, &Session) -> std::result::Result<T, Error>,
    ) -> Result<T> {
        let advice = format!("Sign in again with {}", self.command("login"));
        self.signed_or(&advice, ask)
    }

    /// The same, with other advice for a session that has ended.
    fn signed_or<T>(
        &self,
        advice: &str,
        ask: impl FnOnce(&Service, &Session) -> std::result::Result<T, Error>,
    ) -> Result<T> {
        let session = self.session()?;
        match ask(&self.service, &session) {
            Err(Error::SignedOut) => {
                self.service.forget(&self.home, &session)?;
                Err(format!("your session has ended. {advice}").into())
            }
            // The desktop shows the same words, so they name no command.
            Err(Error::Service(lost))
                if ["unanswered", "unanswered-delete"].contains(&lost.code.as_str()) =>
            {
                Err(format!("{lost} Run {}", self.command("account")).into())
            }
            result => Ok(result?),
        }
    }

    fn profile(&self) -> Result<Profile> {
        self.signed(Service::profile)
    }

    fn decide(&self, decision: &Decision) -> Result<()> {
        self.signed(|service, session| service.decide(session, decision))
    }
}

/// The date of a moment, or of a longer text that starts with it.
fn day(ms: u64) -> String {
    utc(ms).chars().take(10).collect()
}

/// Text of a person below the line it belongs to.
fn below(out: &mut impl Write, text: &str) -> Result<()> {
    for line in plain(text).lines().filter(|l| !l.trim().is_empty()) {
        writeln!(out, "      {line}")?;
    }
    Ok(())
}

fn show(out: &mut impl Write, host: &str, profile: &Profile) -> Result<()> {
    writeln!(
        out,
        "{} in {host}\nGitHub account {}, created on {}. Signed in on {}.",
        profile.login,
        profile.id,
        profile.since,
        match profile.sessions {
            0 | 1 => "this computer".into(),
            n => format!("{n} computers"),
        }
    )?;
    let accepted = profile.listings.first().filter(|m| !m.terms.is_empty());
    if let Some(mine) = accepted {
        writeln!(
            out,
            "You accepted the terms of {} when you last published.",
            mine.terms
        )?;
    }
    if profile.banned {
        writeln!(
            out,
            "A moderator has closed this account. It can no longer publish or rate."
        )?;
    }
    writeln!(out, "\nYour benchmarks")?;
    if profile.listings.is_empty() {
        writeln!(out, "  You have not published anything yet.")?;
    }
    for mine in &profile.listings {
        let state = match mine.state {
            State::Waiting => "waiting for approval",
            State::Public => "public",
            State::Hidden => "hidden by a moderator",
            State::Withdrawn => "withdrawn",
        };
        writeln!(out, "  {} {}  {state}", mine.name, mine.version)?;
        below(out, &mine.title)?;
        if mine.state == State::Hidden {
            below(out, &mine.note)?;
        }
    }
    writeln!(out, "\nYour ratings")?;
    if profile.ratings.is_empty() {
        writeln!(out, "  You have not rated anything yet.")?;
    }
    for given in &profile.ratings {
        let state = if given.hidden {
            "  hidden by a moderator"
        } else {
            ""
        };
        writeln!(out, "  {}  {} of 5{state}", given.name, given.stars)?;
        below(out, &given.text)?;
        if given.hidden {
            below(out, &given.note)?;
        }
    }
    if !profile.reports.is_empty() {
        writeln!(out, "\nYour reports")?;
    }
    for sent in &profile.reports {
        let state = sent
            .closed_ms
            .map_or_else(|| "open".to_owned(), |ms| format!("closed on {}", day(ms)));
        writeln!(
            out,
            "  {}  {} {}  {state}",
            sent.id, sent.name, sent.version
        )?;
        below(out, &sent.detail)?;
    }
    Ok(())
}

fn ratings(out: &mut impl Write, found: &Opinions) -> Result<()> {
    let counts = found.counts.filter(|c| c.iter().any(|n| *n > 0));
    if found.ratings.is_empty() && counts.is_none() {
        writeln!(out, "Nobody has rated it yet.")?;
    }
    if let Some(counts) = counts {
        let all: u64 = counts.into_iter().map(u64::from).sum();
        let width = counts.into_iter().max().unwrap_or(0).to_string().len();
        for (i, n) in counts.into_iter().enumerate().rev() {
            // Ten signs are everybody, and any rating at all has one.
            let filled = (u64::from(n) * 10).div_ceil(all) as usize;
            let bar = "█".repeat(filled) + &"░".repeat(10 - filled);
            writeln!(out, "{} of 5  {bar}  {n:>width$}", i + 1)?;
        }
        writeln!(out)?;
    }
    for rating in &found.ratings {
        let account = rating
            .account
            .map(|n| format!("  account {n}"))
            .unwrap_or_default();
        writeln!(
            out,
            "{} of 5  {}  {}{account}",
            rating.stars,
            rating.login,
            day(rating.written_ms)
        )?;
        below(out, &rating.text)?;
    }
    Ok(())
}

/// The rating of a benchmark, with whatever capitals its name was typed.
fn given<'a>(known: &'a [Given], name: &str) -> Option<&'a Given> {
    known.iter().find(|r| r.name.eq_ignore_ascii_case(name))
}

pub fn run(command: Account, out: &mut impl Write) -> Result<()> {
    match command {
        Account::Login { place } => {
            let desk = Desk::open(place)?;
            let service = &desk.service;
            if let Some(session) = service.session(&desk.home) {
                match service.profile(&session) {
                    Ok(profile) => {
                        return Err(format!(
                            "you are already signed in to {} as {}. To use another account, run {} first",
                            service.host(),
                            profile.login,
                            desk.command("logout")
                        )
                        .into());
                    }
                    Err(Error::SignedOut) => service.forget(&desk.home, &session)?,
                    Err(e) => return Err(e.into()),
                }
            }
            // The window says the same before anybody starts.
            writeln!(
                out,
                "{} receives your GitHub name, account ID and the date you joined. Others see the name beside what you publish and rate.\nTerms    {}\nPrivacy  {}\n",
                service.host(),
                service.page("terms"),
                service.page("privacy")
            )?;
            let login = service.start()?;
            writeln!(
                out,
                "Open {DEVICE_PAGE} and enter {}\nGo on only if GitHub names Modelshot Marketplace. Waiting…",
                plain(&login.user_code)
            )?;
            out.flush()?;
            let session = service.wait(&login, &AtomicBool::new(false))?;
            let session = session.ok_or("the sign-in was cancelled")?;
            service.keep(&desk.home, &session)?;
            writeln!(out, "Signed in to {} as {}", service.host(), session.login)?;
        }
        Account::Logout {
            everywhere: true,
            place,
        } => {
            let desk = Desk::open(place)?;
            desk.signed(|service, session| service.sign_out_everywhere(&desk.home, session))?;
            writeln!(
                out,
                "Signed out of {} on every computer",
                desk.service.host()
            )?;
        }
        Account::Logout { place, .. } => {
            let home = Home::discover()?;
            // It has to end here even without a connection to read the list.
            let service = Place::from(place).source()?.service();
            let service = service.ok_or("this marketplace has no accounts")?;
            let host = service.host();
            let Some(session) = service.session(&home) else {
                writeln!(out, "You are not signed in to {host}")?;
                return Ok(());
            };
            match service.sign_out(&home, &session) {
                Ok(()) | Err(Error::SignedOut) => writeln!(out, "Signed out of {host}")?,
                Err(e @ Error::Io(_)) => return Err(e.into()),
                Err(_) => writeln!(
                    out,
                    "You are signed out on this computer. {host} did not answer, so the session ends there on its own within 90 days."
                )?,
            }
        }
        Account::Show { place } => {
            let desk = Desk::open(place)?;
            show(out, desk.service.host(), &desk.profile()?)?;
        }
        Account::Publish {
            file,
            accept_terms,
            accept_remarks,
            place,
        } => {
            let (listing, _) = catalog::open(&file)?;
            modelshot_engine::ensure_private(&listing)?;
            keys::none_saved_in(&listing)?;
            let remarks = listing.remarks();
            if let Some(remark) = remarks.iter().find(|r| r.secret) {
                return Err(format!("{remark}. Remove it before you publish").into());
            }
            if !remarks.is_empty() && !accept_remarks {
                let list: Vec<_> = remarks.iter().map(|r| format!("\n  {r}")).collect();
                return Err(format!(
                    "look at this before everyone can read it:{}\nCorrect it, or add --accept-remarks to publish it as it is",
                    list.concat()
                )
                .into());
            }
            let desk = Desk::open(place)?;
            let terms = desk.profile()?.terms;
            if accept_terms.as_deref() != Some(&terms) {
                return Err(format!(
                    "publishing makes every question and answer public. Read {} and add --accept-terms {}",
                    desk.service.page("terms"),
                    plain(&terms)
                )
                .into());
            }
            let state = desk.signed(|service, me| service.publish(me, &listing, &terms))?;
            writeln!(
                out,
                "{} {} {}",
                listing.pack.name,
                listing.pack.version,
                match state {
                    State::Public => "is public.",
                    _ => "was sent. It is published after a moderator approves it.",
                }
            )?;
        }
        Account::Withdraw {
            name,
            version,
            yes,
            place,
        } => {
            if !yes {
                return Err(format!(
                    "nobody could download {name} {version} any longer, but copies that people have stay with them. The version number of a public benchmark cannot be reused. Add --yes to withdraw it"
                )
                .into());
            }
            let desk = Desk::open(place)?;
            desk.signed(|service, me| service.withdraw(me, &name, &version))?;
            writeln!(out, "{name} {version} is no longer in the marketplace.")?;
        }
        Account::Ratings { name, place } => {
            ratings(out, &Desk::open(place)?.service.ratings(None, &name)?)?;
        }
        Account::Rate {
            name,
            stars,
            text,
            place,
        } => {
            let desk = Desk::open(place)?;
            let known = desk.profile()?.ratings;
            let given = given(&known, &name);
            if let Some(given) = given.filter(|r| r.hidden) {
                return Err(format!(
                    "a moderator has hidden your rating of {name}, so nobody else sees it. {}",
                    given.note
                )
                .into());
            }
            // The marketplace replaces the whole rating, also its comment.
            let text = text.or_else(|| given.map(|r| r.text.clone()));
            let text = text.unwrap_or_default();
            desk.signed(|service, me| service.rate(me, &name, stars, &text))?;
            writeln!(
                out,
                "Your rating of {name} is public: {stars} of 5, by {}.",
                desk.session()?.login
            )?;
        }
        Account::Unrate { name, place } => {
            let desk = Desk::open(place)?;
            let known = desk.profile()?.ratings;
            // The marketplace answers the same when there was nothing to delete.
            let given = given(&known, &name).ok_or_else(|| {
                let account = desk.command("account");
                format!("you have not rated {name}. See your ratings with {account}")
            })?;
            desk.signed(|service, me| service.unrate(me, &given.name))?;
            // A hidden one stays without its words, or it could come back.
            let what = if given.hidden {
                "The text of your"
            } else {
                "Your"
            };
            writeln!(out, "{what} rating of {} is deleted.", given.name)?;
        }
        Account::Report {
            name,
            version,
            reason,
            detail,
            nameless,
            place,
        } => {
            let home = Home::discover()?;
            let place = Place::from(place);
            let reading = Reading::new(&place, &home, false)?;
            if let Some(problem) = &reading.problem {
                return Err(problem.to_string().into());
            }
            let service = reading.source.service();
            let service = service.filter(|_| reading.catalog.accounts);
            let service = service.ok_or(
                "this marketplace takes no reports here. Report a problem on the page where its files are published",
            )?;
            let entry = reading.choose(&name, version.as_deref())?;
            let desk = Desk {
                home,
                service,
                again: place.again(),
            };
            let known = desk.service.session(&desk.home).filter(|_| !nameless);
            let who = match &known {
                Some(session) => {
                    // The session is forgotten, so the same command goes on
                    // without the name.
                    let advice = format!(
                        "The report was not sent. Sign in again with {}, or repeat this command to send it without your name",
                        desk.command("login")
                    );
                    desk.signed_or(&advice, |service, me| {
                        service.report(Some(me), entry, &reason, &detail)
                    })?;
                    format!("with your name, {}", session.login)
                }
                None => {
                    desk.service.report(None, entry, &reason, &detail)?;
                    "without a name".into()
                }
            };
            writeln!(
                out,
                "Sent {who}. A moderator will look at {} {}.",
                entry.name, entry.version
            )?;
        }
        Account::Unreport { id, place } => {
            let desk = Desk::open(place)?;
            if !desk.profile()?.reports.iter().any(|r| r.id == id) {
                return Err(format!(
                    "your account has no report {id}. See its number with {}",
                    desk.command("account")
                )
                .into());
            }
            desk.signed(|service, me| service.unreport(me, id))?;
            writeln!(out, "The report {id} is deleted.")?;
        }
        Account::Delete { yes, place } => {
            let desk = Desk::open(place)?;
            let login = desk.session()?.login;
            if !yes {
                return Err(format!(
                    "this removes {login}, its ratings and every benchmark it has published in {}. The names of benchmarks that were public stay taken, also for you. Copies that people have downloaded stay with them. Nothing on this computer changes. {} says what remains. Add --yes to delete the account, which cannot be undone",
                    desk.service.host(),
                    desk.service.page("privacy")
                )
                .into());
            }
            // An earlier try may have deleted it without an answer.
            let advice = format!(
                "If you have already deleted the account, it is gone, and signing in would make a new one. Otherwise sign in again with {}",
                desk.command("login")
            );
            desk.signed_or(&advice, |service, me| service.leave(&desk.home, me))?;
            writeln!(
                out,
                "The account {login} and everything it published in {} are deleted.",
                desk.service.host()
            )?;
        }
        Account::Moderate { command } => moderate(command, out)?,
    }
    Ok(())
}

fn moderate(command: Moderate, out: &mut impl Write) -> Result<()> {
    match command {
        Moderate::List { place } => {
            let pending = Desk::open(place)?.signed(Service::pending)?;
            writeln!(out, "Waiting for approval")?;
            if pending.waiting.is_empty() {
                writeln!(out, "  Nothing is waiting.")?;
            }
            for new in &pending.waiting {
                let e = &new.entry;
                writeln!(
                    out,
                    "  {} {}  {}\n      {}\n      {} · {} · {} · sent by {}, account {}",
                    e.name,
                    e.version,
                    e.title,
                    e.summary,
                    counted(e.questions as usize, "question"),
                    e.author,
                    e.license,
                    new.login,
                    new.account
                )?;
            }
            writeln!(out, "\nReports")?;
            if pending.reports.is_empty() {
                writeln!(out, "  Nothing is reported.")?;
            }
            for report in &pending.reports {
                let reason = REASONS.iter().find(|(key, _)| *key == report.reason);
                writeln!(
                    out,
                    "  {}  {} {}  {}{}\n      Published by {} · sent {}",
                    report.id,
                    report.name,
                    report.version,
                    reason.map_or("Something else", |(_, text)| text),
                    if report.state == State::Public {
                        ""
                    } else {
                        "  no longer public"
                    },
                    match (&report.publisher, report.publisher_id) {
                        (Some(login), Some(id)) => format!("{login}, account {id}"),
                        _ => "a deleted account".into(),
                    },
                    report
                        .login
                        .as_deref()
                        .map_or("without a name".into(), |login| format!("by {login}"))
                )?;
                below(out, &report.detail)?;
            }
        }
        Moderate::Read {
            name,
            version,
            place,
        } => {
            let desk = Desk::open(place)?;
            let waiting = desk.signed(Service::pending)?.waiting;
            let found = waiting.into_iter().map(|c| c.entry).find(|e| {
                e.name.eq_ignore_ascii_case(&name) && e.version.eq_ignore_ascii_case(&version)
            });
            let entry =
                found.ok_or_else(|| format!("{name} {version} is not waiting for approval"))?;
            let listing = desk.signed(|service, me| service.preview(me, &entry))?;
            writeln!(out, "{}\n{}", entry.title, entry.summary)?;
            questions(out, &listing.pack)?;
            let approve = format!(
                "moderate approve {} {} --sha256 {}",
                typed(&entry.name),
                typed(&entry.version),
                entry.sha256
            );
            writeln!(
                out,
                "\nTo publish exactly this file, run\n{}",
                desk.command(&approve)
            )?;
        }
        Moderate::Approve {
            name,
            version,
            sha256,
            place,
        } => {
            let desk = Desk::open(place)?;
            let said = format!("{name} {version}");
            let hide = format!(
                "moderate hide {} --version {} --note REASON",
                typed(&name),
                typed(&version)
            );
            let approve = Decision::Approve {
                name,
                version,
                sha256,
            };
            desk.decide(&approve).map_err(|e| {
                // In its own words the marketplace asks the publisher for
                // another title.
                let taken = match e.downcast_ref::<Error>() {
                    Some(Error::Service(r)) if r.code == "title-taken" => "this title",
                    Some(Error::Service(r)) if r.code == "same-questions" => "the same questions",
                    _ => return e,
                };
                format!(
                    "{said} cannot be public, because another public benchmark already has {taken}. To refuse it, run {}",
                    desk.command(&hide)
                )
                .into()
            })?;
            writeln!(out, "{said} is public.")?;
        }
        Moderate::Hide {
            name,
            version,
            note,
            place,
            ..
        } => {
            let said = match &version {
                Some(version) => format!("{name} {version} is hidden"),
                None => format!("Every version of {name} is hidden"),
            };
            Desk::open(place)?.decide(&Decision::Hide {
                name,
                version,
                note,
            })?;
            writeln!(out, "{said}, and its open reports are closed.")?;
        }
        Moderate::Ratings { name, place } => {
            let found =
                Desk::open(place)?.signed(|service, me| service.ratings(Some(me), &name))?;
            ratings(out, &found)?;
        }
        Moderate::HideRating {
            name,
            account,
            note,
            place,
        } => {
            Desk::open(place)?.decide(&Decision::HideRating {
                name,
                account,
                note,
            })?;
            writeln!(out, "The rating is hidden.")?;
        }
        Moderate::CloseReports {
            name,
            version,
            report,
            place,
        } => {
            Desk::open(place)?.decide(&Decision::Close {
                name,
                version,
                report,
            })?;
            writeln!(out, "The reports up to {report} are closed.")?;
        }
        Moderate::CloseAccount {
            account,
            yes,
            place,
        } => {
            let desk = Desk::open(place)?;
            if desk.profile()?.id == account {
                return Err(format!(
                    "this is your own account. To leave, use {}",
                    desk.command("delete-account")
                )
                .into());
            }
            if !yes {
                return Err(format!(
                    "everything that the account {account} has published and rated would be hidden, and it could no longer take part. Add --yes to close it"
                )
                .into());
            }
            desk.decide(&Decision::Ban { account })?;
            writeln!(
                out,
                "The account {account} is closed, and so are the open reports about its benchmarks."
            )?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    const ENGINE: &str = include_str!("../../modelshot-engine/src/account.rs");

    /// The names after `start`, up to the first character that ends one.
    fn names<'a>(text: &'a str, start: &'a str) -> impl Iterator<Item = &'a str> {
        text.split(start).skip(1).map(|rest| {
            let end = rest.find(|c: char| !c.is_alphanumeric() && c != '_');
            &rest[..end.unwrap_or(rest.len())]
        })
    }

    #[test]
    fn the_terminal_and_the_desktop_do_the_same_with_an_account() {
        let here = concat!(include_str!("account.rs"), include_str!("marketplace.rs"));
        let here = here.split("mod tests").next().unwrap();
        let desktop = concat!(
            include_str!("../../modelshot-desktop/src/community.rs"),
            include_str!("../../modelshot-desktop/src/moderation.rs"),
        );
        let service = ENGINE.split("impl Service {").nth(1).unwrap();
        let service = service.split("\n}\n").next().unwrap();
        let actions: Vec<_> = names(service, "pub fn ").collect();
        assert!(actions.contains(&"publish") && actions.contains(&"leave"));
        let decisions = ENGINE.split("pub enum Decision {").nth(1).unwrap();
        let decisions = decisions.split("\n}\n").next().unwrap();
        let decisions: Vec<_> = names(decisions, "\n    ")
            .filter(|n| n.starts_with(|c: char| c.is_ascii_uppercase()))
            .collect();
        assert_eq!(decisions, ["Approve", "Hide", "HideRating", "Close", "Ban"]);
        for (side, code) in [("terminal", here), ("desktop", desktop)] {
            for action in &actions {
                let used = [format!(".{action}("), format!("Service::{action}")];
                assert!(
                    used.iter().any(|u| code.contains(u)),
                    "the {side} lacks what {action} does"
                );
            }
            for decision in &decisions {
                assert!(
                    code.contains(&format!("Decision::{decision} ")),
                    "the {side} lacks the decision {decision}"
                );
            }
        }
    }
}
