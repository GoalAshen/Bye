//! Localhost channel between the urge-blocker window and the service.
//! The SERVICE holds the challenge and verifies the typed text, so a pass can't be forged from a user process.
use cozmo_core::blocker::UrgeChallenge;
use std::{io::{BufRead, BufReader, Write}, net::{TcpListener, TcpStream}, sync::{Arc, Mutex},
          thread, time::{Duration, SystemTime, UNIX_EPOCH}};

pub const ADDR: &str = "127.0.0.1:47831";
pub const PASS_SECS: u64 = 15 * 60;

#[derive(Default)]
struct Inner { challenge: Option<UrgeChallenge>, pass_until: u64 }
#[derive(Clone, Default)]
pub struct Shared(Arc<Mutex<Inner>>);

impl Shared {
    pub fn pass_active(&self) -> bool { crate::engine::now() < self.0.lock().unwrap().pass_until }
}

pub fn serve(shared: Shared) {
    thread::spawn(move || {
        let Ok(l) = TcpListener::bind(ADDR) else { return };
        for s in l.incoming().flatten() { let _ = handle(&shared, s); }
    });
}

fn handle(sh: &Shared, mut s: TcpStream) -> std::io::Result<()> {
    s.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut line = String::new();
    BufReader::new(s.try_clone()?).read_line(&mut line)?;
    let line = line.trim();
    let mut g = sh.0.lock().unwrap();
    if line == "GET" {
        let seed = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos() as u64;
        let c = UrgeChallenge::fallback(seed);
        writeln!(s, "{}", c.text())?;
        g.challenge = Some(c);
    } else if let Some(t) = line.strip_prefix("SUBMIT ") {
        let ok = g.challenge.as_ref().map_or(false, |c| c.verify(t));
        g.challenge = None; // every attempt needs a fresh paragraph
        if ok { g.pass_until = crate::engine::now() + PASS_SECS; }
        writeln!(s, "{}", if ok { "OK" } else { "NO" })?;
    }
    Ok(())
}
