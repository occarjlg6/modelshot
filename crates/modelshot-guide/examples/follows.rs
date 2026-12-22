//! Note that the translations of the manual say what the English says now.
//! Run it after every changed section is translated in all of them:
//! `cargo run -p modelshot-guide --example follows`
use std::path::Path;

fn main() -> std::io::Result<()> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/manual/follows.txt");
    let old = std::fs::read_to_string(&path).unwrap_or_default();
    let mut text = String::from(
        "# The English text that the translations of the manual follow, part by part.\n\
         # docs/TRANSLATION.md says when to write this file again.\n",
    );
    let mut changed = 0;
    for (address, sum) in modelshot_guide::fingerprints() {
        let line = format!("{address} {sum}\n");
        changed += usize::from(!old.contains(&line));
        text.push_str(&line);
    }
    std::fs::write(&path, text)?;
    println!("{changed} parts are new or have changed.");
    Ok(())
}
