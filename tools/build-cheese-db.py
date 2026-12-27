#!/usr/bin/env python3
"""Build the cheese coagulant workbook and inline the database into index.html.

Usage:  python3 tools/build-cheese-db.py
Reads   data/cheese-rennet.json
Writes  data/cheese-rennet-database.xlsx
        index.html (between /*CHEESE_DB_START*/ and /*CHEESE_DB_END*/)
"""
import json, re, pathlib
from openpyxl import Workbook
from openpyxl.styles import Font, PatternFill, Alignment, Border, Side
from openpyxl.utils import get_column_letter
from openpyxl.worksheet.table import Table, TableStyleInfo

ROOT = pathlib.Path(__file__).resolve().parent.parent
db = json.loads((ROOT / "data/cheese-rennet.json").read_text())

LABEL = {"microbial": "Microbial rennet (confirmed)", "fpc": "FPC (fermentation-produced chymosin)",
         "plant": "Plant / thistle rennet", "acid_set": "Acid-set (no rennet)",
         "non_animal_unspecified": "Non-animal, type unspecified", "mixed": "Mixed: varies by product",
         "animal": "Animal rennet", "unconfirmed": "Not confirmed", "follows_cheese": "Follows source cheese",
         "no_coagulant": "No coagulant (milk-filtered)"}
VERDICT = {"microbial": "Lacto-vegetarian", "fpc": "Lacto-vegetarian (FPC, flagged)", "plant": "Lacto-vegetarian",
           "acid_set": "Lacto-vegetarian", "non_animal_unspecified": "Lacto-vegetarian (type unspecified)",
           "mixed": "Check each product", "animal": "Non-vegetarian", "unconfirmed": "Treat as non-veg until confirmed",
           "follows_cheese": "Unconfirmed", "no_coagulant": "Lacto-vegetarian"}
FILL = {"microbial": "D8EFD9", "fpc": "DDE8F6", "plant": "D8EFD9", "acid_set": "D8EFD9",
        "non_animal_unspecified": "EAF2D7", "mixed": "FBEFD0", "animal": "F6D6D0", "unconfirmed": "FBE3C8",
        "follows_cheese": "FBE3C8", "no_coagulant": "D8EFD9"}
ORDER = ["United States and Canada", "Ireland and United Kingdom", "Europe", "Australia, New Zealand and Asia",
         "Plant (thistle) rennet cheeses", "Acid-set cheeses (no rennet)", "Cheeses that must use animal rennet"]
CLS_ORDER = ["microbial", "fpc", "plant", "acid_set", "non_animal_unspecified", "mixed", "animal", "unconfirmed"]

F = "Arial"
hdr_font = Font(name=F, bold=True, color="FFFFFF", size=10)
hdr_fill = PatternFill("solid", fgColor="3B3530")
body = Font(name=F, size=10)
wrap = Alignment(wrap_text=True, vertical="top")
thin = Border(bottom=Side(style="thin", color="DDD6CC"))

def header(ws, row, cols, widths):
    for i, (c, w) in enumerate(zip(cols, widths), 1):
        cell = ws.cell(row=row, column=i, value=c)
        cell.font, cell.fill, cell.alignment = hdr_font, hdr_fill, Alignment(wrap_text=True, vertical="center")
        ws.column_dimensions[get_column_letter(i)].width = w
    ws.freeze_panes = ws.cell(row=row + 1, column=3)

wb = Workbook()
# ---------------- Read me
ws = wb.active; ws.title = "Read me"
ws.column_dimensions["A"].width = 34; ws.column_dimensions["B"].width = 100
lines = [
    (db["title"], None), ("Version (last verified)", db["version"]), ("Next monthly review", db["next_review"]), ("", None),
    ("Rule", "A cheese does not count as vegetarian just because it says 'vegetarian', 'suitable for vegetarians', or has no obvious meat. The coagulant has to be named by the manufacturer, on the label, or in an official specification."),
    ("Three coagulant types", "1) Animal enzymes from the stomachs of calves, lambs or kids. 2) Conventional microbial rennet: enzymes from moulds such as Rhizomucor miehei. 3) Fermentation-produced chymosin (FPC), made by genetically engineered microorganisms. FPC is not the same as microbial rennet: it is listed separately and never counted as microbial."),
    ("Evidence levels", "Brand-wide statement · Product confirmed by the maker · Label names the coagulant · Official specification · Third-party certification (type unspecified) · Claim only ('rennet', 'enzymes' or 'vegetarian' with no source = NOT confirmed)."),
    ("Where to buy", "In the 'Cheese' sheet, open the brand site, then look for the product at a local supermarket. The website's finder adds search links for the main retailers in your country, plus a 'near me' map search."),
    ("Updating", "Edit data/cheese-rennet.json, then run: python3 tools/build-cheese-db.py. That rebuilds this workbook and the copy built into the website. A monthly scheduled task re-checks every source."),
    ("Not advice", "Recipes and suppliers change. A maker can switch enzyme without changing the pack, so always check the current label."),
]
for r, (a, b) in enumerate(lines, 1):
    ws.cell(row=r, column=1, value=a).font = Font(name=F, bold=True, size=14 if r == 1 else 10)
    c = ws.cell(row=r, column=2, value=b); c.font = body; c.alignment = wrap
r += 2
ws.cell(row=r, column=1, value="Class").font = hdr_font; ws.cell(row=r, column=1).fill = hdr_fill
ws.cell(row=r, column=2, value="Meaning").font = hdr_font; ws.cell(row=r, column=2).fill = hdr_fill
for k in CLS_ORDER:
    r += 1
    a = ws.cell(row=r, column=1, value=LABEL[k]); a.font = Font(name=F, bold=True, size=10); a.fill = PatternFill("solid", fgColor=FILL[k])
    b = ws.cell(row=r, column=2, value=db["classes"][k]); b.font = body; b.alignment = wrap

# ---------------- Cheese
ws = wb.create_sheet("Cheese")
cols = ["Section", "Brand / cheese", "Products covered", "Cheese types", "Maker", "Country", "Markets",
        "Coagulant class", "Verdict", "Evidence level", "What the source says", "Exceptions", "Whey note",
        "Source title", "Source URL", "Brand site", "Last verified"]
header(ws, 1, cols, [22, 30, 42, 24, 26, 9, 18, 26, 24, 22, 60, 44, 36, 34, 44, 30, 13])
rows = sorted(db["cheese"], key=lambda e: (ORDER.index(e["section"]), CLS_ORDER.index(e["cls"])))
for i, e in enumerate(rows, 2):
    vals = [e["section"], e["brand"], "; ".join(e["products"]), ", ".join(e["types"]), e["maker"], e["country"],
            ", ".join(e["markets"]), LABEL[e["cls"]], VERDICT[e["cls"]], db["evidence"][e["evidence"]], e["statement"],
            e["exceptions"], e["whey"], e["source"]["title"], e["source"]["url"], e["site"], db["version"]]
    for j, v in enumerate(vals, 1):
        c = ws.cell(row=i, column=j, value=v); c.font = body; c.alignment = wrap; c.border = thin
        if j in (15, 16) and v: c.hyperlink = v; c.font = Font(name=F, size=10, color="0B5CAD", underline="single")
    ws.cell(row=i, column=8).fill = PatternFill("solid", fgColor=FILL[e["cls"]])
last = len(rows) + 1
t = Table(displayName="CheeseCoagulants", ref=f"A1:{get_column_letter(len(cols))}{last}")
t.tableStyleInfo = TableStyleInfo(name="TableStyleLight1", showRowStripes=False); ws.add_table(t)

# ---------------- Whey
ws2 = wb.create_sheet("Whey sources")
wcols = ["Whey source", "Coagulant class", "Verdict", "What the source says", "Source title", "Source URL", "Last verified"]
header(ws2, 1, wcols, [40, 26, 34, 80, 40, 50, 13])
for i, w in enumerate(db["whey"], 2):
    vals = [w["name"], LABEL[w["cls"]], w["verdict"], w["statement"], w["source"]["title"], w["source"]["url"], db["version"]]
    for j, v in enumerate(vals, 1):
        c = ws2.cell(row=i, column=j, value=v); c.font = body; c.alignment = wrap; c.border = thin
        if j == 6 and v: c.hyperlink = v; c.font = Font(name=F, size=10, color="0B5CAD", underline="single")
    ws2.cell(row=i, column=2).fill = PatternFill("solid", fgColor=FILL[w["cls"]])
t2 = Table(displayName="WheySources", ref=f"A1:G{len(db['whey']) + 1}")
t2.tableStyleInfo = TableStyleInfo(name="TableStyleLight1", showRowStripes=False); ws2.add_table(t2)

# ---------------- Summary (formulas)
ws3 = wb.create_sheet("Summary")
ws3.column_dimensions["A"].width = 38; ws3.column_dimensions["B"].width = 14; ws3.column_dimensions["C"].width = 14
for j, h in enumerate(["Coagulant class", "Entries", "Share"], 1):
    c = ws3.cell(row=1, column=j, value=h); c.font = hdr_font; c.fill = hdr_fill
for i, k in enumerate(CLS_ORDER, 2):
    ws3.cell(row=i, column=1, value=LABEL[k]).font = body
    ws3.cell(row=i, column=1).fill = PatternFill("solid", fgColor=FILL[k])
    ws3.cell(row=i, column=2, value=f"=COUNTIF(Cheese!$H$2:$H${last},A{i})").font = body
    c = ws3.cell(row=i, column=3, value=f"=IF($B${len(CLS_ORDER)+2}=0,0,B{i}/$B${len(CLS_ORDER)+2})"); c.font = body; c.number_format = "0.0%"
tr = len(CLS_ORDER) + 2
ws3.cell(row=tr, column=1, value="Total").font = Font(name=F, bold=True, size=10)
ws3.cell(row=tr, column=2, value=f"=SUM(B2:B{tr-1})").font = Font(name=F, bold=True, size=10)
c = ws3.cell(row=tr, column=3, value=f"=SUM(C2:C{tr-1})"); c.font = Font(name=F, bold=True, size=10); c.number_format = "0.0%"
ws3.cell(row=tr + 2, column=1, value="Counts are formulas over the Cheese sheet, so they update when rows change.").font = Font(name=F, italic=True, size=9)

out = ROOT / "data/cheese-rennet-database.xlsx"
wb.save(out)

# ---------------- inline into index.html
idx = ROOT / "index.html"
html = idx.read_text()
payload = json.dumps(db, ensure_ascii=False, separators=(",", ":")).replace("</", "<\\/")
new, n = re.subn(r"/\*CHEESE_DB_START\*/.*?/\*CHEESE_DB_END\*/",
                 lambda m: "/*CHEESE_DB_START*/" + payload + "/*CHEESE_DB_END*/", html, flags=re.S)
if n == 1:
    idx.write_text(new); print("inlined into index.html")
else:
    print("marker not found in index.html; skipped inlining")
print("wrote", out)
