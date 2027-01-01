#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(any(windows, test))]
mod controls;
#[cfg(windows)]
mod desktop;
#[cfg(any(windows, test))]
mod finish;
#[cfg(windows)]
mod island;
#[cfg(windows)]
mod media;
#[cfg(windows)]
mod mic;
#[cfg(windows)]
mod net;
#[cfg(any(windows, test))]
mod release;
#[cfg(windows)]
mod system;
#[cfg(windows)]
mod update;
#[cfg(windows)]
fn main() {
    island::run();
    update::install();
}
#[cfg(not(windows))]
fn main() {
    println!("Simo Island requires Windows 10 1809 or newer.")
}

#[derive(Debug, PartialEq, Copy, Clone)]
enum Action {
    Toggle,
    Prev,
    Play,
    Next,
}
fn hit(open: bool, x: i32, y: i32) -> Action {
    if !open {
        return Action::Toggle;
    }
    match (x, y) {
        (102..=157, 101..=149) => Action::Prev,
        (164..=220, 101..=149) => Action::Play,
        (227..=282, 101..=149) => Action::Next,
        _ => Action::Toggle,
    }
}
fn dimensions(step: i32) -> (i32, i32) {
    let t = step.clamp(0, 240) as f32 / 240.;
    let f = t * t * (3. - 2. * t);
    let panel = (step - 240).clamp(0, 200) as f32 / 200.;
    let extra = (158. * panel * panel * (3. - 2. * panel)).round() as i32;
    (
        224 + 2 * (80. * f).round() as i32,
        38 + extra + (122. * f).round() as i32,
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn closed_only_expands() {
        assert_eq!(hit(false, 160, 18), Action::Toggle);
    }
    #[test]
    fn controls() {
        for (x, a) in [
            (130, Action::Prev),
            (192, Action::Play),
            (254, Action::Next),
        ] {
            assert_eq!(hit(true, x, 125), a)
        }
    }
    #[test]
    fn sizes() {
        assert_eq!(dimensions(0), (224, 38));
        assert_eq!(dimensions(240), (384, 160));
        assert_eq!(dimensions(440), (384, 318));
        for i in 1..=440 {
            assert!(dimensions(i).0 >= dimensions(i - 1).0);
            assert!(dimensions(i).1 >= dimensions(i - 1).1);
            assert_eq!(dimensions(i).0 % 2, 0)
        }
    }
    #[test]
    fn dismiss() {
        assert_eq!(hit(true, 312, 21), Action::Toggle);
        assert_eq!(hit(true, 32, 28), Action::Toggle)
    }
}
