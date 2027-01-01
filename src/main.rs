#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(windows)]
mod island;
#[cfg(windows)]
mod media;
#[cfg(windows)]
fn main() {
    island::run()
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
    Exit,
}
fn hit(open: bool, x: i32, y: i32) -> Action {
    if !open {
        return Action::Toggle;
    }
    match (x, y) {
        (295.., 0..=44) => Action::Exit,
        (88..=137, 65..=111) => Action::Prev,
        (145..=193, 65..=111) => Action::Play,
        (201..=250, 65..=111) => Action::Next,
        _ => Action::Toggle,
    }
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
            (110, Action::Prev),
            (169, Action::Play),
            (225, Action::Next),
        ] {
            assert_eq!(hit(true, x, 88), a)
        }
    }
    #[test]
    fn dismiss() {
        assert_eq!(hit(true, 312, 21), Action::Exit);
        assert_eq!(hit(true, 32, 28), Action::Toggle)
    }
}
