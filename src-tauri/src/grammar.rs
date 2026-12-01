//! Grammar tags: the structures of Spanish a word or sentence shows — tense
//! and mood (preterite or imperfect, the present perfect Spain uses for
//! today's past, the subjunctive and what triggers it), ser and estar,
//! person (vosotros, usted), gender and agreement, object pronouns,
//! prepositions (por or para, the personal a)… A curated list kept here,
//! like the built-in sound pairs: each tag's id is derived from its key
//! (DATA.md), the same on every device, and nothing is written for the list
//! itself.
//!
//! Words and sentences are linked to tags (`word_grammar`,
//! `sentence_grammar`). The tutor tags what it makes (`grammar` on a word or
//! sentence in its tools); older items are tagged only when the learner asks
//! it to ("Tag the grammar in your courses" on the Structures page) — never
//! filled in behind their back (PRINCIPLES.md #4).

use diesel::prelude::*;
use serde::{Deserialize, Serialize};

use crate::db::Conn;
use crate::error::{Error, Result};
#[allow(unused_imports)]
use crate::ids::*;
use crate::schema::{sentence_grammar, word_grammar};

/// One structure: its key (what the tutor writes), its English name, the
/// group it is listed under, and a line on what it is.
#[derive(Debug)]
pub struct Tag {
    pub key: &'static str,
    pub name: &'static str,
    pub group: &'static str,
    pub explain: &'static str,
}

const fn tag(key: &'static str, name: &'static str, group: &'static str, explain: &'static str) -> Tag {
    Tag { key, name, group, explain }
}

const TENSES_GROUP: &str = "Tenses";
const MOODS_GROUP: &str = "Moods and verb forms";
const VERBS: &str = "Key verbs";
const PERSON: &str = "Person and address";
const NOUNS: &str = "Nouns, articles and agreement";
const PRONOUNS: &str = "Pronouns";
const PREPS: &str = "Prepositions";
const NUMBERS: &str = "Numbers";
const QUESTIONS: &str = "Questions";
const FORMS: &str = "Word formation";
const SENTENCE: &str = "Sentences";

/// Every tag, in the order they are listed.
pub const TAGS: &[Tag] = &[
    tag("present", "Present tense", TENSES_GROUP, "What happens now or usually: hablo, como, vivo."),
    tag("present-irregular", "Stem-changing presents", TENSES_GROUP, "e → ie, o → ue, e → i in the stressed stem: quiero, puedo, pido."),
    tag("preterite", "Preterite (indefinido)", TENSES_GROUP, "One finished event at a finished time: ayer comí, en 2010 viví en Sevilla."),
    tag("imperfect", "Imperfect", TENSES_GROUP, "Background, habit or description in the past: cuando era niño, vivía en Madrid."),
    tag("preterite-imperfect", "Preterite or imperfect", TENSES_GROUP, "The event against its background: Leía cuando sonó el teléfono."),
    tag("present-perfect", "Present perfect", TENSES_GROUP, "haber + participle; in Spain the past of today, this week, ever: hoy he comido paella."),
    tag("pluperfect", "Pluperfect", TENSES_GROUP, "What had happened before: ya había salido."),
    tag("future", "Future tense", TENSES_GROUP, "What will happen, or a guess about now: mañana lloverá, serán las tres."),
    tag("near-future", "ir a + infinitive", TENSES_GROUP, "What is going to happen: voy a comer, vamos a ver."),
    tag("conditional", "Conditional", TENSES_GROUP, "Would: me gustaría, podríamos, ¿tendría un momento?"),
    tag("progressive", "estar + gerund", TENSES_GROUP, "What is going on right now: estoy leyendo, está lloviendo."),
    tag("imperative", "Imperative", MOODS_GROUP, "Commands and requests: ¡Ven! Pasad. Siéntese, por favor."),
    tag("imperative-negative", "Negative imperative", MOODS_GROUP, "Don't…: no + subjunctive: no vengas, no lo toquéis."),
    tag("present-subjunctive", "Present subjunctive", MOODS_GROUP, "The mood of wishes, doubts and feelings: que tengas suerte, espero que venga."),
    tag("imperfect-subjunctive", "Imperfect subjunctive", MOODS_GROUP, "The subjunctive in the past and in unreal if-clauses: quería que vinieras, si tuviera tiempo."),
    tag("subjunctive-triggers", "What calls for the subjunctive", MOODS_GROUP, "querer que, para que, ojalá, cuando with the future, no creo que…"),
    tag("si-clauses", "If-clauses", MOODS_GROUP, "si + present for the real, si + imperfect subjunctive for the unreal: si llueve, si pudiera."),
    tag("infinitive", "Infinitive", MOODS_GROUP, "The dictionary form, after another verb or a preposition: me gusta nadar, antes de comer."),
    tag("gerund", "Gerund", MOODS_GROUP, "-ando, -iendo: hablando, comiendo; seguir, llevar + gerund."),
    tag("participle", "Past participle", MOODS_GROUP, "-ado, -ido, and the irregulars: hecho, dicho, visto, escrito."),
    tag("conj-ar", "-ar verbs", VERBS, "Conjugation like hablar: hablo, hablas, habla, hablamos, habláis, hablan."),
    tag("conj-er", "-er verbs", VERBS, "Conjugation like comer: como, comes, come, comemos, coméis, comen."),
    tag("conj-ir", "-ir verbs", VERBS, "Conjugation like vivir: vivo, vives, vive, vivimos, vivís, viven."),
    tag("ser", "ser (to be)", VERBS, "soy, eres, es, somos, sois, son: who or what something is."),
    tag("estar", "estar (to be)", VERBS, "estoy, estás, está, estamos, estáis, están: where, and how right now."),
    tag("ser-estar", "ser or estar", VERBS, "Es aburrido (boring) but está aburrido (bored); es de Madrid but está en Madrid."),
    tag("haber", "hay (there is)", VERBS, "hay, había, habrá: there is, there was; hay que + infinitive."),
    tag("tener", "tener (to have)", VERBS, "tengo, tienes, tiene… and tener hambre, tener frío, tener que + infinitive."),
    tag("ir", "ir (to go)", VERBS, "voy, vas, va, vamos, vais, van; fui in the preterite."),
    tag("gustar", "gustar and verbs like it", VERBS, "The thing liked is the subject: me gusta el café, me gustan los gatos; encantar, doler."),
    tag("reflexive", "Reflexive verbs", VERBS, "Verbs with se: llamarse, levantarse, ducharse — me llamo Ana."),
    tag("modal", "Modal verbs", VERBS, "poder, querer, deber, tener que, hay que + infinitive."),
    tag("saber-conocer", "saber or conocer", VERBS, "saber a fact or how to: sé nadar; conocer a person or place: conozco Toledo."),
    tag("person-1sg", "I (1st person singular)", PERSON, "Verb forms for yo: tengo, hablo, fui."),
    tag("person-2sg", "you (tú)", PERSON, "Verb forms for tú: tienes, hablas, fuiste."),
    tag("person-3sg", "he, she, it (3rd person singular)", PERSON, "Verb forms for él, ella, usted: tiene, habla, fue."),
    tag("person-1pl", "we (1st person plural)", PERSON, "Verb forms for nosotros, nosotras: tenemos, hablamos, fuimos."),
    tag("person-2pl", "you all (vosotros)", PERSON, "Verb forms for vosotros, vosotras, as used in Spain: tenéis, habláis, fuisteis."),
    tag("person-3pl", "they (3rd person plural)", PERSON, "Verb forms for ellos, ellas, ustedes: tienen, hablan, fueron."),
    tag("formal-address", "usted, ustedes: polite address", PERSON, "Polite 'you' takes the 3rd person: ¿Usted tiene tiempo? ¿Ustedes son de aquí?"),
    tag("gender", "Noun gender", NOUNS, "Masculine or feminine, mostly told by the ending: el libro, la mesa; but el día, la mano."),
    tag("articles-definite", "el, la, los, las", NOUNS, "The: el café, la casa, los niños, las calles; el agua for stressed a-."),
    tag("articles-indefinite", "un, una, unos, unas", NOUNS, "A, some: un café, una mesa, unos amigos."),
    tag("contractions", "al and del", NOUNS, "a + el → al, de + el → del: voy al cine, la casa del vecino."),
    tag("adjective-agreement", "Adjective agreement", NOUNS, "Adjectives match their noun's gender and number: un piso pequeño, unas casas pequeñas."),
    tag("adjective-position", "Adjective position", NOUNS, "Most adjectives follow the noun: un coche rojo; some change meaning before it: un gran hombre."),
    tag("plural", "Plural nouns", NOUNS, "-s after a vowel, -es after a consonant: casas, ciudades; lápiz → lápices."),
    tag("possessives", "Possessives", NOUNS, "mi, tu, su, nuestro, vuestro, su: mi casa, vuestros hijos."),
    tag("possessives-stressed", "mío, tuyo, suyo", NOUNS, "After the noun or alone: un amigo mío, es tuyo, el nuestro."),
    tag("demonstratives", "This and that", NOUNS, "este, ese, aquel — this, that, that over there — and esto, eso, aquello."),
    tag("subject-pronouns", "Subject pronouns", PRONOUNS, "yo, tú, él, ella, usted, nosotros, vosotros, ellos: usually left out, the verb says who."),
    tag("direct-object-pronouns", "lo, la, los, las", PRONOUNS, "It, him, her, them as the object: lo veo, la compro, ¿los tienes?"),
    tag("indirect-object-pronouns", "le, les", PRONOUNS, "To or for someone: le doy el libro, les escribo; me, te, nos, os."),
    tag("pronoun-order", "Two object pronouns", PRONOUNS, "Indirect before direct; le, les become se: te lo doy, se lo digo."),
    tag("prepositional-pronouns", "mí, ti, conmigo", PRONOUNS, "After a preposition: para mí, sin ti, conmigo, contigo."),
    tag("leismo", "le for him (leísmo)", PRONOUNS, "In Spain le is accepted for a man as the object: le vi ayer (lo vi)."),
    tag("personal-a", "The personal a", PREPS, "A person as the direct object takes a: veo a María, busco a mi hermano."),
    tag("por-para", "por or para", PREPS, "para for a goal, a recipient or a deadline; por for a cause, a route, an exchange: gracias por, para ti."),
    tag("a-direction", "a: to, at", PREPS, "Going somewhere, and times: voy a Madrid, a las tres, al lado de."),
    tag("en-place", "en: in, on, at", PREPS, "Where something is, and by what transport: en casa, en la mesa, en tren."),
    tag("de-origin", "de: of, from", PREPS, "Origin, possession, material: soy de Bilbao, el coche de Ana, una mesa de madera."),
    tag("con", "con, sin", PREPS, "With and without: café con leche, sin azúcar; conmigo, contigo."),
    tag("place-prepositions", "Where things are", PREPS, "encima de, debajo de, delante de, detrás de, al lado de, entre: el gato está debajo de la mesa."),
    tag("numbers", "Numbers", NUMBERS, "Counting: uno, dos, tres… and un, una before a noun; doscientas personas."),
    tag("ordinals", "Ordinal numbers", NUMBERS, "primero, segundo, tercero: floors and order (el primer piso, la tercera calle)."),
    tag("time-dates", "Time and dates", NUMBERS, "Telling the time and the date: ¿qué hora es? son las ocho y media, el cinco de mayo."),
    tag("question-words", "Question words", QUESTIONS, "qué, quién, dónde, cuándo, cómo, por qué, cuánto, cuál — always with an accent."),
    tag("yes-no-questions", "Yes/no questions", QUESTIONS, "The statement with a rising voice, between ¿ and ?: ¿Tienes tiempo?"),
    tag("negation", "Negation", SENTENCE, "no before the verb, and double negatives: no sé, no tengo nada, nunca he estado."),
    tag("word-order", "Word order", SENTENCE, "Mostly subject, verb, object, but the subject often follows the verb or is left out: ¿Viene tu hermano?"),
    tag("impersonal-se", "Impersonal se", SENTENCE, "se for 'one' or 'people': aquí se habla español, se venden pisos."),
    tag("linking", "Linking clauses", SENTENCE, "que, porque, pero, cuando, si, aunque: joining what you say."),
    tag("relative", "Relative clauses", SENTENCE, "que, quien, donde, lo que: la mujer que vive aquí, lo que quieras."),
    tag("politeness", "Polite phrases", SENTENCE, "por favor, gracias, perdone, ¿me pone…?: asking nicely, Spain's way."),
    tag("comparison", "Comparative and superlative", FORMS, "más … que, menos … que, tan … como; mejor, peor, el más alto."),
    tag("adverbs", "Adverbs", FORMS, "From adjectives with -mente: rápido → rápidamente; bien, mal."),
    tag("diminutives", "Diminutives", FORMS, "Small or affectionate forms: un cafecito, un momentito, un poquito."),
];

/// A tag's id: derived from its key, so it is the same everywhere.
pub fn id_of(key: &str) -> GrammarTagId {
    GrammarTagId::derived("grammar-tag", key)
}

/// Every tag's key, for the tutor's tool schemas (an enum).
pub fn keys() -> Vec<&'static str> {
    TAGS.iter().map(|t| t.key).collect()
}

pub fn by_key(key: &str) -> Option<&'static Tag> {
    let key = key.trim().to_lowercase();
    TAGS.iter().find(|t| t.key == key)
}

pub fn by_id(id: GrammarTagId) -> Option<&'static Tag> {
    TAGS.iter().find(|t| id_of(t.key) == id)
}

/// A tag as the screens and the tutor see it.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TagInfo {
    pub id: GrammarTagId,
    pub key: String,
    pub name: String,
    pub group: String,
    pub explain: String,
}

impl From<&Tag> for TagInfo {
    fn from(t: &Tag) -> Self {
        TagInfo { id: id_of(t.key), key: t.key.into(), name: t.name.into(), group: t.group.into(), explain: t.explain.into() }
    }
}

/// The tags given, checked: every key must be one of the list (the error
/// names the unknown ones, so the tutor can correct itself); duplicates
/// are dropped. At most eight: a tag says what the item is *for*.
pub fn validate(keys: &[String]) -> Result<Vec<&'static Tag>> {
    let mut kept: Vec<&'static Tag> = Vec::new();
    let mut unknown: Vec<String> = Vec::new();
    for key in keys {
        match by_key(key) {
            Some(tag) if !kept.iter().any(|k| k.key == tag.key) => kept.push(tag),
            Some(_) => {}
            None => unknown.push(key.clone()),
        }
    }
    if !unknown.is_empty() {
        return Err(Error::msg(format!(
            "Unknown grammar tags: {}. Use only keys from the list (e.g. \"ser-estar\", \"preterite\", \"personal-a\").",
            unknown.join(", ")
        )));
    }
    kept.truncate(8);
    Ok(kept)
}

/// Gives a word its tags (replacing any it had).
pub fn set_word(conn: &mut Conn, word_id: WordId, tags: &[&Tag]) -> Result<()> {
    diesel::delete(word_grammar::table.filter(word_grammar::word_id.eq(word_id))).execute(conn)?;
    for t in tags {
        diesel::insert_or_ignore_into(word_grammar::table)
            .values((word_grammar::word_id.eq(word_id), word_grammar::tag_id.eq(id_of(t.key))))
            .execute(conn)?;
    }
    Ok(())
}

/// Gives a sentence its tags (replacing any it had).
pub fn set_sentence(conn: &mut Conn, sentence_id: SentenceId, tags: &[&Tag]) -> Result<()> {
    diesel::delete(sentence_grammar::table.filter(sentence_grammar::sentence_id.eq(sentence_id))).execute(conn)?;
    for t in tags {
        diesel::insert_or_ignore_into(sentence_grammar::table)
            .values((sentence_grammar::sentence_id.eq(sentence_id), sentence_grammar::tag_id.eq(id_of(t.key))))
            .execute(conn)?;
    }
    Ok(())
}

/// Every tagged item's tags: word or sentence id (as text) → tag ids.
pub fn all_links(conn: &mut Conn) -> Result<std::collections::HashMap<String, Vec<GrammarTagId>>> {
    let mut out: std::collections::HashMap<String, Vec<GrammarTagId>> = std::collections::HashMap::new();
    for (word, tag) in word_grammar::table.select((word_grammar::word_id, word_grammar::tag_id)).load::<(WordId, GrammarTagId)>(conn)? {
        out.entry(word.to_string()).or_default().push(tag);
    }
    for (sentence, tag) in sentence_grammar::table
        .select((sentence_grammar::sentence_id, sentence_grammar::tag_id))
        .load::<(SentenceId, GrammarTagId)>(conn)?
    {
        out.entry(sentence.to_string()).or_default().push(tag);
    }
    Ok(out)
}

/// One item the tutor tags (`tag_grammar`): a word or a sentence by id.
#[derive(Debug, Deserialize)]
pub struct TagItem {
    pub id: String,
    #[serde(default)]
    pub grammar: Vec<String>,
}

/// Tags existing words and sentences (the tutor, asked by the learner).
/// Every id and tag is checked first; one bad one fails the whole call (it
/// runs in the tool's transaction), with a message saying which.
pub fn tag_items(conn: &mut Conn, items: &[TagItem]) -> Result<(usize, usize)> {
    if items.len() > 200 {
        return Err(Error::msg("At most 200 items per call: tag the rest in another call."));
    }
    let (mut words, mut sentences) = (0, 0);
    for item in items {
        let tags = validate(&item.grammar)?;
        let id = item.id.trim();
        if id.starts_with("wd_") {
            let word = WordId::parse(id).map_err(|e| Error::msg(e.to_string()))?;
            let exists: i64 = crate::schema::words::table.find(word).count().get_result(conn)?;
            if exists == 0 {
                return Err(Error::msg(format!("No word {id}.")));
            }
            set_word(conn, word, &tags)?;
            words += 1;
        } else {
            let sentence = SentenceId::parse(id).map_err(|_| Error::msg(format!("{id}: give a word (wd_…) or a sentence (sn_…) id.")))?;
            let exists: i64 = crate::schema::sentences::table.find(sentence).count().get_result(conn)?;
            if exists == 0 {
                return Err(Error::msg(format!("No sentence {id}.")));
            }
            set_sentence(conn, sentence, &tags)?;
            sentences += 1;
        }
    }
    Ok((words, sentences))
}

/// How many words and sentences in open courses have no tag yet: what the
/// Structures page's "Tag the grammar" button offers to do.
pub fn untagged_count(conn: &mut Conn) -> Result<i64> {
    let words: i64 = diesel::sql_query(
        "SELECT count(DISTINCT w.id) AS n FROM words w
           JOIN course_lessons cl ON cl.lesson_id = w.lesson_id
           JOIN courses c ON c.id = cl.course_id AND c.closed_at IS NULL
          WHERE NOT EXISTS (SELECT 1 FROM word_grammar g WHERE g.word_id = w.id)",
    )
    .get_result::<Count>(conn)?
    .n;
    let sentences: i64 = diesel::sql_query(
        "SELECT count(DISTINCT s.id) AS n FROM sentences s
           JOIN course_lessons cl ON cl.lesson_id = s.lesson_id
           JOIN courses c ON c.id = cl.course_id AND c.closed_at IS NULL
          WHERE NOT EXISTS (SELECT 1 FROM sentence_grammar g WHERE g.sentence_id = s.id)",
    )
    .get_result::<Count>(conn)?
    .n;
    Ok(words + sentences)
}

#[derive(QueryableByName)]
struct Count {
    #[diesel(sql_type = diesel::sql_types::BigInt)]
    n: i64,
}

/// Untagged words and sentences, a page of them, for the tutor to tag: open
/// courses only, one course when asked.
pub fn untagged(conn: &mut Conn, course_id: Option<CourseId>, limit: i64) -> Result<Vec<(String, String, String, String)>> {
    #[derive(QueryableByName)]
    struct Row {
        #[diesel(sql_type = diesel::sql_types::Text)]
        id: String,
        #[diesel(sql_type = diesel::sql_types::Text)]
        pl: String,
        #[diesel(sql_type = diesel::sql_types::Text)]
        en: String,
        #[diesel(sql_type = diesel::sql_types::Text)]
        course: String,
    }
    let course = course_id.map(|c| c.to_string()).unwrap_or_default();
    let rows: Vec<Row> = diesel::sql_query(
        "SELECT DISTINCT w.id AS id, w.pl AS pl, w.en AS en, c.title_en AS course FROM words w
           JOIN course_lessons cl ON cl.lesson_id = w.lesson_id
           JOIN courses c ON c.id = cl.course_id AND c.closed_at IS NULL
          WHERE NOT EXISTS (SELECT 1 FROM word_grammar g WHERE g.word_id = w.id) AND (?1 = '' OR c.id = ?1)
         UNION
         SELECT DISTINCT s.id, s.pl, s.en, c.title_en FROM sentences s
           JOIN course_lessons cl ON cl.lesson_id = s.lesson_id
           JOIN courses c ON c.id = cl.course_id AND c.closed_at IS NULL
          WHERE NOT EXISTS (SELECT 1 FROM sentence_grammar g WHERE g.sentence_id = s.id) AND (?1 = '' OR c.id = ?1)
         ORDER BY course, id LIMIT ?2",
    )
    .bind::<diesel::sql_types::Text, _>(course)
    .bind::<diesel::sql_types::BigInt, _>(limit.clamp(1, 200))
    .load(conn)?;
    Ok(rows.into_iter().map(|r| (r.id, r.pl, r.en, r.course)).collect())
}

/// The vocabulary as the tutor's prompt lists it: key — name, grouped.
pub fn for_tutor() -> String {
    let mut out = String::new();
    let mut group = "";
    for t in TAGS {
        if t.group != group {
            group = t.group;
            out.push_str(&format!("\n  {group}: "));
        } else {
            out.push_str(", ");
        }
        out.push_str(&format!("{} ({})", t.key, t.name));
    }
    out
}

// ---------------------------------------------------------------------------
// Sentences word by word (schema 15)
// ---------------------------------------------------------------------------
//
// The tutor annotates each new sentence token by token: its dictionary
// form (and the learner's word, when they have it), part of speech, case
// (a pronoun's: yo, me, mí), number, gender, person, tense, aspect, mood,
// and why it has that form (`reason`). Every value comes from the lists
// below; an unknown one fails the call by name. Reasons that are grammar
// tags too ("personal-a", "ser-estar") let the Structures page say which
// words the learner gets right or wrong in that structure.

pub const POS: &[(&str, &str)] = &[
    ("noun", "noun"),
    ("verb", "verb"),
    ("adj", "adjective"),
    ("adv", "adverb"),
    ("pron", "pronoun"),
    ("art", "article"),
    ("prep", "preposition"),
    ("conj", "conjunction"),
    ("part", "particle"),
    ("num", "numeral"),
    ("interj", "interjection"),
];
/// Spanish nouns have no cases; its pronouns do (yo, me, mí).
pub const CASES_LIST: &[(&str, &str)] = &[
    ("nominative", "subject"),
    ("accusative", "direct object"),
    ("dative", "indirect object"),
    ("prepositional", "after a preposition"),
];
pub const NUMBERS_LIST: &[(&str, &str)] = &[("sg", "singular"), ("pl", "plural")];
pub const GENDERS: &[(&str, &str)] = &[("m", "masculine"), ("f", "feminine"), ("n", "neuter")];
pub const PERSONS: &[(&str, &str)] = &[("1", "1st person"), ("2", "2nd person"), ("3", "3rd person")];
pub const TENSES: &[(&str, &str)] = &[
    ("present", "present"),
    ("preterite", "preterite"),
    ("imperfect", "imperfect"),
    ("perfect", "present perfect"),
    ("pluperfect", "pluperfect"),
    ("future", "future"),
    ("conditional", "conditional"),
];
pub const ASPECTS: &[(&str, &str)] = &[("perfective", "perfective"), ("imperfective", "imperfective"), ("progressive", "progressive")];
pub const MOODS: &[(&str, &str)] = &[
    ("indicative", "indicative"),
    ("subjunctive", "subjunctive"),
    ("imperative", "imperative"),
    ("infinitive", "infinitive"),
    ("gerund", "gerund"),
    ("participle", "participle"),
];

/// Why a token has its form: the key, how it reads ("a person as the
/// object → a"), and the case it calls for, when it calls for one.
pub struct Reason {
    pub key: &'static str,
    pub label: &'static str,
    pub case: Option<&'static str>,
}

const fn r(key: &'static str, label: &'static str, case: Option<&'static str>) -> Reason {
    Reason { key, label, case }
}

const NOM: Option<&str> = Some("nominative");
const ACC: Option<&str> = Some("accusative");
const DAT: Option<&str> = Some("dative");
const PREP: Option<&str> = Some("prepositional");

pub const REASONS: &[Reason] = &[
    r("subject", "the subject", NOM),
    r("verb-agreement", "agrees with its subject", None),
    r("direct-object", "object → lo, la, los, las", ACC),
    r("indirect-object", "to or for someone → le, les", DAT),
    r("pronoun-order", "two pronouns: indirect first, le → se", None),
    r("after-preposition", "after a preposition → mí, ti", PREP),
    r("agreement", "agrees with its noun", None),
    r("contractions", "a + el → al, de + el → del", None),
    r("infinitive-complement", "after a verb or preposition → infinitive", None),
    r("dictionary-form", "dictionary form", None),
    r("time-expression", "a time expression", None),
    r("preterite", "finished, at a finished time → preterite", None),
    r("imperfect", "background, habit, description → imperfect", None),
    r("present-perfect", "today, this week, ever → present perfect", None),
    r("progressive", "going on now → estar + gerund", None),
    r("subjunctive-triggers", "a wish, doubt or feeling + que → subjunctive", None),
    r("subjunctive-purpose", "para que → subjunctive", None),
    r("subjunctive-future", "cuando about the future → subjunctive", None),
    r("si-clauses", "an unreal if → imperfect subjunctive", None),
    r("imperative-negative", "no + command → subjunctive", None),
    r("ser-estar", "what it is → ser; where or how now → estar", None),
    r("gustar", "gustar agrees with what is liked", None),
    r("reflexive", "reflexive → me, te, se, nos, os", None),
    r("personal-a", "a person as the object → a", ACC),
    r("por-para", "cause, route, exchange → por; goal, recipient → para", None),
    r("a-direction", "going to, at a time → a", None),
    r("en-place", "in, on, at a place → en", None),
    r("de-origin", "of, from → de", None),
    r("con", "with, without → con, sin", None),
    r("place-prepositions", "where it is → encima de, debajo de…", None),
    r("formal-address", "usted → 3rd person", None),
];

pub fn reason(key: &str) -> Option<&'static Reason> {
    REASONS.iter().find(|r| r.key == key)
}

/// How a token value reads, from any of the lists ("direct object",
/// "a person as the object → a", "plural").
pub fn value_label(field: &str, key: &str) -> String {
    if field == "reason" {
        return reason(key).map_or(key, |r| r.label).to_string();
    }
    let list = match field {
        "pos" => POS,
        "case" => CASES_LIST,
        "number" => NUMBERS_LIST,
        "gender" => GENDERS,
        "person" => PERSONS,
        "tense" => TENSES,
        "aspect" => ASPECTS,
        "mood" => MOODS,
        _ => &[],
    };
    list.iter().find(|(k, _)| *k == key).map_or(key, |(_, l)| l).to_string()
}

/// A sentence's words as tokens are numbered: split at spaces, the
/// punctuation around each taken off, empty ones left out. The same
/// numbering for annotations, the learning log's links (wordlinks.rs) and
/// what the screens show. Each as written, and lowercased.
pub fn words_of(text: &str) -> Vec<(String, String)> {
    text.split_whitespace()
        .map(|t| crate::session::split_punctuation(t).1)
        .filter(|w| !w.is_empty())
        .map(|w| (w.to_string(), w.to_lowercase()))
        .collect()
}

/// One token as the tutor gives it.
#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
pub struct TokenIn {
    pub form: String,
    #[serde(default)]
    pub lemma: String,
    /// The learner's word it is, when the tutor knows it (wd_…).
    #[serde(default)]
    pub word_id: Option<String>,
    #[serde(default)]
    pub pos: String,
    #[serde(default)]
    pub case: String,
    #[serde(default)]
    pub number: String,
    #[serde(default)]
    pub gender: String,
    #[serde(default)]
    pub person: String,
    #[serde(default)]
    pub tense: String,
    #[serde(default)]
    pub aspect: String,
    #[serde(default)]
    pub mood: String,
    #[serde(default)]
    pub reason: String,
}

/// A token as kept and read back.
#[derive(Debug, Clone, Default, Serialize, PartialEq, Queryable, Selectable)]
#[diesel(table_name = crate::schema::sentence_tokens)]
#[serde(rename_all = "camelCase")]
pub struct Token {
    pub position: i64,
    pub form: String,
    pub lemma: String,
    pub word_id: Option<WordId>,
    pub pos: String,
    #[diesel(column_name = gram_case)]
    pub case: String,
    pub number: String,
    pub gender: String,
    pub person: String,
    pub tense: String,
    pub aspect: String,
    pub mood: String,
    pub reason: String,
}

/// Checks a sentence's tokens: one per word, in order, each form the
/// sentence's word there; every value from its list (named when it is
/// not); a reason that calls for a case agrees with the token's case; a
/// word id is a word's. Values are lowercased and trimmed.
pub fn validate_tokens(conn: &mut Conn, pl: &str, tokens: &[TokenIn]) -> Result<Vec<Token>> {
    let words = words_of(pl);
    if tokens.len() != words.len() {
        let listed: Vec<&str> = words.iter().map(|(w, _)| w.as_str()).collect();
        return Err(Error::msg(format!(
            "\"{pl}\" has {} words ({}), but {} tokens were given: give one token per word, in order, without punctuation.",
            words.len(),
            listed.join(", "),
            tokens.len()
        )));
    }
    let lists: [(&str, &[(&str, &str)]); 8] = [
        ("pos", POS),
        ("case", CASES_LIST),
        ("number", NUMBERS_LIST),
        ("gender", GENDERS),
        ("person", PERSONS),
        ("tense", TENSES),
        ("aspect", ASPECTS),
        ("mood", MOODS),
    ];
    let mut out = Vec::with_capacity(tokens.len());
    for (i, (tok, (written, lower))) in tokens.iter().zip(&words).enumerate() {
        let n = i + 1;
        if crate::session::split_punctuation(tok.form.trim()).1.to_lowercase() != *lower {
            return Err(Error::msg(format!("Token {n} of \"{pl}\" is \"{}\", but the word there is \"{written}\".", tok.form)));
        }
        let clean = |v: &str| v.trim().to_lowercase();
        let values = [&tok.pos, &tok.case, &tok.number, &tok.gender, &tok.person, &tok.tense, &tok.aspect, &tok.mood].map(|v| clean(v));
        for ((field, list), value) in lists.iter().zip(&values) {
            if !value.is_empty() && !list.iter().any(|(k, _)| k == value) {
                let allowed: Vec<&str> = list.iter().map(|(k, _)| *k).collect();
                return Err(Error::msg(format!(
                    "Unknown {field} \"{value}\" on token {n} ({written}). Use one of: {}.",
                    allowed.join(", ")
                )));
            }
        }
        let why = clean(&tok.reason);
        if !why.is_empty() {
            let Some(found) = reason(&why) else {
                return Err(Error::msg(format!(
                    "Unknown reason \"{why}\" on token {n} ({written}). Use one of: {}.",
                    REASONS.iter().map(|r| r.key).collect::<Vec<_>>().join(", ")
                )));
            };
            if let Some(case) = found.case {
                if !values[1].is_empty() && values[1] != case {
                    return Err(Error::msg(format!(
                        "Token {n} ({written}): the reason \"{why}\" calls for the {case}, but its case is {}.",
                        values[1]
                    )));
                }
            }
        }
        let word_id = match tok.word_id.as_deref().map(str::trim).filter(|w| !w.is_empty()) {
            Some(id) => {
                let word = WordId::parse(id).map_err(|e| Error::msg(format!("Token {n} ({written}): {e}")))?;
                if crate::schema::words::table.find(word).count().get_result::<i64>(conn)? == 0 {
                    return Err(Error::msg(format!("Token {n} ({written}): no word {id}.")));
                }
                Some(word)
            }
            None => None,
        };
        let [pos, case, number, gender, person, tense, aspect, mood] = values;
        out.push(Token {
            position: crate::convert::count(i),
            form: written.clone(),
            lemma: tok.lemma.trim().to_string(),
            word_id,
            pos,
            case: case.clone(),
            number,
            gender,
            person,
            tense,
            aspect,
            mood,
            reason: why,
        });
    }
    Ok(out)
}

/// Keeps a sentence's tokens (replacing any it had). A token without a word
/// id is linked to the learner's word with its lemma, when there is one.
pub fn set_tokens(conn: &mut Conn, sentence_id: SentenceId, tokens: &[Token]) -> Result<()> {
    use crate::schema::sentence_tokens as st;
    diesel::delete(st::table.filter(st::sentence_id.eq(sentence_id))).execute(conn)?;
    let lemmas: Vec<String> = tokens.iter().filter(|t| t.word_id.is_none() && !t.lemma.is_empty()).map(|t| t.lemma.to_lowercase()).collect();
    let mut by_lemma: std::collections::HashMap<String, WordId> = std::collections::HashMap::new();
    if !lemmas.is_empty() {
        // The sentence's own lesson's words first, then any.
        let lesson: Option<LessonId> =
            crate::schema::sentences::table.find(sentence_id).select(crate::schema::sentences::lesson_id).first(conn).optional()?;
        let rows: Vec<(WordId, String, LessonId)> = crate::schema::words::table
            .select((crate::schema::words::id, crate::schema::words::pl, crate::schema::words::lesson_id))
            .load(conn)?;
        for (id, pl, word_lesson) in rows {
            let key = pl.to_lowercase();
            if lemmas.contains(&key) && (Some(word_lesson) == lesson || !by_lemma.contains_key(&key)) {
                by_lemma.insert(key, id);
            }
        }
    }
    for t in tokens {
        let word = t.word_id.or_else(|| by_lemma.get(&t.lemma.to_lowercase()).copied());
        diesel::insert_into(st::table)
            .values((
                st::sentence_id.eq(sentence_id),
                st::position.eq(t.position),
                st::form.eq(&t.form),
                st::lemma.eq(&t.lemma),
                st::word_id.eq(word),
                st::pos.eq(&t.pos),
                st::gram_case.eq(&t.case),
                st::number.eq(&t.number),
                st::gender.eq(&t.gender),
                st::person.eq(&t.person),
                st::tense.eq(&t.tense),
                st::aspect.eq(&t.aspect),
                st::mood.eq(&t.mood),
                st::reason.eq(&t.reason),
            ))
            .execute(conn)?;
    }
    Ok(())
}

/// A sentence's tokens, in order (none when it was never annotated).
pub fn tokens_of(conn: &mut Conn, sentence_id: SentenceId) -> Result<Vec<Token>> {
    use crate::schema::sentence_tokens as st;
    Ok(st::table.filter(st::sentence_id.eq(sentence_id)).order(st::position).select(Token::as_select()).load(conn)?)
}

/// One sentence the tutor annotates (`annotate_sentences`).
#[derive(Debug, Deserialize)]
pub struct AnnotateItem {
    pub id: String,
    pub tokens: Vec<TokenIn>,
}

/// Annotates existing sentences (the tutor, asked by the learner): each
/// checked against its own words; one bad one fails the call, saying which.
pub fn annotate(conn: &mut Conn, items: &[AnnotateItem]) -> Result<usize> {
    if items.len() > 60 {
        return Err(Error::msg("At most 60 sentences per call: annotate the rest in another call."));
    }
    for item in items {
        let id = SentenceId::parse(item.id.trim()).map_err(|e| Error::msg(e.to_string()))?;
        let pl: String = crate::schema::sentences::table
            .find(id)
            .select(crate::schema::sentences::pl)
            .first(conn)
            .optional()?
            .ok_or_else(|| Error::msg(format!("No sentence {}.", item.id)))?;
        let tokens = validate_tokens(conn, &pl, &item.tokens)?;
        set_tokens(conn, id, &tokens)?;
    }
    Ok(items.len())
}

/// Sentences in open courses with no tokens yet.
pub fn unannotated_count(conn: &mut Conn) -> Result<i64> {
    Ok(diesel::sql_query(
        "SELECT count(DISTINCT s.id) AS n FROM sentences s
           JOIN course_lessons cl ON cl.lesson_id = s.lesson_id
           JOIN courses c ON c.id = cl.course_id AND c.closed_at IS NULL
          WHERE NOT EXISTS (SELECT 1 FROM sentence_tokens t WHERE t.sentence_id = s.id)",
    )
    .get_result::<Count>(conn)?
    .n)
}

/// Unannotated sentences, a page of them, for the tutor: (id, Spanish,
/// English, course).
pub fn unannotated(conn: &mut Conn, course_id: Option<CourseId>, limit: i64) -> Result<Vec<(String, String, String, String)>> {
    #[derive(QueryableByName)]
    struct Row {
        #[diesel(sql_type = diesel::sql_types::Text)]
        id: String,
        #[diesel(sql_type = diesel::sql_types::Text)]
        pl: String,
        #[diesel(sql_type = diesel::sql_types::Text)]
        en: String,
        #[diesel(sql_type = diesel::sql_types::Text)]
        course: String,
    }
    let course = course_id.map(|c| c.to_string()).unwrap_or_default();
    let rows: Vec<Row> = diesel::sql_query(
        "SELECT DISTINCT s.id AS id, s.pl AS pl, s.en AS en, c.title_en AS course FROM sentences s
           JOIN course_lessons cl ON cl.lesson_id = s.lesson_id
           JOIN courses c ON c.id = cl.course_id AND c.closed_at IS NULL
          WHERE NOT EXISTS (SELECT 1 FROM sentence_tokens t WHERE t.sentence_id = s.id) AND (?1 = '' OR c.id = ?1)
         ORDER BY course, id LIMIT ?2",
    )
    .bind::<diesel::sql_types::Text, _>(course)
    .bind::<diesel::sql_types::BigInt, _>(limit.clamp(1, 200))
    .load(conn)?;
    Ok(rows.into_iter().map(|r| (r.id, r.pl, r.en, r.course)).collect())
}

/// The token vocabulary as the tutor's tool schema describes it.
pub fn token_schema() -> serde_json::Value {
    let keys = |list: &[(&'static str, &'static str)]| list.iter().map(|(k, _)| *k).collect::<Vec<_>>();
    serde_json::json!({
        "type": "array",
        "description": "The sentence word by word: one token per word, in order, punctuation left out.",
        "items": {
            "type": "object",
            "properties": {
                "form": { "type": "string", "description": "The word as written in the sentence" },
                "lemma": { "type": "string", "description": "Its dictionary form" },
                "word_id": { "type": "string", "pattern": "^wd_[0-7][0-9a-hjkmnp-tv-z]{25}$", "description": "The learner's word it is, when known" },
                "pos": { "type": "string", "enum": keys(POS) },
                "case": { "type": "string", "enum": keys(CASES_LIST) },
                "number": { "type": "string", "enum": keys(NUMBERS_LIST) },
                "gender": { "type": "string", "enum": keys(GENDERS) },
                "person": { "type": "string", "enum": keys(PERSONS) },
                "tense": { "type": "string", "enum": keys(TENSES) },
                "aspect": { "type": "string", "enum": keys(ASPECTS) },
                "mood": { "type": "string", "enum": keys(MOODS) },
                "reason": { "type": "string", "enum": REASONS.iter().map(|r| r.key).collect::<Vec<_>>(), "description": "Why it has this form" }
            },
            "required": ["form", "lemma", "pos"]
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_vocabulary_is_well_formed() {
        assert!(TAGS.len() >= 60, "{}", TAGS.len());
        let keys: std::collections::HashSet<_> = TAGS.iter().map(|t| t.key).collect();
        assert_eq!(keys.len(), TAGS.len(), "no two tags share a key");
        for t in TAGS {
            assert!(t.key.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'), "{}", t.key);
            assert!(!t.name.is_empty() && t.explain.len() > 10, "{}", t.key);
            assert_eq!(by_id(id_of(t.key)).map(|x| x.key), Some(t.key));
        }
        assert_eq!(id_of("ser-estar"), id_of("ser-estar"));
        assert!(id_of("ser-estar").to_string().starts_with("gr_"));
    }

    #[test]
    fn unknown_tags_are_named_and_duplicates_dropped() {
        let ok = validate(&["Ser-Estar".into(), "preterite".into(), "ser-estar".into()]).unwrap();
        assert_eq!(ok.iter().map(|t| t.key).collect::<Vec<_>>(), ["ser-estar", "preterite"]);
        let err = validate(&["preterite".into(), "ablative".into()]).unwrap_err().to_string();
        assert!(err.contains("ablative") && !err.contains("preterite,"), "{err}");
    }

    #[test]
    fn reasons_and_values_are_well_formed() {
        let keys: std::collections::HashSet<_> = REASONS.iter().map(|r| r.key).collect();
        assert_eq!(keys.len(), REASONS.len());
        for r in REASONS {
            if let Some(case) = r.case {
                assert!(CASES_LIST.iter().any(|(k, _)| *k == case), "{}", r.key);
            }
        }
        // The preposition reasons are grammar tags too (the Structures page
        // links them).
        assert!(by_key("personal-a").is_some() && reason("personal-a").is_some());
        assert_eq!(words_of("¡Café, con leche!").iter().map(|(w, _)| w.as_str()).collect::<Vec<_>>(), ["Café", "con", "leche"]);
        assert_eq!(value_label("reason", "personal-a"), "a person as the object → a");
    }
}
