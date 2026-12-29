# Jaano Awareness

**Live at https://ranjpun.github.io/Jaano-Awareness/** (formerly Ingredient Ledger).

**Know what's in your food.** Is it vegan, vegetarian, lacto-vegetarian or non-vegetarian? Check any food, drink, ingredient, E-number, medicine or vaccine in seconds. You get the verdict and exactly how each ingredient is derived. The app also finds vegetarian restaurants and grocery stores anywhere in the world.

A single static page: no accounts, no analytics or ad trackers, no server of its own. (Web fonts load from Google Fonts; self-host them if you want zero third-party requests on page load.) It works offline for the built-in index and calls free public databases straight from your browser.

## The categories

| Verdict | Meaning |
|---|---|
| **Vegan** | Plant, mineral, fungal or microbial. No animal product of any kind. |
| **Vegetarian (no dairy)** | No meat, fish, egg or dairy, but contains a non-dairy by-product of living animals (honey, beeswax, lanolin). Nothing killed. |
| **Lacto-vegetarian** | Contains milk or dairy (ghee, butter, curd, paneer, whey, casein). Taken from a living animal, nothing killed. |
| **Non-vegetarian** | Egg, fish or meat, or any essence, stock, fat, gelatine, extract or by-product of them, plus insects (carmine, shellac) and animal rennet. |
| **Needs checking** | Can come from plants or animals depending on the maker. With **Strict** on (the default), these count as *avoid*. |

**Was an animal killed?** Every entry answers this. If no animal is killed (milk, honey, wool wax, horse-serum antivenoms, vaccines made in cultured cell lines such as Flublok, Flucelvax and Shingrix, and mRNA vaccines), it is listed as **suitable for vegetarians**, with a disclaimer where the product still has an animal origin. Eggs are the one exception by this site's rule.

**Alternatives:** 179 entries list vegetarian or vegan swaps. Examples: agar or pectin for gelatine, beet red for carmine, microbial rennet cheeses, algal omega-3, lichen D3, HPMC capsules, levothyroxine instead of pig thyroid, egg-free flu vaccines, and Priorix instead of gelatine-containing MMR.

**Cheese is strict:** every cheese counts as non-vegetarian unless the label or maker names a non-animal coagulant, because traditional rennet comes from slaughtered calves. A "vegetarian" or "suitable for vegetarians" claim on its own is not enough.

**Cheese & whey rennet finder** (Guide tab, or the "Cheese rennet finder" tile) lists brands and cheeses worldwide by coagulant:

| Class | Meaning | Verdict |
|---|---|---|
| Microbial rennet | Maker or label names a microbial enzyme (e.g. *Rhizomucor miehei*) | Lacto-vegetarian |
| FPC | Fermentation-produced chymosin from genetically engineered microbes. Shown separately and never counted as microbial | Lacto-vegetarian, flagged |
| Plant / thistle | Cardoon (*Cynara cardunculus*) coagulant | Lacto-vegetarian |
| Acid-set | Paneer, chhena, quark: no rennet | Lacto-vegetarian |
| Non-animal, type unspecified | "Non-animal" or "vegetarian rennet", with no word on microbial vs FPC | Lacto-vegetarian (type unknown) |
| Mixed | Varies by product or dairy (e.g. Emmentaler AOP, Fonterra) | Check each product |
| Animal | Required by the PDO specification (Parmigiano Reggiano, Grana Padano, Pecorino Romano) | Non-vegetarian |
| Not confirmed | Only "rennet", "enzymes" or a vegetarian claim | Treat as non-veg |

Each entry gives the products covered, any exceptions, the evidence level, a dated source, and where to buy it (brand site, search links for the main supermarkets in your country, and a nearby-shops map). A second list covers **whey**: sweet whey takes the coagulant of the cheese it came from, while acid whey and native (milk-filtered) whey involve no rennet. The scanner also shows a "Cheese coagulant" read-out for pasted labels.

The data lives in `data/cheese-rennet.json`. Run `python3 tools/build-cheese-db.py` to rebuild both `data/cheese-rennet-database.xlsx` and the copy built into `index.html`. Sources are re-checked monthly.

## What comes first

The **diet verdict** always comes first: vegan, vegetarian, lacto-vegetarian or non-vegetarian, with how each ingredient is made and whether an animal was killed. **Gluten and allergens** come second. For packaged food, the **Jaano health rating** (nutrition, processing and additives) is shown underneath as extra information.

## Gluten-free and allergens

- **Gluten-free category** in the index (ingredients, additives, drinks and dishes with no gluten source). Every entry and product shows *Gluten-free*, *Contains gluten*, *May contain gluten* or *depends*.
- **The 14 allergens** that EU labels must declare (Regulation (EU) 1169/2011, Annex II; this also covers the US "Big 9"). They are read from the product's declared allergens and traces (Open Food Facts) and from a scan of the ingredient text. The legal exemptions are applied: wheat glucose syrups and maltodextrin, fully refined soya oil, distilled spirits, and fish gelatine used as a fining agent.
- **My profile** (top right): choose your diet, *I avoid gluten*, and your allergens. Every result then warns "Contains your allergen" or "May contain your allergen". It is saved in your browser only.

## Jaano health rating (our own, evidence-based)

For packaged food, a rating out of 100 built from published standards. Each part is weighted by how strong the peer-reviewed evidence behind it is:

| Part | Weight | Standard | Evidence |
|---|---|---|---|
| Nutrition | 50% | Nutri-Score (A=100 … E=0), the EU front-of-pack standard derived from the UK FSA nutrient profiling model | In the EPIC cohort (471,495 adults), a diet of lower Nutri-Score quality predicted higher cancer risk ([Deschasaux et al., PLoS Med 2018](https://doi.org/10.1371/journal.pmed.1002651)) |
| Processing | 25% | NOVA (1=100, 2=80, 3=60, 4 ultra-processed=0) ([Monteiro et al. 2018](https://doi.org/10.1017/S1368980017000234)) | An umbrella review of 45 meta-analyses (about 10 million people) linked ultra-processed food to 32 health outcomes ([Lane et al., BMJ 2024](https://doi.org/10.1136/bmj-2023-077310)); an NIH randomised trial found about 500 extra kcal a day on an ultra-processed diet ([Hall et al., Cell Metab 2019](https://doi.org/10.1016/j.cmet.2019.05.008)) |
| Additives | 25% | Start at 100, minus 40 per high-risk, 20 per moderate and 8 per limited additive | Regulator and IARC decisions only (below) |
| Organic | 0% | Shown, not scored | Lower pesticide residues but no clear nutritional or health advantage ([Smith-Spangler et al., Ann Intern Med 2012](https://doi.org/10.7326/0003-4819-157-5-201209040-00007)) |

A high-risk additive caps the rating at 39. Bands: 80+ Excellent, 60–79 Good, 40–59 Fair, 20–39 Limit, under 20 Poor. If NOVA is missing, its weight is shared between nutrition and additives; with no Nutri-Score there is no rating. Sugar, salt and fat use the [UK front-of-pack traffic-light thresholds](https://www.gov.uk/government/publications/front-of-pack-nutrition-labelling-guidance). Each product also gets **better alternatives**: same category, rated Good or better, matching your diet and allergens. Products you scan are kept in a **Recently checked** list.

Additive risk levels are evidence-based only, and each one names its source:
- **High:** withdrawn or not authorised in the EU (e.g. E171), or classed by IARC as Group 1 or 2A as used in food (e.g. nitrites).
- **Moderate:** a mandatory EU warning label (the "Southampton" colours), banned or revoked in the US (e.g. Red No. 3), or IARC Group 2B (e.g. aspartame, BHA).
- **Limited:** EFSA found intake can exceed the safe level for some groups (phosphates, glutamates), or a mandatory laxative warning (polyols).


## Medicines: evidence-based side effects

- **Side effects** come word for word from the official FDA-approved label (openFDA): the boxed warning, the most common adverse reactions, contraindications, and warnings. These sections come from clinical trials and post-marketing data reviewed by the FDA.
- **Component warnings** for excipients use the wording that EU leaflets are required to carry under the European Commission/EMA excipient guideline (lactose, wheat starch, aspartame, sorbitol, peanut/soya oil, azo colours, sulphites, benzyl alcohol, PEG, parabens and others), plus FDA labelling rules and CDC/ACIP vaccine guidance (egg, gelatin, trace antibiotics, latex).

## What it does

- **One search box.** Type an ingredient, E-number, product, dish, medicine or vaccine, or a barcode. It searches the built-in index (330 curated entries with source and process) instantly, then live databases.
- **The index grows.** Scroll and the next entries load automatically. Type in the index filter and, after a short pause, matching ingredients from the Open Food Facts ingredient database that aren't in the index yet are added as **"Added live"** entries. They are classified with this site's rules (egg and cheese count as non-vegetarian) and kept in your browser for next time. The curated built-in entries still work offline.
- **Scan a barcode** with the phone camera, or from a photo.
- **Photo of a label.** On-device text recognition reads the ingredient list, then every ingredient is colour-coded.
- **Paste anything**, such as a label, menu or medicine leaflet, or read a web page.
- **Your diet:** Lacto-vegetarian (dairy, no egg), Lacto-ovo vegetarian (dairy + egg), or Vegan. Every result says "Fine for you / Not for you / Check". The Reference Index puts compatible matches first while keeping all filtered matches visible.
- **Restaurants & food places** worldwide or near you: 100% vegan, pure vegetarian, vegan options, vegetarian options, places whose name says vegetarian, veg-friendly cuisines, and gurdwaras and temples serving free vegetarian langar. Each shows open-now status, menu links and a cuisine-by-cuisine "what to order and what to ask" guide. Results come from three OpenStreetMap services at once (Nominatim, Photon, and Overpass when it isn't overloaded), so local search keeps working when one is down.
- **Any place on Earth:** type a country, state, city, town or village. Suggestions appear as you type (GeoNames via Open-Meteo, including small villages). Pick a whole country or state and the app lists its main towns and cities (from Wikidata) to choose from. Search radius goes up to 50 km.
- **Find a product near you:** "Find near me" on a product lists nearby grocery stores, plus where shoppers recently saw that exact product (Open Prices), sorted by distance.
- **Grocery & food stores:** health/organic, fresh produce and markets, Indian and world grocers, and supermarkets. "Check stock" links search the store's own website, and **"Recently seen here"** shows products shoppers have recently photographed on its shelves (Open Prices).
- **"Where it's been seen"** for any barcode: shops where it was recently on sale, with price and date.
- **Installable** as an app (Add to Home Screen) with light and dark themes.

## Data sources (all free; most need no sign-up)

| Source | Used for | Key |
|---|---|---|
| Open Food Facts (+ search-a-licious, ingredient taxonomy) | Packaged food & drink, barcodes, per-ingredient analysis, allergens, Nutri-Score, NOVA, additives, alternatives | none |
| Open Beauty Facts / Open Products Facts | Personal care & other consumables (barcode fallback) | none |
| Open Prices | Where and when a product was on a shop shelf | none |
| USDA FoodData Central | Generic (unbranded) foods and US branded foods with full ingredients | `DEMO_KEY` (or your own free key) |
| openFDA drug labels, NIH DailyMed | Medicine & vaccine excipients (inactive ingredients), label side effects | none |
| NIH RxNorm | Medicine name spelling suggestions | none |
| TheMealDB, TheCocktailDB | Recipes & cocktails, every ingredient checked | public test key |
| Fruityvice | Whole-fruit facts | none |
| Wikipedia | Background on what something is | none |
| OpenStreetMap (Overpass, Nominatim, Photon by Komoot), Open-Meteo geocoding | Restaurants, stores, gurdwaras/temples, places | none |
| Wikidata | Main towns and cities of a country or state | none |
| Spoonacular *(optional)* | Products, diet-matched recipes, chain-restaurant dishes | your own free key, stored only in your browser |

Not used: Edamam, API Ninjas, FatSecret and RapidAPI need sign-up. wger re-publishes Open Food Facts nutrition data without ingredient lists.

## Run it

Open `index.html` in a browser. That's it: it runs on its built-in JavaScript engine.

## Built in Rust

The engine and the build are Rust (a Cargo workspace in `rust/`):

- **`rust/jaano-core`**: the verdict engine. Text normalisation, the negation and compound-word rules, the keyword scanner (longest term first), the six diet classes, the strict cheese-rennet rule and the coagulant evidence ladder, plus opening hours, place classes and safe links for the map.
- **`rust/jaano-wasm`**: WebAssembly bindings. The page loads `pkg/jaano_wasm.js`, checks on the visitor's device that Rust and JavaScript give the same answers, then lets Rust read every label. If WebAssembly isn't available, the JavaScript engine carries on.
- **`rust/jaano-build`**: the site builder. `verified` rebuilds the Verified Index, `cheese` rebuilds the cheese workbook (`rust_xlsxwriter`), `site` assembles `dist/`. Its output is byte-identical to the old Python builders it replaced.

```sh
cargo test --workspace                       # unit tests + parity with the JavaScript engine
cargo run -p jaano-build -- verified         # Verified Index → data/ and index.html
cargo run -p jaano-build -- cheese           # cheese database → xlsx and index.html
wasm-pack build rust/jaano-wasm --release --target web --out-dir ../../pkg --no-typescript
cargo run -p jaano-build -- site             # dist/ = the deployable site
```

The parity fixtures in `rust/jaano-core/tests/fixtures/` come from `tools/export-parity.js`, which runs the page in a headless browser over 268 labels (`tests/parity/`), 637 opening-hours cases, link and place checks. The Rust engine must match all of them. `.github/workflows/pages.yml` runs the tests, builds the WebAssembly, runs the browser tests against the built site and deploys it.

## Browser screenshots

Requires Node.js 22 and npm. The Playwright suite checks the search/home flow
and Reference Index in desktop and mobile viewports. It also checks index
filtering and a denied-camera flow using a mocked camera permission response;
external requests are intercepted so tests do not need API credentials,
third-party services, or camera hardware.

```sh
npm ci
npx playwright install chromium
npm run test:visual
```

Named screenshots are saved to `test-results/screenshots/` (for example,
`search-home-desktop.png` and `reference-index-mobile.png`). The directory is
generated output and is git-ignored. In GitHub Actions, download the
`jaano-awareness-screenshots` artifact from the Visual browser tests run to
inspect the captured images.

## Deploy

**GitHub Pages (with the Rust engine):** in the repo, go to Settings → Pages → Build and deployment → Source: *GitHub Actions*. Every push to `main` then runs `.github/workflows/pages.yml`, which tests, compiles the Rust engine to WebAssembly and publishes `dist/`. The site appears at https://ranjpun.github.io/Jaano-Awareness/. (With *Deploy from a branch* the site still works, on the JavaScript engine.)

**Cloudflare Pages (recommended):** in the Cloudflare dashboard, go to Workers & Pages → Create → Pages → *Connect to Git* and pick this repo. Set build command to *(none)* and output directory to `/`. Cloudflare also runs `functions/api/proxy.js`, which relays the few allow-listed APIs that browsers can't call directly (for example DailyMed, Fruityvice, and USDA) and caches them for an hour. A visitor-entered USDA key is included in USDA request URLs; if a direct request fails, the site may retry through `/api/proxy`, whose request URL contains the key.

**Spoonacular for every visitor (optional):** in the Cloudflare Pages project, go to Settings → Variables and Secrets and add a secret named `SPOONACULAR_KEY`. `functions/api/spoon.js` then calls Spoonacular server-side with that key. The key never reaches the browser, only the read-only endpoints the site uses are allowed, and answers are cached for 6 hours to save quota. A visitor's own key, if they enter one under API keys, still takes priority.

Or from a terminal: `npx wrangler pages deploy . --project-name ingredient-ledger`

## Honest limits

- **Formulations change.** Treat every verdict as a strong starting point and check the pack in your hand.
- **Sources can vary by maker.** A curated ingredient reference is not product-specific verification; unclear sources are marked for checking (or Avoid with Strict on), and no numeric confidence score is implied.
- **Strict only changes uncertain ingredient sources.** “May contain” and other shared-line warnings are shown separately; Strict does not assess cross-contact risk.
- A clean scan means nothing flagged, not certified.
- Crowd-sourced data (Open Food Facts, OpenStreetMap, Open Prices) can be incomplete or out of date.
- **There is no free public source of live store inventory.** "Recently seen" is proof of a past sighting, not current stock.
- Not medical, religious or allergy advice. Never skip a prescribed medicine or vaccine on this basis; ask your pharmacist for an alternative.

Data © Open Food Facts contributors (ODbL), © OpenStreetMap contributors (ODbL), USDA FoodData Central (public domain), openFDA / NLM (public domain), TheMealDB, Wikipedia (CC BY-SA). Code: GPL-3.0 (see LICENSE).

## Design (v5, Jaano Awareness)

- **Name and logo:** "Jaano" is Hindi for "know". The logo is a leaf under a gold magnifying glass that enlarges its veins, with a pink lotus, composed from photographs (`icons/logo-*.png`; favicon, app and maskable icons in `icons/`).
- **One scrolling page:** hero (logo, search, three quick actions) → three steps → Label checker → Find food → Guide (with the cheese & whey rennet finder) → Ingredient index. The header links jump to each section and light up as you scroll.
- **Diet switch in the header** (Vegan · Vegetarian · Lacto-veg) on wide screens. It's the same setting as the profile dialog.
- Calm green palette with Inter type, and dark mode kept.

## Verified Index (v5)

828 entries, each with how it's made, what it's made from, whether an animal is killed, a confidence level and cited sources:

- **332 food additives**: every E-number on the EU Union list (Reg. 1333/2008 Annex II), with specifications from Reg. 231/2012. EFSA re-evaluation opinions and Wikipedia links come from the Open Food Facts additives taxonomy (ODbL).
- **292 medicine excipients and vaccine components**, sourced from NHS SPS, UKMi, the EMA excipients annex, the FDA Inactive Ingredient Database, UKHSA, the CDC Pink Book and the Gloucestershire NHS drugs-of-animal-origin guide.
- **204 hidden-source ingredients**: natural flavourings, finings, bone char, gelatine desserts, fish sauces and the like, sourced from the VRG Guide to Food Ingredients, 21 CFR 101.22 and EU Reg. 1334/2008.

Where Open Food Facts and this index disagree, the stricter verdict is used. Edit the TSV files in `tools/verified/`, then run `cargo run -p jaano-build -- verified`. That writes `data/verified-index.json` and inlines the index into `index.html`.

## The buy decision

Every product (barcode, product search, medicines, your own additions) opens with a one-line decision for the visitor's own profile: **Good to buy**, **Don't buy**, **Check before you buy** or **Can't tell yet** (for medicines: Suitable, Not suitable, Ask your pharmacist first). Under it are only the facts that decided it:

- the ingredients that don't fit their diet, or whose source isn't stated (strict mode counts those as a no);
- their own allergens, contained or "may contain";
- disagreement with Open Food Facts' own ingredient analysis (never called safe when the two disagree);
- how much there was to go on (no ingredient list means no "Good to buy");
- the health rating, ultra-processing and flagged additives, as information.

Sugar that may have been refined with bone char (invert sugar syrup, refined cane sugar) is never used for the decision or the product's verdict. Wherever sugar appears, a highlighted footnote pop-up explains it instead. The decision always ends with: *Your decision to buy, your choice.*

INS numbers written without the E, as on Indian and Codex labels (`emulsifiers [322(i), 471]`, `INS 412`), are read as E-numbers in both engines.

## Adding products (community research)

The Label checker has an **Add a product** form. The browser:

1. checks the ingredient list with the engine and shows the buy decision;
2. validates the barcode's check digit and looks the product up in Open Food Facts, comparing its ingredient list with the visitor's (a mismatch or a different verdict is flagged); without a barcode it searches by name and offers matches;
3. researches every ingredient Jaano doesn't know in the Open Food Facts ingredient database and adds what it learns to this device's index;
4. saves the product on the device, so searching finds it.

**Send it in** opens the GitHub form `.github/ISSUE_TEMPLATE/add-product.yml`, already filled in (a free GitHub account is needed; a photo of the label can be attached). `.github/workflows/submission.yml` then runs `jaano-build submission`, which reads the issue only from the event file, validates it, researches it again (engine verdict, Open Food Facts, duplicates), replies on the issue and puts the product on a branch `submission/issue-N`. **Nothing goes live until the owner merges that branch**; the site then loads it from `data/community-products.json`. Verdicts are never stored: the page works them out from the ingredient text with its current rules.

## Apps on every platform

- **Any browser, any OS:** the site installs as an app (manifest with icons, shortcuts and screenshots, offline service worker). "Install the app" in the footer; on iPhone and iPad, Safari → Share → Add to Home Screen; on a Mac, Safari → File → Add to Dock.
- **iOS, iPadOS, Apple-silicon Macs and Android:** native apps in `apps/` (Capacitor). The whole site and its reference are bundled, so they work offline; barcodes are scanned with the native ML Kit scanner; sharing uses the system share sheet. They read reviewed community products and the update notice from the live site. `.github/workflows/apps.yml` builds an Android APK and a Play App Bundle (signed when the upload-key secrets are set) and checks that the iOS project compiles.
- **Windows:** the Microsoft Store package is made from the live site with PWABuilder.
- **Keeping current:** `.github/workflows/refresh.yml` runs every Monday: latest Open Food Facts additives data, Verified Index rebuild, all tests, a check of every cited source link, and an issue with a branch to review.

Store text, privacy answers, screenshots and step-by-step publishing: `store/listing.md`, `store/PUBLISHING.md`. Privacy policy: `privacy.html`.

## Search engines

`sitemap.xml` lists the site and `robots.txt` allows every crawler. Search engines read `robots.txt` only from the root of a domain, so on `ranjpun.github.io/Jaano-Awareness/` submit the sitemap in Google Search Console (https://ranjpun.github.io/Jaano-Awareness/sitemap.xml); with a custom domain the robots file is picked up as well.

## Licence

Copyright © 2026 ranjpun. **All rights reserved.** No part of this website, its code, design, logo, text or compiled data may be copied, modified, redistributed or reused without prior written permission. See [LICENSE](LICENSE). Third-party data keeps its own licence (listed in LICENSE).

