//! 実行中プロセスからゲームを検出。Steam は steamapps/common 配下の exe を自動認識。
use crate::config::Config;
use std::collections::BTreeMap;
use sysinfo::{ProcessesToUpdate, System};

/// (プロセス名, 実行ファイルパス)
pub type Proc = (String, String);

pub fn list_processes(sys: &mut System) -> Vec<Proc> {
    sys.refresh_processes(ProcessesToUpdate::All, true);
    sys.processes()
        .values()
        .map(|p| {
            (
                p.name().to_string_lossy().into_owned(),
                p.exe().map(|e| e.to_string_lossy().into_owned()).unwrap_or_default(),
            )
        })
        .collect()
}

pub fn steam_game_from_path(path: &str, ignore: &[String]) -> Option<String> {
    let norm = path.replace('\\', "/");
    let lower = norm.to_lowercase();
    let key = "steamapps/common/";
    let i = lower.find(key)? + key.len();
    let rest = &norm[i..];
    let (folder, _) = rest.split_once('/')?; // 直下がファイルのみの場合は除外
    (!ignore.iter().any(|x| x == folder)).then(|| folder.to_string())
}

/// 現在実行中のゲーム {表示名: source}
pub fn detect_games(cfg: &Config, procs: &[Proc]) -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    for (name, path) in procs {
        if let Some((disp, src)) = cfg.processes.get(&name.to_lowercase()) {
            found.insert(disp.clone(), src.clone());
        } else if let Some(g) = steam_game_from_path(path, &cfg.ignore_steam_folders) {
            found.insert(g, "steam".into());
        }
    }
    found
}
