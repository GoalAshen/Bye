//! Buddy: skins and per-skin physics (gravity, bounciness).

pub struct Skin {
    pub name: &'static str,
    pub rgb: [u8; 3],
    pub gravity: f32,
    pub bounce: f32,
}

const fn s(name: &'static str, rgb: [u8; 3], gravity: f32, bounce: f32) -> Skin {
    Skin { name, rgb, gravity, bounce }
}

pub static SKINS: [Skin; 20] = [
    s("Classic", [120, 170, 255], 1800.0, 0.35),
    s("Mint", [130, 230, 190], 1800.0, 0.35),
    s("Peach", [255, 180, 150], 1800.0, 0.40),
    s("Grape", [170, 130, 230], 1800.0, 0.35),
    s("Sky", [130, 210, 255], 1800.0, 0.35),
    s("Lemon", [255, 230, 110], 1800.0, 0.50),
    s("Rose", [255, 140, 180], 1800.0, 0.35),
    s("Moonbeam", [210, 215, 235], 500.0, 0.60),
    s("Jelly", [255, 120, 200], 1800.0, 0.85),
    s("Rock", [140, 140, 150], 3200.0, 0.05),
    s("Feather", [245, 245, 255], 400.0, 0.30),
    s("Bubble", [150, 230, 255], 700.0, 0.75),
    s("Ember", [255, 120, 60], 1800.0, 0.45),
    s("Frost", [190, 235, 255], 1800.0, 0.25),
    s("Neon", [80, 255, 140], 1800.0, 0.60),
    s("Shadow", [70, 70, 90], 2200.0, 0.20),
    s("Cosmic", [110, 80, 200], 600.0, 0.55),
    s("Gold", [240, 200, 60], 2600.0, 0.15),
    s("Berry", [200, 60, 120], 1800.0, 0.95),
    s("Cloud", [235, 240, 250], 300.0, 0.40),
];

#[derive(Clone, Copy, Debug, Default)]
pub struct Body {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
}

impl Body {
    /// Box of size w x h inside an area `area_w` wide whose floor is at `floor_y`.
    pub fn step(&mut self, skin: &Skin, dt: f32, area_w: f32, floor_y: f32, w: f32, h: f32) {
        self.vy += skin.gravity * dt;
        self.x += self.vx * dt;
        self.y += self.vy * dt;
        if self.y + h >= floor_y {
            self.y = floor_y - h;
            self.vy = if self.vy > 120.0 { -self.vy * skin.bounce } else { 0.0 };
            self.vx *= 0.9;
        }
        if self.x < 0.0 {
            self.x = 0.0;
            self.vx = -self.vx * 0.8;
        }
        if self.x + w > area_w {
            self.x = area_w - w;
            self.vx = -self.vx * 0.8;
        }
    }

    pub fn poke(&mut self, dir: f32) {
        self.vy = -700.0;
        self.vx = dir * 250.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_falls_through_floor() {
        for skin in SKINS.iter() {
            let mut b = Body { x: 100.0, y: 0.0, vx: 300.0, vy: 0.0 };
            for _ in 0..3600 {
                b.step(skin, 1.0 / 60.0, 1920.0, 1000.0, 140.0, 150.0);
                assert!(b.y + 150.0 <= 1000.0 + 0.01, "{} went through the floor", skin.name);
                assert!(b.x >= 0.0 && b.x + 140.0 <= 1920.0 + 0.01, "{} left the screen", skin.name);
            }
        }
    }
                        }
