use crate::db::Totals;
use chrono::Datelike;
use std::collections::HashMap;
use std::io::Write;

pub fn fmt(sec: f64) -> String {
    let s = sec.round() as i64;
    format!("{}h{:02}m", s / 3600, s % 3600 / 60)
}

fn sorted(m: &std::collections::BTreeMap<String, f64>) -> Vec<(&String, &f64)> {
    let mut v: Vec<_> = m.iter().collect();
    v.sort_by(|a, b| b.1.partial_cmp(a.1).unwrap().then(a.0.cmp(b.0)));
    v
}

pub fn print_report(t: &Totals, out: &mut impl Write) -> std::io::Result<()> {
    if t.is_empty() {
        return writeln!(out, "記録がありません。");
    }
    let wd = ["月", "火", "水", "木", "金", "土", "日"];
    let mut grand: HashMap<&String, f64> = HashMap::new();
    for (d, games) in t {
        let total: f64 = games.values().sum();
        writeln!(out, "{} ({})  合計 {}", d, wd[d.weekday().num_days_from_monday() as usize], fmt(total))?;
        for (g, s) in sorted(games) {
            writeln!(out, "    {:<32}{:>8}", g, fmt(*s))?;
            *grand.entry(g).or_default() += s;
        }
    }
    writeln!(out, "{}\nゲーム別合計", "-".repeat(44))?;
    let mut v: Vec<_> = grand.into_iter().collect();
    v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap().then(a.0.cmp(b.0)));
    for (g, s) in v {
        writeln!(out, "    {:<32}{:>8}", g, fmt(s))?;
    }
    Ok(())
}

pub fn write_csv(t: &Totals, path: &str) -> std::io::Result<()> {
    let mut f = std::fs::File::create(path)?;
    f.write_all(b"\xEF\xBB\xBFdate,game,minutes\n")?; // Excel 向け BOM
    for (d, games) in t {
        for (g, s) in sorted(games) {
            writeln!(f, "{},\"{}\",{:.1}", d, g.replace('"', "\"\""), s / 60.0)?;
        }
    }
    Ok(())
}
