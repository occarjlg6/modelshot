//! Finds every text of the application in its source code, for the test that
//! compares them with the translations and for the example that lists them.
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    /// The English text, or its form for more than one.
    pub english: String,
    /// The English form for exactly one, if the text has a count.
    pub one: Option<String>,
    /// The files and lines where it stands, or where a message comes from.
    pub places: Vec<String>,
}

/// Every text with its key, sorted by key.
pub fn texts() -> BTreeMap<String, Found> {
    let mut found = BTreeMap::new();
    for path in sources(|name| name != "modelshot-lang") {
        let place = path.strip_prefix(root()).unwrap().display().to_string();
        let code = fs::read_to_string(&path).unwrap();
        let tokens: TokenStream = code.parse().unwrap_or_else(|e| panic!("{place}: {e}"));
        read(tokens, &place, &mut found);
    }
    let mut from = "messages.txt";
    for line in include_str!("../../texts/messages.txt").lines() {
        match line.strip_prefix('#') {
            Some(comment) => from = comment.trim(),
            None if line.is_empty() => {}
            None => add(&mut found, line.into(), line.into(), None, from.into()),
        }
    }
    found
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The code of the crates with a name that is wanted, without its tests.
fn sources(wanted: impl Fn(&str) -> bool) -> Vec<PathBuf> {
    fn collect(folder: &Path, into: &mut Vec<PathBuf>) {
        let mut entries: Vec<_> = fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        entries.sort();
        for path in entries {
            if path.file_stem().is_some_and(|name| name == "tests") {
                continue;
            }
            if path.is_dir() {
                collect(&path, into);
            } else if path.extension().is_some_and(|e| e == "rs") {
                into.push(path);
            }
        }
    }
    let mut files = Vec::new();
    for entry in fs::read_dir(root().join("crates")).unwrap() {
        let entry = entry.unwrap();
        let source = entry.path().join("src");
        if source.is_dir() && wanted(&entry.file_name().to_string_lossy()) {
            collect(&source, &mut files);
        }
    }
    files.sort();
    files
}

fn add(
    found: &mut BTreeMap<String, Found>,
    key: String,
    english: String,
    one: Option<String>,
    place: String,
) {
    let text = found.entry(key.clone()).or_insert_with(|| Found {
        english,
        one: one.clone(),
        places: Vec::new(),
    });
    assert_eq!(
        text.one, one,
        "{place}: {key:?} stands elsewhere with another form for one, or without a count"
    );
    text.places.push(place);
}

fn read(tokens: TokenStream, place: &str, found: &mut BTreeMap<String, Found>) {
    let tokens: Vec<_> = tokens.into_iter().collect();
    let mut i = 0;
    while i < tokens.len() {
        // A module of tests inside a file.
        if let [TokenTree::Punct(sign), TokenTree::Group(attribute), ..] = &tokens[i..]
            && sign.as_char() == '#'
            && attribute.stream().to_string().replace(' ', "") == "cfg(test)"
        {
            let body = tokens[i..].iter().position(|t| {
                matches!(t, TokenTree::Group(g) if g.delimiter() == Delimiter::Brace)
                    || matches!(t, TokenTree::Punct(p) if p.as_char() == ';')
            });
            i += body.unwrap_or(1) + 1;
            continue;
        }
        if let [
            TokenTree::Ident(name),
            TokenTree::Punct(sign),
            TokenTree::Group(group),
            ..,
        ] = &tokens[i..]
            && sign.as_char() == '!'
        {
            let line = name.span().start().line;
            let inside: Vec<_> = group.stream().into_iter().collect();
            let place = || format!("{place}:{line}");
            match name.to_string().as_str() {
                "t" | "mark" => {
                    let text = literal(inside.first())
                        .unwrap_or_else(|| panic!("{}: the text has to be a literal", place()));
                    let sense = match inside.get(1..3) {
                        Some([TokenTree::Ident(r#as), TokenTree::Ident(sense)]) if r#as == "as" => {
                            format!("|{sense}")
                        }
                        _ => String::new(),
                    };
                    add(found, format!("{text}{sense}"), text, None, place());
                }
                "plural" => {
                    let comma =
                        |t: &TokenTree| matches!(t, TokenTree::Punct(p) if p.as_char() == ',');
                    let mut parts = inside.split(comma).skip(1);
                    let mut form = || {
                        literal(parts.next().and_then(<[_]>::first)).unwrap_or_else(|| {
                            panic!("{}: both forms have to be literals", place())
                        })
                    };
                    let (one, other) = (form(), form());
                    add(found, other.clone(), other, Some(one), place());
                }
                _ => {}
            }
        }
        if let TokenTree::Group(group) = &tokens[i] {
            read(group.stream(), place, found);
        }
        i += 1;
    }
}

fn literal(token: Option<&TokenTree>) -> Option<String> {
    let text = match token? {
        TokenTree::Literal(literal) => literal.to_string(),
        // A macro passes its literals on in a group without signs.
        TokenTree::Group(g) if g.delimiter() == Delimiter::None => g.stream().to_string(),
        _ => return None,
    };
    Some(syn::parse_str::<syn::LitStr>(&text).ok()?.value())
}
