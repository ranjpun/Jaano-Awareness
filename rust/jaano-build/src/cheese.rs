//! Cheese coagulant database: builds data/cheese-rennet-database.xlsx from data/cheese-rennet.json
//! and inlines the database into index.html between /*CHEESE_DB_START*/ and /*CHEESE_DB_END*/.

use rust_xlsxwriter::{Color, Format, FormatAlign, FormatBorder, Formula, Table, TableColumn, TableStyle, Url, Workbook, Worksheet};
use serde_json::Value;
use std::path::Path;

const CLS_ORDER: [&str; 8] = ["microbial", "fpc", "plant", "acid_set", "non_animal_unspecified", "mixed", "animal", "unconfirmed"];
const SECTIONS: [&str; 7] = [
    "United States and Canada", "Ireland and United Kingdom", "Europe", "Australia, New Zealand and Asia",
    "Plant (thistle) rennet cheeses", "Acid-set cheeses (no rennet)", "Cheeses that must use animal rennet",
];

fn label(c: &str) -> &'static str {
    match c {
        "microbial" => "Microbial rennet (confirmed)",
        "fpc" => "FPC (fermentation-produced chymosin)",
        "plant" => "Plant / thistle rennet",
        "acid_set" => "Acid-set (no rennet)",
        "non_animal_unspecified" => "Non-animal, type unspecified",
        "mixed" => "Mixed: varies by product",
        "animal" => "Animal rennet",
        "follows_cheese" => "Follows source cheese",
        "no_coagulant" => "No coagulant (milk-filtered)",
        _ => "Not confirmed",
    }
}
fn verdict(c: &str) -> &'static str {
    match c {
        "microbial" | "plant" | "acid_set" | "no_coagulant" => "Lacto-vegetarian",
        "fpc" => "Lacto-vegetarian (FPC, flagged)",
        "non_animal_unspecified" => "Lacto-vegetarian (type unspecified)",
        "mixed" => "Check each product",
        "animal" => "Non-vegetarian",
        "follows_cheese" => "Unconfirmed",
        _ => "Treat as non-veg until confirmed",
    }
}
fn fill(c: &str) -> u32 {
    match c {
        "microbial" | "plant" | "acid_set" | "no_coagulant" => 0xD8EFD9,
        "fpc" => 0xDDE8F6,
        "non_animal_unspecified" => 0xEAF2D7,
        "mixed" => 0xFBEFD0,
        "animal" => 0xF6D6D0,
        _ => 0xFBE3C8,
    }
}

fn s(v: &Value) -> String {
    match v {
        Value::String(x) => x.clone(),
        Value::Null => String::new(),
        Value::Array(a) => a.iter().map(s).collect::<Vec<_>>().join(", "),
        other => other.to_string(),
    }
}
fn joined(v: &Value, sep: &str) -> String {
    v.as_array().map(|a| a.iter().map(s).collect::<Vec<_>>().join(sep)).unwrap_or_default()
}

struct Fmt {
    hdr: Format,
    body: Format,
    link: Format,
    bold: Format,
}

fn fmts() -> Fmt {
    let base = Format::new().set_font_name("Arial").set_font_size(10);
    Fmt {
        hdr: base.clone().set_bold().set_font_color(Color::White).set_background_color(Color::RGB(0x3B3530)).set_text_wrap().set_align(FormatAlign::VerticalCenter),
        body: base.clone().set_text_wrap().set_align(FormatAlign::Top).set_border_bottom(FormatBorder::Thin).set_border_bottom_color(Color::RGB(0xDDD6CC)),
        link: base.clone().set_font_color(Color::RGB(0x0B5CAD)).set_underline(rust_xlsxwriter::FormatUnderline::Single).set_text_wrap().set_align(FormatAlign::Top),
        bold: base.set_bold(),
    }
}

fn header(ws: &mut Worksheet, f: &Fmt, cols: &[&str], widths: &[f64]) {
    for (i, (c, w)) in cols.iter().zip(widths).enumerate() {
        ws.write_string_with_format(0, i as u16, *c, &f.hdr).unwrap();
        ws.set_column_width(i as u16, *w).unwrap();
    }
    ws.set_freeze_panes(1, 2).unwrap();
}

fn table(ws: &mut Worksheet, name: &str, cols: &[&str], rows: u32) {
    let t = Table::new()
        .set_name(name)
        .set_style(TableStyle::Light1)
        .set_banded_rows(false)
        .set_columns(&cols.iter().map(|c| TableColumn::new().set_header(*c)).collect::<Vec<_>>());
    ws.add_table(0, 0, rows.max(1), cols.len() as u16 - 1, &t).unwrap();
}

pub fn build(root: &Path) {
    let raw = std::fs::read_to_string(root.join("data/cheese-rennet.json")).expect("data/cheese-rennet.json");
    let db: Value = serde_json::from_str(&raw).expect("cheese-rennet.json is not valid JSON");
    let f = fmts();
    let mut wb = Workbook::new();
    let version = s(&db["version"]);

    // ---- Read me
    {
        let ws = wb.add_worksheet().set_name("Read me").unwrap();
        ws.set_column_width(0, 34).unwrap();
        ws.set_column_width(1, 100).unwrap();
        let title = Format::new().set_font_name("Arial").set_font_size(14).set_bold();
        let wrap = Format::new().set_font_name("Arial").set_font_size(10).set_text_wrap().set_align(FormatAlign::Top);
        let lines: Vec<(String, String)> = vec![
            (s(&db["title"]), String::new()),
            ("Version (last verified)".into(), version.clone()),
            ("Next monthly review".into(), s(&db["next_review"])),
            (String::new(), String::new()),
            ("Rule".into(), "A cheese does not count as vegetarian just because it says 'vegetarian', 'suitable for vegetarians', or has no obvious meat. The coagulant has to be named by the manufacturer, on the label, or in an official specification.".into()),
            ("Three coagulant types".into(), "1) Animal enzymes from the stomachs of calves, lambs or kids. 2) Conventional microbial rennet: enzymes from moulds such as Rhizomucor miehei. 3) Fermentation-produced chymosin (FPC), made by genetically engineered microorganisms. FPC is not the same as microbial rennet: it is listed separately and never counted as microbial.".into()),
            ("Evidence levels".into(), "Brand-wide statement · Product confirmed by the maker · Label names the coagulant · Official specification · Third-party certification (type unspecified) · Claim only ('rennet', 'enzymes' or 'vegetarian' with no source = NOT confirmed).".into()),
            ("Where to buy".into(), "In the 'Cheese' sheet, open the brand site, then look for the product at a local supermarket. The website's finder adds search links for the main retailers in your country, plus a 'near me' map search.".into()),
            ("Updating".into(), "Edit data/cheese-rennet.json, then run: cargo run -p jaano-build -- cheese. That rebuilds this workbook and the copy built into the website. A monthly scheduled task re-checks every source.".into()),
            ("Not advice".into(), "Recipes and suppliers change. A maker can switch enzyme without changing the pack, so always check the current label.".into()),
        ];
        let mut r = 0u32;
        for (i, (a, b)) in lines.iter().enumerate() {
            r = i as u32;
            ws.write_string_with_format(r, 0, a, if i == 0 { &title } else { &f.bold }).unwrap();
            if !b.is_empty() {
                ws.write_string_with_format(r, 1, b, &wrap).unwrap();
            }
        }
        r += 2;
        ws.write_string_with_format(r, 0, "Class", &f.hdr).unwrap();
        ws.write_string_with_format(r, 1, "Meaning", &f.hdr).unwrap();
        for k in CLS_ORDER {
            r += 1;
            ws.write_string_with_format(r, 0, label(k), &f.bold.clone().set_background_color(Color::RGB(fill(k)))).unwrap();
            ws.write_string_with_format(r, 1, s(&db["classes"][k]), &wrap).unwrap();
        }
    }

    // ---- Cheese
    let mut rows: Vec<&Value> = db["cheese"].as_array().expect("cheese list").iter().collect();
    rows.sort_by_key(|e| {
        let sec = SECTIONS.iter().position(|x| *x == s(&e["section"])).unwrap_or(99);
        let cls = CLS_ORDER.iter().position(|x| *x == s(&e["cls"])).unwrap_or(99);
        (sec, cls)
    });
    let last = rows.len() as u32;
    {
        let cols = ["Section", "Brand / cheese", "Products covered", "Cheese types", "Maker", "Country", "Markets", "Coagulant class", "Verdict",
            "Evidence level", "What the source says", "Exceptions", "Whey note", "Source title", "Source URL", "Brand site", "Last verified"];
        let ws = wb.add_worksheet().set_name("Cheese").unwrap();
        header(ws, &f, &cols, &[22., 30., 42., 24., 26., 9., 18., 26., 24., 22., 60., 44., 36., 34., 44., 30., 13.]);
        for (i, e) in rows.iter().enumerate() {
            let r = i as u32 + 1;
            let cls = s(&e["cls"]);
            let vals = [
                s(&e["section"]), s(&e["brand"]), joined(&e["products"], "; "), joined(&e["types"], ", "), s(&e["maker"]), s(&e["country"]),
                joined(&e["markets"], ", "), label(&cls).into(), verdict(&cls).into(), s(&db["evidence"][s(&e["evidence"])]), s(&e["statement"]),
                s(&e["exceptions"]), s(&e["whey"]), s(&e["source"]["title"]), s(&e["source"]["url"]), s(&e["site"]), version.clone(),
            ];
            for (j, v) in vals.iter().enumerate() {
                let c = j as u16;
                if (c == 14 || c == 15) && v.starts_with("http") {
                    ws.write_url_with_format(r, c, Url::new(v.as_str()), &f.link).unwrap();
                } else if c == 7 {
                    ws.write_string_with_format(r, c, v, &f.body.clone().set_background_color(Color::RGB(fill(&cls)))).unwrap();
                } else {
                    ws.write_string_with_format(r, c, v, &f.body).unwrap();
                }
            }
        }
        table(ws, "CheeseCoagulants", &cols, last);
    }

    // ---- Whey
    {
        let whey = db["whey"].as_array().cloned().unwrap_or_default();
        let cols = ["Whey source", "Coagulant class", "Verdict", "What the source says", "Source title", "Source URL", "Last verified"];
        let ws = wb.add_worksheet().set_name("Whey sources").unwrap();
        header(ws, &f, &cols, &[40., 26., 34., 80., 40., 50., 13.]);
        for (i, w) in whey.iter().enumerate() {
            let r = i as u32 + 1;
            let cls = s(&w["cls"]);
            let vals = [s(&w["name"]), label(&cls).into(), s(&w["verdict"]), s(&w["statement"]), s(&w["source"]["title"]), s(&w["source"]["url"]), version.clone()];
            for (j, v) in vals.iter().enumerate() {
                let c = j as u16;
                if c == 5 && v.starts_with("http") {
                    ws.write_url_with_format(r, c, Url::new(v.as_str()), &f.link).unwrap();
                } else if c == 1 {
                    ws.write_string_with_format(r, c, v, &f.body.clone().set_background_color(Color::RGB(fill(&cls)))).unwrap();
                } else {
                    ws.write_string_with_format(r, c, v, &f.body).unwrap();
                }
            }
        }
        table(ws, "WheySources", &cols, whey.len() as u32);
    }

    // ---- Summary (formulas over the Cheese sheet)
    {
        let ws = wb.add_worksheet().set_name("Summary").unwrap();
        ws.set_column_width(0, 38).unwrap();
        ws.set_column_width(1, 14).unwrap();
        ws.set_column_width(2, 14).unwrap();
        for (j, h) in ["Coagulant class", "Entries", "Share"].iter().enumerate() {
            ws.write_string_with_format(0, j as u16, *h, &f.hdr).unwrap();
        }
        let n = CLS_ORDER.len() as u32;
        let total_row = n + 1; // 0-based row of the total
        let excel_last = last + 1;
        let pct = Format::new().set_font_name("Arial").set_font_size(10).set_num_format("0.0%");
        let plain = Format::new().set_font_name("Arial").set_font_size(10);
        for (i, k) in CLS_ORDER.iter().enumerate() {
            let r = i as u32 + 1;
            let xr = r + 1;
            ws.write_string_with_format(r, 0, label(k), &plain.clone().set_background_color(Color::RGB(fill(k)))).unwrap();
            ws.write_formula_with_format(r, 1, Formula::new(format!("=COUNTIF(Cheese!$H$2:$H${excel_last},A{xr})")), &plain).unwrap();
            ws.write_formula_with_format(r, 2, Formula::new(format!("=IF($B${t}=0,0,B{xr}/$B${t})", t = total_row + 1)), &pct).unwrap();
        }
        let bold_pct = f.bold.clone().set_num_format("0.0%");
        ws.write_string_with_format(total_row, 0, "Total", &f.bold).unwrap();
        ws.write_formula_with_format(total_row, 1, Formula::new(format!("=SUM(B2:B{})", total_row)), &f.bold).unwrap();
        ws.write_formula_with_format(total_row, 2, Formula::new(format!("=SUM(C2:C{})", total_row)), &bold_pct).unwrap();
        let note = Format::new().set_font_name("Arial").set_font_size(9).set_italic();
        ws.write_string_with_format(total_row + 2, 0, "Counts are formulas over the Cheese sheet, so they update when rows change.", &note).unwrap();
    }

    let out = root.join("data/cheese-rennet-database.xlsx");
    wb.save(&out).expect("save workbook");
    let inlined = crate::inline_block(root, "/*CHEESE_DB_START*/", "/*CHEESE_DB_END*/", &crate::script_json(&db));
    println!("cheese: {} cheeses, {} whey sources → {} · {}", rows.len(), db["whey"].as_array().map(|a| a.len()).unwrap_or(0), out.display(),
        if inlined { "inlined into index.html" } else { "markers missing in index.html" });
}
