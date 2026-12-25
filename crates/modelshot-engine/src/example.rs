//! The offline example: 25 questions about the messages of an online shop, and
//! what a made-up model answers to them on a first run and on every recheck.
//! Both runs are graded and saved like those of a real model.
use crate::{Capture, Error, Permissions};
use modelshot_core::{
    bench::{Pack, Plan, Settings},
    study::{Model, Provider, Record},
};
use serde::Deserialize;
use std::{collections::BTreeMap, sync::LazyLock};

/// The simulated model of the example. Only the example starts with it, and a
/// recheck of the example goes on with it.
pub const MODEL: &str = "example";

const WEEK_MS: u64 = 7 * 24 * 60 * 60 * 1000;
const PACK: &str = include_str!("../../../examples/shop-inbox.modelshot-pack");
const REPLIES: &str = include_str!("../../../examples/shop-inbox-replies.json");

/// The replies that are not the reference word for word, by the ID of the
/// question: the wrong ones, and all JSON objects, laid out as models write them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Replies {
    first: BTreeMap<String, String>,
    recheck: BTreeMap<String, String>,
}

pub fn pack() -> Result<Pack, Error> {
    let pack: Pack = serde_json::from_str(PACK)?;
    pack.validate()?;
    Ok(pack)
}

/// Whether these are the questions of the example. The window asks in every
/// frame, so the digest is read once.
pub fn asks(settings: &Settings) -> bool {
    static DIGEST: LazyLock<Option<String>> = LazyLock::new(|| digest(&pack().ok()?));
    let asked = settings.pack.as_ref().and_then(digest);
    asked.is_some() && asked == *DIGEST
}

fn digest(pack: &Pack) -> Option<String> {
    pack.manifest.as_ref().map(|m| m.sha256.clone())
}

/// The replies of `Replies`, by the prompt. Another benchmark
/// has none of these prompts, so the model answers it correctly.
pub(crate) fn replies(recheck: bool) -> Result<BTreeMap<String, String>, Error> {
    let pack = pack()?;
    let all: Replies = serde_json::from_str(REPLIES)?;
    let mut replies = if recheck { all.recheck } else { all.first };
    let ids = pack.manifest.iter().flat_map(|m| &m.ids);
    let prompts = pack.families.iter().flat_map(|f| f.variants.first());
    Ok(ids
        .zip(prompts)
        .filter_map(|(id, question)| Some((question.prompt.clone(), replies.remove(id)?)))
        .collect())
}

/// The two snapshots of the example. The first one is dated a week before the
/// second, like the runs of somebody who checks a model from time to time.
pub fn pair() -> Result<(Record, Record), Error> {
    let settings = Settings {
        pack: Some(pack()?),
        ..Default::default()
    };
    let capture = |plan, parent_id| {
        Capture {
            model: Model::new(Provider::Mock, MODEL.into()),
            plan,
            parent_id,
            answers: None,
        }
        .run(Permissions::default(), |_, _, _| {})
    };
    let first = capture(Plan::new(settings, 0, 1)?, None)?;
    let before = first.run().created_ms.saturating_sub(WEEK_MS);
    let first = first.simulated_at(before)?;
    let again = capture(first.run().plan.recheck(0)?, Some(first.id().to_owned()))?;
    Ok((first, again))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::{Filter, Sign, View};
    use modelshot_core::analysis;

    #[test]
    fn the_example_has_losses_gains_and_scores_in_between() {
        let (a, b) = pair().unwrap();
        assert!(a.run().simulated && b.run().simulated);
        assert_eq!(a.run().model, b.run().model);
        assert_eq!(b.run().parent_id.as_deref(), Some(a.id()));
        let apart = b.run().created_ms - a.run().created_ms;
        assert!((WEEK_MS..WEEK_MS + 60_000).contains(&apart), "{apart}");
        assert!(asks(&a.run().plan.settings) && !asks(&Settings::default()));

        let cmp = analysis::compare(&a, &b, None, 0.05).unwrap();
        let all = cmp.groups.iter().find(|g| g.category.is_none()).unwrap();
        let percent = |score: Option<f64>| format!("{:.1}", score.unwrap() * 100.);
        // The home page of the website shows the same numbers.
        assert_eq!(
            (percent(all.before), percent(all.after)),
            ("91.7".into(), "73.4".into())
        );

        let view = View::new(Some(&a), &b);
        let count = |sign| view.rows.iter().filter(|row| row.sign == sign).count();
        assert_eq!((count(Sign::Lower), count(Sign::Higher)), (8, 2));
        assert_eq!((view.rows.len(), view.count(Filter::Changed)), (25, 10));
    }

    #[test]
    fn every_scripted_reply_belongs_to_a_question() {
        let all: Replies = serde_json::from_str(REPLIES).unwrap();
        let known = pack().unwrap();
        for (recheck, written) in [(false, &all.first), (true, &all.recheck)] {
            let used = replies(recheck).unwrap();
            assert_eq!(used.len(), written.len());
            // Otherwise the script would not need it.
            for question in known.families.iter().map(|f| &f.variants[0]) {
                assert_ne!(used.get(&question.prompt), Some(&question.reference));
            }
        }
    }

    #[test]
    fn the_example_repeats_exactly_and_a_recheck_answers_like_the_last_run() {
        let (a, b) = pair().unwrap();
        let (c, d) = pair().unwrap();
        assert_eq!(a.run().observations, c.run().observations);
        assert_eq!(b.run().observations, d.run().observations);
        let next = Capture {
            model: b.run().model.clone(),
            plan: b.run().plan.recheck(7).unwrap(),
            parent_id: Some(b.id().to_owned()),
            answers: None,
        }
        .run(Permissions::default(), |_, _, _| {})
        .unwrap();
        assert_eq!(next.run().observations, b.run().observations);
    }
}
