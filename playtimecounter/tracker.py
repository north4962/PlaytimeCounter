import time
from datetime import datetime

from .detect import detect_games


class Tracker:
    def __init__(self, db, cfg, now_fn=datetime.now):
        self.db, self.cfg, self.now = db, cfg, now_fn
        self.active = {}   # game -> session_id

    def tick(self, procs=None):
        now = self.now()
        running = detect_games(self.cfg, procs)
        for game, src in running.items():
            if game in self.active:
                self.db.heartbeat(self.active[game], now)
            else:
                self.active[game] = self.db.start_session(game, src, now)
        for game in list(self.active):
            if game not in running:
                self.db.heartbeat(self.active.pop(game), now)
        return running

    def run(self):
        print("トラッキング開始 (Ctrl+C で終了)")
        try:
            while True:
                running = self.tick()
                if running:
                    print(datetime.now().strftime("%H:%M:%S"), "プレイ中:", ", ".join(running))
                time.sleep(self.cfg["poll_seconds"])
        except KeyboardInterrupt:
            self.tick(procs=[])  # 終了時刻を確定
            print("終了")
