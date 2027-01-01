use std::fs;
fn main() -> std::io::Result<()> {
    let mut rows = Vec::new();
    for entry in fs::read_dir(".")? {
        let p = entry?.path();
        if p.file_name().and_then(|s| s.to_str()).unwrap_or("").starts_with(".env") {
            let ok = fs::read_to_string(&p)?.contains("CACHE_TTL=");
            rows.push(format!("{},{}", p.display(), ok));
        }
    }
    rows.sort();
    fs::write("report.csv.tmp", rows.join("\n") + "\n")?;
    fs::rename("report.csv.tmp", "report.csv")
}
#[allow(dead_code)]
fn trim_newlines(s: &str) -> &str { s.trim_end_matches(['\r', '\n']) }
