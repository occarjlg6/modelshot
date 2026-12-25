//! What a question asks to count or to measure, as minutes in "How many minutes
//! does it take?". The answer to it is right with this unit and without it.
use super::{
    amount::{Amount, amount, power},
    asked::OF,
    same::fold,
    states::small,
    trim::{ARTICLES, Around, Core},
    units::{
        EACH, alike, begins, behind, currency, letter, plain, rivals, sign, spatial, spelled,
        unsure, usual,
    },
    when::{Moment, asking},
    words::{BE, FILLERS, HAVE, REMAINS},
};

/// Words after which a question names what it counts.
const COUNTS: [&str; 22] = [
    "how many",
    "number of",
    "amount of",
    "cuántos",
    "cuántas",
    "cuantos",
    "cuantas",
    "número de",
    "cantidad de",
    "combien de",
    "combien d",
    "nombre de",
    "quantité de",
    "wie viele",
    "wieviele",
    "anzahl der",
    "quantos",
    "quantas",
    "quantidade de",
    "quanti",
    "quante",
    "numero di",
];

/// The same if a unit follows. "Wie viel kostet es?" counts nothing.
const AMOUNTS: [&str; 5] = ["wie viel", "wieviel", "how much", "cuánto", "quanto"];

/// Words of the first table that also stand before what nobody counts, as in "the
/// amount of water".
const MASS: [&str; 6] = [
    "amount of",
    "cantidad de",
    "combien de",
    "combien d",
    "quantité de",
    "quantidade de",
];

/// Plurals without their usual ending, which are counted after these words.
const PLURALS: [&str; 12] = [
    "people", "children", "men", "women", "fish", "sheep", "mice", "geese", "teeth", "cattle",
    "gente", "monde",
];

/// Money and time, whose units a question seldom names.
const MONEY: [&str; 9] = [
    "money", "cash", "dinero", "argent", "geld", "dinheiro", "denaro", "soldi", "contanti",
];
const TIME: [&str; 6] = ["time", "tiempo", "temps", "zeit", "tempo", "duration"];

/// Starts of the words of a question about a price, without accents.
const PRICES: [&str; 32] = [
    "cost",
    "price",
    "pay",
    "paie",
    "paid",
    "earn",
    "spend",
    "spent",
    "revenue",
    "profit",
    "salar",
    "wage",
    "cuesta",
    "cuestan",
    "precio",
    "paga",
    "gasta",
    "cout",
    "prix",
    "depens",
    "gagn",
    "kost",
    "preis",
    "bezahl",
    "verdien",
    "teuer",
    "expensive",
    "worth",
    "custa",
    "preco",
    "prezzo",
    "guadagn",
];

/// Words of a sentence that tells how to answer, as in "Give the distance in
/// km", without accents. "Gold is sold in bars" has none.
const TELLS: [&str; 14] = [
    "give", "use", "state", "da", "dame", "usa", "usar", "usando", "gib", "geben", "dê", "dai",
    "dare", "ache",
];

/// Those among the next ones that also stand in a story, as in "They need to know
/// how many gallons fit".
const NEEDS: [&str; 14] = [
    "should", "must", "shall", "work", "want", "need", "debe", "quier", "necesit", "doi", "soll",
    "muss", "deve", "unit",
];

/// Starts of more of them.
const TELL: [&str; 60] = [
    "answer",
    "respon",
    "reply",
    "express",
    "write",
    "report",
    "round",
    "convert",
    "provide",
    "result",
    "solution",
    "should",
    "must",
    "shall",
    "unit",
    "please",
    "work",
    "want",
    "need",
    "respuesta",
    "contesta",
    "expres",
    "escrib",
    "redonde",
    "indic",
    "convier",
    "debe",
    "solucion",
    "quier",
    "necesit",
    "repon",
    "donne",
    "exprim",
    "ecri",
    "arrond",
    "indiqu",
    "utilis",
    "doi",
    "antwort",
    "angabe",
    "angeb",
    "schreib",
    "rund",
    "nenn",
    "ergebnis",
    "verwend",
    "soll",
    "muss",
    "einheit",
    "umrechn",
    "rechne",
    "escrev",
    "arredond",
    "deve",
    "rispo",
    "esprim",
    "scriv",
    "arroton",
    "risult",
    "respost",
];

/// The same for one that asks for a value without a question mark.
const FINDS: [&str; 13] = [
    "calcul", "find", "comput", "determin", "work", "estim", "encuentr", "halla", "trouv",
    "berechn", "bestimm", "encontr", "trova",
];

/// Words between "how much" and the verb of a question about a price, as in "How
/// much will it cost?".
const PRICED: [&str; 40] = [
    "does", "do", "did", "will", "would", "is", "are", "was", "were", "should", "must", "can",
    "could", "has", "have", "it", "he", "she", "they", "in", "le", "les", "se", "va", "a", "debe",
    "tiene", "que", "deve", "vai", "ha", "il", "elle", "doit", "wird", "muss", "soll", "es", "er",
    "sie",
];

/// Words after which another verb or its object follows, as in "How much can she buy
/// for the same cost?".
const LINKS: [&str; 71] = [
    "to",
    "for",
    "in",
    "than",
    "that",
    "which",
    "who",
    "whose",
    "with",
    "without",
    "by",
    "on",
    "at",
    "from",
    "if",
    "when",
    "while",
    "before",
    "after",
    "until",
    "because",
    "since",
    "so",
    "where",
    "por",
    "para",
    "con",
    "sin",
    "que",
    "si",
    "en",
    "cuando",
    "antes",
    "pour",
    "avec",
    "sans",
    "qui",
    "dans",
    "quand",
    "avant",
    "après",
    "für",
    "um",
    "zu",
    "als",
    "mit",
    "ohne",
    "wenn",
    "bevor",
    "nachdem",
    "dass",
    "com",
    "sem",
    "em",
    "quando",
    "per",
    "che",
    "senza",
    "se",
    "prima",
    "dopo",
    "da",
    "once",
    "what",
    "how",
    "despite",
    "regardless",
    "during",
    "through",
    "over",
    "between",
];

/// Starts of verbs after which "to" leads to the verb of the question, as in "How
/// much does he need to pay?".
const NEEDED: [&str; 7] = ["have", "has", "had", "need", "going", "able", "expect"];

/// Verbs of a question about a price, as in "How much does John pay?".
const PAYS: [&str; 4] = ["pay", "cost", "spend", "earn"];

/// Their forms after "is" or "has".
const PAID: [&str; 4] = ["paid", "spent", "earned", "worth"];

/// Starts of verbs that also stand with time, as in "How much does he spend at the
/// gym?".
const SPENDS: [&str; 2] = ["spend", "spent"];

/// Names of a price, without accents.
const COSTS: [&str; 33] = [
    "price",
    "prices",
    "cost",
    "costs",
    "profit",
    "profits",
    "revenue",
    "salary",
    "wage",
    "wages",
    "earnings",
    "expense",
    "expenses",
    "spending",
    "precio",
    "coste",
    "costo",
    "salario",
    "prix",
    "cout",
    "depense",
    "salaire",
    "preis",
    "kosten",
    "preco",
    "custo",
    "prezzo",
    "guadagno",
    "ganancia",
    "beneficio",
    "lucro",
    "profitto",
    "gewinn",
];

/// Verbs of the other languages, which stand right after "how much". Their adjectives
/// follow the noun, as in "el paquete más costoso".
const KOSTET: [&str; 48] = [
    "cuesta",
    "cuestan",
    "costar",
    "costara",
    "costaria",
    "costo",
    "paga",
    "pagan",
    "pagar",
    "pagara",
    "pago",
    "gasta",
    "gastan",
    "gastar",
    "gastara",
    "gasto",
    "coute",
    "coutent",
    "coutera",
    "couter",
    "paie",
    "paient",
    "paye",
    "payer",
    "paiera",
    "depense",
    "depensent",
    "depenser",
    "gagne",
    "gagnent",
    "gagner",
    "kostet",
    "kosten",
    "bezahlt",
    "bezahlen",
    "verdient",
    "verdienen",
    "custa",
    "custam",
    "custar",
    "custara",
    "costa",
    "costano",
    "costare",
    "costera",
    "pagano",
    "pagare",
    "guadagna",
];

/// Words that they can follow, as in "How much was he paid?".
const HAS: [&str; 7] = ["is", "are", "was", "were", "has", "have", "had"];

/// Words after a price that are no nouns.
const AFTER: [&str; 15] = [
    "across",
    "each",
    "every",
    "now",
    "then",
    "altogether",
    "together",
    "this",
    "him",
    "them",
    "left",
    "be",
    "today",
    "during",
    "after",
];

/// Words between "how much" and the rest of such a question.
const MORE: [&str; 12] = [
    "more",
    "less",
    "extra",
    "additional",
    "total",
    "más",
    "menos",
    "mais",
    "mehr",
    "weniger",
    "più",
    "meno",
];

/// Words before the name of a price, as in "What was the original price?".
const KINDS: [&str; 38] = [
    "amount",
    "sum",
    "new",
    "original",
    "final",
    "average",
    "combined",
    "overall",
    "regular",
    "normal",
    "current",
    "initial",
    "remaining",
    "hourly",
    "daily",
    "weekly",
    "monthly",
    "yearly",
    "annual",
    "net",
    "gross",
    "actual",
    "minimum",
    "maximum",
    "lowest",
    "highest",
    "sale",
    "selling",
    "retail",
    "unit",
    "ticket",
    "su",
    "sus",
    "son",
    "seu",
    "sua",
    "suo",
    "sein",
];

/// Words before the name of what a question asks for, as in "What is the price?".
const WHAT: [&str; 11] = [
    "what is",
    "what was",
    "what are",
    "cuál es",
    "cual es",
    "cuál era",
    "quel est",
    "was ist",
    "qual é",
    "qual è",
    "qual era",
];

/// Words that begin a condition, as in "If the number of juniors is 40, how much
/// does the company pay?".
const IF: [&str; 14] = [
    "if", "when", "given", "since", "suppose", "assuming", "si", "se", "cuando", "quand", "quando",
    "wenn", "falls", "lorsque",
];
/// Those that mean nothing else inside a sentence, as "se" does in "cuánto se paga".
const INNER: [&str; 9] = [
    "if", "when", "given", "assuming", "cuando", "quand", "quando", "wenn", "falls",
];
const AND: [&str; 6] = ["and", "y", "et", "und", "e", "ed"];

/// Words before the unit of the answer, as in "in euros" and "to grams".
const BEFORE: [&str; 13] = [
    "in", "into", "to", "as", "en", "a", "em", "para", "como", "auf", "zu", "als", "come",
];

/// Words that can stand between these words and the unit, as in "how many whole
/// minutes".
const SIZES: [&str; 26] = [
    "more",
    "fewer",
    "less",
    "extra",
    "additional",
    "other",
    "whole",
    "full",
    "total",
    "different",
    "us",
    "the",
    "los",
    "las",
    "otros",
    "otras",
    "más",
    "ganze",
    "ganzen",
    "volle",
    "vollen",
    "weitere",
    "mehr",
    "mais",
    "altri",
    "altre",
];

/// Words that end the name of what is counted, as in "how many cents per euro".
pub(super) const STOPS: [&str; 74] = [
    "in", "of", "per", "to", "from", "for", "with", "on", "at", "by", "a", "an", "the", "and",
    "or", "than", "if", "when", "that", "which", "who", "en", "de", "por", "al", "para", "con",
    "y", "o", "que", "si", "el", "la", "los", "las", "un", "una", "d", "par", "à", "au", "pour",
    "avec", "et", "ou", "qui", "le", "les", "une", "des", "du", "von", "pro", "mit", "auf", "und",
    "oder", "der", "die", "das", "ein", "eine", "im", "em", "com", "e", "os", "as", "um", "uma",
    "di", "il", "che", "nel",
];

/// Words that belong to no unit. They can stand beside one and change nothing.
const SMALL: [&str; 32] = [
    "of", "the", "a", "an", "in", "on", "for", "de", "del", "la", "las", "los", "el", "en", "du",
    "des", "le", "les", "von", "der", "die", "das", "den", "im", "do", "da", "dos", "o", "os",
    "di", "della", "dei",
];

/// What stands before a noun in "Which of these boxes".
const THESE: [&str; 40] = [
    "the", "these", "those", "his", "her", "their", "los", "las", "estos", "estas", "esos", "esas",
    "ces", "les", "ses", "des", "den", "diesen", "dieser", "seinen", "os", "as", "estes", "essas",
    "esses", "i", "gli", "le", "questi", "queste", "quei", "all", "my", "our", "your", "its",
    "sus", "mis", "suas", "seus",
];

/// The same at the end of an answer, as in "42 in total".
const ENDS: [&str; 24] = [
    "in total",
    "in all",
    "total",
    "altogether",
    "overall",
    "exactly",
    "left",
    "remaining",
    "old",
    "en total",
    "exactamente",
    "restantes",
    "au total",
    "en tout",
    "restants",
    "insgesamt",
    "genau",
    "übrig",
    "alt",
    "no total",
    "ao todo",
    "in totale",
    "in tutto",
    "esattamente",
];

/// Words that make another number of the one before them, beside those of
/// `power`. "4 dozen eggs" are not 4 eggs.
const MULTIPLES: [&str; 15] = [
    "off", "hundred", "hundreds", "dozen", "dozens", "k", "cientos", "docena", "docenas", "cents",
    "douzaine", "hundert", "dutzend", "dúzia", "dúzias",
];

/// Words for a factor, as in "How many times faster is it?" and 3x.
const TIMES_OF: [&str; 6] = ["times", "veces", "fois", "mal", "vezes", "volte"];

/// The parts of "6 litres per 100 km": what stands before the word, the last number and
/// the text after it.
fn per(text: &str) -> Option<(&str, &str, &str)> {
    let digit = |c: char| c.is_ascii_digit();
    let end = text.rfind(digit)? + 1;
    let size = |c: char| !digit(c) && !",.".contains(c);
    let start = text[..end].rfind(size).map(|at| at + 1)?;
    let before = text.get(..start)?.trim_end();
    let before = before.strip_suffix('/').or_else(|| {
        let (before, word) = before.rsplit_once(' ')?;
        EACH.contains(&word).then_some(before)
    });
    Some((before?.trim_end(), &text[start..end], text[end..].trim()))
}

/// Words for the form of a number that a question asks for, without accents.
const SHAPES: [&str; 27] = [
    "fraction",
    "decimal",
    "mixed number",
    "scientific notation",
    "standard form",
    "fraccion",
    "numero mixto",
    "notacion cientifica",
    "nombre mixte",
    "notation scientifique",
    "bruch",
    "dezimal",
    "gemischte",
    "wissenschaftlich",
    "fracao",
    "numero misto",
    "notacao cientifica",
    "frazione",
    "notazione scientifica",
    "simplest form",
    "lowest terms",
    "simplif",
    "vereinfach",
    "roman numeral",
    "numeros romanos",
    "chiffres romains",
    "romische",
];

/// The same for a percentage.
const PERCENT: [&str; 10] = [
    "%",
    "percent",
    "per cent",
    "porcentaje",
    "por ciento",
    "pourcent",
    "prozent",
    "porcentagem",
    "por cento",
    "percentual",
];

/// Words of a question that asks for the solutions of an equation.
const SOLVES: [&str; 20] = [
    "solve",
    "solution",
    "equation",
    "roots",
    "zeros of",
    "resuelv",
    "soluci",
    "ecuacion",
    "raices",
    "resou",
    "racines",
    "lose ",
    "losung",
    "gleichung",
    "nullstelle",
    "resolv",
    "soluc",
    "equacao",
    "raizes",
    "equazion",
];

/// Names of units that are also other words, as in "mi hermana", "the second
/// number" and "real numbers".
const WORDS: [&str; 22] = [
    "mi", "mes", "real", "ton", "second", "tag", "cent", "ore", "pie", "pied", "piedi", "fuß",
    "yard", "bit", "unit", "unite", "s", "m", "l", "h", "g", "t",
];

/// Units of time. Only their plural names the unit of an answer, because "in
/// day 3" and "para año nuevo" name none.
const TIMES: [&str; 7] = ["s", "min", "h", "day", "week", "month", "year"];

/// Words of an English sentence, where "a kg" is one kilogram. In other
/// languages "a" can also be "to", as in "convierte 5 lb a kg".
const ENGLISH: [&str; 11] = [
    "the", "how", "what", "which", "is", "are", "of", "if", "and", "does", "with",
];

/// How many words can stand after a number and still be its unit, as in "42
/// boxes of red apples in total".
const UNIT: usize = 12;

/// How many of them can be its name, as in "metros por segundo al cuadrado".
const NAME: usize = 5;

/// Words that ask for an age.
const AGES: [&str; 7] = ["how old", "edad", "âge", "wie alt", "idade", "età", "age"];

/// Words of a question about an angle, whose degrees have no scale, unless it
/// has one of the last ones, too.
const ANGLES: [&str; 17] = [
    "angle",
    "ngul",
    "angol",
    "winkel",
    "dreieck",
    "circle",
    "circul",
    "cercle",
    "cerchio",
    "kreis",
    "rotat",
    "hour hand",
    "minute hand",
    "aguja",
    "aiguille",
    "zeiger",
    "lancett",
];
const HEAT: [&str; 5] = ["temperat", "thermo", "termo", "termó", "termô"];

/// Words that ask for one of several things. The Portuguese "que" and the
/// Italian "che" do so only at the start or after the words below.
const WHICH: [&str; 21] = [
    "which", "what", "qué", "cuál", "cuáles", "quel", "quelle", "quels", "quelles", "welche",
    "welcher", "welches", "welchen", "welchem", "qual", "quais", "quale", "quali", "que", "che",
    "cual",
];
const THAT: [&str; 10] = [
    "a", "em", "de", "in", "da", "di", "com", "con", "por", "per",
];

/// How many words after them can name the thing, as in "What is the second
/// longest river?".
const NAMES: usize = 8;

/// Things whose number is a name.
const LABELS: [&str; 52] = [
    "version",
    "versions",
    "versao",
    "versione",
    "release",
    "build",
    "chapter",
    "capitulo",
    "chapitre",
    "kapitel",
    "capitolo",
    "section",
    "seccion",
    "abschnitt",
    "secao",
    "sezione",
    "paragraph",
    "paragrafo",
    "article",
    "articulo",
    "artikel",
    "articolo",
    "pin",
    "code",
    "codigo",
    "codice",
    "password",
    "contrasena",
    "passwort",
    "senha",
    "id",
    "serial",
    "phone",
    "telephone",
    "telefono",
    "telefone",
    "telefonnummer",
    "zip",
    "postal",
    "postleitzahl",
    "name",
    "nombre",
    "nome",
    "nom",
    "folder",
    "carpeta",
    "ordner",
    "file",
    "archivo",
    "fichier",
    "datei",
    "branch",
];

/// Words of a question whose answer has its own capital letters and apostrophes.
const CASES: [&str; 42] = [
    "genotyp",
    "genotip",
    "symbol",
    "simbol",
    "formula",
    "formel",
    "formule",
    "pascalcase",
    "camelcase",
    "pascal case",
    "camel case",
    "upper case",
    "uppercase",
    "lower case",
    "lowercase",
    "capital letter",
    "mayuscul",
    "minuscul",
    "majuscul",
    "maiuscol",
    "grossbuchstab",
    "großbuchstab",
    "kleinbuchstab",
    "spell",
    "schreibweise",
    "schreibt man",
    "orthograph",
    "way to write",
    "se escribe",
    "abbreviat",
    "abreviat",
    "abreviatura",
    "abkurzung",
    "abrege",
    "abbreviazion",
    "apostroph",
    "apostrofo",
    "capitaliz",
    "title case",
    "correct word",
    "correct plural",
    "correct the",
];

/// The same in a question with code.
const OPTIONS: [&str; 7] = [
    "option", "flag", "switch", "opcion", "opcao", "opzione", "command",
];

/// Words of a question for what a program gives, and for its code.
const GIVES: [&str; 28] = [
    "print",
    "output",
    "return",
    "evaluat",
    "result of",
    "imprime",
    "muestra",
    "devuelve",
    "salida",
    "resultado de",
    "affiche",
    "renvoie",
    "retourne",
    "sortie",
    "resultat de",
    "ausgabe",
    "ausgegeben",
    "gibt",
    "liefert",
    "ergebnis von",
    "exibe",
    "retorna",
    "saida",
    "stampa",
    "restituisce",
    "risultato di",
    "mostra",
    "display",
];
const CODE: [&str; 17] = [
    "command", "option", "function", "method", "keyword", "operator", "comando", "opcion",
    "funcion", "metodo", "commande", "fonction", "befehl", "funktion", "opcao", "funcao",
    "funzione",
];

/// What stands before them in a question that asks for one, as in "What is the command
/// that prints a file?" and not in "What does the command print?"
const NAMING: [&str; 21] = [
    "what ",
    "what is the ",
    "which ",
    "which is the ",
    "que ",
    "cual es el ",
    "cual es la ",
    "quelle ",
    "quelle est la ",
    "welcher ",
    "welche ",
    "wie heisst der ",
    "wie heisst die ",
    "qual ",
    "qual o ",
    "qual a ",
    "qual e o ",
    "qual e a ",
    "quale ",
    "qual e il ",
    "qual e la ",
];

/// Calls that print something in usual languages.
const PRINTS: [&str; 8] = [
    "print(",
    "println",
    "printf",
    "console.log",
    "system.out",
    "cout <<",
    "puts(",
    "puts \"",
];

#[derive(Clone, Copy, PartialEq)]
enum Token<'a> {
    Number,
    Word(&'a str),
    Sign(char),
}

impl<'a> Token<'a> {
    fn word(self) -> Option<&'a str> {
        match self {
            Self::Word(word) => Some(word),
            _ => None,
        }
    }
}

/// The length of a word or of the sign of a unit at the start of a text, such as
/// minutes, €, °c, r$ and m^2.
fn atom(text: &str) -> usize {
    let mut letters = text.chars();
    let next = |text: &str, sign: char| text.starts_with(sign);
    match letters.next() {
        Some(c) if "€$£¥₹¢%".contains(c) => c.len_utf8(),
        Some('°') => {
            let named = letters.next().is_some_and(|c| ['c', 'f'].contains(&c));
            let ends = !letters.next().is_some_and(char::is_alphabetic);
            '°'.len_utf8() + usize::from(named && ends)
        }
        Some(c) if c.is_alphabetic() => {
            let end = text.find(|c: char| !c.is_alphabetic());
            let (word, after) = text.split_at(end.unwrap_or(text.len()));
            let digit = |text: &str| text.starts_with(|c: char| c.is_ascii_digit());
            // "kilowatt-hours"
            let joined = after.strip_prefix('-').and_then(|next| {
                let size = next.find(|c: char| !c.is_alphabetic());
                let end = word.len() + 1 + size.unwrap_or(next.len());
                sign(&text[..end]).map(|_| end - word.len())
            });
            word.len()
                + match after.strip_prefix('^') {
                    Some(power) if digit(power) => 2,
                    _ if next(after, '$') && ["r", "us"].contains(&word) => 1,
                    _ if digit(after) && sign(&text[..=word.len()]).is_some() => 1,
                    _ => joined.unwrap_or(0),
                }
        }
        _ => 0,
    }
}

/// The numbers, words and signs of a text in small letters.
fn tokens(text: &str) -> Vec<Token<'_>> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        let digit = |c: char| c.is_ascii_digit();
        // "$.50"
        let before = text[..text.len() - rest.len()].chars().next_back();
        let bare = c == '.'
            && rest[1..].starts_with(digit)
            && before.is_none_or(|c| c == ' ' || currency(c.encode_utf8(&mut [0; 4])));
        let size = if digit(c) || bare {
            let after = usize::from(bare);
            let end = rest.char_indices().skip(after).find(|&(at, c)| {
                !digit(c) && !(".,'".contains(c) && rest[at + 1..].starts_with(digit))
            });
            end.map_or(rest.len(), |(at, _)| at)
        } else {
            let one = atom(rest);
            let other = rest[one..].strip_prefix('/').map_or(0, atom);
            one + if one > 0 && other > 0 { 1 + other } else { 0 }
        };
        let (part, after) = rest.split_at(size.max(c.len_utf8()));
        rest = after;
        match size {
            0 if c == ' ' => {}
            0 => found.push(Token::Sign(c)),
            _ if digit(c) || bare => found.push(Token::Number),
            _ => found.push(Token::Word(part)),
        }
    }
    found
}

/// Whether some words stand at a place of a text.
fn stands(tokens: &[Token], at: usize, words: &str) -> bool {
    let mut rest = tokens[at..].iter();
    words
        .split(' ')
        .all(|word| rest.next() == Some(&Token::Word(word)))
}

/// The unit at a place of a question.
struct Unit<'a> {
    sign: String,
    name: &'a str,
    /// Where the text goes on.
    end: usize,
    /// Whether a number stands beside it, as in "5 km" and "$5".
    numbered: bool,
}

impl Unit<'_> {
    /// The € of "9 € per hour".
    fn above(mut self) -> Self {
        let above = self.sign.find('/').unwrap_or(self.sign.len());
        self.sign.truncate(above);
        self
    }
}

/// How many words multiply what stands at a place, as in "millions of people",
/// with the ones that join them to it, and their power of ten.
fn multiplied(tokens: &[Token], at: usize) -> (usize, i64) {
    let word = |at: usize| tokens.get(at).and_then(|token| token.word());
    let powers = (at..tokens.len()).map_while(|at| power(word(at)?));
    let (words, sum) = powers.fold((0, 0), |(words, sum), power| (words + 1, sum + power));
    let links = |token: &Token| {
        matches!(
            token,
            Token::Sign('\'') | Token::Word("d" | "de" | "di" | "of")
        )
    };
    let after = tokens.iter().skip(at + words).take(2);
    let links = after.take_while(|token| links(token)).count();
    (if words == 0 { 0 } else { words + links }, sum)
}

/// The place of the number of a unit, as in "5 km" and "3 millones de euros".
fn numbered(tokens: &[Token], at: usize) -> Option<usize> {
    let before = (1..5).filter_map(|back| at.checked_sub(back));
    let mut fits = before.filter(|&from| {
        let words = at - from - 1;
        tokens[from] == Token::Number && (words == 0 || multiplied(tokens, from + 1).0 == words)
    });
    fits.next()
}

fn unit<'a>(tokens: &[Token<'a>], at: usize) -> Option<Unit<'a>> {
    let name = tokens.get(at)?.word().filter(|word| begins(word))?;
    let (sign, end) = (1..=NAME).rev().find_map(|size| {
        let part = tokens.get(at..at + size)?;
        part.last()?.word()?;
        let mut words = String::new();
        for token in part {
            match token {
                Token::Word(word) => words.extend([*word, " "]),
                // "à l'heure" loses its sign in answers, too.
                Token::Sign('\'') => drop(words.pop()),
                _ => return None,
            }
        }
        Some((sign(words.trim_end())?, at + size))
    })?;
    let number = |token: Option<&Token>| token == Some(&Token::Number);
    let before = |back: usize| at.checked_sub(back).and_then(|at| tokens.get(at));
    let joined = before(1) == Some(&Token::Sign('-')) && number(before(2));
    let after = currency(&sign) && number(tokens.get(end));
    Some(Unit {
        numbered: numbered(tokens, at).is_some() || joined || after,
        sign,
        name,
        end,
    })
}

/// What a sentence asks for.
#[derive(Default)]
struct Wanted {
    units: Vec<String>,
    things: Vec<String>,
    /// The words of the unit that it counts, as in "how many frames per second".
    named: Vec<String>,
    /// The word after this unit, as in "how many Mg atoms".
    next: Option<String>,
    /// Whether nobody counts it, as in "the amount of water". Then the answer
    /// has a unit that the question does not name.
    mass: bool,
}

/// What the answer to a question is, if its unit is only in the answer.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Money,
    Time,
}

impl Kind {
    /// The kind whose name is in a text.
    fn named(has: impl Fn(&str) -> bool) -> Option<Self> {
        let any = |list: &[&str]| list.iter().any(|word| has(word));
        let time = || any(&TIME).then_some(Self::Time);
        any(&MONEY).then_some(Self::Money).or_else(time)
    }

    /// What a sentence asks for, as in "How much money does he need?".
    fn of(tokens: &[Token]) -> Option<Self> {
        let mut words = tokens.iter().filter_map(|token| token.word());
        let price = words.any(|word| starts(word, &PRICES));
        let named = Self::named(|word| tokens.contains(&Token::Word(word)));
        named.or(price.then_some(Self::Money))
    }

    fn fits(self, sign: &str) -> bool {
        match self {
            Self::Money => currency(sign),
            Self::Time => TIMES.contains(&sign),
        }
    }
}

/// Whether a word begins with one of these, without its accents.
fn starts(word: &str, list: &[&str]) -> bool {
    let word = plain(word);
    list.iter().any(|start| word.starts_with(start))
}

/// Whether the things after "the amount of" are none that somebody counts.
fn uncounted(things: &[String]) -> bool {
    let mut names = things.iter().filter(|word| !SIZES.contains(&&***word));
    let plural = |word: &String| word.ends_with(['s', 'x']) || PLURALS.contains(&&**word);
    names.next().is_some_and(|first| {
        let known = MONEY.iter().chain(&TIME).any(|word| word == first);
        // "the amount of red apples"
        known || !plural(first) && !names.next().is_some_and(plural)
    })
}

/// What a sentence counts from some place on, as in "how many whole apples are
/// left".
fn counted(tokens: &[Token], at: usize) -> Wanted {
    let word = |at: usize| tokens.get(at).and_then(|token| token.word());
    // "how many a's" and "how many As"
    let letter = match tokens.get(at..at + 3) {
        Some([Token::Word(letter), Token::Sign('\''), Token::Word("s")]) => Some(*letter),
        _ => word(at).filter(|word| *word == "as").map(|_| "a"),
    };
    if let Some(letter) = letter {
        return Wanted {
            things: vec![format!("{letter}s")],
            ..Wanted::default()
        };
    }
    // "how many of the apples"
    let small = |at: &usize| word(*at).is_some_and(|word| SMALL.contains(&word));
    let at = at + (at..tokens.len()).take_while(small).count();
    // "how many millions of people"
    let mut at = at + multiplied(tokens, at).0;
    let mut wanted = Wanted::default();
    let mut sizes = true;
    while let Some(token) = tokens.get(at) {
        match (token, unit(tokens, at)) {
            (Token::Sign('\''), _) => {}
            (_, Some(unit)) if sizes && !unit.numbered => {
                let words = tokens[at..unit.end].iter().filter_map(|token| token.word());
                let next = word(unit.end).filter(|word| !STOPS.contains(word));
                return Wanted {
                    units: vec![unit.sign],
                    things: Vec::new(),
                    named: words.map(str::to_owned).collect(),
                    next: next.map(str::to_owned),
                    mass: false,
                };
            }
            (Token::Word(word), _) if !STOPS.contains(word) && wanted.things.len() < 4 => {
                sizes &= SIZES.contains(word);
                wanted.things.push((*word).to_owned());
                // "4 eggs" is no answer to "How many dozen eggs".
                if MULTIPLES.contains(word) {
                    break;
                }
            }
            _ => break,
        }
        at += 1;
    }
    wanted
}

/// Whether a sentence asks for a unit after a word such as "in" or "to". "2 € a
/// kilo" and "in second place" do not.
fn asks(tokens: &[Token], before: usize, unit: &Unit, english: bool) -> bool {
    let word = tokens[before].word();
    // "in Cent" is German, and "in ore" is Italian.
    if word == Some("in") && ["cent", "ore"].contains(&unit.name) {
        return true;
    }
    if WORDS.contains(&unit.name) && unit.name.len() > 1 {
        return false;
    }
    let short = unit.name.len() < 3 || ["min", "sec"].contains(&unit.name);
    let plural = unit.name.ends_with(['s', 'i']);
    match word {
        Some("a") => {
            let price = before.checked_sub(1).map(|at| tokens[at]);
            let price = price.is_some_and(|token| {
                token == Token::Number || token.word().and_then(sign).is_some_and(|s| currency(&s))
            });
            // "a kW", which has its name here, and not "a caloria".
            let symbol = unit.sign.starts_with(unit.name) && !usual(&unit.sign);
            let symbol = symbol || unit.name.starts_with('°');
            // Nothing stands before the "a" of "A kg costs 2 €".
            before > 0 && !english && !price && (short || plural || symbol)
        }
        _ if TIMES.contains(&&*unit.sign) => short || plural || unit.name.ends_with('n'),
        _ => true,
    }
}

/// The units that a sentence names for its answer, as in "in euros", "to grams",
/// "(km)" and "what percentage".
fn named(tokens: &[Token]) -> Vec<String> {
    let mut found = Vec::new();
    let known = |token: &Token| token.word().is_some_and(|word| ENGLISH.contains(&word));
    let english = tokens.iter().any(known);
    for at in 0..tokens.len() {
        let bracket = tokens[at] == Token::Sign('(');
        let before = tokens[at].word().is_some_and(|word| BEFORE.contains(&word));
        let mut next = at + 1;
        let size = |token: &Token| token.word().is_some_and(|word| SIZES.contains(&word));
        while before && tokens.get(next).is_some_and(size) {
            next += 1;
        }
        // "in millions of euros"
        next += multiplied(tokens, next).0;
        let number = |at: usize| tokens.get(at) == Some(&Token::Number);
        let named = unit(tokens, next).filter(|unit| {
            let closed = tokens.get(unit.end) == Some(&Token::Sign(')'));
            // "in week 3" and "apple(s)"
            let other = unit.numbered || number(unit.end);
            let asks = before && asks(tokens, at, unit, english);
            !other && (asks || bracket && closed && unit.name != "s")
        });
        found.extend(named.map(|unit| unit.sign));
        let share = unit(tokens, at).filter(|unit| unit.sign == "%" && !unit.numbered);
        found.extend(share.map(|unit| unit.sign));
    }
    found
}

/// Whether a sentence tells how to answer, as in "Give the distance in km".
fn tells(tokens: &[Token]) -> bool {
    let mut words = tokens.iter().filter_map(|token| token.word());
    words.any(|word| TELLS.contains(&word) || starts(word, &TELL)) || finds(tokens)
}

/// Whether a sentence says so to the reader. "They need to know how many gallons
/// fit" does not.
fn orders(tokens: &[Token]) -> bool {
    let mut words = tokens.iter().filter_map(|token| token.word());
    words.any(|word| TELLS.contains(&word) || starts(word, &TELL) && !starts(word, &NEEDS))
}

/// The place after "what is" if a text has it here, as in "What is the price?".
fn what(tokens: &[Token], at: usize) -> Option<usize> {
    let short = [Token::Word("what"), Token::Sign('\''), Token::Word("s")];
    let full = WHAT.iter().any(|words| stands(tokens, at, words));
    full.then_some(at + 2)
        .or_else(|| tokens[at..].starts_with(&short).then_some(at + 3))
}

/// Whether it asks for a value, as in "Calculate the price".
fn finds(tokens: &[Token]) -> bool {
    let mut words = tokens.iter().filter_map(|token| token.word());
    words.any(|word| starts(word, &FINDS))
}

/// Whether a word about money only describes the next one, as in "paid workers" and
/// "the price tag".
fn describes(tokens: &[Token], at: usize) -> bool {
    let word = |at: usize| tokens.get(at).and_then(|token| token.word());
    let lists: [&[&str]; 7] = [&STOPS, &PRICED, &THESE, &LINKS, &AFTER, &SIZES, &KINDS];
    let noun = |word: &str| !lists.iter().any(|list| list.contains(&word)) && !EACH.contains(&word);
    tokens.get(at + 1) == Some(&Token::Sign('-')) || word(at + 1).is_some_and(noun)
}

/// Whether the word at a place asks for a value, as in "Calculate" and "Work out".
/// "Work" alone does not.
fn seeks(tokens: &[Token], at: usize) -> bool {
    let work = |word: &str| word.starts_with("work") && !stands(tokens, at, "work out");
    let word = tokens[at].word();
    word.is_some_and(|word| starts(word, &FINDS) && !work(word))
}

/// Whether a sentence asks for a price, as in "How much will it cost?" and
/// "Calculate the total amount of money". "How much rice can she buy for the
/// money?" does not.
fn prices(tokens: &[Token]) -> bool {
    let word = |at: usize| tokens.get(at).and_then(|token| token.word());
    let is = |at: usize, list: &[&str]| word(at).is_some_and(|word| list.contains(&&*plain(word)));
    let after = |mut at: usize, lists: &[&[&str]]| {
        while word(at).is_some_and(|word| lists.iter().any(|list| list.contains(&word))) {
            at += 1;
        }
        at
    };
    let name = |at: usize| is(at, &MONEY) || is(at, &COSTS) && !describes(tokens, at);
    let much = |at: usize| {
        let words = AMOUNTS.iter().chain(&["combien"]);
        let words = words.filter(|words| stands(tokens, at, words));
        words.map(|words| words.split(' ').count()).max()
    };
    let asked = |at: usize| {
        let english = stands(tokens, at, "how much");
        // "How much more does it cost?"
        let at = after(at + much(at)?, &[&MORE]);
        let next = after(at, &[&PRICED]);
        if !english {
            return Some(is(next, &KOSTET) || name(next));
        }
        if next == at {
            return Some(name(at) || is(at, &["expensive"]) && !describes(tokens, at));
        }
        // "How much does the company pay?" has a name before its verb. "How much
        // does the tank that costs $5 hold?" has another verb.
        let own = |at: &usize| {
            let needs = || word(at - 1).is_some_and(|word| starts(word, &NEEDED));
            let link = |word: &str| LINKS.contains(&word) && !(word == "to" && needs());
            let word = |word: &str| !link(word) && !sign(word).is_some_and(|sign| currency(&sign));
            [Token::Sign('\''), Token::Number].contains(&tokens[*at])
                || tokens[*at].word().is_some_and(word)
        };
        // "How much did the man she paid carry?" and "How much was he paid?"
        let has = (at..next).any(|at| is(at, &HAS));
        let verb = |at: usize| {
            let before = word(at - 1).unwrap_or_default();
            // "each pay day"
            let named = THESE.contains(&before) || EACH.contains(&before);
            let verb = is(at, &PAYS) || has && is(at, &PAID);
            // "How much does he carry and earn?" asks for two things.
            let verb = verb && before != "and" && !(named && describes(tokens, at));
            verb || is(at, &COSTS) && !is(at, &PAYS) && name(at)
        };
        Some((next..tokens.len()).take_while(own).any(verb))
    };
    let found = |at: usize| {
        // "What is the total cost?"
        let next = if seeks(tokens, at) {
            Some(at + 1)
        } else {
            what(tokens, at)
        }?;
        Some(name(after(next, &[&SMALL, &SIZES, &THESE, &KINDS])))
    };
    // "How much does it hold and how much does it cost?" asks for both.
    let mut amounts = (0..tokens.len()).filter_map(asked).peekable();
    if amounts.peek().is_some() {
        return amounts.all(|price| price);
    }
    (0..tokens.len()).filter_map(found).any(|price| price)
}

/// A sentence without its conditions, as in "If the number of juniors is 40, how
/// much does the company pay?". They count what is given and not what is asked
/// for. "If he pays in euros" stays, since it names the unit of the price.
fn unconditional<'a>(tokens: &[Token<'a>]) -> Vec<Token<'a>> {
    let asks = |clause: &[Token]| {
        let much = |at: usize| AMOUNTS.iter().any(|words| stands(clause, at, words));
        (0..clause.len()).any(|at| seeks(clause, at) || much(at) || what(clause, at).is_some())
    };
    let begins = |clause: &[Token], list: &[&str]| {
        let first = clause.iter().find_map(|token| token.word());
        first.is_some_and(|word| list.contains(&word))
    };
    let drops =
        |clause: &[Token]| !asks(clause) && !named(clause).iter().any(|unit| currency(unit));
    let mut given = false;
    let mut kept: Vec<&[Token]> = Vec::new();
    for clause in tokens.split(|token| *token == Token::Sign(',')) {
        given = (begins(clause, &IF) || given && begins(clause, &AND)) && drops(clause);
        if given {
            continue;
        }
        // "How much will it cost if the number of days is 12?"
        let inner = |at: &usize| begins(&clause[*at..=*at], &INNER) && drops(&clause[*at..]);
        let end = (1..clause.len())
            .find(inner)
            .filter(|at| asks(&clause[..*at]));
        kept.push(&clause[..end.unwrap_or(clause.len())]);
    }
    kept.join(&Token::Sign(','))
}

/// Whether a sentence only says which unit something has, as "Gold is sold in
/// bars" does before "How much does it cost?". `after` begins with the sign at
/// its end.
fn mentions(tokens: &[Token], wanted: &Wanted, after: &[Token]) -> bool {
    let question = |token: &Token| *token == Token::Sign('?');
    // "(km)" and "what percentage" ask for it.
    let bracket = tokens.contains(&Token::Sign('('));
    let share = wanted.units.iter().any(|unit| unit == "%");
    let named = !wanted.units.is_empty() && wanted.named.is_empty();
    let states = !after.first().is_some_and(question) && !tells(tokens);
    named && states && !bracket && !share && (after.iter().any(question) || finds(after))
}

/// What a sentence asks for, if it says so.
fn wanted(tokens: &[Token]) -> Option<Wanted> {
    let counts = |at: usize| {
        let after = |words: &&&str| stands(tokens, at, words);
        let size = |words: &&str| at + words.split(' ').count();
        let count = COUNTS.iter().find(after);
        let count = count.map(|words| {
            let mut wanted = counted(tokens, size(words));
            let known = |word: &String| MONEY.contains(&&**word);
            wanted.mass = MASS.contains(words) && uncounted(&wanted.things)
                // "Quanti soldi ha?"
                || wanted.things.first().is_some_and(known);
            wanted
        });
        count.or_else(|| {
            let words = AMOUNTS.iter().find(after)?;
            Some(counted(tokens, size(words))).filter(|wanted| !wanted.units.is_empty())
        })
    };
    let mut found = (0..tokens.len()).rev().filter_map(counts);
    let last = found.next().unwrap_or_default();
    // "How many days does he need to save the amount of money?" asks for days.
    let other = last.mass.then(|| found.find(|other| !other.mass));
    let count = other.flatten().unwrap_or(last);
    if !count.units.is_empty() {
        return Some(count);
    }
    let units = named(tokens);
    let asks = !units.is_empty() || !count.things.is_empty();
    asks.then_some(Wanted { units, ..count })
}

/// The power of ten that a question names for its answer, as in "in millions of
/// euros" and "how many thousand steps".
fn powers(tokens: &[Token]) -> Option<i64> {
    const BEFORE: [&str; 14] = [
        "in", "into", "to", "en", "em", "many", "cuántos", "cuántas", "viele", "wieviele",
        "quantos", "quantas", "quanti", "quante",
    ];
    const COUNTS: [&str; 5] = ["number", "combien", "nombre", "número", "numero"];
    let word = |at: usize| tokens.get(at).and_then(|token| token.word());
    let asks = |at: &usize| {
        let back = |back: usize| at.checked_sub(back).and_then(word);
        let of = || back(1).is_some_and(|word| ["of", "de", "di"].contains(&word));
        let counts = || of() && back(2).is_some_and(|word| COUNTS.contains(&word));
        back(1).is_some_and(|word| BEFORE.contains(&word)) || counts()
    };
    let named = (0..tokens.len()).rev().filter(asks);
    named
        .map(|at| multiplied(tokens, at).1)
        .find(|power| *power > 0)
}

/// The words of a question that can name what it asks for, as box in "Which box
/// has the coin?" and ocean in "What is the largest ocean on Earth?".
fn nouns(asked: &[Token]) -> Vec<String> {
    let word = |at: usize| asked.get(at).and_then(|token| token.word());
    let which = |at: &usize| {
        let before = at.checked_sub(1).and_then(word);
        let that = || before.is_none_or(|before| THAT.contains(&before));
        word(*at).is_some_and(|word| match word {
            "que" | "che" => that(),
            _ => WHICH.contains(&word),
        })
    };
    let Some(at) = (0..asked.len()).find(which) else {
        return Vec::new();
    };
    // "Welche Python-Version"
    let after = asked[at + 1..]
        .iter()
        .filter(|token| **token != Token::Sign('-'));
    let words = after.map_while(|token| token.word());
    // "Which of the boxes" asks for a box, and "Which of Ana and Ben" for no Ana.
    let first: Vec<&str> = words.clone().take(2).collect();
    if matches!(first[..], [of, next] if OF.contains(&of) && !THESE.contains(&next)) {
        return Vec::new();
    }
    let words = words.skip_while(|word| SMALL.contains(word) || THESE.contains(word));
    // "What is the largest ocean on Earth?" and "In what country is the city of Lyon?"
    let words = words.skip_while(|word| BE.has(word) || ARTICLES.contains(word));
    let ends = |word: &str| {
        let lists = [&BE, &HAVE, &FILLERS].iter().any(|list| list.has(word));
        lists || small(word) || ["se", "si"].contains(&word)
    };
    let words =
        words.take_while(|word| !STOPS.contains(word) && !ARTICLES.contains(word) && !ends(word));
    words.take(NAMES).map(str::to_owned).collect()
}

/// The scale of a question that has only one, as in "It was 70 °F. How many
/// degrees is it now?".
fn degrees(tokens: &[Token]) -> Option<String> {
    let units = (0..tokens.len()).filter_map(|at| unit(tokens, at));
    let mut scales = units
        .map(|unit| unit.sign)
        .filter(|sign| ["°c", "°f"].contains(&&**sign));
    let first = scales.next()?;
    scales.all(|sign| sign == first).then_some(first)
}

/// The words after the numbers of a question, as apples in "There are 50 apples
/// and 8 are eaten."
fn numbers(tokens: &[Token]) -> Vec<String> {
    let after = (0..tokens.len()).filter(|&at| tokens[at] == Token::Number);
    let words = after.flat_map(|at| {
        let words = tokens[at + 1..].iter().map_while(|token| token.word());
        words
            .take_while(|word| !STOPS.contains(word) && !states(word))
            .take(3)
    });
    words.map(str::to_owned).collect()
}

/// Whether a word is a verb or stands for a noun, as in "How many are left?"
/// and "How many does she have?".
fn states(word: &str) -> bool {
    let lists = [&FILLERS, &HAVE, &BE, &REMAINS];
    lists.iter().any(|list| list.has(word))
}

/// The units of the amounts in a question.
fn used(tokens: &[Token]) -> Vec<String> {
    let units = (0..tokens.len()).filter_map(|at| unit(tokens, at));
    let units = units.filter(|unit| unit.numbered).map(Unit::above);
    units.map(|unit| unit.sign).collect()
}

/// The only one of these units, if a question asks for none. A percentage is of
/// something else, and an area has another unit than its sides.
fn only(used: &[String]) -> Option<String> {
    let signs = || used.iter().filter(|sign| *sign != "%");
    let one = |fits: &dyn Fn(&str) -> bool| {
        let signs = || signs().filter(|sign| fits(sign));
        // "£64" and "20 pounds" have the same unit.
        let first = signs().min_by_key(|sign| sign.len())?;
        signs().all(|sign| same(sign, first)).then(|| first.clone())
    };
    // A pound can also be a weight.
    let price = one(&|sign| sign.split('|').all(currency));
    price.or_else(|| {
        let any = signs().any(|sign| usual(sign));
        one(&|sign| !any || usual(sign)).filter(|sign| !spatial(sign))
    })
}

/// Whether a word compares two things, as in "5 kg more than Ben".
fn than(word: &str) -> bool {
    ["than", "als"].contains(&word)
}

/// Whether two units can be the same one, as in "-4 °C" and "7 degrees".
fn same(one: &str, other: &str) -> bool {
    let degrees = [one, other].iter().all(|sign| sign.starts_with('°'));
    alike(one, other) || degrees && (one == "°" || other == "°")
}

/// Whether a unit is another one or its square or cube, as in cm and cm^2.
fn related(own: &str, other: &str) -> bool {
    let base = |sign| str::split(sign, '^').next().unwrap_or_default();
    alike(own, other) || spatial(own) && base(own) == base(other)
}

/// Whether two words are the same one, also in the plural.
pub(super) fn like(one: &str, other: &str) -> bool {
    let same = one.chars().zip(other.chars()).take_while(|(a, b)| a == b);
    let (same, long) = (same.count(), one.chars().count().max(other.chars().count()));
    // "city" and "cities"
    let ends = |one: &str, other: &str| {
        let stem = one.strip_suffix("ies").filter(|stem| stem.len() > 1);
        stem.is_some() && other.strip_suffix('y') == stem
    };
    one == other || same >= 3 && same + 2 >= long || ends(one, other) || ends(other, one)
}

/// A unit without words that change nothing at its end, as in "minutes in
/// total".
pub(super) fn unended(text: &str) -> &str {
    let end = ENDS.iter().find_map(|end| {
        let before = text.strip_suffix(end)?;
        (before.is_empty() || before.ends_with(' ')).then(|| before.trim_end())
    });
    end.unwrap_or(text)
}

/// What a question says of its answer: which unit a number can have, and which
/// words can stand around any answer.
#[derive(Default)]
pub(super) struct Measure {
    /// The unit that it can have and leave out.
    unit: Option<String>,
    /// Whether the question asks for this unit, as in "in minutes". Then no
    /// other one is right.
    pub(super) strict: bool,
    /// What it counts, as apples in "How many apples are left?".
    things: Vec<String>,
    /// The words after its numbers, unless it measures something.
    numbers: Option<Vec<String>>,
    /// The words that can stand after them.
    words: Vec<String>,
    /// The names of the unit that it counts.
    named: Vec<String>,
    /// The units for each of which it asks, as kg in "What is the price per
    /// kilogram?".
    rates: Vec<String>,
    /// The units of its amounts.
    used: Vec<String>,
    /// Whether it asks for no unit and counts nothing. Then only the answer says
    /// which unit it has.
    open: bool,
    /// Whether it is open although it names a unit or a thing, as in "Gold is
    /// sold in bars. How much does it cost?" and "What is the amount of water?".
    /// Then nothing that it says may contradict the unit of an answer.
    careful: bool,
    /// The units that it only mentions.
    mentioned: Vec<String>,
    /// What it asks for then.
    kind: Option<Kind>,
    /// Whether it asks for an angle in degrees.
    angle: bool,
    /// Whether it asks for the output of a program, which has one form only.
    pub(super) exact: bool,
    /// Units whose letter means nothing here.
    unsure: Vec<&'static str>,
    /// The power of ten that it names, as 6 in "in millions".
    pub(super) power: Option<i64>,
    /// Whether it asks for something such as a version, whose number is a name. 3.1 is
    /// not 3.10 then.
    pub(super) label: bool,
    /// Whether capital letters count, as in the symbol of an element.
    pub(super) cased: bool,
    /// Whether it asks for an age, which nobody gives in months.
    age: bool,
    /// Whether it compares, as in "How much older is Ana than Ben?"
    than: bool,
    /// Whether it asks for a form of a number, as in "Give a fraction", speaks of
    /// percentages and asks for the solutions of an equation.
    shape: bool,
    pub(super) percent: bool,
    solves: bool,
    /// The question in its own letters.
    text: String,
    pub(super) moment: Moment,
    around: Around,
}

impl Measure {
    /// What a question asks for, from its clean text.
    pub(super) fn new(question: &str) -> Self {
        let text = spelled(question).to_lowercase();
        let tokens = tokens(&text);
        let end = |token: &Token| matches!(token, Token::Sign('.' | '?' | '!' | '\n'));
        // The last sentence that asks for something counts.
        let (mut asks, mut mass, mut mentioned) = (None, None, Vec::new());
        let mut last: Option<&[Token]> = None;
        // Whether that is a price, and what it speaks of besides.
        let (mut price, mut spends, mut aside) = (false, false, false);
        let mut from = tokens.len();
        for part in tokens.rsplit(end) {
            let to = from;
            from = (to - part.len()).saturating_sub(1);
            if tokens.get(to) == Some(&Token::Sign('?')) || finds(part) {
                if last.is_none() {
                    price = prices(&unconditional(part));
                    spends = part
                        .iter()
                        .filter_map(|t| t.word())
                        .any(|word| starts(word, &SPENDS));
                }
                last.get_or_insert(part);
            }
            let own = last.is_some_and(|last| std::ptr::eq(last, part));
            let Some(mut wanted) = wanted(part) else {
                continue;
            };
            let time = wanted.units.iter().any(|unit| TIMES.contains(&&**unit));
            if price && own && !(spends && time) {
                let Some(asked) = self::wanted(&unconditional(part)) else {
                    aside = true;
                    continue;
                };
                wanted = asked;
            }
            // "They need to know how many gallons fit. How much does it cost?"
            let money = wanted.units.iter().any(|unit| currency(unit));
            // "How many hours does he work? How much does he spend at the gym?"
            let time = || wanted.units.iter().any(|unit| TIMES.contains(&&**unit));
            let other = !wanted.mass && !money && !(spends && time());
            if price && !own && last.is_some() && other && !orders(part) {
                aside = true;
                mentioned.extend(wanted.units);
            } else if mentions(part, &wanted, &tokens[to..]) {
                mentioned.extend(wanted.units);
            } else if wanted.mass && wanted.units.is_empty() {
                mass.get_or_insert((part, wanted.things));
            } else if mass.is_none() || !wanted.units.is_empty() && tells(part) {
                asks = Some((part, wanted));
                break;
            }
        }
        let has = |words: &[&str]| words.iter().any(|word| text.contains(word));
        let small = question.to_lowercase();
        let folded = plain(&small);
        let code = question.contains('`');
        // "How many lines does it print?" asks for a number.
        let counts = asks
            .as_ref()
            .is_some_and(|(_, wanted)| !wanted.things.is_empty() || !wanted.named.is_empty());
        let counts = counts || mass.is_some();
        let gives = || {
            let asked = asking(&folded);
            let names =
                |(at, _): (usize, &str)| NAMING.iter().any(|start| asked[..at].ends_with(start));
            let named = CODE.iter().any(|word| asked.match_indices(word).any(names));
            code && GIVES.iter().any(|word| asked.contains(word)) && !named
        };
        let exact = !counts && (has(&PRINTS) || gives());
        let asks = asks.filter(|_| !exact);
        let strict = asks
            .as_ref()
            .is_some_and(|(_, wanted)| !wanted.units.is_empty());
        let open = asks.is_none() && !exact && !text.trim().is_empty();
        let careful = open && (aside || mass.is_some() || !mentioned.is_empty());
        let used = used(&tokens);
        // "How much flour is needed for 6 people?" counts no people.
        let much = |at: usize| AMOUNTS.iter().any(|words| stands(&tokens, at, words));
        let counts =
            !careful && used.iter().all(|unit| unit == "person") && !(0..tokens.len()).any(much);
        let numbers = counts.then(|| numbers(&tokens));
        let old = |at: usize| AGES.iter().any(|words| stands(&tokens, at, words));
        let age = (0..tokens.len()).any(old);
        // The last question, which can have instructions after it.
        let asked = tokens
            .iter()
            .rposition(|token| *token == Token::Sign('?'))
            .and_then(|at| tokens[..at].rsplit(end).next())
            .unwrap_or(&tokens);
        let kind = careful.then(|| match (&mass, last) {
            _ if price => Some(Kind::Money),
            (Some((part, _)), Some(own)) if own != *part => Kind::of(own),
            (Some((_, things)), _) => {
                Kind::named(|word| things.first().is_some_and(|first| first == word))
            }
            (None, own) => Kind::of(own.unwrap_or(asked)),
        });
        let kind = kind.flatten();
        let (part, mut wanted) = asks.unwrap_or_else(|| {
            let age = age.then(|| "year".to_owned());
            let fits = |sign: &String| kind.is_none_or(|kind| kind.fits(sign));
            let own = || only(&used).filter(fits);
            let first = mentioned
                .first()
                .filter(|first| fits(first) && mentioned.iter().all(|sign| sign == *first));
            let units = age.or_else(|| first.cloned()).or_else(own);
            (
                &tokens,
                Wanted {
                    units: units.into_iter().collect(),
                    things: mass.map(|(_, things)| things).unwrap_or_default(),
                    ..Wanted::default()
                },
            )
        });
        // "How many are left?" does not say what it counts.
        let mut names = wanted.things.iter();
        let first = names.find(|word| !SIZES.contains(&&***word));
        let unnamed = first.is_none_or(|word| states(word));
        if first.is_some() && unnamed {
            wanted.things.extend(numbers.iter().flatten().cloned());
        }
        let part = if unnamed { &tokens } else { part };
        let mut words: Vec<String> = part
            .iter()
            .filter_map(|token| token.word().map(str::to_owned))
            .collect();
        // To compare, "d'eau" loses its apostrophe.
        words.extend(part.windows(3).filter_map(|part| match part {
            [Token::Word(one), Token::Sign('\''), Token::Word(other)] => {
                Some(format!("{one}{other}"))
            }
            _ => None,
        }));
        words.sort_unstable();
        words.dedup();
        let mut units = wanted.units;
        units.dedup();
        if units == ["°"] {
            units.extend(degrees(&tokens));
            units.drain(..units.len() - 1);
        }
        let each = |at: usize| {
            let each = asked[at].word().is_some_and(|word| EACH.contains(&word));
            // "If it loses 2 litres per hour" asks for nothing.
            let given = |from: usize| unit(asked, from).is_some_and(|u| u.numbered && u.end >= at);
            let given = (at.saturating_sub(4)..at).any(given);
            // "all'ora"
            let next = at + 1 + usize::from(asked.get(at + 1) == Some(&Token::Sign('\'')));
            unit(asked, next).filter(|unit| each && !unit.numbered && !given)
        };
        let rates = (0..asked.len()).filter_map(each).map(|unit| unit.sign);
        let word = |at: usize, name: &str| {
            asked
                .get(at)
                .is_some_and(|token| token.word() == Some(name))
        };
        let yearly = (0..asked.len()).filter(|&at| word(at, "par") && word(at + 1, "an"));
        let rates = rates.chain(yearly.map(|_| "year".to_owned()));
        let mut things = wanted.things;
        things.extend(wanted.next);
        let moment = Moment::new(&small);
        let nouns = nouns(asked);
        let counts = strict || !things.is_empty() || moment.lasts;
        let label = nouns.iter().any(|noun| LABELS.contains(&&*plain(noun)));
        let cased = CASES.iter().any(|word| folded.contains(word))
            || code && OPTIONS.iter().any(|word| folded.contains(word));
        Self {
            unit: units.pop().filter(|_| units.is_empty()),
            strict,
            things,
            numbers,
            words,
            named: wanted.named,
            rates: rates.collect(),
            used,
            open,
            careful,
            mentioned,
            kind,
            angle: has(&ANGLES) && !has(&HEAT),
            exact,
            unsure: unsure(&text),
            power: powers(&tokens),
            label,
            cased,
            age,
            than: asked.iter().any(|token| token.word().is_some_and(than)),
            shape: SHAPES.iter().any(|word| folded.contains(word)),
            percent: PERCENT.iter().any(|word| folded.contains(word)),
            solves: SOLVES.iter().any(|word| folded.contains(word)),
            text: question.to_owned(),
            moment,
            around: Around::new(&small, nouns, counts),
        }
    }

    /// How the question writes a text itself, or `None` if it has it in one way only or
    /// not at all, as in "its or it's?" and "Is it Sie or sie?". The value tells whether
    /// the first letter counts, too.
    pub(super) fn spells(&self, reference: &str) -> Option<bool> {
        let edge = |c: char| !c.is_alphanumeric();
        let core = reference.trim_matches(edge);
        let wanted = fold(core);
        let plain = |text: &str| fold(text).replace(' ', "");
        if core.is_empty() || !plain(&self.text).contains(&plain(core)) {
            return None;
        }
        let mut from = 0;
        let words = self.text.split(char::is_whitespace).map(|word| {
            let at = from;
            from = at + word.len() + 1;
            at..at + word.len()
        });
        let words: Vec<_> = words.filter(|word| !word.is_empty()).collect();
        let size = core.split_whitespace().count();
        let parts = words
            .windows(size)
            .map(|words| self.text[words[0].start..words[size - 1].end].trim_matches(edge));
        let parts: Vec<&str> = parts.collect();
        let same = |part: &str| part == core;
        let first = |text: &str| {
            let mut letters = text.chars();
            letters.next().map(|c| (c, letters.as_str().to_owned()))
        };
        let (letter, rest) = first(core)?;
        let mut found = None;
        for (at, part) in parts.iter().enumerate() {
            if same(part) || fold(part) != wanted {
                continue;
            }
            // Any word can begin a sentence.
            let (other, after) = first(part)?;
            let near = |step: usize| {
                let before = at.checked_sub(step).and_then(|at| parts.get(at));
                before.is_some_and(|part| same(part))
                    || parts.get(at + step).is_some_and(|p| same(p))
            };
            let choice = near(size) || near(size + 1);
            match after == rest {
                true if choice => found = Some(true),
                false if parts.iter().any(|part| same(part)) => {
                    found = Some(found == Some(true) || other != letter);
                }
                _ => {}
            }
        }
        found
    }

    /// The sentence that asks.
    fn asking(&self) -> &str {
        let end = self.text.rfind('?').unwrap_or(self.text.trim_end().len());
        let before = self.text[..end].trim_end_matches(['.', '!', '?', ' ', '\n']);
        let starts = [". ", "? ", "! ", "\n", ": "].iter();
        let starts = starts.filter_map(|sign| Some(before.rfind(sign)? + sign.len()));
        &before[starts.max().unwrap_or(0)..]
    }

    /// Whether the form of a number counts, as in "Write 1500 in scientific notation". If it
    /// does because the question has the same number in another form, its decimals do, too.
    pub(super) fn shapes(&self, reference: &str) -> Option<bool> {
        // More numbers belong to no usual question.
        const MOST: usize = 60;
        let number = amount(reference)?;
        let wanted = fold(reference);
        let edge = |c: char| !c.is_alphanumeric() && !"-%√$€£".contains(c);
        let words: Vec<&str> = self.asking().split_whitespace().take(MOST).collect();
        let mut parts = (0..words.len()).flat_map(|at| {
            let sizes = 1..=3.min(words.len() - at);
            sizes
                .map(|size| words[at..at + size].join(" "))
                .collect::<Vec<_>>()
        });
        let other = parts.any(|part| {
            let part = part.trim_matches(edge);
            let digit = part.contains(|c: char| c.is_ascii_digit());
            let same = |part: &str| amount(part).is_some_and(|one| one.counts(&number));
            digit && fold(part) != wanted && same(part)
        });
        (other || self.shape).then_some(other)
    }

    /// Whether the question asks for the solutions of one equation, or whether a name is
    /// its unknown. The solutions of a system belong to several of them.
    pub(super) fn solves(&self, name: &str) -> bool {
        if name.is_empty() {
            let several = || {
                let unknowns = ('a'..='z').filter(|letter| self.solves(&letter.to_string()));
                self.text.matches('=').count() > 1 && unknowns.count() > 1
            };
            return self.solves && !several();
        }
        let near = |c: Option<char>| c.is_none_or(|c| !c.is_alphabetic());
        let text = &self.text;
        let mut places = text.match_indices(name);
        places.any(|(at, _)| {
            let (before, after) = (&text[..at], &text[at + name.len()..]);
            let next = after.trim_start().chars().next();
            let signs = |c: char| "=+-*/^²³<>≤≥".contains(c);
            near(before.chars().next_back())
                && near(after.chars().next())
                && (next.is_some_and(signs) || before.ends_with(|c: char| c.is_ascii_digit()))
        })
    }

    /// Whether it counts something, as in "How many boxes are there?"
    pub(super) fn counting(&self) -> bool {
        !self.things.is_empty() || !self.named.is_empty()
    }

    /// Whether the question has a word in small letters.
    pub(super) fn tells(&self, word: &str) -> bool {
        let mut words = self.text.split(|c: char| !c.is_alphanumeric());
        words.any(|own| own.to_lowercase() == word)
    }

    /// Whether the sentence that asks has a word.
    pub(super) fn has(&self, word: &str) -> bool {
        let mut words = self.asking().split(|c: char| !c.is_alphanumeric());
        words.any(|own| own.to_lowercase() == word)
    }

    /// An answer without the words that change nothing around it.
    pub(super) fn cores(&self, text: &str) -> Vec<Core> {
        match self.exact {
            true => Vec::new(),
            false => self.around.cores(text),
        }
    }

    /// Whether a unit is the one of the question. In the answer to "What is the
    /// price per kilogram?" $/kg is the $ that the question uses.
    fn asked(&self, sign: &str) -> bool {
        let unit = |sign: &str| {
            let scale = self.angle && ["°c", "°f"].contains(&sign);
            let unit = self.unit.as_ref();
            unit.is_some_and(|unit| same(unit, sign) && !(scale && unit == "°"))
        };
        let rate = |sign: &str| {
            let two = sign.split_once('/');
            two.is_some_and(|(above, below)| {
                unit(above) && self.rates.iter().any(|sign| alike(sign, below))
            })
        };
        unit(sign) || sign.split('|').any(rate)
    }

    /// Whether a word beside the unit of an answer changes nothing, as the last ones
    /// in "42 boxes of red apples".
    fn known(&self, word: &str) -> bool {
        // "3x" after "What is x?" is no 3.
        let single = word.chars().nth(1).is_none();
        let named = !single && self.words.iter().any(|name| like(name, word));
        let changes = MULTIPLES.contains(&word) || than(word) && !self.than;
        !changes && (named || SMALL.contains(&word))
    }

    /// What stands before an amount that the question has too, as in "6 litres per 100 km".
    pub(super) fn per<'a>(&self, text: &'a str) -> Option<&'a str> {
        let (before, size, unit) = per(text)?;
        let before = Some(before).filter(|text| text.contains(|c: char| c.is_ascii_digit()))?;
        let asking = self.asking();
        let ends = asking
            .match_indices(size)
            .map(|(at, _)| &asking[..at + size.len()]);
        let same = |to: &str| {
            let rest = asking[to.len()..].trim_start();
            let end = rest
                .find(|c: char| !c.is_alphanumeric())
                .unwrap_or(rest.len());
            let (own, unit) = (rest[..end].to_lowercase(), unit.to_lowercase());
            let signs = || behind(&own).zip(behind(&unit));
            let same = like(&own, &unit) || signs().is_some_and(|(one, other)| alike(&one, &other));
            same && per(to).is_some_and(|(_, own, _)| own == size)
        };
        ends.clone().any(same).then_some(before)
    }

    /// The words after a number without a size, as in "4 whole weeks".
    fn plain<'a, 'b>(&self, words: &'a [&'b str]) -> &'a [&'b str] {
        let size = |word: &&&str| SIZES.contains(*word) && self.known(word);
        &words[words.iter().take_while(size).count()..]
    }

    /// Whether an answer has the very word that the question counts. "3 Rs" in
    /// the answer to "How many Rs are in strawberry?" has no rupees.
    fn counts(&self, amount: &Amount) -> bool {
        let words: Vec<&str> = unended(&amount.name).split_whitespace().collect();
        let words = self.plain(&words);
        words.split_first().is_some_and(|(thing, rest)| {
            words.len() <= UNIT
                && !amount.unit.contains('/')
                && self.things.iter().any(|counted| {
                    // "How many Rs" and "3 R's"
                    counted == thing || counted.replace('\'', "") == thing.replace('\'', "")
                })
                && rest.iter().all(|word| self.known(word))
        })
    }

    /// What is left of the unit of an answer without what the question says
    /// already. Nothing is left of "minutes in total" in the answer to "How many
    /// minutes does it take?".
    pub(super) fn rest(&self, amount: &Amount) -> String {
        let unit = &*amount.unit;
        let times = || unit == "x" && TIMES_OF.iter().any(|word| self.has(word));
        if self.asked(letter(unit).unwrap_or(unit)) || self.counts(amount) || times() {
            return String::new();
        }
        // The spaces around the € of "2 € per kilo" are gone.
        let mut text = unended(unit.trim()).to_owned();
        for sign in ["€", "¥", "₹"] {
            text = text.replace(sign, &format!("{sign} "));
        }
        let text = text.replace(" /", "/");
        let words: Vec<&str> = text.split_whitespace().collect();
        if words.is_empty() {
            return String::new();
        }
        if words.len() > UNIT {
            return unit.to_owned();
        }
        let (all, words) = (words.len(), self.plain(&words));
        let known = |words: &[&str]| words.iter().all(|word| self.known(word));
        // "5 more than Ben"
        if words.len() < all && known(words) {
            return String::new();
        }
        let sizes = (1..=words.len().min(NAME)).rev();
        let mut signs = sizes.filter_map(|size| Some((behind(&words[..size].join(" "))?, size)));
        match signs.next() {
            Some((sign, size)) if known(&words[size..]) => match self.asked(&sign) {
                true => String::new(),
                // "$60 a year" after "How much is it per year?"
                false => match sign.split_once('/') {
                    Some((above, rate)) if self.rates.iter().any(|own| alike(own, rate)) => {
                        above.to_owned()
                    }
                    _ => sign,
                },
            },
            None if words.first().is_some_and(|word| {
                let mut things = self.things.iter().chain(&self.named);
                things.any(|thing| like(thing, word))
            }) && known(&words[1..]) =>
            {
                String::new()
            }
            _ => unit.to_owned(),
        }
    }

    /// Whether an answer can add a unit to a number that has none in the
    /// reference, as in "8849 m" to "How tall is Mount Everest?". It must not
    /// contradict the question: after kilometres, 75 mph is another speed.
    /// `letter` tells whether the unit is only a letter.
    pub(super) fn adds(&self, unit: &str, letter: bool) -> bool {
        let used = |part: &str, is: fn(&str, &str) -> bool| {
            let mut units = self.used.iter().flat_map(|used| used.split('|'));
            units.any(|used| is(used, part))
        };
        // "85 km" is wrong after "Distances are in miles".
        let other = |own: &str, part: &str| {
            let time = [own, part].iter().all(|sign| TIMES.contains(sign));
            let money = currency(own) && currency(part);
            rivals(own, part) || (time || money) && !alike(own, part)
        };
        // A careful question that has units and tells no kind keeps to them. Cents count
        // only if it has them.
        let agrees = |part: &str| {
            let units = self.used.iter().chain(&self.mentioned);
            let units = units.filter_map(|unit| unit.split('/').next());
            let units: Vec<_> = units.flat_map(|unit| unit.split('|')).collect();
            let has = || units.iter().any(|own| related(own, part));
            let kind = match self.kind {
                Some(kind) => kind.fits(part),
                None => units.is_empty() || has(),
            };
            let cents = ["¢", "penny"].contains(&part) && !units.contains(&part);
            kind && !cents && !units.iter().any(|own| other(own, part))
        };
        let fits = |part: &str| match part {
            "%" => false,
            _ if self.careful && !agrees(part) => false,
            "person" => self.numbers.is_some(),
            // "12 months" is no age of 12.
            _ if self.age => false,
            _ => used(part, alike) || !used(part, rivals),
        };
        let known = |sign: &str| {
            let mut parts = sign.split('/');
            let above = parts.next().is_some_and(fits);
            // A walk of 50 minutes has a speed in km/h.
            let below = parts.all(|part| TIMES.contains(&part) || fits(part));
            above && below && !(letter && self.unsure.contains(&sign))
        };
        // "42 apples", if the question has apples.
        let words: Vec<&str> = unit.split_whitespace().collect();
        let counted = |word: &&str| {
            let mut numbers = self.numbers.iter().flatten();
            numbers.any(|noun| like(noun, word))
        };
        let nouns = || {
            let known = words.iter().all(|word| self.known(word));
            (1..NAME).contains(&words.len()) && words.iter().any(counted) && known
        };
        self.open
            && (!self.careful && nouns()
                || sign(unit).is_some_and(|sign| sign.split('|').any(known)))
    }
}
