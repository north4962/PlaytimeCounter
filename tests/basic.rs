use chrono::{Duration, NaiveDate};
use playtimecounter::{config::Config, db::Db, detect::detect_games, steam, tracker::Tracker};

fn d(y: i32, m: u32, dd: u32) -> NaiveDate { NaiveDate::from_ymd_opt(y, m, dd).unwrap() }

#[test]
fn detect() {
    let procs = vec![
        ("VALORANT-Win64-Shipping.exe".to_string(), String::new()),
        ("hl2.exe".into(), r"C:\Steam\steamapps\common\Half-Life 2\hl2.exe".into()),
        ("steam.exe".into(), r"C:\Steam\steam.exe".into()),
    ];
    let g = detect_games(&Config::default(), &procs);
    assert_eq!(g.get("VALORANT").unwrap(), "riot");
    assert_eq!(g.get("Half-Life 2").unwrap(), "steam");
    assert_eq!(g.len(), 2);
}

#[test]
fn midnight_split() {
    let db = Db::open(":memory:").unwrap();
    db.start_session("VALORANT", "riot", d(2026, 1, 1).and_hms_opt(23, 0, 0).unwrap()).unwrap();
    db.con.execute("UPDATE sessions SET end='2026-01-02T01:30:00'", []).unwrap();
    let t = db.daily_totals(None, None).unwrap();
    assert_eq!(t[&d(2026, 1, 1)]["VALORANT"], 3600.0);
    assert_eq!(t[&d(2026, 1, 2)]["VALORANT"], 5400.0);
}

#[test]
fn tracker_session() {
    let db = Db::open(":memory:").unwrap();
    let cfg = Config::default();
    let mut tr = Tracker::new(&db, &cfg);
    let t0 = d(2026, 1, 1).and_hms_opt(10, 0, 0).unwrap();
    let p = vec![("VALORANT-Win64-Shipping.exe".to_string(), String::new())];
    tr.tick(&p, t0).unwrap();
    tr.tick(&p, t0 + Duration::minutes(30)).unwrap();
    tr.tick(&[], t0 + Duration::minutes(45)).unwrap();
    assert_eq!(db.daily_totals(None, None).unwrap()[&d(2026, 1, 1)]["VALORANT"], 2700.0);
}

#[test]
fn steam_diff() {
    let db = Db::open(":memory:").unwrap();
    let g = |m| vec![steam::Game { appid: 1, name: "G".into(), playtime_forever: m }];
    steam::apply_snapshot(&db, &g(100), d(2026, 1, 1)).unwrap();
    let added = steam::apply_snapshot(&db, &g(160), d(2026, 1, 2)).unwrap();
    assert_eq!(added["G"], 3600);
}

#[test]
fn startup_files() {
    use playtimecounter::startup::*;
    let exe = std::path::Path::new("/opt/ptc");
    let extra = vec!["--db".to_string(), "/x/a.db".to_string()];
    assert!(systemd_unit(exe, &extra).contains("ExecStart=\"/opt/ptc\" \"--db\" \"/x/a.db\" track"));
    assert_eq!(windows_command(exe, &[]), "\"/opt/ptc\" track --hidden");
    assert!(launchd_plist(exe, &[]).contains("<string>track</string>"));
}
