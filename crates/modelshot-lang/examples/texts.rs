//! Lists the texts of the application for whoever translates them.
//!
//! `cargo run -p modelshot-lang --example texts` sorts the files in `texts/`,
//! removes what the application no longer says and prints what each language
//! lacks, with the place of each text in the code.
#[path = "../tests/source/mod.rs"]
mod source;

use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, path::Path};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let texts = source::texts();
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("texts");
    let mut missing = BTreeMap::new();
    for language in ["es", "fr", "de", "pt", "it"] {
        let path = folder.join(language).with_extension("json");
        let mut entries: BTreeMap<String, Value> = serde_json::from_slice(&fs::read(&path)?)?;
        entries.retain(|key, _| texts.contains_key(key));
        fs::write(&path, serde_json::to_string_pretty(&entries)? + "\n")?;
        for (key, found) in texts.iter().filter(|(key, _)| !entries.contains_key(*key)) {
            let entry = missing.entry(key).or_insert_with(
                || json!({ "one": found.one, "places": found.places, "languages": [] }),
            );
            if let Some(Value::Array(languages)) = entry.get_mut("languages") {
                languages.push(language.into());
            }
        }
    }
    println!("{}", serde_json::to_string_pretty(&missing)?);
    Ok(())
}
