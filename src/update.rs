use crate::{net::fetch, release};
use std::{
    env, fs,
    path::PathBuf,
    process::Command,
    sync::{
        atomic::{AtomicBool, Ordering::SeqCst},
        Mutex,
    },
    thread,
    time::{Duration, SystemTime},
};
use windows_sys::{
    w,
    Win32::{Foundation::HWND, System::Registry::*, UI::WindowsAndMessaging::*},
};
pub const DONE: u32 = WM_APP + 5;
static COMMIT: AtomicBool = AtomicBool::new(false);
static BUSY: AtomicBool = AtomicBool::new(false);
static PENDING: Mutex<Option<(release::Asset, Vec<u8>, bool)>> = Mutex::new(None);
pub fn settings() -> Option<PathBuf> {
    let d = PathBuf::from(env::var_os("LOCALAPPDATA")?).join("windOS");
    fs::create_dir_all(&d).ok()?;
    Some(d)
}
pub fn enabled() -> bool {
    settings().is_some_and(|p| !p.join("manual").exists())
}
pub fn toggle() {
    if let Some(p) = settings() {
        let f = p.join("manual");
        if f.exists() {
            let _ = fs::remove_file(f);
        } else {
            let _ = fs::write(f, b"off");
        }
    }
}
const RUN: *const u16 = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
pub fn startup() -> bool {
    unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN,
            w!("SimoIsland"),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut 0,
        ) == 0
    }
}
pub fn toggle_startup() {
    unsafe {
        let result = if startup() {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, w!("SimoIsland"))
        } else {
            let Ok(path) = env::current_exe() else { return };
            let cmd: Vec<_> = format!("\"{}\"", path.display())
                .encode_utf16()
                .chain([0])
                .collect();
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                RUN,
                w!("SimoIsland"),
                REG_SZ,
                cmd.as_ptr() as _,
                (cmd.len() * 2) as u32,
            )
        };
        if result != 0 {
            notice("Could not change startup settings.");
        }
    }
}
fn notice(s: &str) {
    let msg: Vec<_> = s.encode_utf16().chain([0]).collect();
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            msg.as_ptr(),
            w!("Simo Island"),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}
static FAILURE: Mutex<String> = Mutex::new(String::new());
fn check() -> Result<Option<(release::Asset, Vec<u8>)>, String> {
    let meta = fetch(true, "/repos/sbrhere/windOS", 128 * 1024)
        .map_err(|e| format!("Repository check · {}", e.reason()))?;
    let repo: serde_json::Value =
        serde_json::from_slice(&meta).map_err(|_| "Repository check · invalid JSON")?;
    if repo["id"] != 1520026886 || repo["owner"]["id"] != 165356500 {
        return Err("Repository identity mismatch".into());
    }
    let raw = fetch(true, "/repos/sbrhere/windOS/releases/latest", 512 * 1024)
        .map_err(|e| format!("Latest release · {}", e.reason()))?;
    let Some(asset) = release::parse(&raw, env!("CARGO_PKG_VERSION"))
        .map_err(|_| "Invalid release identity, version or asset metadata")?
    else {
        return Ok(None);
    };
    let path = format!(
        "/sbrhere/windOS/releases/download/{}/simo-island.exe",
        asset.tag
    );
    let data = match fetch(false, &path, asset.size) {
        Ok(data) => data,
        Err(first) => {
            let reason = format!("Download {} · {}", asset.tag, first.reason());
            if matches!(
                first,
                crate::net::Error::TooBig
                    | crate::net::Error::Status(401 | 403 | 429)
                    | crate::net::Error::Windows(12175)
            ) {
                return Err(reason);
            }
            let id = asset.id.ok_or_else(|| reason.clone())?;
            fetch(
                true,
                &format!("/repos/sbrhere/windOS/releases/assets/{id}"),
                asset.size,
            )
            .map_err(|e| format!("{reason}. GitHub API · {}", e.reason()))?
        }
    };
    if data.len() != asset.size {
        return Err(format!(
            "Incomplete download · {} of {} bytes",
            data.len(),
            asset.size
        ));
    }
    if !asset.valid(&data) {
        return Err("Downloaded executable failed its SHA-256 or file format check".into());
    }
    Ok(Some((asset, data)))
}
pub fn request(hwnd: HWND, manual: bool) {
    if !manual {
        if !enabled() {
            return;
        }
        if let Some(dir) = settings() {
            if fs::metadata(dir.join("checked"))
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| SystemTime::now().duration_since(t).ok())
                .is_some_and(|d| d < Duration::from_secs(86400))
            {
                return;
            }
        }
    }
    if BUSY.swap(true, SeqCst) {
        if manual {
            notice("Already checking for updates.")
        }
        return;
    }
    let h = hwnd as usize;
    thread::spawn(move || {
        let result = check();
        if result.is_ok() {
            if let Some(dir) = settings() {
                let _ = fs::write(dir.join("checked"), b"ok");
            }
        }
        let status = match result {
            Ok(Some((a, d))) => {
                *PENDING.lock().unwrap() = Some((a, d, manual));
                2
            }
            Ok(None) => 0,
            Err(error) => {
                *FAILURE.lock().unwrap() = error;
                1
            }
        };
        unsafe {
            PostMessageW(h as _, DONE, status, manual as isize);
        }
    });
}
pub fn finish(h: HWND, status: usize, manual: bool) {
    BUSY.store(false, SeqCst);
    if status == 2 {
        if PENDING.lock().unwrap().is_some() && (manual || enabled()) {
            COMMIT.store(true, SeqCst);
            unsafe {
                DestroyWindow(h);
            }
        } else {
            PENDING.lock().unwrap().take();
        }
    } else if manual {
        if status == 0 {
            notice(concat!("Up to date · v", env!("CARGO_PKG_VERSION")))
        } else {
            let reason = FAILURE.lock().unwrap().clone();
            notice(&format!("{reason}\n\nYour current version is unchanged.\nManual download: github.com/sbrhere/windOS/releases/latest"));
        }
    }
}
// After the UI closes, keep the previous executable until the new one starts.
pub fn install() {
    if !COMMIT.load(SeqCst) {
        return;
    }
    let Some((asset, data, manual)) = PENDING.lock().unwrap().take() else {
        return;
    };
    if !manual && !enabled() {
        return;
    }
    let Ok(path) = env::current_exe() else { return };
    let backup = path.with_extension(format!("v{}.previous.exe", env!("CARGO_PKG_VERSION")));
    let result = release::stage(&path, &data, &asset).and_then(|tmp| {
        let res = release::replace(&path, &tmp, &backup);
        if res.is_err() {
            let _ = fs::remove_file(tmp);
        }
        res
    });
    if result.is_err() {
        notice("Update failed. Check folder permissions and the previous backup.");
        let _ = Command::new(&path).spawn();
        return;
    }
    let mut ready = false;
    if let Ok(mut child) = Command::new(&path).spawn() {
        for _ in 0..100 {
            thread::sleep(Duration::from_millis(100));
            if let Ok(Some(_)) = child.try_wait() {
                break;
            }
            unsafe {
                let h = FindWindowW(w!("SimoIsland.WinOS.1"), std::ptr::null());
                let mut id = 0;
                if !h.is_null() {
                    GetWindowThreadProcessId(h, &mut id);
                    if id == child.id() && IsWindowVisible(h) != 0 {
                        ready = true;
                        break;
                    }
                }
            }
        }
        if !ready {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
    if !ready {
        let failed = path.with_extension(format!("{}.failed", asset.tag));
        if fs::rename(&path, &failed).is_ok() && fs::rename(&backup, &path).is_ok() {
            let _ = Command::new(&path).spawn();
        }
        notice("New version did not start. Check the previous copy in the app folder.");
    }
}
