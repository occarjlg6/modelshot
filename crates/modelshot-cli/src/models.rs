//! The models a provider offers, asked only with the permission of a run.
use crate::{
    common::{Result, plain},
    key::{self, KeyFrom},
    options::{USUAL, model_id, no_key, provider},
};
use clap::Args;
use modelshot_core::study::{Model, Provider};
use modelshot_engine::{
    Error,
    display::counted,
    model_list::{self, Catalog, Listed, Trouble},
    names::{self, grouped},
    storage::{Home, Preferences},
    vault,
};
use std::io::{self, Write};

const WHAT_IS_SENT: &str = "\
A hosted provider gets your key and a request for its list. A server on this \
computer gets the request alone. No question of a benchmark is sent, and the \
request does not count toward --max-requests. The providers do not say whether \
it is free of charge.";

#[derive(Args)]
#[command(after_help = WHAT_IS_SENT)]
pub struct Models {
    /// ollama, compatible, openai, openrouter, anthropic or gemini (default: the saved one)
    #[arg(long, value_parser = provider)]
    provider: Option<Provider>,
    /// Where your local server listens, e.g. http://127.0.0.1:8080
    #[arg(long, value_name = "URL")]
    endpoint: Option<String>,
    /// Show only the models whose ID or name holds all of these words
    #[arg(long, value_name = "WORDS")]
    search: Option<String>,
    /// Say whether this exact ID is in the list. The exit code is 1 when it is not
    #[arg(long, value_name = "ID", conflicts_with = "search")]
    model: Option<String>,
    /// Print the list as JSON
    #[arg(long)]
    json: bool,
    /// Allow sending your key to a hosted provider. No question goes with it
    #[arg(long)]
    allow_remote: bool,
    /// Where to take the key of a hosted provider from
    #[arg(long, value_enum, default_value_t, value_name = "WHERE")]
    key_from: KeyFrom,
}

impl Models {
    pub fn run(mut self, out: &mut impl Write) -> Result<()> {
        if let Some(id) = &mut self.model {
            *id = model_id("--model", id)?.to_owned();
        }
        no_key("--endpoint", self.endpoint.as_deref().unwrap_or_default())?;
        no_key("--search", self.search.as_deref().unwrap_or_default())?;
        let home = Home::discover()?;
        let (provider, endpoint) = self.whom(&home.settings()?)?;
        if provider.remote() && !self.allow_remote {
            return Err(key::permission(provider).into());
        }
        // Standard output holds the list and nothing else.
        let notes = &mut io::stderr();
        let store = vault::system();
        let key = key::session(notes, &home, store.as_deref(), provider, self.key_from)?;
        writeln!(notes, "{}", asking(provider, endpoint.as_deref()))?;
        // Nothing has to be saved, so Ctrl+C simply ends the program.
        let answer = model_list::list(
            provider,
            endpoint.as_deref(),
            key.as_ref(),
            self.allow_remote,
            || false,
        );
        let catalog = answer.map_err(|e| failed(provider, endpoint.as_deref(), e))?;
        self.show(out, catalog)
    }

    /// The saved provider and its saved address, unless a command names others.
    fn whom(&self, prefs: &Preferences) -> Result<(Provider, Option<String>)> {
        let provider = self.provider.unwrap_or(prefs.provider);
        if !provider.remote() && !provider.local() {
            return Err(format!(
                "{} has no list of models. Choose a provider, such as --provider ollama",
                names::provider(provider)
            )
            .into());
        }
        if self.endpoint.is_some() && !provider.local() {
            return Err(
                "--endpoint is for ollama and compatible, the servers on this computer".into(),
            );
        }
        let mut model = Model::new(provider, "list".into());
        model.endpoint = match &self.endpoint {
            Some(address) => Some(address.clone()).filter(|address| address != USUAL),
            None if provider == prefs.provider => prefs.desktop_endpoint.clone(),
            None => None,
        };
        // Refused before anything says that this address is asked.
        model.validate()?;
        Ok((provider, model.endpoint))
    }

    fn show(&self, out: &mut impl Write, mut catalog: Catalog) -> Result<()> {
        let all = catalog.models.len();
        let (provider, complete) = (catalog.provider, catalog.complete);
        catalog.models.retain(|model| match &self.model {
            Some(id) => model.id == *id,
            None => model.matches(self.search.as_deref().unwrap_or_default()),
        });
        if self.json {
            writeln!(out, "{}", serde_json::to_string_pretty(&catalog)?)?;
        } else if self.model.is_none() {
            table(out, &catalog.models)?;
            writeln!(out, "{}", total(&catalog, all, self.search.is_some()))?;
        }
        let Some(id) = &self.model else {
            return Ok(());
        };
        let Some(model) = catalog.models.first() else {
            return Err(unlisted(provider, id, complete).into());
        };
        if !self.json {
            one(out, provider, model)?;
        }
        Ok(())
    }
}

fn asking(provider: Provider, endpoint: Option<&str>) -> String {
    let who = model_list::who(provider);
    if provider.remote() {
        format!("Asking {who} for its models. It gets your key and no question.")
    } else {
        let at = endpoint.unwrap_or(names::usual_address(provider));
        format!("Asking {who} at {at} for its models. No question is sent.")
    }
}

fn failed(provider: Provider, endpoint: Option<&str>, error: Error) -> Box<dyn std::error::Error> {
    let Error::ModelList(trouble) = error else {
        return error.into();
    };
    let text = trouble.explained(provider, endpoint);
    if trouble == Trouble::Unreachable && provider.local() {
        return format!("{} with --endpoint", text.trim_end_matches('.')).into();
    }
    text.into()
}

/// The exact ID goes first, alone, so that it can be copied.
fn table(out: &mut impl Write, models: &[Listed]) -> Result<()> {
    // One very long ID does not push the others apart.
    const WIDEST: usize = 44;
    let ids = models.iter().map(|m| shown(&m.id).chars().count());
    let width = ids.filter(|n| *n <= WIDEST).max().unwrap_or_default();
    let mut rest = false;
    for model in models {
        if model.other && !rest {
            rest = true;
            writeln!(
                out,
                "Other uses, such as images, sound, embeddings or batches:"
            )?;
        }
        let line = format!("{:<width$}  {}", shown(&model.id), facts(model).join(" · "));
        writeln!(out, "{}", line.trim_end())?;
    }
    Ok(())
}

/// An ID as it can be pasted behind an option.
fn shown(id: &str) -> String {
    if id.contains(char::is_whitespace) {
        format!("{id:?}")
    } else {
        plain(id)
    }
}

/// What the provider says about a model. The end comes first, because it
/// matters more than a name or an age.
fn facts(model: &Listed) -> Vec<String> {
    let mut facts: Vec<String> = model.ending().into_iter().collect();
    facts.extend(model.name.as_deref().map(plain));
    facts.extend(model.released.as_ref().map(|day| format!("released {day}")));
    facts.extend(
        model
            .context
            .map(|tokens| format!("up to {} input tokens", grouped(tokens))),
    );
    facts
}

fn total(catalog: &Catalog, all: usize, searched: bool) -> String {
    let who = model_list::who(catalog.provider);
    let shown = catalog.models.len();
    match (searched, all, catalog.complete) {
        (_, 0, _) => {
            format!("The list of {who} is empty. You can still use a model by its exact ID.")
        }
        (true, _, true) => format!("Found {shown} of {} of {who}.", counted(all, "model")),
        (true, _, false) => format!(
            "Found {shown} of the first {} of {who}. The list is longer than Modelshot reads.",
            counted(all, "model")
        ),
        (false, _, true) => format!(
            "{} of {who}. This is the whole list.",
            counted(all, "model")
        ),
        (false, _, false) => format!(
            "The first {} of {who}. The list is longer than Modelshot reads, and you can still use any other model by its exact ID.",
            counted(all, "model")
        ),
    }
}

fn one(out: &mut impl Write, provider: Provider, model: &Listed) -> Result<()> {
    writeln!(
        out,
        "{} is in the list of {}.",
        shown(&model.id),
        model_list::who(provider)
    )?;
    let facts = facts(model);
    if !facts.is_empty() {
        writeln!(out, "{}", facts.join(" · "))?;
    }
    if model.ending().is_some() {
        writeln!(out, "Later rechecks may not find this model.")?;
    }
    Ok(())
}

fn unlisted(provider: Provider, id: &str, complete: bool) -> String {
    let who = model_list::who(provider);
    if complete {
        format!(
            "{id:?} is not in the list of {who}. Look for its exact ID with modelshot models --search"
        )
    } else {
        format!(
            "{id:?} is not among the first models of {who}. The list is longer than Modelshot reads, so it may still exist"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listed(id: &str) -> Listed {
        Listed {
            id: id.into(),
            name: None,
            released: None,
            retires: None,
            deprecated: false,
            context: None,
            other: false,
        }
    }

    #[test]
    fn every_fact_stands_behind_an_id_that_can_be_copied() {
        let models = [
            Listed {
                name: Some("Large".into()),
                released: Some("2026-09-21".into()),
                retires: Some("2027-03-01".into()),
                context: Some(200_000),
                ..listed("example-large")
            },
            listed("example"),
            Listed {
                other: true,
                deprecated: true,
                ..listed("example-image")
            },
        ];
        let mut out = Vec::new();
        table(&mut out, &models).unwrap();
        one(&mut out, Provider::Anthropic, &models[2]).unwrap();
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "\
example-large  Retires 2027-03-01 · Large · released 2026-09-21 · up to 200,000 input tokens
example
Other uses, such as images, sound, embeddings or batches:
example-image  Deprecated
example-image is in the list of Anthropic.
Deprecated
Later rechecks may not find this model.
"
        );
    }

    #[test]
    fn a_cut_list_never_says_that_a_model_does_not_exist() {
        let mut catalog = Catalog {
            provider: Provider::Openai,
            models: vec![listed("example")],
            complete: false,
        };
        assert!(total(&catalog, 5000, false).starts_with("The first 5000 models of OpenAI."));
        assert!(total(&catalog, 5000, true).starts_with("Found 1 of the first 5000"));
        assert!(unlisted(Provider::Openai, "x", false).contains("may still exist"));
        catalog.complete = true;
        assert!(total(&catalog, 1, false).starts_with("1 model of OpenAI."));
        assert!(!unlisted(Provider::Openai, "x", true).contains("may still exist"));
    }
}
