//! key=value stores. Machine scope = %PROGRAMDATA%\Cozmo (admin/SYSTEM write, users read-only after install).
//! User scope = %APPDATA%\Cozmo (per-user prefs such as Buddy name/skin).
use crate::{plans::Plan, trial::effective_plan};
use std::{collections::HashMap, fs, io::Write, path::PathBuf};

pub type State = HashMap<String, String>;
#[derive(Clone, Copy)]
pub enum Scope { Machine, User }

pub fn dir(s: Scope) -> PathBuf {
    let var = match s { Scope::Machine => "PROGRAMDATA", Scope::User => "APPDATA" };
    let base = std::env::var(var).or_else(|_| std::env::var("HOME")).unwrap_or_else(|_| ".".into());
    let d = PathBuf::from(base).join("Cozmo");
    let _ = fs::create_dir_all(&d);
    d
}
pub fn load(s: Scope) -> State {
    fs::read_to_string(dir(s).join("state.txt")).unwrap_or_default().lines()
        .filter_map(|l| l.split_once('=')).map(|(k, v)| (k.trim().to_string(), v.trim().to_string())).collect()
}
pub fn save(s: Scope, m: &State) {
    let text: String = m.iter().map(|(k, v)| format!("{k}={v}\n")).collect();
    let _ = fs::write(dir(s).join("state.txt"), text);
}
/// Load, change, save (keeps concurrent writers from clobbering unrelated keys).
pub fn update<F: FnOnce(&mut State)>(s: Scope, f: F) -> State { let mut m = load(s); f(&mut m); save(s, &m); m }
pub fn num(m: &State, k: &str) -> Option<u64> { m.get(k).and_then(|v| v.parse().ok()) }
pub fn list(m: &State, k: &str) -> Vec<String> {
    m.get(k).map(|s| s.split(',').filter(|x| !x.is_empty()).map(String::from).collect()).unwrap_or_default()
}
pub fn push_list(m: &mut State, k: &str, v: &str) {
    let mut l = list(m, k);
    if !l.iter().any(|x| x.eq_ignore_ascii_case(v)) { l.push(v.to_string()); }
    m.insert(k.into(), l.join(","));
}
/// Parent alerts queue (uploaded by the service when Firebase is configured).
pub fn outbox(line: &str) {
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(dir(Scope::Machine).join("outbox.log")) {
        let _ = writeln!(f, "{line}");
    }
}
/// Plan the user effectively has now (paid plan, else Max trial, else Free).
pub fn plan_of(m: &State, now: u64) -> Plan {
    let sub = match m.get("plan").map(String::as_str) {
        Some("lite") => Some(Plan::Lite), Some("pro") => Some(Plan::Pro), Some("max") => Some(Plan::Max), _ => None };
    effective_plan(sub, num(m, "trial_start"), now)
}
