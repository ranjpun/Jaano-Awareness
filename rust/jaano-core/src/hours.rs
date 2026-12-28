//! Opening hours (the common subset of OpenStreetMap's `opening_hours`) and place classes.
//!
//! The page passes the place's local weekday, hour and minute (from the place's time zone), so
//! "open now" is correct for the restaurant, not for wherever the visitor happens to be.

use once_cell::sync::Lazy;
use regex::Regex;

const DAYS: [&str; 7] = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];

fn day_index(s: &str) -> Option<usize> {
    DAYS.iter().position(|d| *d == s)
}

fn in_days(spec: &str, x: usize) -> bool {
    static PART: Lazy<Regex> = Lazy::new(|| Regex::new(r"^(Mo|Tu|We|Th|Fr|Sa|Su)(?:-(Mo|Tu|We|Th|Fr|Sa|Su))?$").unwrap());
    spec.split(',').any(|part| {
        let Some(m) = PART.captures(part.trim()) else { return false };
        let a = day_index(&m[1]).unwrap();
        let b = m.get(2).and_then(|g| day_index(g.as_str())).unwrap_or(a);
        if a <= b { x >= a && x <= b } else { x >= a || x <= b }
    })
}

/// `Some(true)` open, `Some(false)` closed, `None` when the hours can't be read.
/// `weekday` is 0 = Sunday … 6 = Saturday.
pub fn open_now(oh: &str, weekday: u32, hour: u32, minute: u32) -> Option<bool> {
    static RULE: Lazy<Regex> =
        Lazy::new(|| Regex::new(r"^((?:(?:Mo|Tu|We|Th|Fr|Sa|Su)(?:-(?:Mo|Tu|We|Th|Fr|Sa|Su))?,?)+)?\s*(.*)$").unwrap());
    static RANGE: Lazy<Regex> = Lazy::new(|| Regex::new(r"^(\d{1,2}):(\d{2})-(\d{1,2}):(\d{2})$").unwrap());
    static OFF: Lazy<Regex> = Lazy::new(|| Regex::new(r"(?i)^off$|^closed$").unwrap());
    static ANY_DAY: Lazy<Regex> = Lazy::new(|| Regex::new(r"(Mo|Tu|We|Th|Fr|Sa|Su)").unwrap());

    let oh = oh.trim();
    if oh.is_empty() {
        return None;
    }
    if oh == "24/7" {
        return Some(true);
    }
    let mins = (hour % 24 * 60 + minute) as i64;
    let today = (weekday % 7) as usize;
    let yday = (today + 6) % 7;
    let (mut result, mut matched, mut spill) = (None, false, false);
    for rule in oh.split(';') {
        let r = rule.trim();
        if r.is_empty() || r.starts_with("PH") || r.starts_with("SH") {
            continue;
        }
        let m = RULE.captures(r)?;
        let days = m.get(1).map(|g| g.as_str().trim_end_matches(','));
        let rest = m.get(2).map(|g| g.as_str().trim()).unwrap_or("");
        let applies_today = days.map(|d| in_days(d, today)).unwrap_or(true);
        let applies_yday = days.map(|d| in_days(d, yday)).unwrap_or(true);
        if OFF.is_match(rest) {
            if applies_today {
                matched = true;
                result = Some(false);
            }
            continue;
        }
        let mut ranges = Vec::new();
        for x in rest.split(',') {
            let c = RANGE.captures(x.trim())?;
            let n = |i: usize| c[i].parse::<i64>().unwrap();
            ranges.push((n(1) * 60 + n(2), n(3) * 60 + n(4)));
        }
        for &(a, b) in &ranges {
            if b <= a && applies_yday && mins < b {
                spill = true; // last night's hours running past midnight
            }
        }
        if applies_today {
            matched = true;
            result = Some(ranges.iter().any(|&(a, b)| if b > a { mins >= a && mins < b } else { mins >= a }));
        }
    }
    if spill {
        return Some(true);
    }
    if matched {
        result
    } else if ANY_DAY.is_match(oh) {
        Some(false)
    } else {
        None
    }
}

/// Which diet a place serves, from OpenStreetMap tags. `diet:*` tags win; a cuisine of vegan or
/// vegetarian counts as "only" just when no diet tag says otherwise.
pub fn classify_place(diet_vegan: &str, diet_vegetarian: &str, cuisine: &str) -> Option<&'static str> {
    let vn = diet_vegan.to_lowercase();
    let vg = diet_vegetarian.to_lowercase();
    let cu = cuisine.to_lowercase();
    let has = |w: &str| cu.split(';').any(|p| p.trim() == w);
    if vn == "only" || (vn.is_empty() && vg.is_empty() && has("vegan")) {
        return Some("vegan_only");
    }
    if vg == "only" || (vg.is_empty() && vn.is_empty() && has("vegetarian")) {
        return Some("veg_only");
    }
    if vn == "yes" || vn == "limited" {
        return Some("vegan_opt");
    }
    if vg == "yes" || vg == "limited" {
        return Some("veg_opt");
    }
    if has("vegan") {
        return Some("vegan_opt");
    }
    if has("vegetarian") {
        return Some("veg_opt");
    }
    None
}
