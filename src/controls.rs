#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Control {
    Mute,
    Level(u8),
    Wifi,
    Bluetooth,
    Display,
    Power,
}
pub fn percent(x: i32) -> u8 {
    ((x - 71).clamp(0, 230) * 100 + 115).div_euclid(230) as u8
}
pub fn target(x: i32, y: i32) -> Option<Control> {
    use Control::*;
    match (x, y) {
        (204..=366, 158..=192) => Some(Power),
        (16..=128, 198..=254) => Some(Wifi),
        (136..=248, 198..=254) => Some(Bluetooth),
        (256..=368, 198..=254) => Some(Display),
        (16..=58, 263..=307) => Some(Mute),
        (64..=308, 263..=307) => Some(Level(percent(x))),
        _ => None,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slider_bounds() {
        assert_eq!(percent(-100), 0);
        assert_eq!(percent(186), 50);
        assert_eq!(percent(450), 100);
        for x in 0..384 {
            assert!(percent(x) <= percent(x + 1));
        }
    }
    #[test]
    fn controls_are_separate() {
        for (x, c) in [
            (72, Control::Wifi),
            (192, Control::Bluetooth),
            (312, Control::Display),
        ] {
            assert_eq!(target(x, 225), Some(c))
        }
        assert_eq!(target(37, 285), Some(Control::Mute));
        assert_eq!(target(186, 285), Some(Control::Level(50)));
        assert_eq!(target(320, 174), Some(Control::Power));
        assert_eq!(target(132, 230), None);
        assert_eq!(target(192, 125), None);
    }
}
