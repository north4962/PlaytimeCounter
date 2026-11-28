"""実行中プロセスからゲームを検出する。Steam は steamapps/common 配下の exe を自動認識。"""
import json
import os
import re
import subprocess
import sys

DEFAULT_CONFIG = {
    "poll_seconds": 15,
    "steam_api_key": "",
    "steam_id": "",
    "steam_library_paths": [],
    # プロセス名(小文字) -> [表示名, source]
    "processes": {
        "valorant-win64-shipping.exe": ["VALORANT", "riot"],
        "valorant-win64-shipping": ["VALORANT", "riot"],
        "leagueclient.exe": ["League of Legends (Client)", "riot"],
        "league of legends.exe": ["League of Legends", "riot"],
    },
    "ignore_steam_folders": ["Steamworks Shared", "SteamVR", "Steam Controller Configs"],
}


def load_config(path):
    cfg = json.loads(json.dumps(DEFAULT_CONFIG))
    if path and os.path.exists(path):
        with open(path, encoding="utf-8") as f:
            user = json.load(f)
        procs = {k.lower(): v for k, v in user.pop("processes", {}).items()}
        cfg.update(user)
        cfg["processes"].update(procs)
    return cfg


def list_processes():
    """[(name, exe_path)] を返す。psutil があれば使い、無ければ OS コマンド。"""
    try:
        import psutil
        res = []
        for p in psutil.process_iter(["name", "exe"]):
            res.append((p.info.get("name") or "", p.info.get("exe") or ""))
        return res
    except ImportError:
        pass
    if sys.platform == "win32":
        out = subprocess.run(["tasklist", "/fo", "csv", "/nh"], capture_output=True, text=True).stdout
        return [(line.split('","')[0].strip('"'), "") for line in out.splitlines() if line]
    out = subprocess.run(["ps", "-eo", "comm=,args="], capture_output=True, text=True).stdout
    res = []
    for line in out.splitlines():
        parts = line.strip().split(None, 1)
        if parts:
            res.append((parts[0], parts[1] if len(parts) > 1 else ""))
    return res


_STEAM_RE = re.compile(r"steamapps[\\/]common[\\/]([^\\/]+)[\\/]", re.IGNORECASE)


def steam_game_from_path(path, ignore=()):
    m = _STEAM_RE.search(path or "")
    if m and m.group(1) not in ignore:
        return m.group(1)
    return None


def detect_games(cfg, procs=None):
    """現在実行中のゲーム {表示名: source} を返す。"""
    found = {}
    for name, path in (procs if procs is not None else list_processes()):
        hit = cfg["processes"].get(name.lower())
        if hit:
            found[hit[0]] = hit[1]
            continue
        g = steam_game_from_path(path, cfg["ignore_steam_folders"])
        if g:
            found[g] = "steam"
    return found
