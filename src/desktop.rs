use crate::island::label;
use std::{
    cell::Cell,
    mem::{size_of, zeroed},
    ptr::null_mut,
};
use windows_sys::{
    w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{LibraryLoader::GetModuleHandleW, SystemInformation::GetSystemDirectoryW},
        UI::{Input::KeyboardAndMouse::*, Shell::ShellExecuteW, WindowsAndMessaging::*},
    },
};
thread_local! {
 static DOCK:Cell<HWND>=const{Cell::new(null_mut())};
 static HIDDEN:Cell<bool>=const{Cell::new(false)};
 static HOVER:Cell<i32>=const{Cell::new(-1)};
 static GROW:Cell<[i32;6]>=const{Cell::new([0;6])};
}
pub fn hidden() -> bool {
    HIDDEN.get()
}
pub fn enabled() -> bool {
    !DOCK.get().is_null()
}
pub fn pref(key: &str) -> bool {
    crate::update::settings().is_some_and(|d| d.join(key).is_file())
}
pub fn save(key: &str, on: bool) {
    if let Some(dir) = crate::update::settings() {
        let p = dir.join(key);
        if on {
            let _ = std::fs::write(p, b"1");
        } else {
            let _ = std::fs::remove_file(p);
        }
    }
}
unsafe fn fullscreen(main: HWND) -> bool {
    let f = GetForegroundWindow();
    if f.is_null() || f == main || f == DOCK.get() || f == GetShellWindow() || IsIconic(f) != 0 {
        return false;
    }
    let mut class = [0u16; 80];
    let n = GetClassNameW(f, class.as_mut_ptr(), 80);
    if matches!(
        String::from_utf16_lossy(&class[..n as usize]).as_str(),
        "Progman" | "WorkerW" | "Shell_TrayWnd"
    ) {
        return false;
    }
    let monitor = MonitorFromWindow(main, MONITOR_DEFAULTTOPRIMARY);
    let mut info: MONITORINFO = zeroed();
    info.cbSize = size_of::<MONITORINFO>() as _;
    let mut r = zeroed();
    let mut o = POINT { x: 0, y: 0 };
    if GetMonitorInfoW(monitor, &mut info) == 0
        || GetClientRect(f, &mut r) == 0
        || ClientToScreen(f, &mut o) == 0
    {
        return false;
    }
    let m = info.rcMonitor;
    o.x <= m.left && o.y <= m.top && o.x + r.right >= m.right && o.y + r.bottom >= m.bottom
}
pub unsafe fn sync(main: HWND) {
    let hide = fullscreen(main);
    if HIDDEN.replace(hide) == hide {
        return;
    }
    for h in [main, DOCK.get()] {
        if !h.is_null() {
            ShowWindow(h, if hide { SW_HIDE } else { SW_SHOWNOACTIVATE });
        }
    }
}
const W: i32 = 360;
const H: i32 = 96;
pub unsafe fn position() {
    let d = DOCK.get();
    if d.is_null() {
        return;
    }
    let mut r: RECT = zeroed();
    SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut r as *mut _ as _, 0);
    SetWindowPos(
        d,
        HWND_TOPMOST,
        (r.left + r.right - W) / 2,
        r.bottom - H - 8,
        W,
        H,
        SWP_NOACTIVATE | if hidden() { 0 } else { SWP_SHOWWINDOW },
    );
    InvalidateRect(d, null_mut(), 0);
}
pub unsafe fn toggle(main: HWND) {
    if enabled() {
        DestroyWindow(DOCK.replace(null_mut()));
        HOVER.set(-1);
        GROW.set([0; 6]);
        return;
    }
    let name = w!("windOS.Launcher");
    let instance = GetModuleHandleW(null_mut());
    RegisterClassW(&WNDCLASSW {
        lpfnWndProc: Some(proc),
        hInstance: instance,
        lpszClassName: name,
        hCursor: LoadCursorW(null_mut(), IDC_HAND),
        ..zeroed()
    });
    let d = CreateWindowExW(
        WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
        name,
        w!("windOS Dock"),
        WS_POPUP,
        0,
        0,
        W,
        H,
        main,
        null_mut(),
        instance,
        null_mut(),
    );
    DOCK.set(d);
    position();
}
unsafe fn open(h: HWND, id: i32) {
    let owner = GetWindow(h, GW_OWNER);
    if id == 5 {
        PostMessageW(owner, WM_COMMAND, 7, 0);
        return;
    }
    let mut path = [0u16; 512];
    let len = GetSystemDirectoryW(path.as_mut_ptr(), 512) as usize;
    if len == 0 || len >= path.len() {
        return;
    }
    let sys = String::from_utf16_lossy(&path[..len]);
    let target = match id {
        0 => "shell:MyComputerFolder".to_string(),
        1 => "shell:Downloads".into(),
        2 => format!("{sys}\\notepad.exe"),
        3 => format!("{sys}\\calc.exe"),
        4 => "ms-settings:".into(),
        _ => return,
    };
    let text: Vec<_> = target.encode_utf16().chain([0]).collect();
    if ShellExecuteW(
        h,
        w!("open"),
        text.as_ptr(),
        null_mut(),
        null_mut(),
        SW_SHOWNORMAL,
    ) as isize
        <= 32
    {
        MessageBoxW(
            h,
            w!("This shortcut is unavailable."),
            w!("windOS Dock"),
            MB_OK,
        );
    }
}
unsafe extern "system" fn proc(h: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    let x = lp as i16 as i32;
    let y = (lp >> 16) as i16 as i32;
    let index = if (12..348).contains(&x) && (28..92).contains(&y) {
        (x - 12) / 56
    } else {
        -1
    };
    match msg {
        WM_ERASEBKGND => return 1,
        WM_PAINT => paint(h),
        WM_LBUTTONUP => open(h, index),
        WM_RBUTTONUP => {
            PostMessageW(GetWindow(h, GW_OWNER), WM_COMMAND, 8, 0);
        }
        WM_MOUSEMOVE => {
            let mut track = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as _,
                dwFlags: TME_LEAVE,
                hwndTrack: h,
                dwHoverTime: 0,
            };
            TrackMouseEvent(&mut track);
            if HOVER.replace(index) != index {
                SetTimer(h, 1, 16, None);
            }
        }
        0x02a3 => {
            HOVER.set(-1);
            SetTimer(h, 1, 16, None);
        }
        WM_TIMER => {
            let old = GROW.get();
            let mut next = old;
            for (i, n) in next.iter_mut().enumerate() {
                let target = if HOVER.get() == i as i32 { 10 } else { 0 };
                *n += (target - *n).clamp(-2, 2);
            }
            GROW.set(next);
            InvalidateRect(h, null_mut(), 0);
            if old == next {
                KillTimer(h, 1);
            }
        }
        _ => return DefWindowProcW(h, msg, wp, lp),
    }
    0
}
unsafe fn paint(h: HWND) {
    let mut ps = zeroed();
    let out = BeginPaint(h, &mut ps);
    let dc = CreateCompatibleDC(out);
    let mut info: BITMAPINFO = zeroed();
    info.bmiHeader = BITMAPINFOHEADER {
        biSize: size_of::<BITMAPINFOHEADER>() as _,
        biWidth: W,
        biHeight: -H,
        biPlanes: 1,
        biBitCount: 32,
        ..zeroed()
    };
    let mut bits = null_mut();
    let bmp = CreateDIBSection(out, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
    if bits.is_null() || dc.is_null() {
        DeleteDC(dc);
        DeleteObject(bmp);
        EndPaint(h, &ps);
        return;
    }
    let prev = SelectObject(dc, bmp);
    SetBkMode(dc, TRANSPARENT as i32);
    let len = (W * H) as usize;
    let focus = HOVER.get();
    let grow = GROW.get();
    crate::finish::dock(
        std::slice::from_raw_parts_mut(bits as *mut u32, len),
        grow,
        focus,
    );
    let names = [
        "Files",
        "Downloads",
        "Notepad",
        "Calculator",
        "Settings",
        "Control Center",
    ];
    for (i, icon) in [
        "\u{e8b7}", "\u{e896}", "\u{e70f}", "\u{e8ef}", "\u{e713}", "\u{e9e9}",
    ]
    .iter()
    .enumerate()
    {
        label(
            dc,
            icon,
            12 + i as i32 * 56,
            62 - grow[i] / 2,
            56,
            21 + grow[i] / 2,
            0xfffaff,
        );
    }
    if focus >= 0 {
        label(
            dc,
            names[focus as usize],
            (focus * 56 - 20).clamp(0, 240),
            12,
            120,
            12,
            0xf5f7ff,
        );
    }
    GdiFlush();
    for p in std::slice::from_raw_parts_mut(bits as *mut u32, len) {
        if *p != 0 && *p >> 24 == 0 {
            *p |= 0xff000000;
        }
    }
    let blend = BLENDFUNCTION {
        BlendOp: 0,
        BlendFlags: 0,
        SourceConstantAlpha: 255,
        AlphaFormat: 1,
    };
    UpdateLayeredWindow(
        h,
        null_mut(),
        null_mut(),
        &SIZE { cx: W, cy: H },
        dc,
        &POINT { x: 0, y: 0 },
        0,
        &blend,
        ULW_ALPHA,
    );
    SelectObject(dc, prev);
    DeleteObject(bmp);
    DeleteDC(dc);
    EndPaint(h, &ps);
}

thread_local! {static ANCHOR:Cell<Option<(i32,i32)>>=const{Cell::new(None)};}
pub fn load_anchor() {
    let pos = crate::update::settings()
        .and_then(|dir| std::fs::read_to_string(dir.join("position")).ok())
        .and_then(|s| {
            let (x, y) = s.split_once(',')?;
            Some((
                x.parse::<i32>().ok()?.clamp(-65535, 65535),
                y.parse::<i32>().ok()?.clamp(-65535, 65535),
            ))
        });
    ANCHOR.set(pos);
}
pub fn anchor() -> Option<(i32, i32)> {
    ANCHOR.get()
}
pub fn remember(pos: Option<(i32, i32)>) {
    ANCHOR.set(pos);
    if let Some(dir) = crate::update::settings() {
        let path = dir.join("position");
        if let Some((x, y)) = pos {
            let _ = std::fs::write(path, format!("{x},{y}"));
        } else {
            let _ = std::fs::remove_file(path);
        }
    }
}
