//! Jaano Awareness site builder.
//!
//!   cargo run -p jaano-build -- verified [--date YYYY-MM-DD]   rebuild the Verified Index
//!   cargo run -p jaano-build -- cheese                         rebuild the cheese workbook + inline copy
//!   cargo run -p jaano-build -- site [--out dist]              assemble the deployable site
//!   cargo run -p jaano-build -- all                            the first three
//!   cargo run -p jaano-build -- submission --event e.json --report r.md [--apply]   research a product sent in through the issue form
//!
//! Run from the repository root (or anywhere inside it).

mod cheese;
mod submission;
mod verified;

use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    let mut d = std::env::current_dir().expect("cwd");
    loop {
        if d.join("index.html").exists() && d.join("Cargo.toml").exists() {
            return d;
        }
        if !d.pop() {
            panic!("run inside the repository (no index.html + Cargo.toml found above the current folder)");
        }
    }
}

/// Today's date (UTC) as YYYY-MM-DD, without a date crate.
pub fn today() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() as i64;
    let z = secs.div_euclid(86_400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02}")
}

/// Replace the text between two markers in index.html. Returns false if the markers are missing.
pub fn inline_block(root: &Path, start: &str, end: &str, payload: &str) -> bool {
    let idx = root.join("index.html");
    let html = std::fs::read_to_string(&idx).expect("read index.html");
    let (Some(a), Some(b)) = (html.find(start), html.find(end)) else { return false };
    if b < a {
        return false;
    }
    let new = format!("{}{}{}{}", &html[..a], start, payload, &html[b..]);
    std::fs::write(&idx, new).expect("write index.html");
    true
}

/// JSON for embedding in a <script>: compact, and "</" escaped so it can't close the tag.
pub fn script_json<T: serde::Serialize>(v: &T) -> String {
    serde_json::to_string(v).unwrap().replace("</", "<\\/")
}

fn copy_dir(from: &Path, to: &Path, skip: &dyn Fn(&Path) -> bool) -> usize {
    let mut n = 0;
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let p = e.path();
        if skip(&p) {
            continue;
        }
        let t = to.join(e.file_name());
        if p.is_dir() {
            n += copy_dir(&p, &t, skip);
        } else {
            std::fs::copy(&p, &t).unwrap();
            n += 1;
        }
    }
    n
}

/// Assemble the static site: the page and its assets, the data files, and the WebAssembly engine
/// (pkg/, built by wasm-pack) if present. The page falls back to its JavaScript engine without it.
fn site(root: &Path, out: &Path) {
    if out.exists() {
        std::fs::remove_dir_all(out).unwrap();
    }
    std::fs::create_dir_all(out).unwrap();
    let mut n = 0;
    for f in ["index.html", "404.html", "manifest.webmanifest", "sw.js", "robots.txt", "sitemap.xml", "privacy.html", "LICENSE", "CNAME", ".nojekyll"] {
        let p = root.join(f);
        if p.exists() {
            std::fs::copy(&p, out.join(f)).unwrap();
            n += 1;
        }
    }
    for d in ["icons", "data", "pkg", "store"] {
        let p = root.join(d);
        if p.is_dir() {
            let skip_pkg = |q: &Path| {
                let name = q.file_name().unwrap().to_string_lossy();
                name == ".gitignore" || name == "package.json" || name.ends_with(".d.ts") || name == "README.md"
            };
            n += copy_dir(&p, &out.join(d), &skip_pkg);
        }
    }
    if !out.join(".nojekyll").exists() {
        std::fs::write(out.join(".nojekyll"), "").unwrap();
    }
    // version.json: the apps compare their bundled copy with the live site to say when a newer one is out
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    let built = format!("{}T{:02}:{:02}Z", today(), secs % 86_400 / 3600, secs % 3600 / 60);
    let version = env!("CARGO_PKG_VERSION");
    std::fs::write(out.join("version.json"), format!("{{\"version\":\"{version}\",\"built\":\"{built}\"}}\n")).unwrap();
    // the sitemap says when the site last changed: the day it was built
    let sm = out.join("sitemap.xml");
    if let Ok(x) = std::fs::read_to_string(&sm) {
        let re = regex::Regex::new(r"<lastmod>[^<]*</lastmod>").unwrap();
        std::fs::write(&sm, re.replace_all(&x, format!("<lastmod>{}</lastmod>", today()).as_str()).as_ref()).unwrap();
    }
    let wasm = out.join("pkg/jaano_wasm_bg.wasm");
    // stamp the engine version into the page so browsers never pair a new page with a cached old engine
    if let Ok(bytes) = std::fs::read(&wasm) {
        let mut h: u64 = 0xcbf29ce484222325;
        for b in bytes {
            h = (h ^ b as u64).wrapping_mul(0x100000001b3);
        }
        let idx = out.join("index.html");
        let html = std::fs::read_to_string(&idx).unwrap();
        let stamped = html.replacen("/*ENGINE_V*/\"dev\"/*ENGINE_V_END*/", &format!("/*ENGINE_V*/\"{:010x}\"/*ENGINE_V_END*/", h >> 24), 1);
        std::fs::write(&idx, stamped).unwrap();
    }
    println!(
        "site: {n} files in {} · engine: {}",
        out.display(),
        if wasm.exists() { format!("Rust/WebAssembly ({} KB)", std::fs::metadata(&wasm).unwrap().len() / 1024) } else { "JavaScript only (no pkg/)".into() }
    );
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let root = root();
    let date = flag("--date").unwrap_or_else(today);
    let out = root.join(flag("--out").unwrap_or_else(|| "dist".into()));
    match args.first().map(String::as_str) {
        Some("verified") => verified::build(&root, &date),
        Some("cheese") => cheese::build(&root),
        Some("site") => site(&root, &out),
        Some("submission") => {
            let event = flag("--event").expect("--event <path to the GitHub event JSON>");
            let report = flag("--report").unwrap_or_else(|| "submission-report.md".into());
            std::process::exit(submission::run(&root, Path::new(&event), Path::new(&report), args.iter().any(|a| a == "--apply"), &date));
        }
        Some("all") => {
            verified::build(&root, &date);
            cheese::build(&root);
            site(&root, &out);
        }
        _ => {
            eprintln!("usage: jaano-build <verified|cheese|site|all|submission> [--date YYYY-MM-DD] [--out dist] [--event e.json --report r.md --apply]");
            std::process::exit(2);
        }
    }
}
