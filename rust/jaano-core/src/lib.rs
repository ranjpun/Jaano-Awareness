//! Jaano Awareness verdict engine.
//!
//! This crate is the single source of truth for how a label is read: text normalisation, the
//! negation and compound-word rules, keyword scanning (longest term first, each term matching
//! whole words with an optional plural), the strict cheese-rennet rule, the diet classes and the
//! cheese coagulant evidence ladder. It also has the small helpers the map uses (safe links,
//! opening hours, distances). The website calls it through `jaano-wasm`.

use once_cell::sync::Lazy;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use unicode_normalization::UnicodeNormalization;

pub mod hours;
pub use hours::{classify_place, open_now};

// ---------------------------------------------------------------------------------------------
// entries and classes

/// One ledger or Verified Index entry. Only the fields the engine needs are typed; the rest of
/// the record stays with the page.
#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct Entry {
    #[serde(default)]
    pub n: String,
    #[serde(default)]
    pub kw: Vec<String>,
    #[serde(default)]
    pub v: String,
    #[serde(default)]
    pub g: String,
    #[serde(default)]
    pub o: Option<String>,
    #[serde(default)]
    pub s: Option<String>,
    #[serde(default)]
    pub c: Option<String>,
    #[serde(default)]
    pub eo: Option<Value>,
    #[serde(default)]
    pub ch: Option<Value>,
    #[serde(default)]
    pub chv: Option<Value>,
}

fn truthy(v: &Option<Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Number(n)) => n.as_f64().map(|x| x != 0.0).unwrap_or(false),
        Some(Value::String(s)) => !s.is_empty(),
        Some(_) => true,
    }
}

/// The six diet classes, mildest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Klass {
    Vegan,
    Veg,
    Lacto,
    Check,
    Egg,
    Nonveg,
}

impl Klass {
    pub fn as_str(self) -> &'static str {
        match self {
            Klass::Vegan => "vegan",
            Klass::Veg => "veg",
            Klass::Lacto => "lacto",
            Klass::Check => "check",
            Klass::Egg => "egg",
            Klass::Nonveg => "nonveg",
        }
    }
}

static DAIRY_RX: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)dairy|milk|whey|casein|lactose|lactalbumin|butter|ghee|cream|yogh?urt|curd|paneer|cheese|kefir|lassi|khoa|khoya|dahi|colostrum|lactoferrin").unwrap()
});

/// Same rule as the page: egg first, then non-veg, vegan, dairy-or-not, otherwise "check".
pub fn klass(e: &Entry) -> Klass {
    if truthy(&e.eo) {
        return Klass::Egg;
    }
    if e.g == "no" {
        return Klass::Nonveg;
    }
    if e.v == "yes" {
        return Klass::Vegan;
    }
    if e.g == "yes" {
        let first = e.s.as_deref().unwrap_or("").split('.').next().unwrap_or("");
        let hay = format!("{} {} {}", e.o.as_deref().unwrap_or(""), e.n, first);
        return if DAIRY_RX.is_match(&hay) { Klass::Lacto } else { Klass::Veg };
    }
    Klass::Check
}

/// Worst class among the hits (non-veg beats egg beats check beats lacto beats veg beats vegan).
pub fn worst(ks: &[Klass]) -> Option<Klass> {
    ks.iter().copied().max_by_key(|k| match k {
        Klass::Vegan => 0,
        Klass::Veg => 1,
        Klass::Lacto => 2,
        Klass::Check => 3,
        Klass::Egg => 4,
        Klass::Nonveg => 5,
    })
}

// ---------------------------------------------------------------------------------------------
// normalisation

/// Lower-case, strip accents, and unify British/American spellings, exactly like the page's `norm`.
pub fn norm(s: &str) -> String {
    let lower = s.to_lowercase();
    let stripped: String = lower.nfd().filter(|c| !('\u{0300}'..='\u{036f}').contains(c)).collect();
    static COLOUR: Lazy<Regex> = Lazy::new(|| Regex::new("colou?r").unwrap());
    let t = stripped.replace("flavor", "flavour");
    let t = COLOUR.replace_all(&t, "colour").into_owned();
    t.replace("yogurt", "yoghurt").replace('\u{2019}', "'")
}

/// Negations, free-from claims and compound words that would otherwise trigger a false match.
/// The order matters and mirrors the page.
static NEUTRALISE: Lazy<Vec<(Regex, &'static str)>> = Lazy::new(|| {
    let rules: &[(&str, &str)] = &[
        (r"(?i)\b(vegan|plant[- ]based|aquafaba)\s+(mayo|mayonnaise)\b", " veganmayo "),
        (r"(?i)\b(veg|eggless|egg[- ]free|egg[- ]less|without egg)\s+(mayo|mayonnaise)\b", " vegmayo "),
        (r"(?i)\b([a-z0-9]+)\s*-\s*free\b", " ${1}free "),
        (r"(?i)\b(egg|eggs|dairy|milk|lactose|fish|meat|gelatine?|ghee|butter|animal|honey|cheese|chicken|beef|pork|anchovy)\s+free\b", " ${1}free "),
        (r"(?i)\b(vegan|dairyfree|milkfree|plant[- ]based|nondairy|non-dairy|cashew|nut)\s+(cheese|cheeses|cream|butter|milk|yoghurt|yogurt)\b", " plant${2} "),
        (r"(?i)\b(meatfree|meatless|vegan|vegetarian|veggie|plant[- ]based|soy|soya|tofu|mock|faux|vegetable)\s+(sausages?|burgers?|mince|chicken|nuggets?|bacon|meatballs?|ham|chunks|pieces|fillets?|meat|patty|patties)\b", " plantmeat "),
        (r"(?i)\bomega[- ]?3s?\s*\(?\s*(from\s+)?(algal|algae|flax|linseed|chia)[a-z ]*\)?", " algal oil "),
        (r"(?i)\blamb'?s\s+lettuce\b", " cornsalad "),
        (r"(?i)\bturkey\s+berr(y|ies)\b", " turkeyberry "),
        (r"(?i)\b(duck|plum)\s+sauce\b", " plumsauce "),
        (r"(?i)\b(made in|product of|origin:?)\s+turkey\b", " madeinturkiye "),
        (r"(?i)\b(no|without|zero|non)[- ](added[- ])?(egg|eggs|dairy|milk|fish|meat|gelatine?|ghee|butter|cheese|animal rennet)\b", " no${3} "),
        (r"(?i)\beggless\b", " eggfree "),
        (r"(?i)\b(soy|soya|sunflower|rapeseed|canola)\s+lecithin\b", " plantlecithin "),
        (r"(?i)\b(beef|beefsteak)\s+tomato(es)?\b", " beeftomato "),
        (r"(?i)\bhot\s*dog\s+(buns?|rolls?)\b", " bun "),
        (r"(?i)\b(chicken|hen) of the woods\b", " mushroom "),
        (r"(?i)(coconut|almond|soy|soya|oat|rice|cashew|hemp|plant|pea|flax|macadamia|hazelnut|walnut|sesame)\s+(milk|cream|yoghurt|drink|cheese)", "${1}${2}"),
        (r"(?i)(cocoa|shea|peanut|apple|almond|cashew|sunflower|seed)\s+butter", "${1}butter"),
        (r"(?i)butter\s+beans?", "butterbeans"),
        (r"(?i)cream\s+of\s+tartar", "creamoftartar"),
        (r"(?i)milk\s+thistle", "milkthistle"),
        (r"(?i)(egg\s*plant)", "aubergine"),
        (r"(?i)(vegetarian|vegan)\s+(rennet)", "${1}${2}"),
        (r"(?i)(may contain|produced in a (factory|facility)[^.;]*|traces of|made on (the )?same (line|equipment)[^.;]*)[^.;]*", " maycontainallergen "),
    ];
    rules.iter().map(|(p, r)| (Regex::new(&ascii_word(p)).expect(p), *r)).collect()
});

/// JavaScript's `\b` is ASCII-only; make Rust's match it.
fn ascii_word(p: &str) -> String {
    p.replace(r"\b", r"(?-u:\b)")
}


// ---------------------------------------------------------------------------------------------
// INS numbers

const INS_CLASS: &str = "(?:emulsifiers?|stabili[sz]ers?|thickeners?|thickening agents?|raising agents?|leavening agents?|acidity regulators?|preservatives?|antioxidants?|colou?rs?|colouring|flavou?r enhancers?|gelling agents?|humectants?|firming agents?|anti-?caking agents?|sweeteners?|glazing agents?|improvers?|flour treatment agents?|acidulants?|bulking agents?|sequestrants?|foaming agents?)";
const INS_NUM: &str = r"[0-9]{3,4}[a-f]?(?:[ ]*\([ivx]{1,4}\))?";
const INS_SEP: &str = "[ ]*(?:,|&|and)[ ]*";

static INS_CODE: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)(?-u:\b)ins[ ]*(?:no\.?[ ]*)?:?[ ]*([0-9]{3,4}[a-f]?)(?-u:\b)").unwrap());
static INS_BRACKET: Lazy<Regex> = Lazy::new(|| Regex::new(&format!(r"(?i)(?-u:\b)({INS_CLASS}[ ]*:?[ ]*)([(\[])((?:[^()\[\]]|\([ivx]{{1,4}}\))*)([)\]])")).unwrap());
static INS_BARE: Lazy<Regex> = Lazy::new(|| Regex::new(&format!(r"(?i)(?-u:\b)({INS_CLASS}[ ]*:?[ ]*)({INS_NUM}(?:{INS_SEP}{INS_NUM})*)([^a-zA-Z0-9%]|$)")).unwrap());
static INS_ONE: Lazy<Regex> = Lazy::new(|| Regex::new(&format!(r"(?i)^([ ]*)({INS_NUM})([ ]*)$")).unwrap());
static INS_SEP_RX: Lazy<Regex> = Lazy::new(|| Regex::new(&format!("(?i){INS_SEP}")).unwrap());

fn ins_item(x: &str) -> String {
    INS_ONE.replace(x, "${1}E${2}${3}").into_owned()
}

/// INS / E numbers written without the E (Indian, Codex and many Asian labels): "INS 471" → E471,
/// and bare numbers in an additive class, "emulsifiers [322(i), 471]" → "emulsifiers [E322(i), E471]".
/// Same rules as the page's `insNumbers`.
pub fn ins_numbers(t: &str) -> String {
    let t = INS_CODE.replace_all(t, "E${1}");
    let t = INS_BRACKET.replace_all(&t, |c: &regex::Captures| {
        format!("{}{}{}{}", &c[1], &c[2], c[3].split(',').map(ins_item).collect::<Vec<_>>().join(","), &c[4])
    });
    INS_BARE
        .replace_all(&t, |c: &regex::Captures| {
            let nums = &c[2];
            let mut out = String::new();
            let mut last = 0;
            for m in INS_SEP_RX.find_iter(nums) {
                out.push_str(&ins_item(&nums[last..m.start()]));
                out.push_str(m.as_str());
                last = m.end();
            }
            out.push_str(&ins_item(&nums[last..]));
            format!("{}{}{}", &c[1], out, &c[3])
        })
        .into_owned()
}

pub fn neutralise(text: &str) -> String {
    let mut t = format!(" {} ", norm(&ins_numbers(text)));
    for (re, rep) in NEUTRALISE.iter() {
        t = re.replace_all(&t, *rep).into_owned();
    }
    t
}

static VEG_RENNET: Lazy<Regex> = Lazy::new(|| {
    Regex::new(&ascii_word(r"vegetarianrennet|veganrennet|microbial (rennet|enzymes?|coagulant)|non[- ]animal (rennet|enzymes?|coagulant)|(vegetable|plant|thistle|cardoon) (rennet|coagulant)|fermentation[- ]produced chymosin|recombinant chymosin|\bfpc\b")).unwrap()
});

// ---------------------------------------------------------------------------------------------
// the scanner

struct Term {
    term: String,
    entry: usize,
}

/// A loaded ledger, ready to scan labels.
pub struct Engine {
    pub entries: Vec<Entry>,
    pub klasses: Vec<Klass>,
    terms: Vec<Term>,
    chv: Option<usize>,
}

fn is_word(c: u8) -> bool {
    c.is_ascii_lowercase() || c.is_ascii_digit()
}
fn is_word_ci(c: u8) -> bool {
    c.is_ascii_alphanumeric()
}

/// `(^|[^a-z0-9])TERM(?:s|es)?([^a-z0-9]|$)`, case-insensitive, as in the page.
fn term_matches(body: &str, term: &str) -> bool {
    let b = body.as_bytes();
    let tb = term.as_bytes();
    if tb.is_empty() {
        return false;
    }
    let lower_b: Vec<u8> = b.iter().map(|c| c.to_ascii_lowercase()).collect();
    let lower_t: Vec<u8> = tb.iter().map(|c| c.to_ascii_lowercase()).collect();
    let mut start = 0;
    while start + lower_t.len() <= lower_b.len() {
        let Some(pos) = find(&lower_b[start..], &lower_t) else { return false };
        let i = start + pos;
        let before_ok = i == 0 || !is_word(lower_b[i - 1]) && !is_word_ci(b[i - 1]);
        if before_ok {
            let after = i + lower_t.len();
            let ok_at = |j: usize| j >= lower_b.len() || !is_word_ci(b[j]);
            if ok_at(after)
                || (after < lower_b.len() && lower_b[after] == b's' && ok_at(after + 1))
                || (after + 1 < lower_b.len() && lower_b[after] == b'e' && lower_b[after + 1] == b's' && ok_at(after + 2))
            {
                return true;
            }
        }
        start = i + 1;
    }
    false
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.len() > hay.len() {
        return None;
    }
    let first = needle[0];
    let mut i = 0;
    while i + needle.len() <= hay.len() {
        match hay[i..hay.len() - needle.len() + 1].iter().position(|&c| c == first) {
            None => return None,
            Some(p) => {
                i += p;
                if &hay[i..i + needle.len()] == needle {
                    return Some(i);
                }
                i += 1;
            }
        }
    }
    None
}

static MAY_CONTAIN_START: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?i)^(may contain|traces of|produced in|made on|manufactured in)").unwrap());

/// One part of a split ingredient list and what it matched.
#[derive(Debug, Clone, Serialize)]
pub struct Part {
    pub text: String,
    pub warning: bool,
    pub hits: Vec<usize>,
    pub worst: Option<Klass>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Analysis {
    pub parts: Vec<Part>,
    pub hits: Vec<usize>,
    pub worst: Option<Klass>,
    pub count: usize,
    pub unknown: Vec<String>,
}

impl Engine {
    /// Build from entries in page order (the index of each entry is its id on the page).
    pub fn new(entries: Vec<Entry>) -> Engine {
        let klasses: Vec<Klass> = entries.iter().map(klass).collect();
        let mut terms = Vec::new();
        for (i, e) in entries.iter().enumerate() {
            if e.n.to_lowercase().starts_with("'may contain") {
                continue;
            }
            let mut seen = std::collections::HashSet::new();
            for k in &e.kw {
                let t = norm(k);
                if t.chars().count() < 3 || !seen.insert(t.clone()) {
                    continue;
                }
                terms.push(Term { term: t, entry: i });
            }
        }
        // longest first; ties keep page order (a stable sort, like Array.prototype.sort)
        terms.sort_by(|a, b| b.term.encode_utf16().count().cmp(&a.term.encode_utf16().count()));
        let chv = entries.iter().position(|e| truthy(&e.chv));
        Engine { entries, klasses, terms, chv }
    }

    pub fn from_json(json: &str) -> Result<Engine, serde_json::Error> {
        Ok(Engine::new(serde_json::from_str(json)?))
    }

    /// The entries a piece of label text matches, in the order the page finds them.
    pub fn scan(&self, text: &str) -> Vec<usize> {
        if text.is_empty() {
            return vec![];
        }
        let body = neutralise(text);
        let mut hits = Vec::new();
        let mut seen = std::collections::HashSet::new();
        let mut covered: Vec<&str> = Vec::new();
        for t in &self.terms {
            if covered.iter().any(|m| m.contains(t.term.as_str())) {
                continue;
            }
            if !seen.contains(&t.entry) && term_matches(&body, &t.term) {
                seen.insert(t.entry);
                covered.push(&t.term);
                hits.push(t.entry);
            }
        }
        if VEG_RENNET.is_match(&body) && hits.iter().any(|&i| truthy(&self.entries[i].ch)) {
            static RENNET_NAMES: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)^animal rennet$|^rennet \(unspecified\)$").unwrap());
            let mut out: Vec<usize> = hits
                .into_iter()
                .filter(|&i| !truthy(&self.entries[i].ch) && !RENNET_NAMES.is_match(&self.entries[i].n))
                .collect();
            if let Some(v) = self.chv {
                if !out.contains(&v) {
                    out.push(v);
                }
            }
            return out;
        }
        hits
    }

    pub fn worst_of(&self, hits: &[usize]) -> Option<Klass> {
        worst(&hits.iter().map(|&i| self.klasses[i]).collect::<Vec<_>>())
    }

    /// Split an ingredient list and classify every part, as the label checker does.
    pub fn analyze(&self, text: &str) -> Analysis {
        let text = ins_numbers(text);
        let parts_txt: Vec<String> = split_ingredients(&text).into_iter().take(400).collect();
        let mut all: Vec<usize> = Vec::new();
        let mut parts = Vec::new();
        let mut unknown: Vec<String> = Vec::new();
        static CLEAN: Lazy<Regex> = Lazy::new(|| Regex::new(r"\(.*?\)|\[.*?\]|[\d.,]+\s*%|[*:]").unwrap());
        static WS: Lazy<Regex> = Lazy::new(|| Regex::new(r"\s+").unwrap());
        for p in parts_txt {
            if MAY_CONTAIN_START.is_match(&p) {
                parts.push(Part { text: p, warning: true, hits: vec![], worst: None });
                continue;
            }
            let h = self.scan(&p);
            for &i in &h {
                if !all.contains(&i) {
                    all.push(i);
                }
            }
            if h.is_empty() {
                let u = WS.replace_all(&CLEAN.replace_all(&p, " "), " ").trim().to_string();
                let n = u.chars().count();
                if (3..=40).contains(&n) && u.chars().any(|c| c.is_ascii_alphabetic()) && !unknown.contains(&u) {
                    unknown.push(u);
                }
            }
            let w = self.worst_of(&h);
            parts.push(Part { text: p, warning: false, hits: h, worst: w });
        }
        unknown.truncate(40);
        let count = parts.len();
        let worst = self.worst_of(&all);
        Analysis { parts, hits: all, worst, count, unknown }
    }
}

/// Split on commas, semicolons, bullets, new lines and full stops at depth 0 of brackets.
pub fn split_ingredients(text: &str) -> Vec<String> {
    static LEAD: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)^(ingredients?|contains?|zutaten|ingr[eé]dients)\s*[:\-]\s*").unwrap());
    static WS: Lazy<Regex> = Lazy::new(|| Regex::new(r"\s+").unwrap());
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut depth: i32 = 0;
    let mut cur = String::new();
    let push = |cur: &mut String, out: &mut Vec<String>| {
        let t = WS.replace_all(cur, " ").trim().to_string();
        if !t.is_empty() {
            out.push(t);
        }
        cur.clear();
    };
    for (idx, &ch) in chars.iter().enumerate() {
        if ch == '(' || ch == '[' {
            depth += 1;
        } else if ch == ')' || ch == ']' {
            depth = (depth - 1).max(0);
        }
        let sep = matches!(ch, ',' | ';' | '\n' | '\u{2022}' | '\u{00b7}' | '|');
        let next_ws = chars.get(idx + 1).map(|c| c.is_whitespace()).unwrap_or(true);
        let full_stop = ch == '.' && next_ws && !cur.chars().last().map(|c| c.is_ascii_digit()).unwrap_or(false);
        if depth == 0 && (sep || full_stop) {
            push(&mut cur, &mut out);
        } else {
            cur.push(ch);
        }
    }
    push(&mut cur, &mut out);
    out.into_iter().map(|t| LEAD.replace(&t, "").into_owned()).filter(|t| !t.is_empty()).collect()
}

// ---------------------------------------------------------------------------------------------
// cheese coagulant evidence ladder

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Coagulant {
    pub cls: &'static str,
    pub why: String,
}

/// What a label says about the cheese coagulant: animal, microbial, FPC (kept separate), plant,
/// non-animal of unstated type, acid-set, whey (follows its source cheese) or not confirmed.
pub fn coagulant_info(text: &str) -> Option<Coagulant> {
    let b = neutralise(text);
    let rx = |p: &str| Regex::new(&ascii_word(p)).unwrap().is_match(&b);
    if !rx("cheese|rennet|chymosin|coagulant|whey|enzyme|paneer|ricotta|curd|mozzarella|cheddar|parmesan") {
        return None;
    }
    let animal = rx(r"animal rennet|calf rennet|lamb rennet|kid rennet|veal rennet|animal enzymes?|pepsin|lamb paste|rennet \(animal\)");
    let microbial = rx("microbial (rennet|enzymes?|coagulant)|rhizomucor|mucor miehei");
    let fpc = rx(r"fermentation[- ]produced chymosin|recombinant chymosin|\bfpc\b");
    let plant = rx("(vegetable|plant|thistle|cardoon) (rennet|coagulant)|cynara");
    let nonanimal = rx("non[- ]animal (rennet|enzymes?|coagulant)|vegetarianrennet|veganrennet");
    let claim = rx(r"suitable for vegetarians|vegetarian society|green dot|v-label|\bvegetarian\b");
    let vague = rx(r"\brennet\b|\benzymes?\b|coagulant");
    let whey = rx(r"\bwhey\b");
    let acid = rx("paneer|chhena|citric acid|lemon juice|vinegar|lactic acid");
    let (cls, mut why): (&str, String) = if animal {
        ("animal", "The text names an animal coagulant.".into())
    } else if microbial && fpc {
        ("microbial", "Both microbial rennet and FPC are named. Both are non-animal, but FPC is not conventional microbial rennet.".into())
    } else if microbial {
        ("microbial", "The text names microbial rennet or a microbial enzyme.".into())
    } else if fpc {
        ("fpc", "The text names fermentation-produced chymosin (FPC). It is made by genetically engineered microorganisms and is not conventional microbial rennet. No animal is killed.".into())
    } else if plant {
        ("plant", "The text names a plant (thistle or cardoon) coagulant.".into())
    } else if nonanimal {
        ("non_animal_unspecified", "The text says the rennet is non-animal or vegetarian, but not whether it is microbial or FPC.".into())
    } else if vague {
        let mut w = String::from("Only 'rennet', 'enzymes' or 'coagulant' is listed, without the source.");
        if claim {
            w.push_str(" A vegetarian claim on its own does not confirm the coagulant.");
        }
        ("unconfirmed", w)
    } else if acid && !whey {
        ("acid_set", "Set with acid or culture; no rennet is listed.".into())
    } else if whey {
        ("follows_cheese", "Whey is listed. Its coagulant is whatever the source cheese used, and that is rarely stated. Acid whey (from Greek yogurt, cottage cheese, paneer) and native milk-filtered whey involve no rennet.".into())
    } else if claim {
        ("unconfirmed", "There is a vegetarian claim, but the coagulant isn't named, so it is not confirmed.".into())
    } else {
        return None;
    };
    if whey && cls != "follows_cheese" {
        why.push_str(" Whey in the list follows its source cheese's coagulant, which is usually not stated.");
    }
    Some(Coagulant { cls, why })
}

// ---------------------------------------------------------------------------------------------
// map helpers

/// Only http(s) links survive; a bare domain gets https://. Crowd-edited map data can hold
/// `javascript:` or other schemes, which are dropped. Parsing follows the WHATWG URL standard,
/// as browsers do, so the result matches the page's `new URL(u).href`.
pub fn safe_url(u: &str) -> String {
    let u = u.trim();
    if u.is_empty() {
        return String::new();
    }
    static SCHEME: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)^[a-z][a-z0-9+.-]*:").unwrap());
    static HTTP: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)^https?://").unwrap());
    let full = if HTTP.is_match(u) {
        u.to_string()
    } else if SCHEME.is_match(u) {
        return String::new();
    } else {
        format!("https://{u}")
    };
    match url::Url::parse(&full) {
        Ok(x) if x.scheme() == "http" || x.scheme() == "https" => x.as_str().to_string(),
        _ => String::new(),
    }
}

/// Great-circle distance in metres.
pub fn distance_m(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let r = 6_371_008.8_f64;
    let (p1, p2) = (lat1.to_radians(), lat2.to_radians());
    let dp = (lat2 - lat1).to_radians();
    let dl = (lon2 - lon1).to_radians();
    let a = (dp / 2.0).sin().powi(2) + p1.cos() * p2.cos() * (dl / 2.0).sin().powi(2);
    2.0 * r * a.sqrt().asin()
}

#[cfg(test)]
mod tests;
