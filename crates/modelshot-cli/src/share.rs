//! What others can see without Modelshot: a report of a result, or a picture
//! of it for a post.
use crate::{
    common::{self, DEFAULT_THRESHOLD, Result, load, preflight_output, with_ending},
    options::method,
    render,
};
use clap::{Args, ValueEnum};
use modelshot_core::study::{self, Method, now_ms};
use modelshot_engine::{
    card::{DARK, LIGHT, Picture, WIDTH},
    clipboard::Clipboard,
    display::{counted, path as shown},
    library::kind,
    lookup,
    report::{self, Held},
    share::{self, published},
    storage::{Document, Entry, Home, timed_name, utc},
    told,
};
use std::io::Write;
use std::path::{Path, PathBuf};
#[cfg(target_os = "linux")]
use std::time::{Duration, Instant};

#[derive(Args)]
pub struct Export {
    /// Snapshot: a file, the start of an ID, latest or baseline
    #[arg(value_name = "SNAPSHOT")]
    file: PathBuf,
    /// Earlier run to compare against
    #[arg(long, value_name = "SNAPSHOT")]
    baseline: Option<PathBuf>,
    /// html to read, or json for programs. Without it the ending of --out decides, and html is the
    /// default
    #[arg(long,value_parser=["html","json"])]
    format: Option<String>,
    /// Leave out questions, answers, names and settings, and keep the totals
    #[arg(long)]
    redact: bool,
    /// Add the scores of your earlier snapshots of the same model and questions
    #[arg(long,conflicts_with_all=["redact","method"])]
    with_history: bool,
    /// Count only one kind of grade: deterministic (by a rule), ai (by a judge) or human (by a person)
    #[arg(long,value_parser=method)]
    method: Option<Method>,
    /// New report file, or a folder for one with a name by the time. A name without the ending
    /// .html or .json gets it (default: beside a snapshot named by its file, otherwise in the
    /// exports folder)
    #[arg(long, value_name = "FILE")]
    out: Option<PathBuf>,
}

/// One line on a snapshot that goes into a report.
fn chosen(role: &str, document: &Document) -> Result<String> {
    let entry = Entry::from_document(document, PathBuf::new())?;
    Ok(format!(
        "{role} · {} / {:?} · {} · ID {}",
        entry.provider,
        entry.model,
        utc(entry.time_ms),
        entry.id.get(..8).unwrap_or(&entry.id)
    ))
}

impl Export {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        let current = load(&self.file)?;
        let previous = self.baseline.as_deref().map(load).transpose()?;
        if let (Some(Document::Study(a)), Document::Study(b)) = (&previous, &current) {
            render::compared(a, b, self.method, DEFAULT_THRESHOLD)?;
        }
        // A wrong ending is refused before anything is read or written.
        let endings = self.endings();
        let destination = destination(&self.file, self.out.as_deref(), endings)?;
        preflight_output(Some(&destination))?;
        let history = if self.with_history {
            Home::discover()?.history(true)?.entries
        } else {
            Vec::new()
        };
        let bytes = report::render(
            &current,
            previous.as_ref(),
            &history,
            report::Options {
                redact: self.redact,
                method: self.method,
                json: endings == JSON,
            },
        )?;
        match &previous {
            Some(earlier) => {
                writeln!(out, "{}", chosen("Before", earlier)?)?;
                writeln!(out, "{}", chosen("After", &current)?)?;
            }
            None => writeln!(out, "{}", chosen("Snapshot", &current)?)?,
        }
        let (contents, kind) = if self.redact {
            (
                "The report holds scores and counts only. Questions, answers, names and settings are left out.".into(),
                "redacted aggregate",
            )
        } else {
            (
                self.evidence(&current, previous.as_ref()),
                "full evidence (private)",
            )
        };
        writeln!(out, "{contents}")?;
        if self.method.is_some() && Held::of(&current, self.method).held == 0 {
            writeln!(out, "{}", told::no_grade(self.method))?;
        }
        study::write_new(&destination, &bytes)?;
        writeln!(out, "Saved {kind} report {}", shown(&destination))?;
        if self.with_history && report::comparable(&current, &history)?.len() < 2 {
            writeln!(out, "{}", report::NO_HISTORY)?;
        }
        Ok(())
    }
}

const HTML: &[&str] = &["html", "htm"];
const JSON: &[&str] = &["json"];

impl Export {
    /// The endings of the kind of report that was asked for, the usual one
    /// first. The name of the file says it when `--format` does not.
    fn endings(&self) -> &'static [&'static str] {
        let json = match (&self.format, &self.out) {
            (Some(format), _) => format == "json",
            (None, Some(path)) => !path.is_dir() && kind(path) == JSON[0],
            (None, None) => false,
        };
        if json { JSON } else { HTML }
    }

    /// Which questions and answers a full report holds. One kind of grade
    /// leaves out the answers without it.
    fn evidence(&self, current: &Document, previous: Option<&Document>) -> String {
        const WHOLE: &str = "The report holds every question and answer, the settings and the reviews. Keep it private, or use --redact to leave them out.";
        let Some(method) = self.method else {
            return WHOLE.into();
        };
        let after = Held::of(current, Some(method));
        let before = previous.map(|earlier| Held::of(earlier, Some(method)));
        let whole = [before, Some(after)]
            .into_iter()
            .flatten()
            .all(|h| h.held == h.all);
        // Every answer can be there without a score.
        let answers = |held: Held| {
            let some = if whole { held.graded } else { held.held };
            format!("{some} of {}", counted(held.all, "answer"))
        };
        let answers = match before {
            Some(before) => format!("{} before and {} after", answers(before), answers(after)),
            None => answers(after),
        };
        if whole {
            let one = before.is_none() && (after.graded == 1 || after.all == 1);
            let have = if one { "has" } else { "have" };
            return format!("{WHOLE} {answers} {have} {}.", told::grade_by(method));
        }
        format!(
            "The report holds every question, the settings, the reviews and {answers}, those with {}. Keep it private, or use --redact to leave them out.",
            told::grade_by(method)
        )
    }
}

/// Beside a snapshot that was named by its file. One of the history has a name
/// that nobody chose, so what is made of it goes where the application puts
/// it, under the time it was made.
fn destination(file: &Path, out: Option<&Path>, endings: &[&str]) -> Result<PathBuf> {
    let named = lookup::snapshot(file)? == file;
    let folder = match out {
        Some(folder) if folder.is_dir() => folder.to_owned(),
        Some(path) => return with_ending(path, endings),
        None if named => return Ok(file.with_extension(endings[0])),
        None => Home::discover()?.exports()?,
    };
    Ok(folder.join(timed_name(&folder, now_ms()?, endings[0])?))
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Name {
    /// Its name and version
    Show,
    /// "A private benchmark"
    Hide,
}

#[derive(Args)]
pub struct Share {
    /// Snapshot: a file, the start of an ID, latest or baseline
    #[arg(value_name = "SNAPSHOT")]
    file: PathBuf,
    /// Earlier run to show the change from
    #[arg(long, value_name = "SNAPSHOT")]
    baseline: Option<PathBuf>,
    /// Copy the image, ready to paste into a post
    #[arg(long)]
    copy: bool,
    /// Print the same result as text, to go beside the image
    #[arg(long)]
    text: bool,
    /// Draw the image on a dark page
    #[arg(long)]
    dark: bool,
    /// Whether the image names a benchmark that somebody wrote (default: show it when its terms let
    /// others share it)
    #[arg(long, value_enum, value_name = "WHEN")]
    benchmark_name: Option<Name>,
    /// New PNG file, or a folder for one with a name by the time (default without --copy and --text:
    /// beside a snapshot named by its file, otherwise in the exports folder)
    #[arg(long, value_name = "FILE")]
    out: Option<PathBuf>,
}

impl Share {
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        let latest = common::study(&self.file)?;
        let before = self.baseline.as_deref().map(common::study).transpose()?;
        let named = match self.benchmark_name {
            Some(choice) => choice == Name::Show,
            None => published(&latest.run().plan),
        };
        let card = share::picture(before.as_ref(), &latest, named)?;
        let alone = !self.copy && !self.text;
        let file = (alone || self.out.is_some())
            .then(|| destination(&self.file, self.out.as_deref(), &["png"]))
            .transpose()?;
        preflight_output(file.as_deref())?;
        if self.text {
            write!(out, "{}", share::text(&card))?;
        }
        if file.is_none() && !self.copy {
            return Ok(());
        }
        let picture = card.draw(if self.dark { &DARK } else { &LIGHT }, WIDTH);
        let mut done = Vec::new();
        if let Some(file) = &file {
            study::write_new(file, &picture.png()?)?;
            done.push(format!("Saved the image to {}", shown(file)));
        }
        let copied = if self.copy { copy(&picture) } else { Ok(()) };
        if self.copy && copied.is_ok() {
            done.push("Copied the image. Paste it into your post.".into());
        }
        if !done.is_empty() {
            done.push(
                "It shows scores and settings, no question or answer. Nothing is uploaded.".into(),
            );
            if !named && self.benchmark_name.is_none() {
                done.push(
                    "The name of your benchmark is left out. --benchmark-name show puts it in."
                        .into(),
                );
            }
        }
        for line in done {
            // Text that was asked for can go into a file or another program,
            // so nothing else stands beside it on standard output.
            if self.text {
                writeln!(std::io::stderr(), "{line}")?;
            } else {
                writeln!(out, "{line}")?;
            }
        }
        copied.map_err(|why| {
            let instead = if file.is_none() {
                ". Save it with --out FILE instead"
            } else {
                ""
            };
            format!("{why}{instead}").into()
        })
    }
}

/// Windows and macOS keep what was copied.
#[cfg(not(target_os = "linux"))]
fn copy(picture: &Picture) -> Result<()> {
    Ok(Clipboard::new()?.copy(picture)?)
}

/// On Linux a program has to stay for as long as somebody may paste what it
/// copied. This one is about to end, so a second one in the background stays
/// until something else is copied, as wl-copy and xclip do.
#[cfg(target_os = "linux")]
fn copy(picture: &Picture) -> Result<()> {
    use std::io::{BufRead, BufReader};
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Stdio};
    let mut child = Command::new(std::env::current_exe()?)
        .arg("hold-picture")
        .args([picture.width.to_string(), picture.height.to_string()])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        // Ctrl+C and the end of this terminal are not meant for it.
        .process_group(0)
        .current_dir("/")
        .spawn()?;
    if let Some(mut input) = child.stdin.take() {
        // When it stops early, its answer says why.
        let _ = input.write_all(&picture.pixels);
    }
    let mut answer = String::new();
    if let Some(output) = child.stdout.take() {
        BufReader::new(output).read_line(&mut answer)?;
    }
    let answer = answer.trim();
    match answer.strip_prefix(READY).map(|ms| ms.trim().parse()) {
        Some(Ok(took)) => {
            // It copies a second time to stay. When this command ends, that
            // is over too, so it takes nothing back that is copied later.
            std::thread::sleep(Duration::from_millis(took) * 2);
            Ok(())
        }
        _ if answer.is_empty() => Err("the image could not be copied".into()),
        _ => Err(answer.into()),
    }
}

/// The background program says this, and how many milliseconds a copy takes.
#[cfg(target_os = "linux")]
const READY: &str = "ready";

/// The program in the background. Another one starts it, never a person.
#[derive(Args)]
pub struct Hold {
    width: usize,
    height: usize,
}

impl Hold {
    #[cfg(target_os = "linux")]
    pub fn run(self, out: &mut impl Write) -> Result<()> {
        use std::io::Read;
        const MOST: usize = 1 << 28;
        let pixels = self.width.checked_mul(self.height);
        let size = pixels.and_then(|n| n.checked_mul(4)).filter(|n| *n <= MOST);
        let size = size.ok_or("this is not a picture")?;
        let mut pixels = Vec::new();
        let input = std::io::stdin().lock();
        input.take(size as u64 + 1).read_to_end(&mut pixels)?;
        if pixels.len() != size {
            return Err("this is not a picture".into());
        }
        let picture = Picture {
            width: self.width,
            height: self.height,
            pixels,
        };
        let started = Instant::now();
        let copied = Clipboard::new().and_then(|mut clipboard| {
            clipboard.copy(&picture)?;
            Ok(clipboard)
        });
        let answer = match &copied {
            Ok(_) => format!("{READY} {}", started.elapsed().as_millis() + 1),
            Err(why) => why.to_string(),
        };
        writeln!(out, "{answer}")?;
        out.flush()?;
        let Ok(mut clipboard) = copied else {
            return Ok(());
        };
        std::thread::spawn(|| {
            let Ok(mut clipboard) = Clipboard::new() else {
                return;
            };
            while clipboard.alive() {
                std::thread::sleep(Duration::from_secs(20));
            }
            std::process::exit(0);
        });
        Ok(clipboard.hold(&picture)?)
    }

    #[cfg(not(target_os = "linux"))]
    pub fn run(self, _: &mut impl Write) -> Result<()> {
        Err("this system keeps a copied picture on its own".into())
    }
}
