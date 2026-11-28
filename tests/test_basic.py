import os, sys, tempfile, unittest
from datetime import date, datetime, timedelta
sys.path.insert(0, os.path.dirname(os.path.dirname(__file__)))
from playtimecounter.db import DB
from playtimecounter.detect import DEFAULT_CONFIG, detect_games
from playtimecounter.steam import apply_snapshot
from playtimecounter.tracker import Tracker


class T(unittest.TestCase):
    def setUp(self):
        self.db = DB(":memory:")

    def test_detect(self):
        procs = [("VALORANT-Win64-Shipping.exe", ""),
                 ("hl2.exe", r"C:\Steam\steamapps\common\Half-Life 2\hl2.exe"),
                 ("steam.exe", r"C:\Steam\steam.exe")]
        self.assertEqual(detect_games(DEFAULT_CONFIG, procs),
                         {"VALORANT": "riot", "Half-Life 2": "steam"})

    def test_midnight_split(self):
        self.db.start_session("VALORANT", "riot", datetime(2026, 1, 1, 23, 0))
        self.db.con.execute("UPDATE sessions SET end='2026-01-02T01:30:00'")
        t = self.db.daily_totals()
        self.assertEqual(t[date(2026, 1, 1)]["VALORANT"], 3600)
        self.assertEqual(t[date(2026, 1, 2)]["VALORANT"], 5400)

    def test_tracker(self):
        clock = [datetime(2026, 1, 1, 10, 0)]
        tr = Tracker(self.db, DEFAULT_CONFIG, lambda: clock[0])
        p = [("VALORANT-Win64-Shipping.exe", "")]
        tr.tick(p); clock[0] += timedelta(minutes=30); tr.tick(p)
        clock[0] += timedelta(minutes=15); tr.tick([])
        self.assertEqual(self.db.daily_totals()[date(2026, 1, 1)]["VALORANT"], 2700)

    def test_steam_diff(self):
        d1, d2 = date(2026, 1, 1), date(2026, 1, 2)
        apply_snapshot(self.db, [{"appid": 1, "name": "G", "playtime_forever": 100}], d1)
        added = apply_snapshot(self.db, [{"appid": 1, "name": "G", "playtime_forever": 160}], d2)
        self.assertEqual(added, {"G": 3600})


if __name__ == "__main__":
    unittest.main()
