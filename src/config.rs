use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct Config {
    pub poll_seconds: u64,
    pub steam_api_key: String,
    pub steam_id: String,
    /// プロセス名(小文字) -> (表示名, source)
    pub processes: HashMap<String, (String, String)>,
    pub ignore_steam_folders: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        let mut processes = HashMap::new();
        for (p, n, s) in [
            ("valorant-win64-shipping.exe", "VALORANT", "riot"),
            ("valorant-win64-shipping", "VALORANT", "riot"),
            ("leagueclient.exe", "League of Legends (Client)", "riot"),
            ("league of legends.exe", "League of Legends", "riot"),
        ] {
            processes.insert(p.into(), (n.into(), s.into()));
        }
        Config {
            poll_seconds: 15,
            steam_api_key: String::new(),
            steam_id: String::new(),
            processes,
            ignore_steam_folders: ["Steamworks Shared", "SteamVR", "Steam Controller Configs"]
                .map(String::from)
                .to_vec(),
        }
    }
}

impl Config {
    /// 既定値にユーザー設定の processes をマージして読み込む。
    pub fn load(path: &Path) -> anyhow::Result<Config> {
        let mut cfg = Config::default();
        if path.exists() {
            let user: Config = serde_json::from_str(&std::fs::read_to_string(path)?)?;
            let defaults = std::mem::take(&mut cfg.processes);
            cfg = user;
            for (k, v) in defaults {
                cfg.processes.entry(k).or_insert(v);
            }
            cfg.processes = cfg.processes.into_iter().map(|(k, v)| (k.to_lowercase(), v)).collect();
        }
        Ok(cfg)
    }
}
