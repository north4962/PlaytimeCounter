"""Steam Web API から総プレイ時間を取得し、前回との差分を当日分として加算する。

Steam API は日毎の履歴を返さないため、トラッカー未起動中のプレイ分の補完用。
プロセス監視で記録済みの時間は二重計上しないよう差し引く。
"""
import json
import urllib.parse
import urllib.request
from datetime import date, datetime, time, timedelta

API = "https://api.steampowered.com/IPlayerService/GetOwnedGames/v1/"


def fetch_owned(api_key, steam_id):
    q = urllib.parse.urlencode({"key": api_key, "steamid": steam_id,
                                "include_appinfo": 1, "format": "json"})
    with urllib.request.urlopen(f"{API}?{q}", timeout=30) as r:
        return json.load(r)["response"].get("games", [])


def apply_snapshot(db, games, today=None):
    """games: [{appid,name,playtime_forever(分)}]。差分を daily_extra に記録。"""
    today = today or date.today()
    day = today.isoformat()
    added = {}
    tracked = db.daily_totals(since=today, until=today).get(today, {})
    for g in games:
        appid, name, mins = g["appid"], g["name"], g.get("playtime_forever", 0)
        prev = db.con.execute(
            "SELECT minutes FROM steam_snapshots WHERE appid=? ORDER BY day DESC LIMIT 1",
            (appid,)).fetchone()
        db.con.execute("INSERT OR REPLACE INTO steam_snapshots VALUES(?,?,?,?)",
                       (appid, name, mins, day))
        if prev is None:          # 初回は基準点のみ(過去分の日付は不明)
            continue
        delta = (mins - prev[0]) * 60
        # 同日にトラッカーが計測済みの分は除く
        delta -= int(tracked.get(name, 0))
        if delta > 0:
            db.con.execute(
                "INSERT INTO daily_extra VALUES(?,?,?,?) ON CONFLICT(day,game) "
                "DO UPDATE SET seconds=seconds+excluded.seconds", (day, name, "steam", delta))
            added[name] = delta
    db.con.commit()
    return added
