#![cfg_attr(windows, windows_subsystem = "windows")]
#[cfg(windows)]
mod desktop;
#[cfg(any(windows, test))]
mod layout;

#[cfg(windows)]
fn main() {
    unsafe { desktop::run() }
}
#[cfg(not(windows))]
fn main() {
    eprintln!("windOS requires Windows 10 or 11.")
}
