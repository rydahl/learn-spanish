//! Sound pairs: Spanish sounds an English ear runs together — r and rr, a
//! soft d and a tapped r, n and ñ, Spain's z (like “think”) and s, e and i,
//! o and u, p and b, l and ll, and where the stress falls — heard in pairs
//! of real words that differ only there ("pero" / "perro"). The app says
//! one; the learner picks which it was; then the other is played, so the
//! two are heard side by side.
//!
//! Pairs come from two places:
//! - a word's own near neighbour, which the tutor gives when it makes the
//!   word (`words.near_pl`, `near_en`: schema 10);
//! - the built-in list below, the core contrasts, which ships with the app
//!   like the demo course. Its pairs have ids derived from their words
//!   (DATA.md), the same on every device; nothing is written for them.
//!
//! A words lesson ends with a short round of them, and a sentences lesson
//! has one before its gaps, but only of pairs with the lesson's own words
//! (see [`for_words`], [`for_sentences`]): a pair that merely shares a sound
//! with them is not played. The quick game "Sound pairs" plays the whole
//! built-in list.

use std::collections::HashSet;

use rand::seq::SliceRandom;
use serde::Serialize;

use crate::models::{Exercise, Pair};
use crate::session::{split_punctuation, SentenceRow, WordRow};
#[allow(unused_imports)]
use crate::ids::*;

/// Sound pairs in a lesson's round: a short one.
// Spec: SPK-9, SPK-11
pub const ROUND: usize = 2;

/// One contrast: what to listen for, the letters that make it, and real word
/// pairs that differ only there.
struct Contrast {
    /// What the card says to listen for.
    label: &'static str,
    /// A word with any of these has the sound.
    letters: &'static [&'static str],
    /// (Spanish, English) and (Spanish, English): the pair.
    pairs: &'static [(&'static str, &'static str, &'static str, &'static str)],
}

const CONTRASTS: &[Contrast] = &[
    Contrast {
        label: "r or rr",
        letters: &["rr"],
        pairs: &[
            ("pero", "but", "perro", "dog"),
            ("caro", "expensive", "carro", "cart"),
            ("para", "for", "parra", "grapevine"),
            ("coro", "choir", "corro", "circle of people"),
        ],
    },
    Contrast {
        label: "d or r",
        letters: &["d"],
        pairs: &[("cada", "each", "cara", "face"), ("todo", "all", "toro", "bull"), ("mido", "I measure", "miro", "I look")],
    },
    Contrast {
        label: "n or ñ",
        letters: &["ñ"],
        pairs: &[("cana", "grey hair", "caña", "small beer"), ("mono", "monkey", "moño", "hair bun"), ("pena", "sorrow", "peña", "group of friends")],
    },
    Contrast {
        label: "z or s",
        letters: &["z", "ce", "ci"],
        pairs: &[("caza", "hunt", "casa", "house"), ("cocer", "to cook", "coser", "to sew"), ("cien", "a hundred", "sien", "temple (of the head)")],
    },
    Contrast {
        label: "Where the stress falls",
        letters: &["á", "é", "í", "ó", "ú"],
        pairs: &[
            ("papa", "potato", "papá", "dad"),
            ("esta", "this", "está", "is"),
            ("hablo", "I speak", "habló", "he spoke"),
            ("término", "end", "terminó", "it ended"),
        ],
    },
    Contrast { label: "e or i", letters: &["i"], pairs: &[("mesa", "table", "misa", "mass"), ("peso", "weight", "piso", "flat")] },
    Contrast { label: "o or u", letters: &["u"], pairs: &[("oso", "bear", "uso", "use")] },
    Contrast {
        label: "p or b",
        letters: &["b", "v"],
        pairs: &[("peso", "weight", "beso", "kiss"), ("pala", "shovel", "bala", "bullet"), ("pata", "paw", "bata", "dressing gown")],
    },
    Contrast { label: "l or ll", letters: &["ll"], pairs: &[("polo", "pole", "pollo", "chicken"), ("lama", "mud", "llama", "flame")] },
];

/// A pair of words to tell apart by ear.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SoundPair {
    /// A built-in pair's derived id; None for a word's own neighbour.
    pub id: Option<SoundPairId>,
    /// What to listen for: "r or rr".
    pub label: String,
    pub a: String,
    pub a_en: String,
    pub b: String,
    pub b_en: String,
}

/// A built-in pair's id: from its words, so it is the same everywhere.
fn pair_id(a: &str, b: &str) -> SoundPairId {
    SoundPairId::derived("sound-pair", &format!("{a}/{b}"))
}

/// The built-in pairs, every one.
pub fn built_in() -> Vec<SoundPair> {
    CONTRASTS
        .iter()
        .flat_map(|c| {
            c.pairs.iter().map(|(a, a_en, b, b_en)| SoundPair {
                id: Some(pair_id(a, b)),
                label: c.label.into(),
                a: (*a).into(),
                a_en: (*a_en).into(),
                b: (*b).into(),
                b_en: (*b_en).into(),
            })
        })
        .collect()
}

/// What to listen for between two words: the first contrast whose letters
/// one word has and the other hasn't.
pub fn label_for(a: &str, b: &str) -> String {
    let (a, b) = (a.to_lowercase(), b.to_lowercase());
    CONTRASTS
        .iter()
        .find(|c| c.letters.iter().any(|l| a.contains(l) != b.contains(l)))
        .map_or_else(|| "Listen closely".into(), |c| c.label.into())
}

/// A word as pairs are matched on: lower case, without punctuation, its
/// accents kept ("papá" is not "papa").
fn key(word: &str) -> String {
    crate::tiles::fold(word)
}

/// The built-in pairs with one of these words (as [`key`]s).
fn built_in_with(keys: &HashSet<String>) -> Vec<SoundPair> {
    built_in().into_iter().filter(|p| keys.contains(&key(&p.a)) || keys.contains(&key(&p.b))).collect()
}

/// A word and its own near neighbour, as a pair; None without one.
fn own_pair(w: &WordRow) -> Option<SoundPair> {
    let near = w.near.as_ref()?;
    Some(SoundPair { id: None, label: label_for(&w.pl, &near.pl), a: w.pl.clone(), a_en: w.meaning.clone(), b: near.pl.clone(), b_en: near.en.clone() })
}

/// A round from the pairs found: own neighbours first, then built-in pairs,
/// each in a random order, the same two words once; at most [`ROUND`].
fn pick(mut own: Vec<SoundPair>, mut built: Vec<SoundPair>, rng: &mut impl rand::Rng) -> Vec<SoundPair> {
    own.shuffle(rng);
    built.shuffle(rng);
    let mut pairs: Vec<SoundPair> = Vec::new();
    let mut seen: HashSet<(String, String)> = HashSet::new();
    for pair in own.into_iter().chain(built) {
        let (a, b) = (key(&pair.a), key(&pair.b));
        if seen.insert(if a <= b { (a, b) } else { (b, a) }) {
            pairs.push(pair);
        }
    }
    pairs.truncate(ROUND);
    pairs
}

/// The whole words of some sentences, as [`key`]s.
fn words_in(sentences: &[&str]) -> HashSet<String> {
    sentences
        .iter()
        .flat_map(|s| s.split_whitespace())
        .map(|token| key(split_punctuation(token).1))
        .filter(|word| !word.is_empty())
        .collect()
}

/// Every built-in word a lesson's round could say, for words and sentences:
/// both words of each built-in pair with one of the words, or with a word
/// of one of the sentences. For keeping a course's audio ready (offline.rs).
// Spec: OFF-3
pub fn spoken_for(words: &[String], sentences: &[String]) -> Vec<String> {
    let texts: Vec<&str> = sentences.iter().map(String::as_str).collect();
    let mut keys = words_in(&texts);
    keys.extend(words.iter().map(|w| key(w)));
    built_in_with(&keys).into_iter().flat_map(|p| [p.a, p.b]).collect()
}

/// The pairs for a words lesson, each with one of its words: a word's own
/// near neighbour, or a built-in pair that has the word itself; at most
/// [`ROUND`], none when nothing matches.
// Spec: SPK-9
pub fn for_words(words: &[&WordRow], rng: &mut impl rand::Rng) -> Vec<SoundPair> {
    let keys: HashSet<String> = words.iter().map(|w| key(&w.pl)).collect();
    pick(words.iter().filter_map(|w| own_pair(w)).collect(), built_in_with(&keys), rng)
}

/// The pairs for a sentences lesson, each with a whole word of one of its
/// sentences: a built-in pair that has the word, or the near neighbour of
/// one of `words` (its course's) where that word stands in a sentence, as
/// it is or in a form the sentence's endings give for it; at most
/// [`ROUND`], none when nothing matches.
// Spec: SPK-11
pub fn for_sentences(sentences: &[&SentenceRow], words: &[WordRow], rng: &mut impl rand::Rng) -> Vec<SoundPair> {
    let texts: Vec<&str> = sentences.iter().map(|s| s.pl.as_str()).collect();
    let tokens = words_in(&texts);
    // Each sentence as its words joined by one space, padded, so a word of
    // several ("buenos días") is found whole.
    let lines: Vec<String> = texts.iter().map(|t| format!(" {} ", key(t))).collect();
    let bases: HashSet<String> = sentences
        .iter()
        .flat_map(|s| &s.endings)
        .filter(|e| tokens.contains(&key(&e.form)))
        .map(|e| key(&e.base))
        .collect();
    let stands = |w: &WordRow| {
        let k = key(&w.pl);
        !k.is_empty() && (bases.contains(&k) || lines.iter().any(|l| l.contains(&format!(" {k} "))))
    };
    let own = words.iter().filter(|w| stands(w)).filter_map(own_pair).collect();
    pick(own, built_in_with(&tokens), rng)
}

/// One card: the app says one of the pair; which was it? The two words are
/// the options, in the pair's order (so the card reads the same each time);
/// `pairs` carries both with their meanings, for after.
pub fn exercise(pair: &SoundPair, lesson_id: LessonId, rng: &mut impl rand::Rng) -> Exercise {
    let (said, said_en) = if rng.random_bool(0.5) { (&pair.a, &pair.a_en) } else { (&pair.b, &pair.b_en) };
    Exercise {
        key: format!("p{lesson_id}-{}-{}-sound", pair.a, pair.b),
        kind: "soundPair".into(),
        item_kind: "set".into(),
        item_id: lesson_id.to_string(),
        is_new: false,
        prompt: pair.label.clone(),
        hint: String::new(),
        answer: said.clone(),
        options: vec![pair.a.clone(), pair.b.clone()],
        tokens: vec![],
        pl: said.clone(),
        meaning: said_en.clone(),
        gaps: vec![],
        pairs: vec![
            Pair { pl: pair.a.clone(), en: pair.a_en.clone(), image: None },
            Pair { pl: pair.b.clone(), en: pair.b_en.clone(), image: None },
        ],
        image: None,
        option_images: vec![],
        context: vec![],
        endings: vec![],
        scene: None,
        story: None,
        reply: None,
        explanation: String::new(),
    }
}

/// A words lesson's round of sound pairs.
// Spec: SPK-9
pub fn round(words: &[&WordRow], lesson_id: LessonId, rng: &mut impl rand::Rng) -> Vec<Exercise> {
    for_words(words, rng).iter().map(|pair| exercise(pair, lesson_id, rng)).collect()
}

/// A sentences lesson's round of sound pairs.
// Spec: SPK-11
pub fn sentence_round(sentences: &[&SentenceRow], words: &[WordRow], lesson_id: LessonId, rng: &mut impl rand::Rng) -> Vec<Exercise> {
    for_sentences(sentences, words, rng).iter().map(|pair| exercise(pair, lesson_id, rng)).collect()
}

/// What to do to make a sound: its spellings, and a word of advice for when
/// it was wanted but something else was heard.
struct Sound {
    spellings: &'static [&'static str],
    advice: &'static str,
}

/// Two sounds a learner's mouth runs together, as a speaking card hears
/// them: the same contrasts as the pairs above (and their labels, so a tip
/// can play the pair), plus a few that only matter when speaking.
struct Confusion {
    label: &'static str,
    a: Sound,
    b: Sound,
}

const ROLLED_RR: &str = "roll the rr: several quick taps of the tongue behind the teeth";
const TAPPED_R: &str = "just one quick tap of the tongue, like the tt in American “butter”";
const SOFT_D: &str = "between vowels d is soft: the tongue light against the teeth, like the th in “this”";
const NY: &str = "ñ is like the ny in “canyon”: the middle of the tongue up against the roof of the mouth";
const PLAIN_N: &str = "try a plain n, the tongue tip behind the teeth";
const TH: &str = "in Spain z, and c before e or i, are said like the th in “think”";
const PLAIN_S: &str = "try a plain s, as in “sun”";
const ACCENT: &str = "stress the syllable with the accent mark";
const USUAL_STRESS: &str = "stress the usual syllable: the one before the last, or the last after a consonant other than n or s";

const CONFUSIONS: &[Confusion] = &[
    Confusion { label: "r or rr", a: Sound { spellings: &["rr"], advice: ROLLED_RR }, b: Sound { spellings: &["r"], advice: TAPPED_R } },
    Confusion { label: "d or r", a: Sound { spellings: &["d"], advice: SOFT_D }, b: Sound { spellings: &["r"], advice: TAPPED_R } },
    Confusion { label: "n or ñ", a: Sound { spellings: &["ñ"], advice: NY }, b: Sound { spellings: &["n"], advice: PLAIN_N } },
    Confusion { label: "z or s", a: Sound { spellings: &["z", "ce", "ci"], advice: TH }, b: Sound { spellings: &["s", "se", "si"], advice: PLAIN_S } },
    Confusion {
        label: "Where the stress falls",
        a: Sound { spellings: &["á", "é", "í", "ó", "ú"], advice: ACCENT },
        b: Sound { spellings: &["a", "e", "i", "o", "u"], advice: USUAL_STRESS },
    },
    Confusion {
        label: "e or i",
        a: Sound { spellings: &["e"], advice: "a short, pure e, as in “met”, never sliding into “ay”" },
        b: Sound { spellings: &["i"], advice: "a clear i, like the ee in “see”" },
    },
    Confusion {
        label: "o or u",
        a: Sound { spellings: &["o"], advice: "a pure o, the lips rounded, never sliding into “ow”" },
        b: Sound { spellings: &["u"], advice: "a clear u, like the oo in “food”" },
    },
    Confusion {
        label: "p or b",
        a: Sound { spellings: &["p"], advice: "say p without the puff of air of an English p, or it is heard as b" },
        b: Sound { spellings: &["b", "v"], advice: "b and v are one sound: the lips together, the voice on" },
    },
    Confusion {
        label: "l or ll",
        a: Sound { spellings: &["ll"], advice: "in most of Spain ll sounds like the y in “yes”" },
        b: Sound { spellings: &["l"], advice: "try a clear l, the tongue tip behind the teeth" },
    },
    Confusion {
        label: "j or h",
        a: Sound { spellings: &["j"], advice: "j is a rasp at the back of the throat, like the ch in Scottish “loch”" },
        b: Sound { spellings: &["h"], advice: "h is silent: start straight on the vowel" },
    },
];

/// A word said that was heard as another, and the sound that likely did it.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SoundTip {
    /// The word as it should be: "perro".
    pub word: String,
    /// What was heard: "pero".
    pub heard: String,
    /// The contrast: "r or rr".
    pub label: String,
    /// What to try: "roll the rr: several quick taps of the tongue".
    pub advice: String,
    /// A built-in pair of the contrast, to hear side by side; None when the
    /// contrast has none.
    pub pair: Option<SoundPair>,
}

/// Whether `heard` is `word` with one sound of `want` said as `got`.
fn swapped(word: &str, heard: &str, want: &Sound, got: &Sound) -> bool {
    want.spellings.iter().any(|w| {
        word.match_indices(w).any(|(at, _)| {
            got.spellings.iter().any(|g| {
                let candidate = format!("{}{g}{}", &word[..at], &word[at + w.len()..]);
                candidate == heard
            })
        })
    })
}

/// Why `word` may have been heard as `heard`: the first known contrast that
/// turns the one into the other by a single sound, with the advice for the
/// sound that was wanted. None when the two differ otherwise (a different
/// word, an ending, more than one sound).
pub fn misheard(word: &str, heard: &str) -> Option<SoundTip> {
    let (w, h) = (word.to_lowercase(), heard.to_lowercase());
    if w == h || w.is_empty() || h.is_empty() {
        return None;
    }
    CONFUSIONS.iter().find_map(|c| {
        let want = if swapped(&w, &h, &c.a, &c.b) {
            &c.a
        } else if swapped(&w, &h, &c.b, &c.a) {
            &c.b
        } else {
            return None;
        };
        Some(SoundTip {
            word: word.into(),
            heard: heard.into(),
            label: c.label.into(),
            advice: want.advice.into(),
            pair: built_in().into_iter().find(|p| p.label == c.label),
        })
    })
}

/// Which known contrast tells `word` from `heard`, and which way: the
/// contrast's label, the spelling in the word and the one heard in its
/// place ("r or rr", "rr", "r" for "perro" heard as "pero"). For the
/// learning log (mistakes.rs): a sound pair missed, a word misheard.
pub fn swap(word: &str, heard: &str) -> Option<Swap> {
    let (w, h) = (word.to_lowercase(), heard.to_lowercase());
    if w == h || w.is_empty() || h.is_empty() {
        return None;
    }
    let find = |want: &Sound, got: &Sound| -> Option<(String, String)> {
        want.spellings.iter().find_map(|ws| {
            w.match_indices(ws).find_map(|(at, _)| {
                got.spellings.iter().find_map(|gs| {
                    let candidate = format!("{}{gs}{}", &w[..at], &w[at + ws.len()..]);
                    (candidate == h).then(|| ((*ws).to_string(), (*gs).to_string()))
                })
            })
        })
    };
    CONFUSIONS.iter().find_map(|c| {
        let (said, got) = find(&c.a, &c.b).or_else(|| find(&c.b, &c.a))?;
        Some(Swap { label: c.label.into(), said, heard: got })
    })
}

/// A contrast and which way it went (see [`swap`]).
#[derive(Debug, Clone, PartialEq)]
pub struct Swap {
    pub label: String,
    pub said: String,
    pub heard: String,
}

/// Whether two spellings sound the same: b and v, ll and y, g and j before
/// e or i, qu and k are one sound each, and h is silent, so a word heard
/// with the other spelling was said right. (Spain keeps z and s apart.)
pub fn sound_alike(a: &str, b: &str) -> bool {
    let fold = |s: &str| {
        s.to_lowercase()
            .replace("ch", "\u{1}")
            .replace('h', "")
            .replace('\u{1}', "ch")
            .replace('v', "b")
            .replace("ll", "y")
            .replace("ge", "je")
            .replace("gi", "ji")
            .replace("qu", "k")
    };
    fold(a) == fold(b)
}

/// A word's near neighbour as the tutor gave it, cleaned: one real word,
/// not the word itself (letters folded). None to leave it out.
pub fn clean_near(pl: &str, near: &str) -> Option<String> {
    let near = crate::text::clean(near);
    let single = !near.is_empty() && !near.contains(char::is_whitespace);
    (single && near.to_lowercase() != pl.to_lowercase()).then_some(near)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;

    fn row(pl: &str, near: Option<(&str, &str)>) -> WordRow {
        WordRow {
            id: WordId::new(),
            pl: pl.into(),
            meaning: format!("{pl} in English"),
            pos: "n-f".into(),
            reps: 0,
            image: None,
            near: near.map(|(pl, en)| crate::session::Near { pl: pl.into(), en: en.into() }),
            familiarity: 0,
        }
    }

    #[test]
    fn built_in_pairs_are_real_pairs_with_ids_the_same_everywhere() {
        let pairs = built_in();
        assert!(pairs.len() >= 15);
        for p in &pairs {
            assert_ne!(p.a.to_lowercase(), p.b.to_lowercase());
            assert!(!p.a_en.is_empty() && !p.b_en.is_empty());
            assert_eq!(p.id, Some(pair_id(&p.a, &p.b)));
        }
        let ids: std::collections::HashSet<_> = pairs.iter().map(|p| p.id).collect();
        assert_eq!(ids.len(), pairs.len(), "no two pairs share an id");
    }

    #[test]
    fn the_contrast_is_named() {
        assert_eq!(label_for("pero", "perro"), "r or rr");
        assert_eq!(label_for("caza", "casa"), "z or s");
        assert_eq!(label_for("papa", "papá"), "Where the stress falls");
        assert_eq!(label_for("gato", "pato"), "Listen closely");
    }

    fn sentence(pl: &str, endings: &[(&str, &str)]) -> SentenceRow {
        SentenceRow {
            id: SentenceId::new(),
            pl: pl.into(),
            meaning: String::new(),
            endings: endings.iter().map(|(form, base)| crate::tiles::Ending { form: (*form).into(), base: (*base).into(), wrong: vec![] }).collect(),
            familiarity: 0,
        }
    }

    // Spec: SPK-9
    #[test]
    fn a_words_lesson_plays_only_pairs_with_its_own_words() {
        let mut rng = rand::rngs::StdRng::seed_from_u64(7);
        // "carretera" shares sounds with built-in pairs but is in none, and
        // has no neighbour: no round.
        let plain = [row("carretera", None), row("gato", None)];
        let refs: Vec<&WordRow> = plain.iter().collect();
        assert!(for_words(&refs, &mut rng).is_empty());
        assert!(round(&refs, LessonId::new(), &mut rng).is_empty());
        // A word that is itself in a built-in pair gets that pair.
        let own = [row("carretera", None), row("Perro", None)];
        let refs: Vec<&WordRow> = own.iter().collect();
        let pairs = for_words(&refs, &mut rng);
        assert_eq!(pairs.len(), 1);
        assert_eq!((pairs[0].a.as_str(), pairs[0].b.as_str()), ("pero", "perro"));
        assert!(pairs[0].id.is_some());
        let card = exercise(&pairs[0], LessonId::new(), &mut rng);
        assert!(card.options.contains(&card.answer));
        assert_eq!(card.options, [pairs[0].a.clone(), pairs[0].b.clone()]);
        // A near neighbour is used, first, and not again as the built-in pair
        // of the same two words.
        let near = [row("café", None), row("perro", Some(("pero", "but"))), row("leche", None)];
        let refs: Vec<&WordRow> = near.iter().collect();
        let pairs = for_words(&refs, &mut rng);
        assert_eq!(pairs.len(), 1);
        assert_eq!((pairs[0].a.as_str(), pairs[0].b.as_str(), pairs[0].id), ("perro", "pero", None));
    }

    // Spec: SPK-9, SPK-11
    #[test]
    fn a_round_has_at_most_round_pairs() {
        let mut rng = rand::rngs::StdRng::seed_from_u64(3);
        let many = [row("pero", None), row("casa", None), row("mesa", None), row("hilo", Some(("filo", "edge")))];
        let refs: Vec<&WordRow> = many.iter().collect();
        assert_eq!(for_words(&refs, &mut rng).len(), ROUND);
        let s = [sentence("Pero cada casa tiene una mesa y un perro.", &[])];
        let refs: Vec<&SentenceRow> = s.iter().collect();
        assert_eq!(for_sentences(&refs, &[], &mut rng).len(), ROUND);
    }

    // Spec: SPK-11
    #[test]
    fn a_sentences_lesson_plays_pairs_with_words_of_its_sentences() {
        let mut rng = rand::rngs::StdRng::seed_from_u64(11);
        // "Pero" stands in a sentence: a built-in pair with "pero".
        let s = [sentence("Pero hoy no trabajo.", &[])];
        let refs: Vec<&SentenceRow> = s.iter().collect();
        let pairs = for_sentences(&refs, &[], &mut rng);
        assert!(!pairs.is_empty() && pairs.len() <= ROUND);
        assert!(pairs.iter().all(|p| p.a == "pero"), "{pairs:?}");
        // Whole words only: "perezoso" is not "pero", and shared sounds bring nothing.
        let none = [sentence("El gato es perezoso y come carne.", &[])];
        let refs: Vec<&SentenceRow> = none.iter().collect();
        assert!(for_sentences(&refs, &[], &mut rng).is_empty());
        let plain = [sentence("Tengo un gato.", &[])];
        let refs: Vec<&SentenceRow> = plain.iter().collect();
        assert!(sentence_round(&refs, &[], LessonId::new(), &mut rng).is_empty());
        // A course word's near neighbour, where the word stands in a sentence,
        // as it is or in a form its endings give; not where it doesn't.
        let words = [row("pelo", Some(("pero", "but"))), row("hablar", Some(("hablas", "you speak"))), row("año", Some(("ano", "anus")))];
        let said = |pl: &str, endings: &[(&str, &str)], rng: &mut rand::rngs::StdRng| {
            let s = [sentence(pl, endings)];
            let refs: Vec<&SentenceRow> = s.iter().collect();
            for_sentences(&refs, &words, rng).into_iter().map(|p| format!("{}/{}", p.a, p.b)).collect::<Vec<_>>()
        };
        assert_eq!(said("Pelo largo, y hablamos bien.", &[("hablamos", "hablar")], &mut rng).len(), 2);
        assert_eq!(said("Hablamos bien.", &[("hablamos", "hablar")], &mut rng), ["hablar/hablas"]);
        assert!(said("Hablamos bien.", &[], &mut rng).is_empty(), "no form given: no match");
        assert_eq!(said("¡Qué pelo!", &[], &mut rng), ["pelo/pero"]);
    }

    #[test]
    fn a_near_word_is_one_other_word() {
        assert_eq!(clean_near("perro", " pero "), Some("pero".into()));
        assert_eq!(clean_near("perro", "Perro"), None);
        assert_eq!(clean_near("perro", "two words"), None);
        assert_eq!(clean_near("perro", ""), None);
    }

    #[test]
    fn a_word_heard_as_another_names_the_sound() {
        let tip = misheard("perro", "pero").expect("rr heard as r");
        assert_eq!(tip.label, "r or rr");
        assert!(tip.advice.contains("roll the rr"), "{}", tip.advice);
        assert!(tip.pair.is_some(), "the contrast has a pair to hear");
        let tip = misheard("pero", "perro").unwrap();
        assert!(tip.advice.contains("one quick tap"));
        assert_eq!(misheard("cada", "cara").unwrap().label, "d or r");
        assert_eq!(misheard("caña", "cana").unwrap().label, "n or ñ");
        assert_eq!(misheard("caza", "casa").unwrap().label, "z or s");
        assert!(misheard("cien", "sien").unwrap().advice.contains("think"));
        assert_eq!(misheard("papá", "papa").unwrap().label, "Where the stress falls");
        assert_eq!(misheard("misa", "mesa").unwrap().label, "e or i");
        assert_eq!(misheard("uso", "oso").unwrap().label, "o or u");
        assert_eq!(misheard("jola", "hola").unwrap().label, "j or h");
        // Not a sound: another word, another ending, or the same word.
        assert_eq!(misheard("café", "leche"), None);
        assert_eq!(misheard("hablo", "hablamos"), None);
        assert_eq!(misheard("casa", "Casa"), None);
    }

    #[test]
    fn spellings_of_one_sound_sound_alike() {
        assert!(sound_alike("vaca", "baca"));
        assert!(sound_alike("Hola", "ola"));
        assert!(sound_alike("calle", "caye"));
        assert!(sound_alike("gente", "jente"));
        assert!(sound_alike("mucho", "mucho"));
        assert!(!sound_alike("mucho", "muco"));
        assert!(!sound_alike("caza", "casa"));
    }
}
