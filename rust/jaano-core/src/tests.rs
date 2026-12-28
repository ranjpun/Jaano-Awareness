use super::*;

fn e(n: &str, kw: &[&str], v: &str, g: &str) -> Entry {
    Entry { n: n.into(), kw: kw.iter().map(|s| s.to_string()).collect(), v: v.into(), g: g.into(), ..Default::default() }
}

#[test]
fn norm_matches_page() {
    assert_eq!(norm("Crème Fraîche"), "creme fraiche");
    assert_eq!(norm("Natural FLAVOR, color"), "natural flavour, colour");
    assert_eq!(norm("Yogurt’s"), "yoghurt's");
}

#[test]
fn longest_term_wins_and_covers_shorter() {
    let eng = Engine::new(vec![e("Fish", &["fish"], "no", "no"), e("Fish sauce", &["fish sauce"], "no", "no"), e("Salt", &["salt"], "yes", "yes")]);
    assert_eq!(eng.scan("fish sauce, salt"), vec![1, 2]);
    assert_eq!(eng.scan("fishes"), vec![0]);
    assert!(eng.scan("selfish").is_empty());
}

#[test]
fn negations_are_neutralised() {
    let eng = Engine::new(vec![e("Egg", &["egg"], "no", "no"), e("Milk", &["milk"], "no", "yes")]);
    assert!(eng.scan("egg-free, no milk").is_empty());
    assert!(eng.scan("eggless sponge").is_empty());
    assert_eq!(eng.scan("eggs"), vec![0]);
}

#[test]
fn split_keeps_brackets_together() {
    assert_eq!(split_ingredients("Ingredients: flour (wheat, calcium), sugar. Salt"), vec!["flour (wheat, calcium)", "sugar", "Salt"]);
    assert_eq!(split_ingredients("1.5% salt"), vec!["1.5% salt"]);
}

#[test]
fn coagulant_ladder() {
    assert_eq!(coagulant_info("milk, salt, animal rennet").unwrap().cls, "animal");
    assert_eq!(coagulant_info("milk, microbial rennet").unwrap().cls, "microbial");
    assert_eq!(coagulant_info("milk, fermentation-produced chymosin").unwrap().cls, "fpc");
    assert_eq!(coagulant_info("milk, salt, rennet").unwrap().cls, "unconfirmed");
    assert_eq!(coagulant_info("paneer (milk, citric acid)").unwrap().cls, "acid_set");
    assert!(coagulant_info("water, sugar").is_none());
}

#[test]
fn map_helpers() {
    assert_eq!(safe_url("javascript:alert(1)"), "");
    assert_eq!(safe_url("example.com"), "https://example.com/");
    assert_eq!(open_now("Mo-Sa 18:00-02:00; Su off", 0, 1, 0), Some(true)); // Saturday night spills into Sunday
    assert_eq!(open_now("Mo-Sa 18:00-02:00; Su off", 0, 19, 0), Some(false));
    assert_eq!(classify_place("", "", "indian;vegetarian"), Some("veg_only"));
    let d = distance_m(51.5007, -0.1246, 48.8584, 2.2945);
    assert!((d - 340_000.0).abs() < 2_000.0, "{d}");
}
