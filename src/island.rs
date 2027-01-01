use crate::desktop;
use crate::{
    controls::{self, Control},
    hit, media, system, update, Action,
};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
thread_local! {
 static TOAST:Cell<Option<(i32,bool)>>=const{Cell::new(None)};
 static AC:Cell<Option<bool>>=const{Cell::new(None)};
}
static QUIET: AtomicBool = AtomicBool::new(false);
unsafe fn toast(h: HWND, level: i32, flag: bool) {
    if desktop::hidden() || QUIET.load(Relaxed) || OPEN.load(Relaxed) || MIC.load(Relaxed) {
        return;
    }
    TOAST.set(Some((level, flag)));
    SetTimer(h, 7, 1800, None);
    InvalidateRect(h, null_mut(), 0);
}
static MIC: AtomicBool = AtomicBool::new(false);
static PANEL: AtomicBool = AtomicBool::new(false);
static DRAG: AtomicBool = AtomicBool::new(false);
use std::{cell::Cell, time::Instant};
thread_local! {static LAST:Cell<Option<Instant>>=const{Cell::new(None)};}
use std::{
    mem::zeroed,
    ptr::null_mut,
    sync::{
        atomic::{AtomicBool, Ordering::Relaxed},
        mpsc::Sender,
        OnceLock,
    },
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::DragDetect;
use windows_sys::{
    w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{LibraryLoader::GetModuleHandleW, SystemInformation::GetLocalTime},
        UI::{HiDpi::*, WindowsAndMessaging::*},
    },
};
static STEP: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
static OPEN: AtomicBool = AtomicBool::new(false);
static BUS: OnceLock<Sender<media::Event>> = OnceLock::new();
const PAPER: u32 = 0xeef5fa;
const MUTED: u32 = 0xd2cedb;

pub fn run() {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_SYSTEM_AWARE);
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let name = w!("SimoIsland.WinOS.1");
        let old = FindWindowW(name, null_mut());
        if !old.is_null() {
            PostMessageW(old, WM_APP + 2, 0, 0);
            return;
        }
        let instance = GetModuleHandleW(null_mut());
        let class = WNDCLASSW {
            lpfnWndProc: Some(proc),
            hInstance: instance,
            lpszClassName: name,
            hCursor: LoadCursorW(null_mut(), IDC_HAND),
            ..zeroed()
        };
        if RegisterClassW(&class) == 0 {
            return;
        }
        let h = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            name,
            w!("Simo Island"),
            WS_POPUP,
            0,
            0,
            216,
            36,
            null_mut(),
            null_mut(),
            instance,
            null_mut(),
        );
        if h.is_null() {
            return;
        }
        desktop::load_anchor();
        resize(h, false);
        QUIET.store(desktop::pref("quiet"), Relaxed);
        AC.set(system::plugged());
        if !QUIET.load(Relaxed) {
            system::listen(h);
        }
        if desktop::pref("dock") {
            desktop::toggle(h);
        }
        desktop::sync(h);
        SetTimer(h, 6, 1000, None);
        SetTimer(h, 4, 10000, None);
        crate::mic::start(h as usize);
        let _ = BUS.set(media::start(h as usize));
        let mut t = zeroed();
        GetLocalTime(&mut t);
        SetTimer(
            h,
            1,
            60000 - t.wSecond as u32 * 1000 - t.wMilliseconds as u32,
            None,
        );
        let mut msg = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
unsafe fn resize(h: HWND, center: bool) {
    let (width, height) = crate::dimensions(STEP.load(Relaxed));

    let mut area: RECT = zeroed();
    SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut area as *mut _ as _, 0);
    let default = ((area.left + area.right) / 2, area.top + 8);
    let (cx, top) = if center {
        default
    } else {
        desktop::anchor().unwrap_or(default)
    };
    let x = (cx - width / 2).clamp(area.left, (area.right - width).max(area.left));
    let y = top.clamp(area.top, (area.bottom - height).max(area.top));
    SetWindowPos(
        h,
        HWND_TOPMOST,
        x,
        y,
        width,
        height,
        SWP_NOACTIVATE | if desktop::hidden() { 0 } else { SWP_SHOWWINDOW },
    );
    InvalidateRect(h, null_mut(), 0);
}
unsafe fn animate(h: HWND, open: bool, panel: bool) {
    TOAST.set(None);
    OPEN.store(open, Relaxed);
    PANEL.store(panel, Relaxed);
    if panel {
        system::refresh();
        SetTimer(h, 5, 2000, None);
    } else {
        KillTimer(h, 5);
        if DRAG.swap(false, Relaxed) {
            ReleaseCapture();
        }
    }
    LAST.with(|t| t.set(Some(Instant::now())));
    SetTimer(h, 2, 12, None);
}
unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_EXITSIZEMOVE => {
            let mut rect = zeroed();
            if GetWindowRect(h, &mut rect) != 0 {
                desktop::remember(Some(((rect.left + rect.right) / 2, rect.top)));
                resize(h, false);
            }
        }
        WM_COMMAND if wp == 8 => {
            desktop::toggle(h);
            desktop::save("dock", desktop::enabled());
        }
        WM_DISPLAYCHANGE => {
            desktop::position();
            resize(h, false);
        }
        WM_TIMER if wp == 6 => {
            let was = desktop::hidden();
            desktop::sync(h);
            if desktop::hidden() != was {
                if desktop::hidden() {
                    KillTimer(h, 3);
                    KillTimer(h, 5);
                } else {
                    if PANEL.load(Relaxed) {
                        system::refresh();
                        SetTimer(h, 5, 2000, None);
                    }
                    refresh_timer(h);
                    InvalidateRect(h, null_mut(), 0);
                }
            }
        }
        WM_TIMER if wp == 7 => {
            KillTimer(h, 7);
            TOAST.set(None);
            InvalidateRect(h, null_mut(), 0);
        }
        system::VOLUME => {
            if PANEL.load(Relaxed) {
                system::level_changed(wp.min(100) as u8, lp != 0);
                InvalidateRect(h, null_mut(), 0);
            } else {
                toast(h, wp.min(100) as i32, lp != 0);
            }
        }
        crate::mic::STATUS => {
            if wp != 0 {
                TOAST.set(None);
            }
            if MIC.swap(wp != 0, Relaxed) != (wp != 0) {
                InvalidateRect(h, null_mut(), 0);
            }
        }
        WM_DEVICECHANGE | WM_POWERBROADCAST => {
            if msg == WM_POWERBROADCAST {
                let power = system::plugged();
                if AC.replace(power) != power {
                    if let Some(v) = power {
                        toast(h, -1, v);
                    }
                }
            }
            if !QUIET.load(Relaxed) {
                system::listen(h);
            }
            crate::mic::refresh();
            return DefWindowProcW(h, msg, wp, lp);
        }
        WM_COMMAND if wp == 7 => animate(h, true, !PANEL.load(Relaxed)),
        WM_TIMER if wp == 5 => {
            if PANEL.load(Relaxed) && !DRAG.load(Relaxed) {
                let old = system::snapshot();
                system::refresh();
                if old != system::snapshot() {
                    InvalidateRect(h, null_mut(), 0);
                }
            }
        }
        WM_MOUSEMOVE if DRAG.load(Relaxed) => {
            let level = controls::percent(lp as i16 as i32);
            if system::snapshot().0.is_some_and(|v| v.0 != level) {
                system::act(h, Control::Level(level));
                InvalidateRect(h, null_mut(), 0);
            }
        }
        WM_LBUTTONUP if DRAG.swap(false, Relaxed) => {
            ReleaseCapture();
        }
        WM_CAPTURECHANGED => DRAG.store(false, Relaxed),
        update::DONE => update::finish(h, wp, lp != 0),
        WM_TIMER if wp == 4 => {
            SetTimer(h, 4, 3600000, None);
            update::request(h, false);
        }
        WM_APP_CENTER => {
            desktop::remember(None);
            resize(h, true)
        }
        WM_PAINT => paint(h),
        WM_ERASEBKGND => return 1,
        WM_TIMER if wp == 2 => {
            let goal = if PANEL.load(Relaxed) {
                440
            } else if OPEN.load(Relaxed) {
                240
            } else {
                0
            };
            let old = STEP.load(Relaxed);
            let now = Instant::now();
            let dt = LAST.with(|last| last.replace(Some(now))).map_or(16, |t| {
                now.duration_since(t).as_millis().clamp(1, 48) as i32
            });
            let next = old + (goal - old).clamp(-dt, dt);
            STEP.store(next, Relaxed);
            resize(h, false);
            if next == goal {
                KillTimer(h, 2);
                if goal <= 240 {
                    system::release();
                }
                refresh_timer(h);
            }
        }
        media::UPDATE if wp == 1 && !OPEN.load(Relaxed) => return 0,
        WM_TIMER if wp == 3 => {
            InvalidateRect(h, null_mut(), 0);
        }
        WM_TIMER | media::UPDATE => {
            if msg == media::UPDATE {
                refresh_timer(h);
            }
            if msg == WM_TIMER {
                SetTimer(h, 1, 60000, None);
            }
            InvalidateRect(h, null_mut(), 0);
        }
        WM_LBUTTONDOWN => {
            let x = lp as i16 as i32;
            let y = (lp >> 16) as i16 as i32;
            if STEP.load(Relaxed) == 440 && PANEL.load(Relaxed) {
                if let Some(control) = controls::target(x, y) {
                    if matches!(control, Control::Level(_)) {
                        DRAG.store(true, Relaxed);
                        SetCapture(h);
                    }
                    system::act(h, control);
                    InvalidateRect(h, null_mut(), 0);
                    return 0;
                }
            }
            if STEP.load(Relaxed) >= 240 && (318..=362).contains(&x) && (103..=147).contains(&y) {
                animate(h, true, !PANEL.load(Relaxed));
                return 0;
            }
            let mut pt = POINT { x, y };
            ClientToScreen(h, &mut pt);
            if DragDetect(h, pt) != 0 {
                SendMessageW(h, WM_NCLBUTTONDOWN, HTCAPTION as usize, 0);
            } else {
                if y >= 156 && STEP.load(Relaxed) > 240 {
                    return 0;
                }
                match hit(STEP.load(Relaxed) >= 240, x, y) {
                    Action::Toggle => {
                        animate(h, !OPEN.load(Relaxed), false);
                    }

                    a => {
                        if let Some(bus) = BUS.get() {
                            let _ = bus.send(media::Event::Control(a));
                        }
                    }
                }
            }
        }
        WM_RBUTTONUP => {
            let menu = CreatePopupMenu();
            AppendMenuW(
                menu,
                MF_STRING | if PANEL.load(Relaxed) { MF_CHECKED } else { 0 },
                7,
                w!("Control Center"),
            );
            AppendMenuW(
                menu,
                MF_STRING | if desktop::enabled() { MF_CHECKED } else { 0 },
                8,
                w!("Quick Dock"),
            );
            AppendMenuW(
                menu,
                MF_STRING | if !QUIET.load(Relaxed) { MF_CHECKED } else { 0 },
                9,
                w!("Volume and power alerts"),
            );
            AppendMenuW(menu, MF_STRING, 1, w!("Recenter"));
            AppendMenuW(
                menu,
                MF_STRING | if update::startup() { MF_CHECKED } else { 0 },
                3,
                w!("Start with Windows"),
            );
            AppendMenuW(menu, MF_SEPARATOR, 0, null_mut());
            AppendMenuW(
                menu,
                MF_STRING | if update::enabled() { MF_CHECKED } else { 0 },
                4,
                w!("Automatic updates"),
            );
            AppendMenuW(menu, MF_STRING, 5, w!("Check for updates…"));
            AppendMenuW(menu, MF_SEPARATOR, 0, null_mut());
            let version: Vec<u16> = concat!("Simo Island   ·   ", env!("CARGO_PKG_VERSION"))
                .encode_utf16()
                .chain([0])
                .collect();
            AppendMenuW(menu, MF_STRING | MF_GRAYED, 6, version.as_ptr());
            AppendMenuW(menu, MF_STRING, 2, w!("Exit"));
            let mut p = zeroed();
            GetCursorPos(&mut p);
            SetForegroundWindow(h);
            let cmd = TrackPopupMenu(
                menu,
                TPM_RETURNCMD | TPM_RIGHTBUTTON,
                p.x,
                p.y,
                0,
                h,
                null_mut(),
            );
            DestroyMenu(menu);
            if cmd == 8 {
                SendMessageW(h, WM_COMMAND, 8, 0);
            } else if cmd == 9 {
                let on = QUIET.fetch_xor(true, Relaxed);
                desktop::save("quiet", !on);
                if on {
                    system::listen(h)
                } else {
                    system::stop();
                }
            } else if cmd == 7 {
                animate(h, true, !PANEL.load(Relaxed));
            } else if cmd == 3 {
                update::toggle_startup()
            } else if cmd == 4 {
                update::toggle()
            } else if cmd == 5 {
                update::request(h, true)
            } else if cmd == 1 {
                desktop::remember(None);
                resize(h, true)
            } else if cmd == 2 {
                DestroyWindow(h);
            }
        }
        WM_DESTROY => {
            system::stop();
            for id in 1..=7 {
                KillTimer(h, id);
            }
            PostQuitMessage(0);
        }
        _ => return DefWindowProcW(h, msg, wp, lp),
    }
    0
}
const WM_APP_CENTER: u32 = WM_APP + 2;
pub(crate) unsafe fn label(dc: HDC, s: &str, x: i32, y: i32, width: i32, size: i32, color: u32) {
    let icon = s.starts_with(|ch: char| ('\u{e000}'..='\u{f8ff}').contains(&ch));
    let font = CreateFontW(
        -size,
        0,
        0,
        0,
        if icon {
            400
        } else if size >= 15 {
            700
        } else {
            600
        },
        0,
        0,
        0,
        1,
        0,
        0,
        4,
        0,
        if icon {
            w!("Segoe MDL2 Assets")
        } else {
            w!("Segoe UI")
        },
    );
    let old = SelectObject(dc, font);
    SetTextColor(dc, color);
    let mut rect = RECT {
        left: x,
        top: y - 16,
        right: x + width,
        bottom: y + 16,
    };
    let mut buf: Vec<u16> = s.encode_utf16().collect();
    if x == 88 && size == 15 {
        rect.top = y - 20;
        rect.bottom = y + 20;
        DrawTextW(
            dc,
            buf.as_mut_ptr(),
            buf.len() as i32,
            &mut rect,
            DT_WORDBREAK | DT_END_ELLIPSIS | DT_NOPREFIX | DT_EDITCONTROL,
        );
        SelectObject(dc, old);
        DeleteObject(font);
        return;
    }
    DrawTextW(
        dc,
        buf.as_mut_ptr(),
        buf.len() as i32,
        &mut rect,
        DT_VCENTER
            | DT_SINGLELINE
            | DT_END_ELLIPSIS
            | DT_NOPREFIX
            | if x == 88 { DT_LEFT } else { DT_CENTER },
    );
    SelectObject(dc, old);
    DeleteObject(font);
}
unsafe fn paint(h: HWND) {
    let mut ps = zeroed();
    let out = BeginPaint(h, &mut ps);
    let mut rect = zeroed();
    GetClientRect(h, &mut rect);
    let (wd, ht) = (rect.right, rect.bottom);

    if wd <= 0 || ht <= 0 || wd > 4096 || ht > 4096 {
        EndPaint(h, &ps);
        return;
    }
    let dc = CreateCompatibleDC(out);
    let mut info: BITMAPINFO = zeroed();
    info.bmiHeader = BITMAPINFOHEADER {
        biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: wd,
        biHeight: -ht,
        biPlanes: 1,
        biBitCount: 32,
        ..zeroed()
    };
    let mut bits = null_mut();
    let bmp = CreateDIBSection(out, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
    if dc.is_null() || bmp.is_null() || bits.is_null() {
        DeleteDC(dc);
        DeleteObject(bmp);
        EndPaint(h, &ps);
        return;
    }
    let prev = SelectObject(dc, bmp);
    SetBkMode(dc, TRANSPARENT as i32);
    let now = media::NOW.lock().unwrap();
    let mut time = zeroed();
    GetLocalTime(&mut time);
    let clock = format!("{:02}:{:02}", time.wHour, time.wMinute);
    let (title, subtitle, playing) = match now.as_ref() {
        Some(t) => (
            t.title.as_str(),
            if t.artist.is_empty() {
                "Windows Media"
            } else {
                t.artist.as_str()
            },
            t.playing,
        ),
        None => (clock.as_str(), "Waiting for playback", false),
    };

    let step = ((wd - 224) * 12 + 80) / 160;

    let big = ht >= 90;
    let side = 24 + step * 3;
    let left = 7 + step;
    let top = 7 + step * 2 / 3;
    let mid = top + side / 2;
    let timeline = now
        .as_ref()
        .and_then(|v| v.timeline)
        .map(|(pos, total, stamp)| {
            (
                (pos + if playing {
                    stamp.elapsed().as_secs()
                } else {
                    0
                })
                .min(total),
                total,
            )
        });
    let (volume, battery) = system::snapshot();
    let mic = MIC.load(Relaxed);
    let frame = crate::finish::Frame {
        mic,
        alert: TOAST.get().filter(|_| !mic && ht == 38),
        volume,
        width: wd,
        height: ht,
        step,
        art: now.as_ref().and_then(|v| v.cover.as_deref()),
        playing,
        active: now.is_some(),
        progress: timeline.map(|(pos, total)| pos as f32 / total as f32),
    };
    let count = (wd * ht) as usize;
    frame.draw(std::slice::from_raw_parts_mut(bits as *mut u32, count));
    if let Some((level, flag)) = TOAST.get().filter(|_| !mic && ht == 38) {
        let icon = match (level, flag) {
            (-1, true) => "\u{e945}",
            (-1, false) => "\u{e83f}",
            (_, true) => "\u{e74f}",
            _ => "\u{e995}",
        };
        let text = if level < 0 {
            system::battery()
        } else if flag {
            "Muted".to_string()
        } else {
            format!("Volume   {level}%")
        };
        label(
            dc,
            icon,
            5,
            19,
            32,
            16,
            if level < 0 && flag { 0xa1ef78 } else { PAPER },
        );
        label(dc, &text, 37, 19, 177, 14, PAPER);
    } else if !big {
        label(
            dc,
            if mic { "Mic in use" } else { title },
            left + side + 5,
            mid,
            wd - left - side - 46,
            14,
            PAPER,
        );
    } else {
        let long = title.chars().count() > 27;
        label(
            dc,
            title,
            88,
            mid - 10,
            wd - 142,
            if long { 15 } else { 17 },
            PAPER,
        );
        label(
            dc,
            if mic { "Mic in use" } else { subtitle },
            88,
            mid + if long { 20 } else { 11 },
            wd - 142,
            14,
            if mic { 0x66aaff } else { MUTED },
        );
        if let Some((pos, total)) = timeline {
            let time = |t: u64| format!("{}:{:02}", t / 60, t % 60);
            label(dc, &time(pos), 11, 91, 48, 12, MUTED);
            label(dc, &time(total), wd - 59, 91, 48, 12, MUTED);
        }
    }
    if ht > 160 {
        label(dc, "Control Center", 13, 177, 125, 15, PAPER);
        label(dc, &battery, 207, 177, 160, 13, MUTED);
        for (x, glyph, text) in [
            (72, "\u{e701}", "Wi-Fi"),
            (192, "\u{e702}", "Bluetooth"),
            (312, "\u{e706}", "Display"),
        ] {
            label(dc, glyph, x - 22, 216, 44, 18, 0xadd0ff);
            label(dc, text, x - 54, 239, 108, 13, PAPER);
        }
        let icon = match volume {
            None => "\u{e767}",
            Some((_, true)) => "\u{e74f}",
            _ => "\u{e995}",
        };
        label(dc, icon, 16, 285, 42, 17, PAPER);
        let value = match volume {
            None => "N/A".into(),
            Some((_, true)) => "Muted".into(),
            Some((level, false)) => format!("{level}%"),
        };
        label(dc, &value, 310, 285, 58, 13, PAPER);
    }
    GdiFlush();
    frame.composite(std::slice::from_raw_parts_mut(bits as *mut u32, count));
    drop(now);
    let blend = BLENDFUNCTION {
        BlendOp: 0,
        BlendFlags: 0,
        SourceConstantAlpha: 255,
        AlphaFormat: 1,
    };
    let size = SIZE { cx: wd, cy: ht };
    let origin = POINT { x: 0, y: 0 };
    UpdateLayeredWindow(
        h,
        null_mut(),
        null_mut(),
        &size,
        dc,
        &origin,
        0,
        &blend,
        ULW_ALPHA,
    );
    SelectObject(dc, prev);
    DeleteObject(bmp);
    DeleteDC(dc);
    EndPaint(h, &ps);
}

unsafe fn refresh_timer(h: HWND) {
    let ticking = !desktop::hidden()
        && OPEN.load(Relaxed)
        && media::NOW
            .lock()
            .unwrap()
            .as_ref()
            .is_some_and(|t| t.playing && t.timeline.is_some());
    if ticking {
        SetTimer(h, 3, 1000, None);
    } else {
        KillTimer(h, 3);
    }
}
