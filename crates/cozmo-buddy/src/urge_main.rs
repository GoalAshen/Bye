//! Urge blocker window. The service issues the paragraph and checks the typed text;
//! a pass for urge-listed apps lasts 15 minutes. Pasting is disabled.
use eframe::egui;
use std::{io::{BufRead, BufReader, Write}, net::TcpStream, time::Duration};

const ADDR: &str = "127.0.0.1:47831";

fn ask(req: &str) -> Option<String> {
    let mut s = TcpStream::connect(ADDR).ok()?;
    s.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    writeln!(s, "{req}").ok()?;
    let mut line = String::new();
    BufReader::new(s).read_line(&mut line).ok()?;
    Some(line.trim().to_string())
}

struct Urge { text: String, typed: String, msg: String }

impl eframe::App for Urge {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        ctx.input_mut(|i| i.events.retain(|e| !matches!(e, egui::Event::Paste(_))));
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Urge blocker");
            ui.label("Take a breath. Type this paragraph by hand (pasting is disabled).");
            ui.add_space(6.0);
            ui.label(&self.text);
            ui.add_space(6.0);
            ui.add(egui::TextEdit::multiline(&mut self.typed).desired_width(f32::INFINITY).desired_rows(7));
            if ui.button("Submit").clicked() && !self.text.is_empty() {
                let t = self.typed.split_whitespace().collect::<Vec<_>>().join(" ");
                match ask(&format!("SUBMIT {t}")).as_deref() {
                    Some("OK") => { self.msg = "Done. You have a 15 minute pass.".into(); self.text.clear(); }
                    _ => { self.msg = "Not exact. Here is a new paragraph.".into(); self.text = ask("GET").unwrap_or_default(); }
                }
                self.typed.clear();
            }
            ui.label(&self.msg);
        });
    }
}

fn main() -> Result<(), eframe::Error> {
    let text = ask("GET").unwrap_or_else(|| "The Cozmo service is not running.".into());
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([560.0, 460.0]).with_always_on_top(),
        ..Default::default()
    };
    eframe::run_native("Cozmo Urge Blocker", opts, Box::new(move |_cc| Box::new(Urge { text, typed: String::new(), msg: String::new() })))
}
