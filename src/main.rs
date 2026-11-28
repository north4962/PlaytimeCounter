use chrono::{Duration, Local, NaiveDate};
use clap::{Parser, Subcommand};
use playtimecounter::{config::Config, db::Db, gui, report, startup, steam, tracker::Tracker};
use std::path::PathBuf;

#[derive(Parser)]
#[command(version, about = "Steam/Riot(VALORANT)の日毎プレイ時間集計")]
struct Cli {
    #[arg(long)]
    db: Option<PathBuf>,
    #[arg(long)]
    config: Option<PathBuf>,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// 常駐してゲームの起動を監視・記録
    Track {
        /// (Windows) コンソール無しで再起動して常駐。自動起動用
        #[arg(long, hide = true)]
        hidden: bool,
    },
    /// ブラウザでグラフ表示(ローカルのみ待ち受け)
    Gui {
        #[arg(long, default_value_t = 8787)]
        port: u16,
        /// ブラウザを自動で開かない
        #[arg(long)]
        no_open: bool,
    },
    /// ログイン時の自動起動を登録
    InstallStartup,
    /// 自動起動の登録を解除
    UninstallStartup,
    /// 日毎の集計を表示
    Report {
        #[arg(long, default_value_t = 7)]
        days: i64,
        #[arg(long)]
        from: Option<NaiveDate>,
        #[arg(long)]
        to: Option<NaiveDate>,
        #[arg(long)]
        csv: Option<String>,
    },
    /// Steam API の総プレイ時間の差分を当日分として補完
    SyncSteam,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
        .unwrap_or_default()
        .join(".playtimecounter");
    // 自動起動時に引き継ぐグローバル引数
    let mut extra: Vec<String> = vec![];
    if let Some(p) = &cli.db {
        extra.extend(["--db".into(), std::fs::canonicalize(p).unwrap_or(p.clone()).display().to_string()]);
    }
    if let Some(p) = &cli.config {
        extra.extend(["--config".into(), std::fs::canonicalize(p).unwrap_or(p.clone()).display().to_string()]);
    }
    match &cli.cmd {
        Cmd::InstallStartup => return Ok(println!("{}", startup::install(&extra)?)),
        Cmd::UninstallStartup => return Ok(println!("{}", startup::uninstall()?)),
        Cmd::Track { hidden: true } if startup::detach_hidden(&extra)? => return Ok(()),
        _ => {}
    }
    let db_path = cli.db.unwrap_or_else(|| home.join("playtime.db"));
    std::fs::create_dir_all(db_path.parent().unwrap_or(&home))?;
    let db = Db::open(&db_path.to_string_lossy())?;
    let cfg = Config::load(&cli.config.unwrap_or_else(|| home.join("config.json")))?;

    match cli.cmd {
        Cmd::Track { .. } => Tracker::new(&db, &cfg).run()?,
        Cmd::Report { days, from, to, csv } => {
            let until = to.unwrap_or_else(|| Local::now().date_naive());
            let since = from.unwrap_or(until - Duration::days(days - 1));
            let totals = db.daily_totals(Some(since), Some(until))?;
            report::print_report(&totals, &mut std::io::stdout())?;
            if let Some(p) = csv {
                report::write_csv(&totals, &p)?;
                println!("CSV出力: {p}");
            }
        }
        Cmd::Gui { port, no_open } => gui::serve(&db, port, !no_open)?,
        Cmd::InstallStartup | Cmd::UninstallStartup => unreachable!(),
        Cmd::SyncSteam => {
            anyhow::ensure!(
                !cfg.steam_api_key.is_empty() && !cfg.steam_id.is_empty(),
                "config.json に steam_api_key と steam_id を設定してください"
            );
            let games = steam::fetch_owned(&cfg.steam_api_key, &cfg.steam_id)?;
            for (g, s) in steam::apply_snapshot(&db, &games, Local::now().date_naive())? {
                println!("+{}分  {g}", s / 60);
            }
            println!("同期完了");
        }
    }
    Ok(())
}
