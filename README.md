# PlaytimeCounter

Steam と VALORANT(Riot) などで遊んだゲームの**日毎のプレイ時間**を集計するツール。Rust 製のシングルバイナリ(SQLite 同梱)。

## 仕組み
- **プロセス監視 (`track`)**: 一定間隔でプロセスを確認し、起動〜終了をセッションとして SQLite に保存。
  - Steam: 実行ファイルが `steamapps/common/<ゲーム名>/` 配下なら自動でゲームと認識(フォルダ名が表示名)。
  - VALORANT など Riot: `config.json` のプロセス名マップで認識(既定で VALORANT / League of Legends を登録)。
  - 日跨ぎのプレイは 0 時で自動分割して日毎に集計。
- **Steam API 同期 (`sync-steam`, 任意)**: Steam は日別履歴を公開していないため、総プレイ時間の前回との差分を当日分に加算し、トラッカー未起動中のプレイを補完(計測済み分は二重計上しません)。Riot は公式のプレイ時間 API が無いため、プロセス監視のみです。

## 使い方
```bash
cargo build --release   # target/release/playtimecounter
playtimecounter track                 # ゲームと一緒に常駐させる(スタートアップ登録推奨)
playtimecounter report --days 7       # 直近7日の日毎集計
playtimecounter report --from 2026-11-01 --to 2026-11-30 --csv out.csv
playtimecounter sync-steam            # 要 steam_api_key / steam_id
playtimecounter gui                   # ブラウザでグラフ表示 (--port 8787 / --no-open)
playtimecounter install-startup       # ログイン時の自動起動を登録
playtimecounter uninstall-startup     # 解除
```
データは `~/.playtimecounter/playtime.db`、設定は `~/.playtimecounter/config.json`。

```json
{
  "poll_seconds": 15,
  "steam_api_key": "YOUR_KEY",
  "steam_id": "7656119xxxxxxxxxx",
  "processes": {"MyGame.exe": ["My Game", "other"]}
}
```
Steam の「ゲームの詳細」を公開設定にすると `sync-steam` が利用できます。

## テスト
```bash
cargo test
```

## 自動起動
`install-startup` が実行中のバイナリのパスで登録します(登録後に exe を移動した場合は再実行)。`--db` / `--config` を付けて実行するとその指定も引き継ぎます。
- Windows: `HKCU\...\Run` に登録。ログイン時はコンソール非表示で起動
- Linux: `~/.config/systemd/user/playtimecounter.service` を作成し `systemctl --user enable --now`
- macOS: `~/Library/LaunchAgents/com.playtimecounter.plist` を作成し `launchctl load`

## GUI(グラフ表示)
`playtimecounter gui` で `127.0.0.1` 限定のローカルサーバを起動し、ブラウザを開きます。外部通信・外部ライブラリは不要です。
- 日毎の積み上げ棒グラフ(ホバーで内訳)、ゲーム別合計、合計/1日平均/最多プレイなどのサマリ
- 期間切替(7日/30日/90日/1年)、凡例クリックでゲームの表示切替、ライト/ダーク自動対応
- 60秒ごとに自動更新(`track` の記録をリアルタイムに確認可能)

## リリース(Windows exe の自動ビルド)
`Cargo.toml` の version と一致するタグを push すると、GitHub Actions が Windows 上でテスト・ビルドし、exe を含む zip と SHA256 を Releases に公開します。
```bash
git tag v0.2.0 && git push origin v0.2.0
```
Actions タブの "Release" を手動実行(workflow_dispatch)すると、Release は作らずビルド成果物だけを確認できます。
