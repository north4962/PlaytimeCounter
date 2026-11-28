"""SQLite 保存層。セッション(開始〜終了)を記録し、日毎に按分して集計する。"""
import sqlite3
from collections import defaultdict
from datetime import datetime, timedelta

SCHEMA = """
CREATE TABLE IF NOT EXISTS sessions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    game TEXT NOT NULL,
    source TEXT NOT NULL,          -- steam / riot / other
    start TEXT NOT NULL,           -- ISO8601 ローカル時刻
    end TEXT NOT NULL              -- 実行中は最終確認時刻(ハートビート)
);
CREATE TABLE IF NOT EXISTS steam_snapshots (
    appid INTEGER NOT NULL,
    name TEXT NOT NULL,
    minutes INTEGER NOT NULL,      -- playtime_forever
    day TEXT NOT NULL,
    PRIMARY KEY (appid, day)
);
CREATE TABLE IF NOT EXISTS daily_extra (
    day TEXT NOT NULL,
    game TEXT NOT NULL,
    source TEXT NOT NULL,
    seconds INTEGER NOT NULL,      -- Steam API の差分から推定した追加分
    PRIMARY KEY (day, game)
);
"""


class DB:
    def __init__(self, path):
        self.con = sqlite3.connect(path)
        self.con.executescript(SCHEMA)

    def start_session(self, game, source, now):
        cur = self.con.execute(
            "INSERT INTO sessions(game,source,start,end) VALUES(?,?,?,?)",
            (game, source, now.isoformat(), now.isoformat()))
        self.con.commit()
        return cur.lastrowid

    def heartbeat(self, session_id, now):
        self.con.execute("UPDATE sessions SET end=? WHERE id=?", (now.isoformat(), session_id))
        self.con.commit()

    def sessions(self):
        rows = self.con.execute("SELECT game,source,start,end FROM sessions").fetchall()
        return [(g, s, datetime.fromisoformat(a), datetime.fromisoformat(b)) for g, s, a, b in rows]

    def daily_totals(self, since=None, until=None):
        """{date: {game: seconds}} を返す。日跨ぎセッションは0時で分割。"""
        out = defaultdict(lambda: defaultdict(float))
        for game, _src, start, end in self.sessions():
            cur = start
            while cur < end:
                nxt = min(end, datetime.combine(cur.date() + timedelta(days=1), datetime.min.time()))
                out[cur.date()][game] += (nxt - cur).total_seconds()
                cur = nxt
        for day, game, _src, sec in self.con.execute("SELECT day,game,source,seconds FROM daily_extra"):
            out[datetime.fromisoformat(day).date()][game] += sec
        return {d: dict(g) for d, g in out.items()
                if (since is None or d >= since) and (until is None or d <= until)}
