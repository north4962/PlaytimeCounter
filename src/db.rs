//! SQLite 保存層。セッションを記録し、日毎に按分して集計する。
use chrono::{Duration, NaiveDate, NaiveDateTime};
use rusqlite::{params, Connection};
use std::collections::BTreeMap;

const FMT: &str = "%Y-%m-%dT%H:%M:%S";
pub type Totals = BTreeMap<NaiveDate, BTreeMap<String, f64>>;

pub struct Db {
    pub con: Connection,
}

impl Db {
    pub fn open(path: &str) -> anyhow::Result<Db> {
        let con = Connection::open(path)?;
        con.execute_batch(
            "CREATE TABLE IF NOT EXISTS sessions(
                id INTEGER PRIMARY KEY AUTOINCREMENT, game TEXT NOT NULL,
                source TEXT NOT NULL, start TEXT NOT NULL, end TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS steam_snapshots(
                appid INTEGER NOT NULL, name TEXT NOT NULL, minutes INTEGER NOT NULL,
                day TEXT NOT NULL, PRIMARY KEY(appid, day));
             CREATE TABLE IF NOT EXISTS daily_extra(
                day TEXT NOT NULL, game TEXT NOT NULL, source TEXT NOT NULL,
                seconds INTEGER NOT NULL, PRIMARY KEY(day, game));",
        )?;
        Ok(Db { con })
    }

    pub fn start_session(&self, game: &str, source: &str, now: NaiveDateTime) -> anyhow::Result<i64> {
        let t = now.format(FMT).to_string();
        self.con.execute(
            "INSERT INTO sessions(game,source,start,end) VALUES(?,?,?,?)",
            params![game, source, t, t],
        )?;
        Ok(self.con.last_insert_rowid())
    }

    pub fn heartbeat(&self, id: i64, now: NaiveDateTime) -> anyhow::Result<()> {
        self.con
            .execute("UPDATE sessions SET end=? WHERE id=?", params![now.format(FMT).to_string(), id])?;
        Ok(())
    }

    /// {日付: {ゲーム: 秒}}。日跨ぎセッションは0時で分割。
    pub fn daily_totals(&self, since: Option<NaiveDate>, until: Option<NaiveDate>) -> anyhow::Result<Totals> {
        let mut out: Totals = BTreeMap::new();
        let mut st = self.con.prepare("SELECT game,start,end FROM sessions")?;
        let rows = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)))?;
        for row in rows {
            let (game, s, e) = row?;
            let (mut cur, end) = (NaiveDateTime::parse_from_str(&s, FMT)?, NaiveDateTime::parse_from_str(&e, FMT)?);
            while cur < end {
                let midnight = (cur.date() + Duration::days(1)).and_hms_opt(0, 0, 0).unwrap();
                let nxt = end.min(midnight);
                *out.entry(cur.date()).or_default().entry(game.clone()).or_default() += (nxt - cur).num_seconds() as f64;
                cur = nxt;
            }
        }
        let mut st = self.con.prepare("SELECT day,game,seconds FROM daily_extra")?;
        let rows = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?)))?;
        for row in rows {
            let (d, g, sec) = row?;
            *out.entry(d.parse()?).or_default().entry(g).or_default() += sec as f64;
        }
        out.retain(|d, _| since.is_none_or(|s| *d >= s) && until.is_none_or(|u| *d <= u));
        Ok(out)
    }
}
