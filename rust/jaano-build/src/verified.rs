//! The Verified Index: EU additives, medicine excipients and hidden animal sources, each with
//! its official sources. Reads tools/verified/*.tsv and the Open Food Facts additives taxonomy,
//! writes data/verified-index.json and the block between /*VI_START*/ and /*VI_END*/.

use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

static SRC: &[(&str, &str, &str)] = &[
    ("EU1333", "EU Reg. 1333/2008 Annex II: Union list of authorised food additives", "https://eur-lex.europa.eu/eli/reg/2008/1333/oj"),
    ("EU231", "EU Reg. 231/2012: specifications for food additives", "https://eur-lex.europa.eu/eli/reg/2012/231/oj"),
    ("EU2022", "EU Reg. 2022/63: titanium dioxide (E171) removed from the Union list", "https://eur-lex.europa.eu/eli/reg/2022/63/oj"),
    ("EU1334", "EU Reg. 1334/2008 on flavourings (source materials may be vegetable, animal or microbial)", "https://eur-lex.europa.eu/eli/reg/2008/1334/oj"),
    ("EU1169", "EU Reg. 1169/2011 on food information (allergen labelling of egg, milk, fish)", "https://eur-lex.europa.eu/eli/reg/2011/1169/oj"),
    ("FDA101", "US FDA 21 CFR 101.22: natural flavor may include meat, seafood, poultry, eggs or dairy", "https://www.ecfr.gov/current/title-21/section-101.22"),
    ("SPS", "NHS Specialist Pharmacy Service: Avoiding animal contents within medicines", "https://sps.nhs.uk/articles/avoiding-animal-contents-within-medicines/"),
    // the 2019 UKMi Q&A link no longer resolves; SPS current guidance replaces it (same entry as SPS, listed once)
    ("SPSQA", "NHS Specialist Pharmacy Service: Avoiding animal contents within medicines", "https://sps.nhs.uk/articles/avoiding-animal-contents-within-medicines/"),
    ("VSOC", "The Vegan Society: Practical considerations for vegan-friendly medicines", "https://www.vegansociety.com/node/130863"),
    ("PJ", "The Pharmaceutical Journal: Going vegan, the rise of animal-free medicines", "https://pharmaceutical-journal.com/article/feature/going-vegan-the-rise-of-animal-free-medicines"),
    ("BMJ", "Tatham & Patel, BMJ 2014: animal-derived excipients in the 100 most prescribed medicines", "https://pmc.ncbi.nlm.nih.gov/articles/PMC4173731"),
    ("UKHSA", "UKHSA: Guide to the use of human and animal products in vaccines", "https://www.gov.uk/government/publications/use-of-human-and-animal-products-in-vaccines/guide-to-the-use-of-human-and-animal-products-in-vaccines"),
    ("GEL", "UKHSA: Vaccines and porcine gelatine", "https://www.gov.uk/government/publications/vaccines-and-porcine-gelatine/vaccines-and-porcine-gelatine"),
    ("GLOS", "Gloucestershire Hospitals NHS: Drugs of animal origin guidance", "https://www.gloshospitals.nhs.uk/documents/26266/Drugs_of_Animal_Origin_Guidance.pdf"),
    ("IID", "US FDA Inactive Ingredient Database (excipients in approved drugs)", "https://www.fda.gov/drugs/drug-approvals-and-databases/inactive-ingredients-database-download"),
    ("EMA", "EMA: Annex on excipients with known effect in the labelling and package leaflet", "https://www.ema.europa.eu/en/annex-european-commission-guideline-excipients-labelling-and-package-leaflet-medicinal-products-human-use"),
    ("CDC", "CDC Pink Book Appendix B: Vaccines (vaccine ingredient tables)", "https://www.cdc.gov/pinkbook/hcp/table-of-contents/appendix-b-vaccines.html"),
    ("VRG", "Vegetarian Resource Group: Guide to Food Ingredients", "https://www.vrg.org/ingredients/index.php"),
];

fn src(k: &str) -> (String, String) {
    match SRC.iter().find(|s| s.0 == k) {
        Some(s) => (s.1.into(), s.2.into()),
        None => panic!("unknown source key {k:?}: add it to SRC in rust/jaano-build/src/verified.rs"),
    }
}

/// verdict code → (vegan, vegetarian, egg)
fn verdict(v: &str) -> (&'static str, &'static str, bool) {
    match v {
        "V" => ("yes", "yes", false),
        "C" => ("maybe", "maybe", false),
        "L" | "G" => ("no", "yes", false),
        "E" => ("no", "no", true),
        "N" => ("no", "no", false),
        _ => panic!("unknown verdict {v:?}"),
    }
}
fn kill(v: &str) -> &'static str {
    match v { "V" => "none", "C" => "depends", "L" | "G" | "E" => "no", _ => "yes" }
}
fn kn(k: &str) -> &'static str {
    match k {
        "none" => "No animal involved.",
        "depends" => "Depends on the source the maker used: plant, mineral, synthetic or microbial versions involve no animal; animal versions come from slaughtered animals.",
        "no" => "Taken from living animals; no animal is killed to obtain it.",
        "egg" => "No animal is killed to collect eggs, but egg counts as non-vegetarian under this site's egg rule (switch to 'Vegetarian + egg' if egg is fine for you).",
        _ => "Comes from slaughtered or killed animals, fish or insects.",
    }
}
fn summary(v: &str) -> &'static str {
    match v {
        "V" => "No animals are involved. Safe for vegans.",
        "C" => "It can be plant, synthetic or animal-derived. Ask the maker or look for a vegan/vegetarian claim.",
        "L" => "Dairy-derived: fine for lacto-vegetarians, not vegan.",
        "G" => "An animal product taken without killing (bees or sheep): vegetarian, not vegan.",
        "E" => "Egg-derived: not vegan, and non-vegetarian under this site's egg rule.",
        _ => "Comes from killed animals, fish or insects: non-vegetarian.",
    }
}

/// Words too generic to be scan keywords.
static STOP: Lazy<HashSet<&'static str>> = Lazy::new(|| {
    [
        "sugar", "salt", "water", "alcohol", "starch", "oil", "fat", "colour", "color", "flavour", "flavouring", "flavourings",
        "flavoring", "flavor", "white sugar", "cane sugar", "granulated sugar", "brown sugar", "soft brown sugar", "light brown sugar",
        "icing sugar", "powdered sugar", "confectioner's sugar", "pastry", "bread", "sliced bread", "pasta", "spaghetti", "penne",
        "chips", "fries", "chocolate", "dark chocolate", "sponge", "margarine", "spread", "soap", "toothpaste", "lipstick", "lip gloss",
        "candles", "tallow candles", "gum base", "energy drink", "batter", "sucrose", "glucose", "saccharose", "dextrin", "fortified cereal",
        "fruit wax", "edible glitter", "lustre dust", "natural colour", "red colour", "pink colour", "mel", "chalk", "saline",
        // qualifiers that come from bracketed parts of names, e.g. "Musk (natural)", "Calcium (bone meal)": on a label
        // they mean something else ("natural flavour", "calcium 120 mg", "blood orange", "for topical use")
        "natural", "animal", "animals", "calcium", "sodium", "potassium", "magnesium", "iron", "zinc", "dark", "dried", "fruit",
        "flavoured", "fortified", "topical", "british", "blood", "powdered", "linear", "acidic", "capsules", "capsule", "bovine",
        "equine", "human", "mixed", "synthetic", "liquid", "soft", "hard", "white", "yellow", "red", "green", "black",
        "cosmetic", "cosmetics", "vaccine", "vaccines", "food", "foods", "supplement", "supplements", "pharmaceutical",
        "unspecified", "mallow", "ceylon", "bengal", "plant", "vegetable", "microbial", "fish", "milk", "egg", "eggs",
    ]
    .into_iter()
    .collect()
});

/// Everyday words that must keep their meaning on food labels (the general ledger entry keeps them).
static KW_BLOCK: &[&str] = &[
    "insulin", "albumin", "squalene", "omega-3", "omega 3", "salmon", "dha", "fish oil", "gelatin", "gelatine", "honey",
    "beeswax", "lanolin", "shellac", "carmine", "cochineal", "lecithin", "whey", "casein", "lactose", "glycerin", "glycerol",
];
static KW_KEEP: &[(&str, &[&str])] = &[
    ("E901 Beeswax, white and yellow", &["beeswax"]),
    ("E904 Shellac", &["shellac"]),
    ("E120 Cochineal, carminic acid, carmines", &["carmine", "cochineal"]),
    ("E322 Lecithins", &["lecithin"]),
    ("E422 Glycerol", &["glycerol", "glycerin"]),
    ("Lactose monohydrate", &["lactose"]),
    ("Lanolin", &["lanolin"]),
    ("Fish oil (pharmaceutical)", &["fish oil"]),
];

fn re(p: &str) -> Regex {
    Regex::new(p).unwrap()
}

fn norm(s: &str) -> String {
    static WS: Lazy<Regex> = Lazy::new(|| re(r"\s+"));
    WS.replace_all(&s.trim().to_lowercase(), " ").into_owned()
}

fn clean_name(s: &str) -> String {
    static R: Lazy<Regex> = Lazy::new(|| re(r"\s*\((pharmaceutical|food|excipient|food / gum base|food / cosmetics|supplements?|cosmetic|medical nutrition|vaccine [a-z ]+|hard capsule shell|soft capsule shell|tablet binder|suppository / pessary shell|oral dispersible film / gummy|nipple creams|eye ointments|eye drops|in medicines|unspecified|some|restaurant|commercial|traditional|claim only|cereal marshmallows|vitamin coatings|cheese|cask ale finings|sugar refining|set|household)\)"));
    R.replace_all(s, "").trim().to_string()
}

fn terms_from(name: &str, aliases: &str) -> Vec<String> {
    static SPLIT: Lazy<Regex> = Lazy::new(|| re(r"\s*/\s*|,\s*"));
    static COMMA: Lazy<Regex> = Lazy::new(|| re(r",\s*"));
    static PAREN: Lazy<Regex> = Lazy::new(|| re(r"\(([^)]*)\)"));
    static DROP_PAREN: Lazy<Regex> = Lazy::new(|| re(r"\s*\([^)]*\)"));
    let base = clean_name(name);
    let mut parts: Vec<String> = vec![base.clone()];
    parts.extend(SPLIT.split(&base).map(String::from));
    parts.extend(aliases.split(',').map(|x| x.trim().to_string()));
    for m in PAREN.captures_iter(&base) {
        parts.extend(COMMA.split(&m[1]).map(String::from));
    }
    let mut out: Vec<String> = Vec::new();
    for p in parts {
        let p = norm(&DROP_PAREN.replace_all(&p, ""));
        let unbalanced = p.matches('(').count() != p.matches(')').count();
        if p.chars().count() < 3 || STOP.contains(p.as_str()) || p == "—" || unbalanced {
            continue;
        }
        if !out.contains(&p) {
            out.push(p);
        }
    }
    out
}

#[derive(Default, Clone)]
struct Off {
    names: Vec<String>,
    vegan: Option<String>,
    efsa: Option<String>,
    efsa_url: Option<String>,
    wiki: Option<String>,
}

fn load_off(txt: &str) -> HashMap<String, Off> {
    static BLOCK: Lazy<Regex> = Lazy::new(|| re(r"\n\s*\n"));
    static HEAD: Lazy<Regex> = Lazy::new(|| re(r"(?m)^en:\s*(E\d{3,4}[a-z]?(?:\((?:i|ii|iii|iv|v|vi)\))?)\s*,?\s*(.*)$"));
    let mut off = HashMap::new();
    for b in BLOCK.split(txt) {
        let Some(m) = HEAD.captures(b) else { continue };
        let g = |k: &str| re(&format!(r"(?m)^{k}:en:\s*(.+)$")).captures(b).map(|c| c[1].to_string());
        off.insert(
            m[1].to_lowercase(),
            Off {
                names: m[2].split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect(),
                vegan: g("vegan"),
                efsa: g("efsa_evaluation"),
                efsa_url: g("efsa_evaluation_url"),
                wiki: g("wikipedia"),
            },
        );
    }
    off
}

fn rows(dir: &Path, f: &str) -> Vec<Vec<String>> {
    std::fs::read_to_string(dir.join(f))
        .unwrap_or_else(|e| panic!("{f}: {e}"))
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| l.split('|').map(|x| x.trim().to_string()).collect())
        .collect()
}

fn upper_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

#[allow(clippy::too_many_arguments)]
fn entry(name: &str, aka: &str, c: &str, fnc: &str, v: &str, frm: &str, how: &str, srcs: &[String], vicat: &str, ecode: &str, date: &str) -> Map<String, Value> {
    static DAIRY: Lazy<Regex> = Lazy::new(|| re(r"(?i)milk|whey|lactose|dairy|cheese|cream|butter"));
    let (vg, g, eo) = verdict(v);
    let kl = kill(v);
    let mut o = upper_first(frm);
    if v == "L" && !DAIRY.is_match(&o) {
        o.push_str(" (dairy)");
    }
    let mut seen_urls = HashSet::new();
    let sources: Vec<Value> = srcs.iter().map(|k| src(k)).filter(|(_, u)| seen_urls.insert(u.clone())).map(|(l, u)| json!({"label": l, "url": u})).collect();
    let mut e = Map::new();
    e.insert("n".into(), json!(name));
    e.insert("aka".into(), json!(aka));
    e.insert("c".into(), json!(c));
    e.insert("s".into(), json!(format!("{name} is made from {frm}. {}", summary(v))));
    e.insert("v".into(), json!(vg));
    e.insert("g".into(), json!(g));
    e.insert("t".into(), json!(how));
    e.insert("kw".into(), json!([]));
    e.insert("kl".into(), json!(kl));
    e.insert("kn".into(), json!(kn(if eo { "egg" } else { kl })));
    e.insert("o".into(), json!(o));
    e.insert("h".into(), json!(how));
    e.insert("sources".into(), Value::Array(sources));
    e.insert("vi".into(), json!({"cat": vicat, "fn": fnc, "e": ecode, "conf": if v != "C" { "High" } else { "Medium" }, "from": frm, "date": date}));
    if eo {
        e.insert("eo".into(), json!(1));
    }
    e
}

fn kws_of(e: &Map<String, Value>) -> Vec<String> {
    e["kw"].as_array().unwrap().iter().map(|x| x.as_str().unwrap().to_string()).collect()
}

pub fn build(root: &Path, date: &str) {
    let dir = root.join("tools/verified");
    let off = load_off(&std::fs::read_to_string(dir.join("off-additives.txt")).expect("off-additives.txt"));
    static PAREN_ALL: Lazy<Regex> = Lazy::new(|| re(r"\(.*\)"));
    static FATTY: Lazy<Regex> = Lazy::new(|| re(r"(?i)fat|fatty|stear|oleic|palmit|glycer"));
    static CODEISH: Lazy<Regex> = Lazy::new(|| re(r"^[a-z]{1,4}\d[a-z0-9]*$"));
    static E_NUM: Lazy<Regex> = Lazy::new(|| re(r"^e ?\d"));
    const VRG: &[&str] = &["E120", "E904", "E901", "E920", "E1105", "E966", "E322", "E471", "E422", "E570", "E153", "E441"];

    let mut out: Vec<Map<String, Value>> = Vec::new();
    // ---- additives
    for r in rows(&dir, "additives.tsv") {
        let [code, name, fnc, v, frm, how] = <[String; 6]>::try_from(r.clone()).unwrap_or_else(|_| panic!("additives.tsv row needs 6 fields: {r:?}"));
        let lc = code.to_lowercase();
        let o = off.get(&lc).or_else(|| off.get(PAREN_ALL.replace_all(&lc, "").as_ref())).cloned().unwrap_or_default();
        let mut srcs: Vec<String> = vec!["EU1333".into(), "EU231".into()];
        if code == "E171" {
            srcs.push("EU2022".into());
        }
        let mut extra: Vec<(String, String)> = Vec::new();
        if let Some(u) = &o.efsa_url {
            let label = match &o.efsa { Some(t) => format!("EFSA opinion: {t}").chars().take(150).collect(), None => "EFSA re-evaluation".to_string() };
            extra.push((label, u.clone()));
        }
        if let Some(w) = &o.wiki {
            let short = name.split(',').next().unwrap().split('(').next().unwrap().trim();
            extra.push((format!("Wikipedia: {short}"), w.clone()));
        }
        if v == "C" && FATTY.is_match(&format!("{frm}{how}")) {
            srcs.push("SPS".into());
        }
        if VRG.contains(&code.as_str()) {
            srcs.push("VRG".into());
        }
        let vicat = if fnc.starts_with("Flavour") { "Flavour enhancers" } else if fnc == "Enzyme" { "Enzymes" } else { "Food additives" };
        let name_l = name.to_lowercase();
        let aka: Vec<&str> = o.names.iter().filter(|n| !name_l.contains(&n.to_lowercase())).map(String::as_str).take(6).collect();
        let mut e = entry(&format!("{code} {name}"), &aka.join(", "), "add", &fnc, &v, &frm, &how, &srcs, vicat, &code, date);
        if let Value::Array(s) = e.get_mut("sources").unwrap() {
            for (t, u) in extra {
                s.push(json!({"label": t, "url": u}));
            }
        }
        if let Some(ov) = &o.vegan {
            let mapped = match ov.as_str() { "yes" => Some("V"), "no" => Some("N"), "maybe" => Some("C"), _ => None };
            if mapped.is_some() && mapped != Some(v.as_str()) && !("LGE".contains(v.as_str()) && ov == "no") {
                let t = e["t"].as_str().unwrap().to_string();
                e.insert("t".into(), json!(format!("{t} (Open Food Facts lists vegan: {ov}; this index uses the stricter reading where the sources differ.)")));
            }
        }
        let mut kws = vec![lc.clone(), PAREN_ALL.replace_all(&lc, "").into_owned(), lc.replacen('e', "e ", 1)];
        let alias_names: Vec<&str> = o.names.iter().filter(|n| n.chars().count() > 3).map(String::as_str).collect();
        kws.extend(terms_from(&name, &alias_names.join(", ")));
        let mut seen = HashSet::new();
        let kws: Vec<String> = kws
            .into_iter()
            .filter(|k| seen.insert(k.clone()))
            .filter(|k| !k.is_empty() && !STOP.contains(k.as_str()) && !(CODEISH.is_match(k) && !E_NUM.is_match(k)) && k != "asuccin")
            .collect();
        e.insert("kw".into(), json!(kws));
        out.push(e);
    }
    // ---- excipients and hidden sources
    for (f, c) in [("excipients.tsv", "excip"), ("hidden.tsv", "hidden")] {
        for r in rows(&dir, f) {
            let [name, aka, fnc, v, frm, how, keys] = <[String; 7]>::try_from(r.clone()).unwrap_or_else(|_| panic!("{f} row needs 7 fields: {r:?}"));
            let srcs: Vec<String> = keys.split(',').filter(|k| !k.is_empty()).map(String::from).collect();
            let vicat = if fnc.starts_with("Flavour") {
                "Flavourings"
            } else if fnc.contains("Vitamin") || fnc.contains("Fortificant") {
                "Vitamins"
            } else if fnc.contains("Enzyme") || fnc.contains("Coagulant") {
                "Enzymes"
            } else if c == "excip" {
                "Medicine excipients"
            } else {
                "Hidden sources"
            };
            let shown = if c == "hidden" { clean_name(&name) } else { name.clone() };
            let mut e = entry(&shown, &aka, c, &fnc, &v, &frm, &how, &srcs, vicat, "", date);
            e.insert("kw".into(), json!(terms_from(&name, &aka)));
            out.push(e);
        }
    }
    // keep everyday words for the general entries
    for e in out.iter_mut() {
        let n = e["n"].as_str().unwrap().to_string();
        let keep: &[&str] = KW_KEEP.iter().find(|k| k.0 == n).map(|k| k.1).unwrap_or(&[]);
        let kws: Vec<String> = kws_of(e).into_iter().filter(|k| !KW_BLOCK.contains(&k.as_str()) || keep.contains(&k.as_str())).collect();
        e.insert("kw".into(), json!(kws));
    }
    // a keyword belongs to the first entry that claims it inside the Verified Index
    let mut own: HashMap<String, usize> = HashMap::new();
    for i in 0..out.len() {
        let mut keep = vec![];
        for k in kws_of(&out[i]) {
            if let Some(&j) = own.get(&k) {
                if j != i {
                    continue;
                }
            }
            own.insert(k.clone(), i);
            keep.push(k);
        }
        out[i].insert("kw".into(), json!(keep));
    }

    let entries: Vec<Value> = out.into_iter().map(Value::Object).collect();
    std::fs::create_dir_all(root.join("data")).unwrap();
    let file = json!({"built": date, "count": entries.len(), "entries": entries});
    let mut buf = Vec::new();
    let mut ser = serde_json::Serializer::with_formatter(&mut buf, serde_json::ser::PrettyFormatter::with_indent(b" "));
    serde::Serialize::serialize(&file, &mut ser).unwrap();
    std::fs::write(root.join("data/verified-index.json"), buf).unwrap();
    let inlined = crate::inline_block(root, "/*VI_START*/", "/*VI_END*/", &crate::script_json(&entries));
    let mut by_c: BTreeMap<&str, usize> = BTreeMap::new();
    let mut by_cat: BTreeMap<&str, usize> = BTreeMap::new();
    for e in &entries {
        *by_c.entry(e["c"].as_str().unwrap()).or_default() += 1;
        *by_cat.entry(e["vi"]["cat"].as_str().unwrap()).or_default() += 1;
    }
    println!("verified: {} entries {:?} {:?} · {}", entries.len(), by_c, by_cat, if inlined { "inlined into index.html" } else { "markers missing in index.html" });
}
