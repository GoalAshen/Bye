//! App killing and install/uninstall of the Windows service.
use cozmo_core::store::{self, Scope};
use std::{fs, os::windows::process::CommandExt, path::PathBuf, process::Command};
use sysinfo::System;

pub fn kill_apps(blocked: &[String]) -> Vec<String> {
    if blocked.is_empty() { return vec![]; }
    let mut sys = System::new();
    sys.refresh_processes();
    let mut hit = vec![];
    for p in sys.processes().values() {
        if blocked.iter().any(|b| p.name().eq_ignore_ascii_case(b)) && p.kill() { hit.push(p.name().to_string()); }
    }
    hit
}

fn run(cmd: &str, args: &[&str]) -> bool { Command::new(cmd).args(args).status().map(|s| s.success()).unwrap_or(false) }

/// Run as Administrator. Copies binaries to Program Files, locks the data folder,
/// registers a SYSTEM auto-start service that restarts itself, and starts Buddy at login.
pub fn install() -> Result<(), String> {
    let pf = std::env::var("ProgramFiles").map_err(|e| e.to_string())?;
    let dest = PathBuf::from(pf).join("Cozmo");
    fs::create_dir_all(&dest).map_err(|e| format!("need Administrator: {e}"))?;
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    let src = me.parent().ok_or("no exe dir")?.to_path_buf();
    // stop an old copy first so files can be replaced
    run("sc", &["stop", "CozmoService"]);
    for f in ["cozmo.exe", "cozmo-buddy.exe", "cozmo-urge.exe"] {
        let s = src.join(f);
        if s.exists() { fs::copy(&s, dest.join(f)).map_err(|e| format!("copy {f}: {e}"))?; }
    }
    let exe = dest.join("cozmo.exe");
    let data = store::dir(Scope::Machine);
    // SYSTEM + Administrators full control, Users read-only
    run("icacls", &[data.to_str().unwrap_or(""), "/inheritance:r", "/grant:r",
        "*S-1-5-18:(OI)(CI)F", "*S-1-5-32-544:(OI)(CI)F", "*S-1-5-32-545:(OI)(CI)R"]);
    store::update(Scope::Machine, |m| {
        if !m.contains_key("trial_start") {
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
            m.insert("trial_start".into(), now.to_string());
        }
    });
    Command::new("sc").args(["create", "CozmoService"])
        .raw_arg(format!("binPath= \"{}\" service start= auto obj= LocalSystem DisplayName= Cozmo", exe.display()))
        .status().map_err(|e| e.to_string())?;
    run("sc", &["failure", "CozmoService", "reset=", "0", "actions=", "restart/5000/restart/5000/restart/5000"]);
    run("sc", &["start", "CozmoService"]);
    let buddy = dest.join("cozmo-buddy.exe");
    Command::new("reg").args(["add", r"HKLM\Software\Microsoft\Windows\CurrentVersion\Run", "/v", "CozmoBuddy", "/t", "REG_SZ"])
        .raw_arg(format!("/d \"{}\" /f", buddy.display())).status().map_err(|e| e.to_string())?;
    Ok(())
}

pub fn uninstall() {
    run("sc", &["stop", "CozmoService"]);
    run("sc", &["delete", "CozmoService"]);
    run("reg", &["delete", r"HKLM\Software\Microsoft\Windows\CurrentVersion\Run", "/v", "CozmoBuddy", "/f"]);
    // remove our block from the hosts file
    let hosts = PathBuf::from(std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into())).join(r"System32\drivers\etc\hosts");
    if let Ok(cur) = fs::read_to_string(&hosts) { let _ = fs::write(&hosts, cozmo_core::web::strip_block(&cur)); }
}
