//! Steam Web API の総プレイ時間の差分を当日分として加算する(トラッカー未起動中の補完)。
use crate::db::Db;
use chrono::NaiveDate;
use rusqlite::{params, OptionalExtension};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize, Debug)]
pub struct Game {
    pub appid: i64,
    pub name: String,
    #[serde(default)]
    pub playtime_forever: i64,
}

pub fn fetch_owned(key: &str, steam_id: &str) -> anyhow::Result<Vec<Game>> {
    let v: serde_json::Value = ureq::get("https://api.steampowered.com/IPlayerService/GetOwnedGames/v1/")
        .query("key", key)
        .query("steamid", steam_id)
        .query("include_appinfo", "1")
        .query("format", "json")
        .call()?
        .into_json()?;
    Ok(serde_json::from_value(v["response"]["games"].clone()).unwrap_or_default())
}

pub fn apply_snapshot(db: &Db, games: &[Game], today: NaiveDate) -> anyhow::Result<BTreeMap<String, i64>> {
    let day = today.to_string();
    let tracked = db.daily_totals(Some(today), Some(today))?.remove(&today).unwrap_or_default();
    let mut added = BTreeMap::new();
    for g in games {
        let prev: Option<i64> = db
            .con
            .query_row(
                "SELECT minutes FROM steam_snapshots WHERE appid=? ORDER BY day DESC LIMIT 1",
                [g.appid],
                |r| r.get(0),
            )
            .optional()?;
        db.con.execute(
            "INSERT OR REPLACE INTO steam_snapshots VALUES(?,?,?,?)",
            params![g.appid, g.name, g.playtime_forever, day],
        )?;
        let Some(prev) = prev else { continue }; // 初回は基準点のみ
        let delta = (g.playtime_forever - prev) * 60 - tracked.get(&g.name).copied().unwrap_or(0.0) as i64;
        if delta > 0 {
            db.con.execute(
                "INSERT INTO daily_extra VALUES(?,?,'steam',?) ON CONFLICT(day,game) \
                 DO UPDATE SET seconds=seconds+excluded.seconds",
                params![day, g.name, delta],
            )?;
            added.insert(g.name.clone(), delta);
        }
    }
    Ok(added)
}
