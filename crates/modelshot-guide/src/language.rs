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

pub const SPANISH: Language = Language {
    tag: "es",
    contents: "Índice",
    version: "Versión",
    of: "de",
    fillers: &[
        "a", "al", "algo", "como", "con", "cual", "cuando", "de", "del", "donde", "e", "el", "en",
        "es", "esa", "ese", "esta", "este", "esto", "hace", "hacer", "hago", "hay", "la", "las",
        "le", "lo", "los", "me", "mi", "mis", "no", "o", "para", "poner", "por", "porque", "puedo",
        "que", "quien", "se", "si", "sin", "son", "su", "sus", "te", "tu", "un", "una", "unas",
        "unos", "y", "ya",
    ],
};

pub const FRENCH: Language = Language {
    tag: "fr",
    contents: "Sommaire",
    version: "Version",
    of: "sur",
    fillers: &[
        "a", "ai", "au", "aux", "avec", "c", "ce", "ces", "cet", "cette", "comment", "d", "dans",
        "de", "des", "du", "elle", "en", "est", "et", "faire", "fait", "il", "ils", "j", "je", "l",
        "la", "le", "les", "leur", "m", "ma", "mes", "mettre", "mon", "n", "ne", "ou", "par",
        "pas", "peut", "peux", "pour", "pourquoi", "puis", "qu", "quand", "que", "quel", "quelle",
        "qui", "s", "sa", "se", "ses", "si", "son", "sont", "sur", "t", "un", "une", "vous", "y",
    ],
};

pub const GERMAN: Language = Language {
    tag: "de",
    contents: "Inhalt",
    version: "Version",
    of: "von",
    fillers: &[
        "aber", "als", "am", "an", "auf", "aus", "bei", "bin", "das", "dem", "den", "der", "des",
        "die", "ein", "eine", "einem", "einen", "einer", "es", "fur", "habe", "hat", "ich", "im",
        "in", "ist", "kann", "konnen", "man", "mein", "meine", "meinen", "mit", "nach", "nicht",
        "oder", "sich", "sie", "sind", "so", "soll", "um", "und", "vom", "von", "wann", "warum",
        "was", "welche", "welcher", "welches", "wenn", "wer", "wie", "wird", "wo", "zu", "zum",
        "zur",
    ],
};

pub const PORTUGUESE: Language = Language {
    tag: "pt-BR",
    contents: "Sumário",
    version: "Versão",
    of: "de",
    fillers: &[
        "a", "ao", "aos", "as", "com", "como", "da", "das", "de", "do", "dos", "e", "ela", "ele",
        "em", "essa", "esse", "esta", "este", "eu", "faco", "faz", "fazer", "isso", "isto", "la",
        "lhe", "mas", "me", "meu", "meus", "minha", "minhas", "na", "nas", "no", "nos", "o",
        "onde", "os", "ou", "para", "pela", "pelo", "por", "porque", "posso", "qual", "quando",
        "que", "quem", "sao", "se", "sem", "ser", "seu", "sua", "um", "uma", "voce",
    ],
};

pub const ITALIAN: Language = Language {
    tag: "it",
    contents: "Indice",
    version: "Versione",
    of: "di",
    fillers: &[
        "a", "ai", "al", "alla", "alle", "c", "che", "chi", "ci", "come", "con", "cosa", "cui",
        "d", "da", "dal", "dalla", "de", "dei", "del", "dell", "della", "delle", "di", "do",
        "dove", "e", "ed", "fa", "fare", "fra", "gli", "ha", "ho", "i", "il", "in", "io", "l",
        "la", "le", "lo", "ma", "mettere", "mi", "mia", "mie", "mio", "nel", "nell", "nella",
        "non", "o", "per", "perche", "posso", "qual", "quale", "quando", "questa", "questo", "se",
        "si", "sono", "su", "sul", "sulla", "un", "una", "uno",
    ],
};
