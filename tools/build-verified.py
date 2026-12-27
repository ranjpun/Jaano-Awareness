#!/usr/bin/env python3
"""Build the Verified Index and inline it into index.html.

Sources:
  tools/verified/additives.tsv   EU Union list of food additives (Reg. 1333/2008 Annex II), one row per E-number
  tools/verified/excipients.tsv  medicine excipients and vaccine components
  tools/verified/hidden.tsv      ingredients that can hide an animal source
  tools/verified/off-additives.txt  Open Food Facts additives taxonomy (ODbL) for synonyms, EFSA opinions, Wikipedia links

Writes data/verified-index.json and the block between /*VI_START*/ and /*VI_END*/ in index.html.
Usage: python3 tools/build-verified.py
"""
import json, re, pathlib, datetime

ROOT = pathlib.Path(__file__).resolve().parent.parent
V = ROOT / "tools" / "verified"
TODAY = datetime.date.today().isoformat()

SRC = {
  "EU1333": ("EU Reg. 1333/2008 Annex II: Union list of authorised food additives", "https://eur-lex.europa.eu/eli/reg/2008/1333/oj"),
  "EU231": ("EU Reg. 231/2012: specifications for food additives", "https://eur-lex.europa.eu/eli/reg/2012/231/oj"),
  "EU2022": ("EU Reg. 2022/63: titanium dioxide (E171) removed from the Union list", "https://eur-lex.europa.eu/eli/reg/2022/63/oj"),
  "EU1334": ("EU Reg. 1334/2008 on flavourings (source materials may be vegetable, animal or microbial)", "https://eur-lex.europa.eu/eli/reg/2008/1334/oj"),
  "EU1169": ("EU Reg. 1169/2011 on food information (allergen labelling of egg, milk, fish)", "https://eur-lex.europa.eu/eli/reg/2011/1169/oj"),
  "FDA101": ("US FDA 21 CFR 101.22: natural flavor may include meat, seafood, poultry, eggs or dairy", "https://www.ecfr.gov/current/title-21/section-101.22"),
  "SPS": ("NHS Specialist Pharmacy Service: Avoiding animal contents within medicines", "https://sps.nhs.uk/articles/avoiding-animal-contents-within-medicines/"),
  "SPSQA": ("UK Medicines Information Q&A: Excipients, considerations for vegan patients (2019)", "https://www.sps.nhs.uk/wp-content/uploads/2019/07/QA-Vegan-excipients-2019.docx"),
  "VSOC": ("The Vegan Society: Practical considerations for vegan-friendly medicines", "https://www.vegansociety.com/node/130863"),
  "PJ": ("The Pharmaceutical Journal: Going vegan, the rise of animal-free medicines", "https://pharmaceutical-journal.com/article/feature/going-vegan-the-rise-of-animal-free-medicines"),
  "BMJ": ("Tatham & Patel, BMJ 2014: animal-derived excipients in the 100 most prescribed medicines", "https://pmc.ncbi.nlm.nih.gov/articles/PMC4173731"),
  "UKHSA": ("UKHSA: Guide to the use of human and animal products in vaccines", "https://www.gov.uk/government/publications/use-of-human-and-animal-products-in-vaccines/guide-to-the-use-of-human-and-animal-products-in-vaccines"),
  "GEL": ("UKHSA: Vaccines and porcine gelatine", "https://www.gov.uk/government/publications/vaccines-and-porcine-gelatine/vaccines-and-porcine-gelatine"),
  "GLOS": ("Gloucestershire Hospitals NHS: Drugs of animal origin guidance", "https://www.gloshospitals.nhs.uk/documents/26266/Drugs_of_Animal_Origin_Guidance.pdf"),
  "IID": ("US FDA Inactive Ingredient Database (excipients in approved drugs)", "https://www.accessdata.fda.gov/scripts/cder/iig/index.cfm"),
  "EMA": ("EMA: Annex on excipients with known effect in the labelling and package leaflet", "https://www.ema.europa.eu/en/annex-european-commission-guideline-excipients-labelling-and-package-leaflet-medicinal-products-human-use"),
  "CDC": ("CDC Pink Book Appendix B: Vaccine excipient summary", "https://www.cdc.gov/vaccines/pubs/pinkbook/downloads/appendices/B/excipient-table-2.pdf"),
  "VRG": ("Vegetarian Resource Group: Guide to Food Ingredients", "https://www.vrg.org/ingredients/index.php"),
}
VERDICT = {"V": ("yes", "yes", 0), "C": ("maybe", "maybe", 0), "L": ("no", "yes", 0), "G": ("no", "yes", 0), "E": ("no", "no", 1), "N": ("no", "no", 0)}
KILL = {"V": "none", "C": "depends", "L": "no", "G": "no", "E": "no", "N": "yes"}
KN = {
  "none": "No animal involved.",
  "depends": "Depends on the source the maker used: plant, mineral, synthetic or microbial versions involve no animal; animal versions come from slaughtered animals.",
  "no": "Taken from living animals; no animal is killed to obtain it.",
  "egg": "No animal is killed to collect eggs, but egg counts as non-vegetarian under this site's egg rule (switch to 'Vegetarian + egg' if egg is fine for you).",
  "yes": "Comes from slaughtered or killed animals, fish or insects.",
}
SUMMARY = {"V": "No animals are involved. Safe for vegans.",
           "C": "It can be plant, synthetic or animal-derived. Ask the maker or look for a vegan/vegetarian claim.",
           "L": "Dairy-derived: fine for lacto-vegetarians, not vegan.",
           "G": "An animal product taken without killing (bees or sheep): vegetarian, not vegan.",
           "E": "Egg-derived: not vegan, and non-vegetarian under this site's egg rule.",
           "N": "Comes from killed animals, fish or insects: non-vegetarian."}
STOP = {"sugar", "salt", "water", "alcohol", "starch", "oil", "fat", "colour", "color", "flavour", "flavouring", "flavourings",
        "flavoring", "flavor", "white sugar", "cane sugar", "granulated sugar", "brown sugar", "soft brown sugar", "light brown sugar",
        "icing sugar", "powdered sugar", "confectioner's sugar", "pastry", "bread", "sliced bread", "pasta", "spaghetti", "penne",
        "chips", "fries", "chocolate", "dark chocolate", "sponge", "margarine", "spread", "soap", "toothpaste", "lipstick", "lip gloss",
        "candles", "tallow candles", "gum base", "energy drink", "batter", "sucrose", "glucose", "saccharose", "dextrin", "fortified cereal",
        "fruit wax", "edible glitter", "lustre dust", "natural colour", "red colour", "pink colour", "colour", "mel", "chalk", "salt", "saline"}

def norm(s): return re.sub(r"\s+", " ", s.strip().lower())
def clean_name(s): return re.sub(r"\s*\((pharmaceutical|food|excipient|food / gum base|food / cosmetics|supplements?|cosmetic|medical nutrition|vaccine [a-z ]+|hard capsule shell|soft capsule shell|tablet binder|suppository / pessary shell|oral dispersible film / gummy|nipple creams|eye ointments|eye drops|in medicines|unspecified|some|restaurant|commercial|traditional|claim only|cereal marshmallows|vitamin coatings|cheese|cask ale finings|sugar refining|set|household)\)", "", s).strip()

def terms_from(name, aliases):
    out = []
    base = clean_name(name)
    parts = [base] + re.split(r"\s*/\s*|,\s*", base) + [x.strip() for x in aliases.split(",")]
    for m in re.findall(r"\(([^)]*)\)", base): parts += re.split(r",\s*", m)
    for p in parts:
        p = norm(re.sub(r"\s*\([^)]*\)", "", p))
        if len(p) < 3 or p in STOP or p == "—": continue
        if p not in out: out.append(p)
    return out

off = {}
txt = (V / "off-additives.txt").read_text(encoding="utf-8")
for b in re.split(r"\n\s*\n", txt):
    m = re.search(r"^en:\s*(E\d{3,4}[a-z]?(?:\((?:i|ii|iii|iv|v|vi)\))?)\s*,?\s*(.*)$", b, re.M)
    if not m: continue
    g = lambda k: (re.search(r"^" + k + r":en:\s*(.+)$", b, re.M) or [None, None])[1]
    off[m.group(1).lower()] = {"names": [x.strip() for x in m.group(2).split(",") if x.strip()], "vegan": g("vegan"),
                               "efsa": g("efsa_evaluation"), "efsa_url": g("efsa_evaluation_url"), "wiki": g("wikipedia")}

def rows(fn):
    for line in (V / fn).read_text(encoding="utf-8").splitlines():
        if line.strip() and not line.startswith("#"): yield [x.strip() for x in line.split("|")]

def entry(name, aka, c, fn, verdict, frm, how, srcs, vicat, ecode=""):
    v, g, eo = VERDICT[verdict]
    kl = KILL[verdict]
    o = frm[0].upper() + frm[1:]
    if verdict == "L" and not re.search(r"milk|whey|lactose|dairy|cheese|cream|butter", o, re.I): o += " (dairy)"
    e = {"n": name, "aka": aka, "c": c, "s": (name + " is made from " + frm + ". " + SUMMARY[verdict]), "v": v, "g": g,
         "t": how, "kw": [], "kl": kl, "kn": KN["egg" if eo else kl], "o": o, "h": how,
         "sources": [{"label": SRC[k][0] if k in SRC else k[0], "url": SRC[k][1] if k in SRC else k[1]} for k in srcs],
         "vi": {"cat": vicat, "fn": fn, "e": ecode, "conf": "High" if verdict != "C" else "Medium", "from": frm, "date": TODAY}}
    if eo: e["eo"] = 1
    return e

out = []
seen_kw = {}
# ---- additives
for code, name, fn, verdict, frm, how in rows("additives.tsv"):
    o = off.get(code.lower()) or off.get(re.sub(r"\(.*\)", "", code.lower())) or {}
    srcs = ["EU1333", "EU231"]
    if code == "E171": srcs.append("EU2022")
    extra = []
    if o.get("efsa_url"): extra.append((("EFSA opinion: " + o["efsa"])[:150] if o.get("efsa") else "EFSA re-evaluation", o["efsa_url"]))
    if o.get("wiki"): extra.append(("Wikipedia: " + name.split(",")[0].split("(")[0].strip(), o["wiki"]))
    if verdict == "C" and re.search(r"fat|fatty|stear|oleic|palmit|glycer", frm + how, re.I): srcs.append("SPS")
    if code in ("E120", "E904", "E901", "E920", "E1105", "E966", "E322", "E471", "E422", "E570", "E153", "E441"): srcs.append("VRG")
    vicat = "Flavour enhancers" if fn.startswith("Flavour") else ("Enzymes" if fn == "Enzyme" else "Food additives")
    e = entry(code + " " + name, ", ".join([n for n in o.get("names", []) if n.lower() not in name.lower()][:6]), "add", fn, verdict, frm, how, srcs, vicat, code)
    e["sources"] += [{"label": t, "url": u} for t, u in extra]
    if o.get("vegan") and {"yes": "V", "no": "N", "maybe": "C"}.get(o["vegan"]) not in (verdict, None) and not (verdict in "LGE" and o["vegan"] == "no"):
        e["t"] += " (Open Food Facts lists vegan: " + o["vegan"] + "; this index uses the stricter reading where the sources differ.)"
    kws = [code.lower(), re.sub(r"\(.*\)", "", code.lower()), code.lower().replace("e", "e ", 1)]
    kws += terms_from(name, ", ".join(n for n in o.get("names", []) if len(n) > 3))
    e["kw"] = [k for k in dict.fromkeys(kws) if k and k not in STOP and not re.match(r"^(?!e ?\d)[a-z]{1,4}\d[a-z0-9]*$", k) and k not in ("asuccin",)]
    out.append(e)
# ---- excipients and hidden sources
for fn_tsv, c in (("excipients.tsv", "excip"), ("hidden.tsv", "hidden")):
    for name, aka, fn, verdict, frm, how, keys in rows(fn_tsv):
        srcs = [k for k in keys.split(",") if k]
        if fn.startswith("Flavour"): vicat = "Flavourings"
        elif "Vitamin" in fn or "Fortificant" in fn: vicat = "Vitamins"
        elif "Enzyme" in fn or "Coagulant" in fn: vicat = "Enzymes"
        else: vicat = "Medicine excipients" if c == "excip" else "Hidden sources"
        e = entry(clean_name(name) if c == "hidden" else name, aka, c, fn, verdict, frm, how, srcs, vicat)
        e["kw"] = terms_from(name, aka)
        out.append(e)

# everyday words that must keep their meaning on food labels (the general entry keeps them)
KW_BLOCK = {"insulin", "albumin", "squalene", "omega-3", "omega 3", "salmon", "dha", "fish oil", "gelatin", "gelatine", "honey",
            "beeswax", "lanolin", "shellac", "carmine", "cochineal", "lecithin", "whey", "casein", "lactose", "glycerin", "glycerol"}
KW_KEEP = {"E901 Beeswax, white and yellow": {"beeswax"}, "E904 Shellac": {"shellac"}, "E120 Cochineal, carminic acid, carmines": {"carmine", "cochineal"},
           "E322 Lecithins": {"lecithin"}, "E422 Glycerol": {"glycerol", "glycerin"}, "Lactose monohydrate": {"lactose"},
           "Lanolin": {"lanolin"}, "Fish oil (pharmaceutical)": {"fish oil"}}
for e in out:
    keep = KW_KEEP.get(e["n"], set())
    e["kw"] = [k for k in e["kw"] if k not in KW_BLOCK or k in keep]
# a keyword belongs to the first entry that claims it inside the Verified Index
own = {}
for e in out:
    keep = []
    for k in e["kw"]:
        if k in own and own[k] is not e: continue
        own[k] = e; keep.append(k)
    e["kw"] = keep

(ROOT / "data").mkdir(exist_ok=True)
(ROOT / "data" / "verified-index.json").write_text(json.dumps({"built": TODAY, "count": len(out), "entries": out}, ensure_ascii=False, indent=1), encoding="utf-8")
idx = ROOT / "index.html"
html = idx.read_text(encoding="utf-8")
payload = json.dumps(out, ensure_ascii=False, separators=(",", ":")).replace("</", "<\\/")
new, n = re.subn(r"/\*VI_START\*/.*?/\*VI_END\*/", lambda m: "/*VI_START*/" + payload + "/*VI_END*/", html, flags=re.S)
if n == 1: idx.write_text(new, encoding="utf-8")
from collections import Counter
print("entries", len(out), Counter(e["c"] for e in out), Counter(e["vi"]["cat"] for e in out), "inlined" if n == 1 else "marker missing")
