//! The Rust engine must answer exactly as the page's JavaScript engine does. The fixtures come
//! from tools/export-parity.js, which runs the page in a headless browser.
use jaano_core::*;
use serde::Deserialize;

#[derive(Deserialize)]
struct Scan { t: String, worst: Option<Klass>, hits: Vec<usize>, parts: Vec<String>, scan: Vec<usize>, coag: Option<String>, unknown: Vec<String> }
#[derive(Deserialize)]
struct Oh { h: String, d: u32, hh: u32, mm: u32, r: Option<bool> }
#[derive(Deserialize)]
struct Safe { u: String, r: String }
#[derive(Deserialize)]
struct Place { a: String, b: String, c: String, r: Option<String> }
#[derive(Deserialize)]
struct Parity { klasses: Vec<Klass>, scans: Vec<Scan>, oh: Vec<Oh>, safe: Vec<Safe>, places: Vec<Place> }

fn load() -> (Engine, Parity) {
    let eng = Engine::from_json(include_str!("fixtures/ledger.json")).unwrap();
    let p: Parity = serde_json::from_str(include_str!("fixtures/parity.json")).unwrap();
    (eng, p)
}

#[test]
fn klass_parity() {
    let (eng, p) = load();
    assert_eq!(eng.klasses.len(), p.klasses.len());
    let bad: Vec<_> = eng.klasses.iter().zip(&p.klasses).enumerate().filter(|(_, (a, b))| a != b).map(|(i, (a, b))| format!("{} rust={:?} js={:?}", eng.entries[i].n, a, b)).collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn label_parity() {
    let (eng, p) = load();
    let mut bad = vec![];
    for s in &p.scans {
        let a = eng.analyze(&s.t);
        let parts = split_ingredients(&s.t);
        let scan = eng.scan(&s.t);
        let coag = coagulant_info(&s.t).map(|c| c.cls.to_string());
        if parts != s.parts { bad.push(format!("split {:?}: rust={:?} js={:?}", s.t, parts, s.parts)); }
        if scan != s.scan { bad.push(format!("scan {:?}: rust={:?} js={:?}", s.t, names(&eng, &scan), names(&eng, &s.scan))); }
        if a.worst != s.worst || a.hits != s.hits { bad.push(format!("analyze {:?}: rust={:?} {:?} js={:?} {:?}", s.t, a.worst, names(&eng, &a.hits), s.worst, names(&eng, &s.hits))); }
        if a.unknown != s.unknown { bad.push(format!("unknown {:?}: rust={:?} js={:?}", s.t, a.unknown, s.unknown)); }
        if coag != s.coag { bad.push(format!("coag {:?}: rust={:?} js={:?}", s.t, coag, s.coag)); }
    }
    assert!(bad.is_empty(), "{} mismatches of {}\n{}", bad.len(), p.scans.len(), bad.join("\n"));
}

fn names(eng: &Engine, v: &[usize]) -> Vec<String> { v.iter().map(|&i| eng.entries[i].n.clone()).collect() }

#[test]
fn hours_url_place_parity() {
    let (_, p) = load();
    let bad: Vec<_> = p.oh.iter().filter(|o| open_now(&o.h, o.d, o.hh, o.mm) != o.r).map(|o| format!("{:?} d{} {}:{} js={:?}", o.h, o.d, o.hh, o.mm, o.r)).collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    for s in &p.safe { assert_eq!(safe_url(&s.u), s.r, "safe_url({:?})", s.u); }
    for q in &p.places { assert_eq!(classify_place(&q.a, &q.b, &q.c).map(String::from), q.r, "{:?}", (&q.a, &q.b, &q.c)); }
}
