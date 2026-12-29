// Records what the JavaScript engine in index.html answers for a set of labels, so the Rust engine
// (rust/jaano-core) can be tested against it. Run from the repo root:
//   NODE_PATH=/path/to/node_modules node tools/export-parity.js
// Writes rust/jaano-core/tests/fixtures/ledger.json and parity.json.
const { chromium } = require("playwright");
const fs = require("fs"), path = require("path");
const root = path.resolve(__dirname, "..");
const cases = [];
for (const f of ["tests/parity/cases.json", "tests/parity/cases2.json", "tests/parity/c3.json"]) {
  const p = path.join(root, f); if (fs.existsSync(p)) JSON.parse(fs.readFileSync(p, "utf8")).forEach(c => cases.push(Array.isArray(c) ? c[0] : c));
}
const extra = [
  "Ingredients: wheat flour, sugar, palm oil, whey powder (milk), emulsifier (soy lecithin), raising agent. May contain egg.",
  "Pasteurised milk, salt, cheese cultures, microbial rennet", "milk, salt, rennet", "milk, salt, animal rennet, lysozyme (egg)",
  "Milk, salt, vegetarian rennet. Suitable for vegetarians", "milk, cultures, fermentation-produced chymosin", "paneer (milk, citric acid)",
  "whey protein concentrate", "parmesan cheese (milk, salt, rennet)", "Cheddar cheese (milk, salt, cultures, non-animal rennet)",
  "Gelatine-free gummies: sugar, glucose syrup, pectin, citric acid, carnauba wax", "vegan mayo, lettuce, tomato, plant-based burger patty",
  "Chicken of the woods, lamb's lettuce, beefsteak tomatoes, butter beans, cocoa butter, coconut milk, cream of tartar",
  "Contains: milk, egg, fish (anchovy), shellfish", "E120, E904, E441; E322, E471", "Fish sauce (anchovy extract, salt, sugar)",
  "Omega-3 (from algal oil), vitamin D3 (lichen)", "Lactose-free milk, dairy-free cheese, no added sugar", "Pepsin, trypsin, pancreatin",
  "100% pure honey", "aquafaba, chickpeas, tahini", "Beef stock, onion, carrot", "  ", "salt.\nsugar • oil | water; vinegar", "1.5% salt, 2.5 g sugar. Water.",
  "Refined wheat flour (maida), sugar, edible vegetable oil (palm), cashew (4%), butter (1.5%), invert sugar syrup, milk solids, raising agents [503(ii), 500(ii)], iodised salt, emulsifiers [322(i), 471], artificial flavours. May contain gluten, nuts.",
  "Emulsifier: 471, 322 and 476; colour 150d", "Stabiliser (INS 412), acidity regulator 330", "Thickener 1442, preservative 211 & 202, sweetener 955 (sucralose)",
  "Colours (INS 102, INS 110), emulsifier 471.", "Contains permitted natural colour 160b, artificial flavours", "Sodium 1500 mg, colours 150%, emulsifiers 471x",
  "GELLING AGENT (E441), EMULSIFIER 471, Flavour Enhancer 627 & 631", "Ins no. 1422, INS:500(ii), ins 471a"
];
(async () => {
  const b = await chromium.launch(); const p = await b.newPage();
  await p.route("**/*", r => new URL(r.request().url()).protocol === "file:" ? r.continue() : r.abort());
  await p.goto("file://" + path.join(root, "index.html")); await p.waitForTimeout(500);
  const out = await p.evaluate(({ cases, extra }) => {
    const ledger = DATA.map(e => { const o = { n: e.n, kw: e.kw || [], v: e.v || "", g: e.g || "" };
      for (const k of ["o", "s", "c", "eo", "ch", "chv"]) if (e[k] != null) o[k] = e[k]; return o; });
    const klasses = DATA.map(e => e.k);
    const labels = [...cases, ...extra];
    const scans = labels.map(t => { const a = analyze(t); return { t, worst: a.worst, hits: a.hits.map(e => e.i),
      parts: splitIngredients(t), scan: scanText(t).map(e => e.i), coag: (coagulantInfo(t) || {}).cls || null, unknown: a.unknown }; });
    const hours = ["Mo-Fr 09:00-17:00", "Mo-Su 11:00-23:00", "24/7", "Mo-Sa 18:00-02:00; Su off", "Tu-Su 12:00-15:00,18:00-22:30", "Sa-Mo 10:00-20:00",
      "Mo-Fr 08:00-12:00; PH off", "sunrise-sunset", "Mo,We,Fr 10:00-14:00", "10:00-22:00", "Fr-Sa 20:00-04:00", "closed", ""];
    const oh = [];
    for (const h of hours) for (let d = 0; d < 7; d++) for (const [hh, mm] of [[1, 30], [9, 0], [12, 30], [16, 59], [17, 0], [21, 15], [23, 59]])
      oh.push({ h, d, hh, mm, r: openNow(h, { getDay: () => d, getHours: () => hh, getMinutes: () => mm }) });
    const urls = ["example.com", "https://Example.com/menu?a=1", "javascript:alert(1)", "data:text/html,x", "http://x.org/a b", "  www.cafe.in  ", "ftp://x", "mailto:a@b.c", "", "HTTPS://shop.example"];
    const safe = urls.map(u => ({ u, r: safeUrl(u) }));
    const places = [["only", "", ""], ["", "only", ""], ["", "", "vegan"], ["", "", "indian;vegetarian"], ["yes", "", "pizza"], ["", "limited", ""],
      ["no", "", "vegan"], ["", "yes", "vegetarian"], ["", "", "pizza"]].map(([a, b, c]) => ({ a, b, c, r: classifyPlace({ "diet:vegan": a, "diet:vegetarian": b, cuisine: c }) }));
    return { ledger, klasses, scans, oh, safe, places };
  }, { cases, extra });
  const dir = path.join(root, "rust/jaano-core/tests/fixtures");
  fs.writeFileSync(path.join(dir, "ledger.json"), JSON.stringify(out.ledger));
  delete out.ledger;
  fs.writeFileSync(path.join(dir, "parity.json"), JSON.stringify(out));
  console.log("ledger", out.klasses.length, "labels", out.scans.length, "hours", out.oh.length);
  await b.close();
})();
