//! WebAssembly bindings: the page builds one `Engine` from its ledger and then calls it for every
//! label it reads. Results that are more than a number or a string come back as JSON text.
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Engine(jaano_core::Engine);

#[wasm_bindgen]
impl Engine {
    /// `ledger` is a JSON array of entries in page order (n, kw, v, g, o, s, c, eo, ch, chv).
    #[wasm_bindgen(constructor)]
    pub fn new(ledger: &str) -> Result<Engine, JsError> {
        jaano_core::Engine::from_json(ledger).map(Engine).map_err(|e| JsError::new(&format!("ledger: {e}")))
    }
    /// Entry indexes a piece of label text matches, in the page's order.
    pub fn scan(&self, text: &str) -> Vec<u32> {
        self.0.scan(text).into_iter().map(|i| i as u32).collect()
    }
    /// Full label analysis as JSON: {parts:[{text,warning,hits,worst}], hits, worst, count, unknown}.
    pub fn analyze(&self, text: &str) -> String {
        serde_json::to_string(&self.0.analyze(text)).unwrap()
    }
    /// The diet class of every entry, as computed by Rust (for the self-check).
    pub fn klasses(&self) -> String {
        serde_json::to_string(&self.0.klasses).unwrap()
    }
    pub fn len(&self) -> usize {
        self.0.entries.len()
    }
}

#[wasm_bindgen]
pub fn split_ingredients(text: &str) -> String {
    serde_json::to_string(&jaano_core::split_ingredients(text)).unwrap()
}

/// `{"cls": "...", "why": "..."}` or an empty string when the text says nothing about a coagulant.
#[wasm_bindgen]
pub fn coagulant(text: &str) -> String {
    jaano_core::coagulant_info(text).map(|c| serde_json::to_string(&c).unwrap()).unwrap_or_default()
}

#[wasm_bindgen]
pub fn safe_url(u: &str) -> String {
    jaano_core::safe_url(u)
}

/// 1 open, 0 closed, -1 unknown. `weekday` 0 = Sunday, in the place's own time zone.
#[wasm_bindgen]
pub fn open_now(oh: &str, weekday: u32, hour: u32, minute: u32) -> i32 {
    match jaano_core::open_now(oh, weekday, hour, minute) { Some(true) => 1, Some(false) => 0, None => -1 }
}

#[wasm_bindgen]
pub fn classify_place(diet_vegan: &str, diet_vegetarian: &str, cuisine: &str) -> String {
    jaano_core::classify_place(diet_vegan, diet_vegetarian, cuisine).unwrap_or("").to_string()
}

#[wasm_bindgen]
pub fn distance_m(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    jaano_core::distance_m(lat1, lon1, lat2, lon2)
}

#[wasm_bindgen]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}
