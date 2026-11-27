//! The enforcement loop (runs inside the Windows service every TICK seconds).
use crate::{enforce, ipc::Shared, sessions, sync};
use cozmo_core::{blocker::ScreenLimit, parental::*, store::{self, Scope, State}};
use std::{sync::mpsc::{Receiver, RecvTimeoutError}, time::{Duration, SystemTime, UNIX_EPOCH}};

pub const TICK: u64 = 5;
pub fn now() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) }

struct FileNotifier;
impl Notifier for FileNotifier {
    fn notify_parent(&self, ev: &ParentEvent) { store::outbox(&format!("{} {:?}", now(), ev)); }
}
pub fn alert(ev: ParentEvent) { FileNotifier.notify_parent(&ev); }

pub fn limit_from(m: &State) -> ScreenLimit {
    match store::num(m, "limit_mins") {
        Some(l) => ScreenLimit::restore(l as u32, store::num(m, "used_secs").unwrap_or(0), m.get("locked").map_or(false, |v| v == "1")),
        None => ScreenLimit::new(),
    }
}
pub fn limit_to(m: &mut State, l: &ScreenLimit) {
    m.insert("limit_mins".into(), l.limit_mins().to_string());
    m.insert("used_secs".into(), l.used_secs().to_string());
    m.insert("locked".into(), if l.is_locked() { "1" } else { "0" }.into());
}

pub fn run_until(shared: &Shared, rx: Receiver<()>) {
    let mut n = 0u64;
    loop {
        tick(shared, n);
        n += 1;
        match rx.recv_timeout(Duration::from_secs(TICK)) { Err(RecvTimeoutError::Timeout) => {}, _ => break }
    }
}

fn tick(shared: &Shared, n: u64) {
    let m = store::load(Scope::Machine);
    let children = store::list(&m, "child_users");
    let child_active = sessions::console_user().map_or(false, |u| children.iter().any(|c| c.eq_ignore_ascii_case(&u)));
    let day = now() / 86_400;
    let mut l = limit_from(&m);
    let new_day = store::num(&m, "day") != Some(day);
    if new_day { l.reset_day(); }
    if child_active { l.add_usage(TICK); }
    let mut hit = false;
    if child_active && l.is_blocked() {
        if store::num(&m, "hit_day") != Some(day) { hit = true; alert(ParentEvent::ScreenTimeHit); }
        sessions::logoff_console();
    }
    if child_active {
        let mut apps = store::list(&m, "blocked_apps");
        if !shared.pass_active() { apps.extend(store::list(&m, "urge_apps")); }
        for app in enforce::kill_apps(&apps) { alert(ParentEvent::BlockedAccess(app)); }
    }
    store::update(Scope::Machine, |m| {
        m.insert("used_secs".into(), l.used_secs().to_string());
        if new_day { m.insert("day".into(), day.to_string()); }
        if hit { m.insert("hit_day".into(), day.to_string()); }
    });
    if n % 60 == 0 { sync::run(); } // every 5 minutes (and at start)
}
