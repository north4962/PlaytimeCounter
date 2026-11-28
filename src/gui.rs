//! ローカル Web GUI。127.0.0.1 だけで待ち受け、ブラウザにグラフを表示する(読み取り専用)。
use crate::db::Db;
use chrono::{Duration, Local};
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

const HTML: &str = include_str!("gui.html");

pub fn daily_json(db: &Db, days: i64) -> anyhow::Result<String> {
    let until = Local::now().date_naive();
    let since = until - Duration::days(days.clamp(1, 3650) - 1);
    let totals = db.daily_totals(Some(since), Some(until))?;
    let days_map: serde_json::Map<String, serde_json::Value> = totals
        .iter()
        .map(|(d, g)| {
            let games: serde_json::Map<_, _> = g.iter().map(|(k, v)| (k.clone(), (*v).into())).collect();
            (d.to_string(), games.into())
        })
        .collect();
    Ok(serde_json::json!({"from": since.to_string(), "to": until.to_string(), "days": days_map}).to_string())
}

/// (ステータス, Content-Type, 本文)
pub fn route(db: &Db, path: &str, host: &str, port: u16) -> (u16, &'static str, String) {
    // DNS リバインディング対策: Host が自分自身のときだけ応答
    if host != format!("127.0.0.1:{port}") && host != format!("localhost:{port}") {
        return (403, "text/plain", "forbidden".into());
    }
    let (p, q) = path.split_once('?').unwrap_or((path, ""));
    match p {
        "/" => (200, "text/html; charset=utf-8", HTML.into()),
        "/api/daily" => {
            let days = q.split('&').find_map(|kv| kv.strip_prefix("days=")).and_then(|v| v.parse().ok()).unwrap_or(30);
            match daily_json(db, days) {
                Ok(j) => (200, "application/json", j),
                Err(e) => (500, "text/plain", e.to_string()),
            }
        }
        _ => (404, "text/plain", "not found".into()),
    }
}

fn handle(db: &Db, mut s: TcpStream, port: u16) -> std::io::Result<()> {
    s.set_read_timeout(Some(std::time::Duration::from_secs(5)))?;
    let mut buf = [0u8; 4096];
    let n = s.read(&mut buf)?;
    let req = String::from_utf8_lossy(&buf[..n]);
    let mut lines = req.lines();
    let path = lines.next().and_then(|l| l.strip_prefix("GET ")).and_then(|l| l.split(' ').next());
    let host = lines.find_map(|l| l.strip_prefix("Host: ").or_else(|| l.strip_prefix("host: "))).unwrap_or("");
    let (code, ctype, body) = match path {
        Some(p) => route(db, p, host.trim(), port),
        None => (405, "text/plain", "method not allowed".into()),
    };
    write!(
        s,
        "HTTP/1.1 {code} X\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

pub fn serve(db: &Db, port: u16, open: bool) -> anyhow::Result<()> {
    let l = TcpListener::bind(("127.0.0.1", port))?;
    let port = l.local_addr()?.port();
    let url = format!("http://127.0.0.1:{port}/");
    println!("GUI: {url} (Ctrl+C で終了)");
    if open {
        let _ = match std::env::consts::OS {
            "windows" => std::process::Command::new("cmd").args(["/c", "start", "", &url]).spawn(),
            "macos" => std::process::Command::new("open").arg(&url).spawn(),
            _ => std::process::Command::new("xdg-open").arg(&url).spawn(),
        };
    }
    for s in l.incoming().flatten() {
        let _ = handle(db, s, port);
    }
    Ok(())
}
