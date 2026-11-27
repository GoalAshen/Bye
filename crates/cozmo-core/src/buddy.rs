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
