//! Product submissions from the "Add a product" issue form.
//!
//!   jaano-build submission --event $GITHUB_EVENT_PATH --report report.md [--apply]
//!
//! Reads the issue from the GitHub event file (never from the command line, so nothing a visitor
//! writes can reach a shell), validates it, researches it and writes a report for the issue.
//! With --apply it also adds the product to data/community-products.json; the workflow puts that
//! on a branch for the owner to review. Exit code 0 = valid, 3 = needs fixing, 2 = internal error.

use jaano_core::{coagulant_info, Engine, Klass};
use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::{json, Value};
use std::path::Path;

pub struct Sub {
    pub name: String,
    pub brand: String,
    pub barcode: String,
    pub country: String,
    pub ingredients: String,
    pub photos: Vec<String>,
    pub consent: bool,
}

const NO_RESPONSE: &str = "_No response_";

/// The issue form renders each field as "### Label" followed by its value.
pub fn parse_body(body: &str) -> Sub {
    static HEAD: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?m)^### +(.+?)\s*$").unwrap());
    let mut fields: Vec<(String, String)> = Vec::new();
    let heads: Vec<_> = HEAD.captures_iter(body).map(|c| (c.get(0).unwrap().start(), c.get(0).unwrap().end(), c[1].to_lowercase())).collect();
    for (i, (_, end, label)) in heads.iter().enumerate() {
        let stop = heads.get(i + 1).map(|h| h.0).unwrap_or(body.len());
        let v = body[*end..stop].trim().to_string();
        fields.push((label.clone(), if v == NO_RESPONSE { String::new() } else { v }));
    }
    let get = |starts: &str| fields.iter().find(|(l, _)| l.starts_with(starts)).map(|(_, v)| v.clone()).unwrap_or_default();
    let one_line = |s: String| s.split_whitespace().collect::<Vec<_>>().join(" ");
    static PHOTO: Lazy<Regex> = Lazy::new(|| {
        Regex::new(r"https://(?:github\.com/user-attachments/assets/[0-9a-f-]{36}|user-images\.githubusercontent\.com/[0-9]+/[0-9a-f-]+\.(?:png|jpe?g|webp|heic))").unwrap()
    });
    let photo = get("photo");
    Sub {
        name: one_line(get("product name")),
        brand: one_line(get("brand")),
        barcode: get("barcode").chars().filter(|c| !c.is_whitespace() && *c != '-').collect(),
        country: one_line(get("country")),
        ingredients: get("ingredients").replace("\r\n", "\n").trim().to_string(),
        photos: PHOTO.find_iter(&photo).map(|m| m.as_str().to_string()).take(4).collect(),
        consent: get("permission").contains("[X]") || get("permission").contains("[x]"),
    }
}

/// GS1 check digit for 8, 12, 13 and 14 digit barcodes.
pub fn gtin_ok(c: &str) -> bool {
    if !(c.len() == 8 || (12..=14).contains(&c.len())) || !c.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let d: Vec<u32> = c.bytes().map(|b| (b - b'0') as u32).collect();
    let (body, chk) = d.split_at(d.len() - 1);
    let sum: u32 = body.iter().rev().enumerate().map(|(i, n)| n * if i % 2 == 0 { 3 } else { 1 }).sum();
    (10 - sum % 10) % 10 == chk[0]
}

pub fn problems(s: &Sub) -> Vec<String> {
    let mut p = vec![];
    let n = s.name.chars().count();
    if !(2..=120).contains(&n) {
        p.push("The product name is missing or longer than 120 characters.".into());
    }
    if s.brand.chars().count() > 80 {
        p.push("The brand is longer than 80 characters.".into());
    }
    if s.country.chars().count() > 60 {
        p.push("The country is longer than 60 characters.".into());
    }
    let letters = s.ingredients.chars().filter(|c| c.is_alphabetic()).count();
    if letters < 3 || s.ingredients.chars().count() > 4000 {
        p.push("The ingredient list is missing or longer than 4,000 characters.".into());
    }
    if !s.barcode.is_empty() && !gtin_ok(&s.barcode) {
        p.push(format!("The barcode `{}` isn't valid (wrong length or its last digit doesn't check out). Please copy it again from the pack.", s.barcode));
    }
    if !s.consent {
        p.push("The permission box isn't ticked.".into());
    }
    static LINK: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)https?://|<script|javascript:").unwrap());
    if LINK.is_match(&s.name) || LINK.is_match(&s.brand) || LINK.is_match(&s.ingredients) {
        p.push("Links and code aren't accepted in the name, brand or ingredients.".into());
    }
    p
}

fn tokens(t: &str) -> std::collections::HashSet<String> {
    static PAREN: Lazy<Regex> = Lazy::new(|| Regex::new(r"\([^)]*\)").unwrap());
    PAREN.replace_all(&jaano_core::norm(t), " ").split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| w.len() > 2).map(String::from).collect()
}
pub fn similarity(a: &str, b: &str) -> f64 {
    let (a, b) = (tokens(a), tokens(b));
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let n = a.intersection(&b).count();
    n as f64 / (a.len() + b.len() - n) as f64
}

fn class_name(k: Klass) -> &'static str {
    match k {
        Klass::Vegan => "vegan",
        Klass::Veg => "vegetarian (no dairy)",
        Klass::Lacto => "lacto-vegetarian (dairy)",
        Klass::Check => "check the source",
        Klass::Egg => "contains egg",
        Klass::Nonveg => "non-vegetarian",
    }
}

fn get_json(url: &str) -> Result<Value, String> {
    let agent = ureq::AgentBuilder::new().timeout(std::time::Duration::from_secs(20)).user_agent("JaanoAwareness-submissions/1.0 (+https://github.com/ranjpun/Jaano-Awareness)").build();
    let r = agent.get(url).call().map_err(|e| e.to_string())?;
    serde_json::from_str(&r.into_string().map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

fn md(s: &str) -> String {
    // keep visitor text inert inside the bot's reply
    s.replace('`', "'").replace('<', "&lt;").replace('>', "&gt;").replace('@', "@\u{200b}")
}

pub fn run(root: &Path, event: &Path, report: &Path, apply: bool, today: &str) -> i32 {
    let ev: Value = match std::fs::read_to_string(event).ok().and_then(|t| serde_json::from_str(&t).ok()) {
        Some(v) => v,
        None => {
            eprintln!("can't read the event file");
            return 2;
        }
    };
    let issue = &ev["issue"];
    let number = issue["number"].as_u64().unwrap_or(0);
    let submitted = issue["created_at"].as_str().unwrap_or(today).chars().take(10).collect::<String>();
    let s = parse_body(issue["body"].as_str().unwrap_or(""));
    let mut out = String::from("### Jaano's research\n\n");
    let probs = problems(&s);
    if !probs.is_empty() {
        out.push_str("Thanks for sending this in. A few things need fixing before it can be reviewed. **Edit the issue** (the ··· menu on your post) and the check runs again:\n\n");
        for p in &probs {
            out.push_str(&format!("- {p}\n"));
        }
        std::fs::write(report, out).unwrap();
        return 3;
    }
    out.push_str(&format!("**{}**{}{}\n\n", md(&s.name), if s.brand.is_empty() { String::new() } else { format!(" · {}", md(&s.brand)) },
        if s.barcode.is_empty() { String::new() } else { format!(" · barcode `{}` (check digit OK)", s.barcode) }));

    // 1. Jaano's own reading of the list
    let engine = Engine::from_json(include_str!("../../jaano-core/tests/fixtures/ledger.json")).expect("ledger");
    let a = engine.analyze(&s.ingredients);
    let flagged: Vec<String> = a.hits.iter().filter(|&&i| engine.klasses[i] != Klass::Vegan).map(|&i| format!("{} ({})", engine.entries[i].n, class_name(engine.klasses[i]))).collect();
    out.push_str(&format!("1. **Ingredients:** {} parts read, {} recognised. Overall: **{}**.{}{}\n",
        a.count, a.hits.len(), a.worst.map(class_name).unwrap_or("nothing flagged"),
        if flagged.is_empty() { String::new() } else { format!(" Flagged: {}.", md(&flagged.join(", "))) },
        if a.unknown.is_empty() { String::new() } else { format!(" Not in the reference yet: {}.", md(&a.unknown.iter().take(8).cloned().collect::<Vec<_>>().join(", "))) }));
    if let Some(c) = coagulant_info(&s.ingredients) {
        out.push_str(&format!("   Cheese coagulant: **{}**. {}\n", c.cls, c.why));
    }

    // 2. Open Food Facts
    let mut research = vec![];
    if !s.barcode.is_empty() {
        let url = format!("https://world.openfoodfacts.org/api/v2/product/{}?fields=product_name,brands,ingredients_text,ingredients_text_en", s.barcode);
        match get_json(&url) {
            Ok(j) if j["status"].as_i64() == Some(1) => {
                let p = &j["product"];
                let theirs = p["ingredients_text_en"].as_str().filter(|x| !x.is_empty()).or(p["ingredients_text"].as_str()).unwrap_or("");
                let title = format!("{} {}", p["brands"].as_str().unwrap_or(""), p["product_name"].as_str().unwrap_or("")).trim().to_string();
                let line = if theirs.is_empty() {
                    format!("found as \"{}\", with no ingredient list", md(&title))
                } else {
                    let sim = similarity(&s.ingredients, theirs);
                    let tw = engine.analyze(theirs).worst;
                    format!("found as \"{}\"; ingredient lists {} ({}% of words in common){}", md(&title), if sim >= 0.6 { "match" } else { "**differ**" }, (sim * 100.0).round(),
                        if tw != a.worst { format!("; **its list reads as {}**", tw.map(class_name).unwrap_or("nothing flagged")) } else { String::new() })
                };
                out.push_str(&format!("2. **Open Food Facts:** {line}. [Record](https://world.openfoodfacts.org/product/{})\n", s.barcode));
                research.push(format!("Open Food Facts: {line}."));
            }
            Ok(_) => {
                out.push_str("2. **Open Food Facts:** this barcode isn't there yet.\n");
                research.push("Open Food Facts: barcode not found.".into());
            }
            Err(e) => out.push_str(&format!("2. **Open Food Facts:** couldn't be reached ({}).\n", md(&e))),
        }
    } else {
        let q: String = format!("{} {}", s.brand, s.name).trim().chars().filter(|c| c.is_alphanumeric() || *c == ' ').collect();
        let url = format!("https://world.openfoodfacts.org/cgi/search.pl?search_terms={}&search_simple=1&action=process&json=1&page_size=3&fields=code,product_name,brands", q.split_whitespace().collect::<Vec<_>>().join("+"));
        match get_json(&url) {
            Ok(j) => {
                let ps: Vec<String> = j["products"].as_array().cloned().unwrap_or_default().iter()
                    .filter_map(|p| p["code"].as_str().filter(|c| gtin_ok(c)).map(|c| format!("{} {} `{}`", p["brands"].as_str().unwrap_or(""), p["product_name"].as_str().unwrap_or(""), c).trim().to_string()))
                    .collect();
                if ps.is_empty() {
                    out.push_str("2. **Open Food Facts:** no similar product found by name.\n");
                } else {
                    out.push_str(&format!("2. **Open Food Facts:** possible matches by name: {}. If one is this product, add its barcode.\n", md(&ps.join("; "))));
                    research.push(format!("Open Food Facts name matches: {}.", ps.join("; ")));
                }
            }
            Err(e) => out.push_str(&format!("2. **Open Food Facts:** couldn't be reached ({}).\n", md(&e))),
        }
    }

    // 3. duplicates in the community file
    let path = root.join("data/community-products.json");
    let mut db: Value = std::fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_else(|| json!({"products": []}));
    let key = |p: &Value| -> String {
        let bc = p["barcode"].as_str().unwrap_or("");
        if !bc.is_empty() { bc.to_string() } else { jaano_core::norm(&format!("{}|{}", p["name"].as_str().unwrap_or(""), p["brand"].as_str().unwrap_or(""))) }
    };
    let rec = json!({
        "name": s.name, "brand": s.brand, "barcode": s.barcode, "country": s.country, "ingredients": s.ingredients,
        "issue": number, "submitted": submitted, "reviewed": today, "photos": s.photos, "research": research.join(" ")
    });
    let k = key(&rec);
    let list = db["products"].as_array_mut().expect("products list");
    let replaced = list.iter().position(|p| key(p) == k && p["issue"].as_u64() != Some(number));
    out.push_str(&match replaced {
        Some(i) => format!("3. **Already in Jaano** from issue #{}; this submission will replace it when merged. Compare the two lists.\n", list[i]["issue"]),
        None => "3. **New to Jaano.**\n".into(),
    });
    if s.photos.is_empty() {
        out.push_str("\nNo photo attached. A photo of the ingredient list makes the review quicker.\n");
    }
    if apply {
        list.retain(|p| key(p) != k);
        list.insert(0, rec);
        db["updated"] = json!(today);
        let mut buf = Vec::new();
        let mut ser = serde_json::Serializer::with_formatter(&mut buf, serde_json::ser::PrettyFormatter::with_indent(b" "));
        serde::Serialize::serialize(&db, &mut ser).unwrap();
        buf.push(b'\n');
        std::fs::write(&path, buf).unwrap();
    }
    out.push_str("\n_The website works out the verdict from the ingredient text with its current rules, so it stays up to date. Guidance, not certification._\n");
    std::fs::write(report, out).unwrap();
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gtin() {
        assert!(gtin_ok("4006381333931"));
        assert!(!gtin_ok("4006381333932"));
        assert!(gtin_ok("96385074"));
        assert!(!gtin_ok("12345"));
    }
    #[test]
    fn form() {
        let body = "### Product name\n\nMarie Gold\n\n### Brand\n\nBritannia\n\n### Barcode\n\n4006381333931\n\n### Country where you bought it\n\n_No response_\n\n### Ingredients, exactly as printed\n\nWheat flour, sugar, milk solids\n\n### Photo of the ingredient list (optional)\n\n![img](https://github.com/user-attachments/assets/0b1c2d3e-4f50-6172-8394-a5b6c7d8e9f0)\n\n### What the website found (filled in automatically)\n\n_No response_\n\n### Permission\n\n- [X] I copied this from the product myself, and Jaano may use it on its website.";
        let s = parse_body(body);
        assert_eq!(s.name, "Marie Gold");
        assert_eq!(s.brand, "Britannia");
        assert_eq!(s.country, "");
        assert_eq!(s.ingredients, "Wheat flour, sugar, milk solids");
        assert_eq!(s.photos.len(), 1);
        assert!(s.consent);
        assert!(problems(&s).is_empty(), "{:?}", problems(&s));
        let bad = parse_body(&body.replace("4006381333931", "4006381333932").replace("[X]", "[ ]"));
        assert_eq!(problems(&bad).len(), 2);
    }
    #[test]
    fn sim() {
        assert!((similarity("wheat flour, sugar", "Sugar, wheat flour") - 1.0).abs() < 1e-9);
        assert!(similarity("wheat flour, sugar", "rice, salt") < 0.01);
    }
}
