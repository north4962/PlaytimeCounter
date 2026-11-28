use crate::{config::Config, db::Db, detect};
use chrono::{Local, NaiveDateTime};
use std::collections::HashMap;
use sysinfo::System;

pub struct Tracker<'a> {
    db: &'a Db,
    cfg: &'a Config,
    active: HashMap<String, i64>,
}

impl<'a> Tracker<'a> {
    pub fn new(db: &'a Db, cfg: &'a Config) -> Self {
        Tracker { db, cfg, active: HashMap::new() }
    }

    pub fn tick(&mut self, procs: &[detect::Proc], now: NaiveDateTime) -> anyhow::Result<Vec<String>> {
        let running = detect::detect_games(self.cfg, procs);
        for (game, src) in &running {
            match self.active.get(game) {
                Some(id) => self.db.heartbeat(*id, now)?,
                None => {
                    let id = self.db.start_session(game, src, now)?;
                    self.active.insert(game.clone(), id);
                }
            }
        }
        let ended: Vec<String> = self.active.keys().filter(|g| !running.contains_key(*g)).cloned().collect();
        for g in ended {
            let id = self.active.remove(&g).unwrap();
            self.db.heartbeat(id, now)?;
        }
        Ok(running.into_keys().collect())
    }

    pub fn run(&mut self) -> anyhow::Result<()> {
        println!("トラッキング開始 (Ctrl+C で終了。クラッシュしても最大 {} 秒分の誤差のみ)", self.cfg.poll_seconds);
        let mut sys = System::new();
        loop {
            let now = Local::now().naive_local();
            let running = self.tick(&detect::list_processes(&mut sys), now)?;
            if !running.is_empty() {
                println!("{} プレイ中: {}", now.format("%H:%M:%S"), running.join(", "));
            }
            std::thread::sleep(std::time::Duration::from_secs(self.cfg.poll_seconds));
        }
    }
}
