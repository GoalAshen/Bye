//! Floating Buddy: always-on-top, falls with per-skin gravity, click to poke.
//! Sits and cheers while a video player is running (cheers need Lite+).
use cozmo_core::{buddy::*, plans::*, store::{self, Scope}};
use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Vec2, ViewportCommand};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use sysinfo::System;

const W: f32 = 140.0;
const H: f32 = 150.0;
const BODY: f32 = 88.0;
const MEDIA: &[&str] = &["vlc.exe", "mpv.exe", "Video.UI.exe", "wmplayer.exe", "PotPlayerMini64.exe"];
const CHEERS: &[&str] = &["Great pick!", "This is fun!", "Popcorn time!", "Best part coming up!"];

struct Buddy {
    body: Body, skin: &'static Skin, name: String, full: bool, sys: System,
    watching: bool, last_check: Instant, last_cheer: Instant, cheer: Option<(String, Instant)>, t: f32, n: usize,
}

impl Buddy {
    fn new() -> Self {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let plan = store::plan_of(&store::load(Scope::Machine), now);
        let prefs = store::load(Scope::User);
        let max = plan.skin_slots().map_or(SKINS.len(), |s| (s as usize).min(SKINS.len())).max(1);
        let idx = store::num(&prefs, "skin").unwrap_or(0) as usize;
        Self {
            body: Body { x: 300.0, y: 0.0, vx: 0.0, vy: 0.0 },
            skin: &SKINS[idx.min(max - 1)],
            name: prefs.get("buddy_name").cloned().unwrap_or_else(|| "Cozmo".into()),
            full: plan.has(Feature::EntertainingLiveFull),
            sys: System::new(), watching: false, last_check: Instant::now() - Duration::from_secs(10),
            last_cheer: Instant::now(), cheer: None, t: 0.0, n: 0,
        }
    }
}

impl eframe::App for Buddy {
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] { [0.0; 4] }

    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let dt = ctx.input(|i| i.stable_dt).min(0.033);
        let mon = ctx.input(|i| i.viewport().monitor_size).unwrap_or(Vec2::new(1920.0, 1080.0));
        self.t += dt;

        if self.last_check.elapsed() > Duration::from_secs(3) {
            self.sys.refresh_processes();
            self.watching = self.sys.processes().values().any(|p| MEDIA.iter().any(|m| p.name().eq_ignore_ascii_case(m)));
            self.last_check = Instant::now();
        }
        if self.watching && self.full && self.last_cheer.elapsed() > Duration::from_secs(40) {
            self.n += 1;
            self.cheer = Some((CHEERS[self.n % CHEERS.len()].to_string(), Instant::now()));
            self.last_cheer = Instant::now();
        }
        if self.cheer.as_ref().map_or(false, |(_, t)| t.elapsed() > Duration::from_secs(5)) { self.cheer = None; }

        self.body.step(self.skin, dt, mon.x, mon.y - 48.0, W, H);
        ctx.send_viewport_cmd(ViewportCommand::OuterPosition(Pos2::new(self.body.x, self.body.y)));

        egui::CentralPanel::default().frame(egui::Frame::none()).show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(W, H), Sense::click());
            if resp.clicked() && !self.watching { self.body.poke(if self.n % 2 == 0 { 1.0 } else { -1.0 }); self.n += 1; }
            let p = ui.painter();
            let c = rect.min + Vec2::new(W / 2.0, H - 20.0 - BODY / 2.0);
            let [r, g, b] = self.skin.rgb;
            p.circle_filled(c, BODY / 2.0, Color32::from_rgb(r, g, b));
            p.circle_stroke(c, BODY / 2.0, Stroke::new(2.0, Color32::from_black_alpha(90)));
            let blink = (self.t % 4.0) < 0.12;
            for dx in [-16.0, 16.0] {
                let e = c + Vec2::new(dx, -8.0);
                if self.watching || blink {
                    p.line_segment([e - Vec2::new(6.0, 0.0), e + Vec2::new(6.0, 0.0)], Stroke::new(3.0, Color32::BLACK));
                } else {
                    p.circle_filled(e, 6.0, Color32::BLACK);
                    p.circle_filled(e + Vec2::new(2.0, -2.0), 2.0, Color32::WHITE);
                }
            }
            p.line_segment([c + Vec2::new(-10.0, 16.0), c + Vec2::new(10.0, 16.0)], Stroke::new(3.0, Color32::BLACK));
            let tag = Rect::from_center_size(rect.min + Vec2::new(W / 2.0, H - 9.0), Vec2::new(W - 20.0, 18.0));
            p.rect_filled(tag, 6.0, Color32::from_black_alpha(150));
            p.text(tag.center(), Align2::CENTER_CENTER, &self.name, FontId::proportional(13.0), Color32::WHITE);
            if let Some((msg, _)) = &self.cheer {
                let bub = Rect::from_center_size(rect.min + Vec2::new(W / 2.0, 14.0), Vec2::new(W - 10.0, 22.0));
                p.rect_filled(bub, 8.0, Color32::WHITE);
                p.text(bub.center(), Align2::CENTER_CENTER, msg, FontId::proportional(12.0), Color32::BLACK);
            }
        });
        ctx.request_repaint_after(Duration::from_millis(16));
    }
}

fn main() -> Result<(), eframe::Error> {
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([W, H]).with_decorations(false).with_transparent(true).with_always_on_top(),
        ..Default::default()
    };
    eframe::run_native("Cozmo Buddy", opts, Box::new(|_cc| Box::new(Buddy::new())))
}
