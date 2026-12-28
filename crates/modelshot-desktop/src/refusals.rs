//! What a marketplace refuses, in the language of the reader. The server sends
//! a code that never changes, the parts of its sentence and the sentence in
//! English, which is what people see for a code that this version does not know.
use modelshot_engine::{Error, account::Refusal};
use modelshot_lang::{say, sentence, t};

pub fn told(error: &Error) -> String {
    match error {
        Error::Service(refusal) => refused(refusal),
        _ => sentence(&error.to_string()),
    }
}

fn refused(refusal: &Refusal) -> String {
    let part = |name: &str| refusal.parts.get(name).map_or("…", String::as_str);
    match refusal.code.as_str() {
        "banned" => t!("This account can no longer publish or rate here.").into(),
        "busy" => t!("Something changed at the same moment. Try again.").into(),
        "cancelled" => t!("The sign-in was cancelled on GitHub.").into(),
        "day-full" => t!(
            "You have published {most} versions in one day. Continue tomorrow.",
            most = part("most")
        ),
        "decided" => {
            t!("Someone has decided this already, or the file has changed. Look at the list again.")
                .into()
        }
        "entry-too-long" => {
            t!("Its description and first question are too long for the list. Shorten them.").into()
        }
        "expired" => t!("The code has expired. Start again.").into(),
        "failed" => t!("Something went wrong here. Try again later.").into(),
        "file-too-large" => t!(
            "This is larger than {most} KiB, the most accepted here.",
            most = part("most")
        ),
        "github" => t!("GitHub did not answer as it should. Try again in a moment.").into(),
        "invalid" => t!("This request is not valid.").into(),
        "moderators" => t!("Only moderators can do this.").into(),
        "name-taken" => t!(
            "The name {name} is taken. Choose another one.",
            name = part("name")
        ),
        "no-accounts" => t!("Accounts are not available here yet.").into(),
        "no-address" => t!("There is nothing at this address.").into(),
        "no-reason" => t!("Choose what is wrong.").into(),
        "no-room" => t!(
            "Your question sets take up the {most} MB that an account has. Withdraw an old version first.",
            most = part("most")
        ),
        "no-stars" => t!("Choose from 1 to 5 stars.").into(),
        "not-found" => t!("This question set is not published here, or it was removed.").into(),
        "not-yours" => t!("You have not published this version.").into(),
        "own" => t!("You cannot rate your own question set.").into(),
        "queue-full" => t!(
            "You have {most} question sets that wait for approval. Wait for an answer first.",
            most = part("most")
        ),
        "reported" => t!(
            "It is already reported, and a moderator will look at it. You do not need to do more."
        )
        .into(),
        "same-questions" => {
            t!("The same questions are already published under another name.").into()
        }
        "signed-out" => t!("Sign in again.").into(),
        "terms" => t!("The terms have changed. Read and accept them, then publish again.").into(),
        "text-too-long" => t!("Write at most {most} characters.", most = part("most")),
        "text-too-short" => t!("Write at least {least} characters.", least = part("least")),
        "title-taken" => t!("Another question set already has this title. Choose another one.").into(),
        "too-many" => t!("Too many requests. Try again in a minute.").into(),
        "too-many-lines" => t!("Write at most {most} lines.", most = part("most")),
        "too-new" => t!(
            "Your GitHub account must be at least {days} days old to rate.",
            days = part("days")
        ),
        "unfit" => t!(
            "This question set cannot be published: {reason}.",
            // A sentence of its own, inside of another one.
            reason = say(part("reason")).trim_end_matches('.')
        ),
        "unseen" => t!("The text contains characters that cannot be shown.").into(),
        "version-used" => t!(
            "You have already sent {name} {version}. Give it a higher version, such as 1.1 after 1.",
            name = part("name"),
            version = part("version")
        ),
        "withdrawn" => t!("This version was withdrawn.").into(),
        // These never come from the server.
        "changed" => t!("Its publisher has changed the file. Refresh the list.").into(),
        "stopped" => t!("It stopped. Try again.").into(),
        "unanswered" => t!(
            "The answer did not arrive, so this may have been done. Look at your account before you try again."
        )
        .into(),
        "unanswered-again" => t!(
            "The answer did not arrive, so this may have been done. Trying again does no harm."
        )
        .into(),
        "unanswered-delete" => t!(
            "The answer did not arrive, so your account may be deleted already. Look at it before you try again. If your session has ended, the account is gone, and signing in would make a new one."
        )
        .into(),
        _ => sentence(&refusal.text),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    /// Every code of the server, with its sentence. `npm run refusals` in
    /// modelshot-marketplace writes it.
    const TABLE: &str = include_str!("tests/refusals.json");

    #[test]
    fn every_refusal_of_the_server_has_a_sentence_here() {
        let table: BTreeMap<String, String> = serde_json::from_str(TABLE).unwrap();
        for (code, text) in &table {
            let names = text.split('{').skip(1).filter_map(|t| t.split_once('}'));
            let parts: BTreeMap<_, _> = names
                .map(|(name, _)| (name.to_owned(), format!("<{name}>")))
                .collect();
            // The server speaks of benchmarks, as its files do.
            let ours = text.replace("benchmark", "question set");
            let expected = parts.iter().fold(ours, |text, (name, value)| {
                text.replace(&format!("{{{name}}}"), value)
            });
            let refusal = Refusal {
                code: code.clone(),
                text: "Only the server knows this one".into(),
                parts,
            };
            assert_eq!(told(&Error::Service(refusal)), expected, "{code}");
        }
        let unknown = Refusal {
            code: "from-a-newer-server".into(),
            text: "Wait for the full moon".into(),
            parts: BTreeMap::new(),
        };
        assert_eq!(told(&Error::Service(unknown)), "Wait for the full moon.");
    }
}
