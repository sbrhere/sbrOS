// Geometry uses logical pixels. The renderer and pointer both use these rectangles.
pub const BAR: usize = 0;
pub const DOCK: usize = 1;
pub const PANEL: usize = 2;
pub const WIDTH: i32 = 398;
pub const HEIGHT: i32 = 294;
pub const APPS: [&str; 7] = [
    "Files",
    "Browser",
    "Notes",
    "Calculator",
    "Terminal",
    "Settings",
    "Controls",
];
pub const TILES: [&str; 6] = [
    "Network",
    "Bluetooth",
    "Display",
    "Sound",
    "Personalize",
    "Task Manager",
];
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area(pub i32, pub i32, pub i32, pub i32);
impl Area {
    pub fn contains(self, x: i32, y: i32) -> bool {
        x >= self.0 && y >= self.1 && x < self.0 + self.2 && y < self.1 + self.3
    }
}
pub fn areas(kind: usize, w: i32) -> Vec<Area> {
    match kind {
        BAR => vec![
            Area(8, 2, 96, 28),
            Area(108, 2, 54, 28),
            Area(164, 2, 65, 28),
            Area(w - 120, 2, 110, 28),
        ],
        DOCK => (0..7)
            .map(|i| Area(9 + i * 53 + if i >= 5 { 9 } else { 0 }, 4, 52, 54))
            .collect(),
        _ => {
            let mut a: Vec<_> = (0..6)
                .map(|i| Area(14 + i % 2 * 153, 48 + i / 2 * 47, 145, 40))
                .collect();
            a.extend((0..5).map(|i| Area(14 + i * 61, 196, 54, 38)));
            a.extend([
                Area(14, 246, 140, 34),
                Area(167, 246, 145, 34),
                Area(276, 7, 36, 34),
            ]);
            a
        }
    }
}
pub fn hit(k: usize, w: i32, x: i32, y: i32) -> i32 {
    areas(k, w)
        .iter()
        .position(|a| a.contains(x, y))
        .map_or(-1, |v| v as i32)
}
pub fn animate(current: i32, active: bool) -> i32 {
    (current + if active { 2 } else { -2 }).clamp(0, 8)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounds_and_hits() {
        for (k, w, h) in [
            (BAR, 520, 32),
            (BAR, 1366, 32),
            (DOCK, WIDTH, 62),
            (PANEL, 326, HEIGHT),
        ] {
            for (i, a) in areas(k, w).iter().enumerate() {
                assert!(a.0 >= 0 && a.1 >= 0 && a.0 + a.2 <= w && a.1 + a.3 <= h);
                for x in a.0..a.0 + a.2 {
                    for y in a.1..a.1 + a.3 {
                        assert_eq!(hit(k, w, x, y), i as i32)
                    }
                }
            }
            assert_eq!(hit(k, w, -1, 5), -1);
        }
    }
    #[test]
    fn counts() {
        assert_eq!(areas(DOCK, WIDTH).len(), APPS.len());
        assert_eq!(areas(PANEL, 326).len(), TILES.len() + 8);
    }
    #[test]
    fn settles() {
        let mut n = 0;
        for _ in 0..10 {
            n = animate(n, true)
        }
        assert_eq!(n, 8);
        for _ in 0..10 {
            n = animate(n, false)
        }
        assert_eq!(n, 0)
    }
}
