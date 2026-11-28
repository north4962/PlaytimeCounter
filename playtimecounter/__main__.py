import argparse
import os
import sys
from datetime import date, datetime, timedelta

from .db import DB
from .detect import load_config
from .report import print_report, write_csv
from .steam import apply_snapshot, fetch_owned
from .tracker import Tracker

HOME = os.path.join(os.path.expanduser("~"), ".playtimecounter")


def main(argv=None):
    ap = argparse.ArgumentParser(prog="playtimecounter", description="Steam/Riot(VALORANT)の日毎プレイ時間集計")
    ap.add_argument("--db", default=os.path.join(HOME, "playtime.db"))
    ap.add_argument("--config", default=os.path.join(HOME, "config.json"))
    sub = ap.add_subparsers(dest="cmd", required=True)
    sub.add_parser("track", help="常駐してゲームの起動を監視・記録")
    r = sub.add_parser("report", help="日毎の集計を表示")
    r.add_argument("--days", type=int, default=7, help="直近N日 (既定7)")
    r.add_argument("--from", dest="since", help="開始日 YYYY-MM-DD")
    r.add_argument("--to", dest="until", help="終了日 YYYY-MM-DD")
    r.add_argument("--csv", help="CSVに書き出す")
    sub.add_parser("sync-steam", help="Steam APIの総プレイ時間の差分を当日分として補完")
    a = ap.parse_args(argv)

    os.makedirs(os.path.dirname(a.db), exist_ok=True)
    db, cfg = DB(a.db), load_config(a.config)

    if a.cmd == "track":
        Tracker(db, cfg).run()
    elif a.cmd == "report":
        until = date.fromisoformat(a.until) if a.until else date.today()
        since = date.fromisoformat(a.since) if a.since else until - timedelta(days=a.days - 1)
        totals = db.daily_totals(since, until)
        print_report(totals)
        if a.csv:
            write_csv(totals, a.csv)
            print(f"CSV出力: {a.csv}")
    elif a.cmd == "sync-steam":
        if not cfg["steam_api_key"] or not cfg["steam_id"]:
            sys.exit("config.json に steam_api_key と steam_id を設定してください")
        added = apply_snapshot(db, fetch_owned(cfg["steam_api_key"], cfg["steam_id"]))
        for g, s in added.items():
            print(f"+{s // 60}分  {g}")
        print("同期完了")


if __name__ == "__main__":
    main()
