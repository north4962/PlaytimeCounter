import csv
import sys
from datetime import date, timedelta


def fmt(sec):
    sec = int(round(sec))
    return f"{sec // 3600}h{(sec % 3600) // 60:02d}m"


def build_rows(totals):
    return [(d, g, s) for d in sorted(totals) for g, s in sorted(totals[d].items(), key=lambda x: -x[1])]


def print_report(totals, out=sys.stdout):
    if not totals:
        print("記録がありません。", file=out)
        return
    grand = {}
    for d in sorted(totals):
        day_total = sum(totals[d].values())
        print(f"{d} ({'月火水木金土日'[d.weekday()]})  合計 {fmt(day_total)}", file=out)
        for g, s in sorted(totals[d].items(), key=lambda x: -x[1]):
            print(f"    {g:<32}{fmt(s):>8}", file=out)
            grand[g] = grand.get(g, 0) + s
    print("-" * 44, file=out)
    print("ゲーム別合計", file=out)
    for g, s in sorted(grand.items(), key=lambda x: -x[1]):
        print(f"    {g:<32}{fmt(s):>8}", file=out)


def write_csv(totals, path):
    with open(path, "w", newline="", encoding="utf-8-sig") as f:
        w = csv.writer(f)
        w.writerow(["date", "game", "minutes"])
        for d, g, s in build_rows(totals):
            w.writerow([d.isoformat(), g, round(s / 60, 1)])
