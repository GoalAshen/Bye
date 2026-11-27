//! Network jobs: upload parent alerts to Firebase, refresh the adult blocklist, apply hosts file.
use cozmo_core::{store::{self, Scope, State}, web};
use std::{fs, path::PathBuf, time::{Duration, SystemTime}};

fn agent(secs: u64) -> ureq::Agent { ureq::AgentBuilder::new().timeout(Duration::from_secs(secs)).build() }

pub fn run() {
    let m = store::load(Scope::Machine);
    push_alerts(&m);
    apply_sites(&m);
}

fn push_alerts(m: &State) {
    let (Some(url), Some(fam)) = (m.get("firebase_url"), m.get("family_id")) else { return };
    let path = store::dir(Scope::Machine).join("outbox.log");
    let Ok(text) = fs::read_to_string(&path) else { return };
    if text.trim().is_empty() { return; }
    let mut endpoint = format!("{}/families/{}/alerts.json", url.trim_end_matches('/'), fam);
    if let Some(t) = m.get("firebase_auth") { endpoint.push_str(&format!("?auth={t}")); }
    let a = agent(10);
    for line in text.lines() {
        let (t, ev) = line.split_once(' ').unwrap_or(("0", line));
        let body = format!("{{\"t\":{},\"event\":\"{}\"}}", t.parse::<u64>().unwrap_or(0),
            ev.replace('\\', "\\\\").replace('"', "\\\""));
        if a.post(&endpoint).send_string(&body).is_err() { return; } // retry next round
    }
    let _ = fs::write(&path, "");
}

fn apply_sites(m: &State) {
    let mut list = vec![];
    if m.get("adult_block").map_or(false, |v| v == "1") {
        let cache = store::dir(Scope::Machine).join("adult_list.txt");
        let stale = fs::metadata(&cache).and_then(|x| x.modified()).ok()
            .and_then(|t| SystemTime::now().duration_since(t).ok())
            .map_or(true, |d| d > Duration::from_secs(86_400));
        if stale {
            let url = m.get("blocklist_url").map(String::as_str).unwrap_or(web::DEFAULT_ADULT_LIST_URL);
            if let Ok(r) = agent(60).get(url).call() {
                if let Ok(t) = r.into_string() { let _ = fs::write(&cache, t); }
            }
        }
        list = web::parse_blocklist(&fs::read_to_string(&cache).unwrap_or_default());
    }
    let extra = store::list(m, "blocked_sites");
    let hosts = PathBuf::from(std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into()))
        .join(r"System32\drivers\etc\hosts");
    let Ok(cur) = fs::read_to_string(&hosts) else { return };
    let new = web::apply_block(&cur, &list, &extra);
    if new != cur { let _ = fs::write(&hosts, new); }
}
