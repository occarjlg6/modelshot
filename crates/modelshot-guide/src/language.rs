//! What a manual says by itself, beside its text: a few words on the pages of
//! the PDF, and the words that a search leaves out.

/// The words of one language.
#[derive(Debug, PartialEq, Eq)]
pub struct Language {
    /// Its short name, such as `en`, for programs that read a page aloud.
    pub tag: &'static str,
    pub contents: &'static str,
    pub version: &'static str,
    /// Between two numbers of pages, as in "3 of 127".
    pub of: &'static str,
    /// Words that say nothing about what is sought, in small letters and
    /// without accents.
    pub fillers: &'static [&'static str],
}

pub const ENGLISH: Language = Language {
    tag: "en",
    contents: "Contents",
    version: "Version",
    of: "of",
    fillers: &[
        "a", "an", "and", "are", "at", "be", "can", "did", "do", "does", "for", "from", "get",
        "how", "i", "in", "is", "it", "its", "me", "my", "of", "on", "or", "put", "s", "should",
        "t", "the", "this", "to", "what", "when", "where", "which", "why", "with", "you", "your",
    ],
};
