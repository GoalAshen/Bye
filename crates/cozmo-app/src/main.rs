//! cozmo.exe: admin/parent CLI + Windows service entry.
//! cozmo install | uninstall | status
//! cozmo child-user <windows-username> | parent child|teen | set-limit <mins>
//! cozmo trust <code> | unlock <code> | block-app <exe> | urge-app <exe> | block-site <domain>
//! cozmo firebase <db-url> <family-id> [auth] | plan free|lite|pro|max
mod engine;
mod enforce;
mod ipc;
mod service;
mod sessions;
mod sync;

use cozmo_core::{blocker::*, parental::*, plans::*, store::{self, Scope}, trial::MAX_TRIAL_DAYS};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let cmd = a.get(1).map(String::as_str).unwrap_or("status");
    let x = a.get(2).map(String::as_str);
    let y = a.get(3).map(String::as_str);
    let z = a.get(4).map(String::as_str);
    match (cmd, x, y) {
        ("service", _, _) => { if let Err(e) = service::run() { eprintln!("service error: {e}"); } }
        ("install", _, _) => match enforce::install() { Ok(()) => println!("installed. Next: cozmo child-user <name>"), Err(e) => println!("failed: {e}") },
        ("uninstall", _, _) => { enforce::uninstall(); println!("removed"); }
        ("status", _, _) => status(),
        ("child-user", Some(u), _) => { store::update(Scope::Machine, |m| store::push_list(m, "child_users", u)); println!("enforcing limits on user {u}"); }
        ("block-app", Some(v), _) => { store::update(Scope::Machine, |m| store::push_list(m, "blocked_apps", v)); println!("blocking app {v}"); }
        ("urge-app", Some(v), _) => { store::update(Scope::Machine, |m| store::push_list(m, "urge_apps", v)); println!("{v} needs the urge challenge"); }
        ("block-site", Some(v), _) => { store::update(Scope::Machine, |m| store::push_list(m, "blocked_sites", v)); println!("blocking site {v}"); }
        ("plan", Some(p), _) => { store::update(Scope::Machine, |m| { m.insert("plan".into(), p.into()); }); println!("plan set to {p}"); }
        ("firebase", Some(url), Some(fam)) => {
            store::update(Scope::Machine, |m| {
                m.insert("firebase_url".into(), url.into()); m.insert("family_id".into(), fam.into());
                if let Some(t) = z { m.insert("firebase_auth".into(), t.into()); }
            });
            println!("parent alerts will upload to {url}");
        }
        ("set-limit", Some(v), _) => {
            let m = store::load(Scope::Machine);
            let mut l = engine::limit_from(&m);
            match v.parse::<u32>().map(|n| l.set(n)) {
                Ok(Ok(())) => { store::update(Scope::Machine, |m| engine::limit_to(m, &l)); println!("limit set and locked: {v} min"); }
                Ok(Err(e)) => println!("refused: {e:?}"),
                Err(_) => println!("give minutes, e.g. set-limit 120"),
            }
        }
        ("parent", Some(p), _) => {
            let age = if p == "child" { AgePreset::Child5to9 } else { AgePreset::Teen10to17 };
            let pol = ParentalPolicy::from_preset(age);
            let m = store::load(Scope::Machine);
            let mut l = engine::limit_from(&m);
            let limit_set = l.set(pol.daily_limit_mins).is_ok();
            store::update(Scope::Machine, |m| {
                m.insert("preset".into(), p.into());
                m.insert("adult_block".into(), "1".into());
                if limit_set { engine::limit_to(m, &l); }
            });
            println!("preset {p}: {} min/day{}, adult sites blocked", pol.daily_limit_mins, if limit_set { "" } else { " (limit already locked, unchanged)" });
        }
        ("trust", Some(code), _) => {
            if store::load(Scope::Machine).contains_key("trust_hash") { println!("trusted code already set"); return; }
            let t = TrustedUnlock::new(engine::now(), code);
            let (s, h) = t.parts();
            store::update(Scope::Machine, |m| { m.insert("trust_salt".into(), s.to_string()); m.insert("trust_hash".into(), h.to_string()); });
            println!("trusted-person code saved");
        }
        ("unlock", Some(code), _) => {
            let m = store::load(Scope::Machine);
            let (Some(s), Some(h)) = (store::num(&m, "trust_salt"), store::num(&m, "trust_hash")) else { println!("no trusted code set"); return };
            let ok = TrustedUnlock::from_parts(s, h).verify(code);
            if ok {
                let mut l = engine::limit_from(&m); l.unlock(true);
                store::update(Scope::Machine, |m| engine::limit_to(m, &l));
                println!("unlocked: set a new limit");
            } else { engine::alert(ParentEvent::TamperAttempt); println!("wrong code"); }
        }
        _ => println!("see top of main.rs for commands"),
    }
}

fn status() {
    let m = store::load(Scope::Machine);
    let l = engine::limit_from(&m);
    println!("plan: {:?} (Max trial {} days) | limit {} min locked={} | used {} min", store::plan_of(&m, engine::now()), MAX_TRIAL_DAYS, l.limit_mins(), l.is_locked(), l.used_secs() / 60);
    println!("children: {:?} | blocked apps: {:?} | urge apps: {:?}", store::list(&m, "child_users"), store::list(&m, "blocked_apps"), store::list(&m, "urge_apps"));
    for p in [Plan::Lite, Plan::Pro, Plan::Max] {
        let pr = price(p).unwrap();
        println!("{:?}: ${:.2}/mo or ${:.2}/yr", p, pr.monthly_cents as f64 / 100.0, pr.yearly_cents as f64 / 100.0);
    }
}
