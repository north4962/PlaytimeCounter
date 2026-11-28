//! OSログイン時の自動起動の登録/解除。
//! Windows: HKCU Run キー / Linux: systemd --user / macOS: LaunchAgent
use anyhow::{bail, Context};
use std::path::{Path, PathBuf};
use std::process::Command;

const NAME: &str = "PlaytimeCounter";
const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

fn home() -> anyhow::Result<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from).context("HOME が未設定です")
}

pub fn systemd_unit(exe: &Path, extra: &[String]) -> String {
    let args = extra.iter().map(|a| format!(" \"{a}\"")).collect::<String>();
    format!(
        "[Unit]\nDescription=PlaytimeCounter game playtime tracker\n\n[Service]\nExecStart=\"{}\"{args} track\nRestart=on-failure\n\n[Install]\nWantedBy=default.target\n",
        exe.display()
    )
}

pub fn launchd_plist(exe: &Path, extra: &[String]) -> String {
    let mut a = vec![exe.display().to_string()];
    a.extend(extra.iter().cloned());
    a.push("track".into());
    let items: String = a.iter().map(|s| format!("    <string>{s}</string>\n")).collect();
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\"><dict>\n  <key>Label</key><string>com.playtimecounter</string>\n  <key>ProgramArguments</key><array>\n{items}  </array>\n  <key>RunAtLoad</key><true/>\n  <key>KeepAlive</key><true/>\n</dict></plist>\n"
    )
}

/// Windows の Run キーに書くコマンド。--hidden でコンソール無しの子プロセスに切り替わる。
pub fn windows_command(exe: &Path, extra: &[String]) -> String {
    let args = extra.iter().map(|a| format!(" \"{a}\"")).collect::<String>();
    format!("\"{}\"{args} track --hidden", exe.display())
}

fn run(cmd: &mut Command) -> anyhow::Result<()> {
    let st = cmd.status().with_context(|| format!("{:?} を実行できません", cmd.get_program()))?;
    if !st.success() {
        bail!("{:?} が失敗しました ({st})", cmd.get_program());
    }
    Ok(())
}

/// extra: `--db X --config Y` など、track にも渡したいグローバル引数。
pub fn install(extra: &[String]) -> anyhow::Result<String> {
    let exe = std::env::current_exe()?.canonicalize()?;
    match std::env::consts::OS {
        "windows" => {
            run(Command::new("reg").args(["add", RUN_KEY, "/v", NAME, "/t", "REG_SZ", "/d"])
                .arg(windows_command(&exe, extra)).arg("/f"))?;
            Ok(format!("登録しました: {RUN_KEY}\\{NAME} (次回ログインから自動起動)"))
        }
        "linux" => {
            let dir = home()?.join(".config/systemd/user");
            std::fs::create_dir_all(&dir)?;
            let f = dir.join("playtimecounter.service");
            std::fs::write(&f, systemd_unit(&exe, extra))?;
            run(Command::new("systemctl").args(["--user", "daemon-reload"]))?;
            run(Command::new("systemctl").args(["--user", "enable", "--now", "playtimecounter.service"]))?;
            Ok(format!("登録して起動しました: {}", f.display()))
        }
        "macos" => {
            let dir = home()?.join("Library/LaunchAgents");
            std::fs::create_dir_all(&dir)?;
            let f = dir.join("com.playtimecounter.plist");
            std::fs::write(&f, launchd_plist(&exe, extra))?;
            let _ = Command::new("launchctl").arg("unload").arg(&f).status();
            run(Command::new("launchctl").arg("load").arg(&f))?;
            Ok(format!("登録して起動しました: {}", f.display()))
        }
        os => bail!("{os} は未対応です"),
    }
}

pub fn uninstall() -> anyhow::Result<String> {
    match std::env::consts::OS {
        "windows" => {
            run(Command::new("reg").args(["delete", RUN_KEY, "/v", NAME, "/f"]))?;
            Ok("登録を解除しました".into())
        }
        "linux" => {
            let _ = Command::new("systemctl").args(["--user", "disable", "--now", "playtimecounter.service"]).status();
            let f = home()?.join(".config/systemd/user/playtimecounter.service");
            if f.exists() {
                std::fs::remove_file(&f)?;
            }
            let _ = Command::new("systemctl").args(["--user", "daemon-reload"]).status();
            Ok("登録を解除しました".into())
        }
        "macos" => {
            let f = home()?.join("Library/LaunchAgents/com.playtimecounter.plist");
            let _ = Command::new("launchctl").arg("unload").arg(&f).status();
            if f.exists() {
                std::fs::remove_file(&f)?;
            }
            Ok("登録を解除しました".into())
        }
        os => bail!("{os} は未対応です"),
    }
}

/// Windows: コンソール無しで自分自身を再起動して終了する。他OSでは何もしない。
pub fn detach_hidden(extra: &[String]) -> anyhow::Result<bool> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        Command::new(std::env::current_exe()?)
            .args(extra)
            .arg("track")
            .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
            .spawn()?;
        return Ok(true);
    }
    #[cfg(not(windows))]
    {
        let _ = extra;
        Ok(false)
    }
}
