// All HWND and animation state lives on the thread that owns the message queue.
use crate::layout::*;
use std::{
    cell::Cell,
    mem::{size_of, zeroed},
    ptr::{null, null_mut},
};
use windows_sys::{
    w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{LibraryLoader::GetModuleHandleW, Power::*, SystemInformation::*},
        UI::{HiDpi::*, Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
    },
};
thread_local! {
static WINDOWS:Cell<[HWND;3]>=const{Cell::new([null_mut();3])};
static SCALE:Cell<i32>=const{Cell::new(96)};
static HOVER:Cell<[i32;3]>=const{Cell::new([-1;3])};
static GROW:Cell<[i32;7]>=const{Cell::new([0;7])};
static GLASS:Cell<bool>=const{Cell::new(true)};
static PIN:Cell<bool>=const{Cell::new(true)};
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
fn px(n: i32) -> i32 {
    (n * SCALE.get() + 48) / 96
}
fn logical(n: i32) -> i32 {
    (n * 96 + SCALE.get() / 2) / SCALE.get()
}
fn rgb(c: u32) -> u32 {
    (c & 255) << 16 | c & 0xff00 | c >> 16
}
const BG: u32 = 0x141417;
const WHITE: u32 = 0xf5f3ef;
const DIM: u32 = 0xb7b4b2;
const GOLD: u32 = 0xf3bd92;
const ICONS: [&str; 7] = [
    "\u{e8b7}", "\u{e774}", "\u{e70f}", "\u{e8ef}", "\u{e756}", "\u{e713}", "\u{e9e9}",
];
const COLORS: [u32; 7] = [
    0xffce82, 0x92dacc, 0xf1e6cb, 0xe99c82, 0xbab6ea, 0xd2d3da, GOLD,
];
const TICON: [&str; 6] = [
    "\u{e701}", "\u{e702}", "\u{e7f4}", "\u{e767}", "\u{e790}", "\u{e9d9}",
];
const MEDIA: [&str; 5] = ["\u{e993}", "\u{e892}", "\u{e768}", "\u{e893}", "\u{e995}"];
const KEYS: [u16; 5] = [
    VK_VOLUME_DOWN,
    VK_MEDIA_PREV_TRACK,
    VK_MEDIA_PLAY_PAUSE,
    VK_MEDIA_NEXT_TRACK,
    VK_VOLUME_UP,
];
struct Canvas(HDC);
impl Canvas {
    unsafe fn block(&self, Area(x, y, w, h): Area, r: i32, c: u32) {
        let brush = CreateSolidBrush(rgb(c));
        let old = SelectObject(self.0, brush);
        RoundRect(self.0, x * 2, y * 2, (x + w) * 2, (y + h) * 2, 4 * r, 4 * r);
        SelectObject(self.0, old);
        DeleteObject(brush);
    }
    unsafe fn label(&self, Area(x, y, w, h): Area, s: &str, size: i32, c: u32, weight: i32) {
        let face = if s.starts_with(|v: char| v as u32 >= 0xe000) {
            w!("Segoe MDL2 Assets")
        } else {
            w!("Segoe UI")
        };
        let f = CreateFontW(
            -size * 2,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            DEFAULT_CHARSET as _,
            0,
            0,
            ANTIALIASED_QUALITY as _,
            0,
            face,
        );
        let old = SelectObject(self.0, f);
        SetTextColor(self.0, rgb(c));
        let mut a = RECT {
            left: x * 2,
            top: y * 2,
            right: (x + w) * 2,
            bottom: (y + h) * 2,
        };
        DrawTextW(
            self.0,
            wide(s).as_ptr(),
            -1,
            &mut a,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
        );
        SelectObject(self.0, old);
        DeleteObject(f);
    }
    unsafe fn draw(&self, k: usize, w: i32, h: i32) {
        let boxes = areas(k, w);
        let over = HOVER.get()[k];
        self.block(Area(-1, -1, w + 3, h + 3), 0, 0x494547);
        self.block(Area(1, 1, w - 1, h - 1), if k == BAR { 0 } else { 18 }, BG);
        for (i, &a) in boxes.iter().enumerate() {
            if over == i as i32 {
                self.block(a, 10, 0x39373a)
            }
        }
        match k {
            BAR => {
                for (i, s) in ["windOS", "Files", "Settings", "Controls"]
                    .iter()
                    .enumerate()
                {
                    self.label(boxes[i], s, 13, if i == 0 { GOLD } else { WHITE }, 600)
                }
                self.label(Area(w - 117, 2, 26, 28), ICONS[6], 14, GOLD, 400);
                if w >= 1040 {
                    if let Some(app) = APPS.get(HOVER.get()[DOCK] as usize) {
                        self.label(Area(240, 2, 130, 28), app, 12, GOLD, 500);
                    }
                }
                if w >= 700 {
                    let t = now();
                    let weekday =
                        ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"][t.wDayOfWeek as usize];
                    let m = [
                        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct",
                        "Nov", "Dec",
                    ][t.wMonth as usize - 1];
                    self.label(
                        Area(w / 2 - 110, 0, 220, 32),
                        &format!(
                            "{}  {} {}     {:02}:{:02}",
                            weekday, t.wDay, m, t.wHour, t.wMinute
                        ),
                        13,
                        WHITE,
                        600,
                    );
                    let mut p: SYSTEM_POWER_STATUS = zeroed();
                    if GetSystemPowerStatus(&mut p) != 0 && p.BatteryLifePercent <= 100 {
                        self.label(
                            Area(w - 197, 2, 70, 28),
                            &format!(
                                "{}%{}",
                                p.BatteryLifePercent,
                                if p.ACLineStatus == 1 { "  +" } else { "" }
                            ),
                            12,
                            DIM,
                            600,
                        )
                    }
                }
            }
            DOCK => {
                let growth = GROW.get();
                for (i, a) in boxes.iter().enumerate() {
                    let g = growth[i];
                    let tile = Area(a.0 + 6 - g / 2, 12 - g, 40 + g, 40 + g);
                    self.block(tile, 12, if i == 6 { GOLD } else { 0x2b2a2f });
                    self.label(
                        tile,
                        ICONS[i],
                        22 + g / 2,
                        if i == 6 { BG } else { COLORS[i] },
                        400,
                    );
                }
                self.block(Area(277, 16, 1, 30), 0, 0x504d50);
            }
            _ => {
                self.label(Area(12, 6, 130, 36), "Control Center", 17, WHITE, 600);
                self.label(boxes[13], "\u{e711}", 12, DIM, 400);
                for (i, &name) in TILES.iter().enumerate() {
                    let a = boxes[i];
                    if i as i32 != over {
                        self.block(a, 11, 0x242427)
                    }
                    self.label(Area(a.0 + 5, a.1, 31, 40), TICON[i], 16, GOLD, 400);
                    self.label(Area(a.0 + 34, a.1, 106, 40), name, 13, WHITE, 500);
                }
                for (i, &icon) in MEDIA.iter().enumerate() {
                    let a = boxes[i + 6];
                    if i == 2 {
                        self.block(a, 17, GOLD)
                    }
                    self.label(a, icon, 17, if i == 2 { BG } else { WHITE }, 400)
                }
                self.label(
                    boxes[11],
                    if GLASS.get() {
                        "Tint   ·   Glass"
                    } else {
                        "Tint   ·   Solid"
                    },
                    13,
                    GOLD,
                    600,
                );
                self.label(boxes[12], "Quit windOS", 13, DIM, 500);
            }
        }
    }
}
unsafe fn paint(hwnd: HWND, k: usize) {
    let mut ps = zeroed();
    let dc = BeginPaint(hwnd, &mut ps);
    let mut rc = zeroed();
    GetClientRect(hwnd, &mut rc);
    let (w, h) = (logical(rc.right), logical(rc.bottom));
    if w > 0 && h > 0 {
        let buf = CreateCompatibleDC(dc);
        let bmp = CreateCompatibleBitmap(dc, w * 2, h * 2);
        if !buf.is_null() && !bmp.is_null() {
            let old = SelectObject(buf, bmp);
            SelectObject(buf, GetStockObject(NULL_PEN));
            SetBkMode(buf, TRANSPARENT as _);
            Canvas(buf).draw(k, w, h);
            SetStretchBltMode(dc, HALFTONE);
            SetBrushOrgEx(dc, 0, 0, null_mut());
            StretchBlt(
                dc,
                0,
                0,
                rc.right,
                rc.bottom,
                buf,
                0,
                0,
                w * 2,
                h * 2,
                SRCCOPY,
            );
            SelectObject(buf, old);
        }
        DeleteObject(bmp);
        DeleteDC(buf);
    }
    EndPaint(hwnd, &ps);
}
const APPBAR: u32 = WM_APP + 7;
thread_local! {
 static BUSY:Cell<bool>=const{Cell::new(false)};
 static REGISTERED:Cell<bool>=const{Cell::new(false)};
 static TASKBAR:Cell<u32>=const{Cell::new(u32::MAX)};
}
unsafe fn appbar(msg: u32) -> RECT {
    let mut d: APPBARDATA = zeroed();
    d.cbSize = size_of::<APPBARDATA>() as u32;
    d.hWnd = WINDOWS.get()[BAR];
    d.uCallbackMessage = APPBAR;
    d.uEdge = ABE_TOP;
    d.rc.right = GetSystemMetrics(SM_CXSCREEN);
    d.rc.bottom = px(32);
    if msg == ABM_SETPOS {
        SHAppBarMessage(ABM_QUERYPOS, &mut d);
        d.rc.bottom = d.rc.top + px(32);
    }
    let ok = SHAppBarMessage(msg, &mut d);
    if msg == ABM_NEW {
        REGISTERED.set(ok != 0)
    }
    if msg == ABM_REMOVE {
        REGISTERED.set(false)
    }
    d.rc
}
unsafe fn arrange() {
    if BUSY.replace(true) {
        return;
    }
    let ws = WINDOWS.get();
    if REGISTERED.get() {
        let r = appbar(ABM_SETPOS);
        SetWindowPos(
            ws[BAR],
            HWND_TOPMOST,
            r.left,
            r.top,
            r.right - r.left,
            px(32),
            SWP_NOACTIVATE,
        );
    }
    let mut work: RECT = zeroed();
    SystemParametersInfoW(SPI_GETWORKAREA, 0, (&mut work as *mut RECT).cast(), 0);
    for (k, x, y, w, h) in [
        (
            DOCK,
            (work.right + work.left - px(WIDTH)) / 2,
            work.bottom - px(72),
            WIDTH,
            62,
        ),
        (PANEL, work.right - px(338), work.top + px(10), 326, HEIGHT),
    ] {
        let hwnd = ws[k];
        let top = if k == DOCK && !PIN.get() {
            HWND_NOTOPMOST
        } else {
            HWND_TOPMOST
        };
        SetWindowPos(hwnd, top, x, y, px(w), px(h), SWP_NOACTIVATE);
        let reg = CreateRoundRectRgn(0, 0, px(w) + 1, px(h) + 1, px(36), px(36));
        if SetWindowRgn(hwnd, reg, 1) == 0 {
            DeleteObject(reg);
        }
    }
    BUSY.set(false);
}
unsafe fn tint() {
    for (i, h) in WINDOWS.get().into_iter().enumerate() {
        SetLayeredWindowAttributes(
            h,
            0,
            if GLASS.get() { [232, 226, 240][i] } else { 255 },
            LWA_ALPHA,
        );
        InvalidateRect(h, null(), 0);
    }
}
unsafe fn toggle(h: HWND) {
    ShowWindow(
        h,
        if IsWindowVisible(h) != 0 {
            SW_HIDE
        } else {
            SW_SHOWNOACTIVATE
        },
    );
}
unsafe fn open(target: &str) {
    let ws = WINDOWS.get();
    ShowWindow(ws[PANEL], SW_HIDE);
    if ShellExecuteW(
        ws[BAR],
        null(),
        wide(target).as_ptr(),
        null(),
        null(),
        SW_SHOWNORMAL,
    ) as isize
        <= 32
    {
        MessageBoxW(
            ws[BAR],
            wide(&format!("Windows couldn't open {target}.")).as_ptr(),
            w!("windOS"),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}
unsafe fn launch(i: usize) {
    let root = std::env::var("SystemRoot").unwrap_or_else(|_| String::from(r"C:\Windows"));
    match i {
        0 => open(&format!(r"{root}\explorer.exe")),
        1 => open("https://www.google.com/"),
        2..=4 => open(&format!(
            r"{root}\System32\{}",
            ["notepad.exe", "calc.exe", "cmd.exe"][i - 2]
        )),
        5 => open("ms-settings:"),
        _ => toggle(WINDOWS.get()[PANEL]),
    }
}
unsafe fn menu(hwnd: HWND) {
    let m = CreatePopupMenu();
    let ws = WINDOWS.get();
    for (id, label, on) in [
        (1, "Control Center", IsWindowVisible(ws[PANEL]) != 0),
        (2, "Show Dock", IsWindowVisible(ws[DOCK]) != 0),
        (3, "Keep Dock on top", PIN.get()),
        (4, "Translucent tint", GLASS.get()),
        (5, "Project on GitHub", false),
        (6, "Quit windOS", false),
    ] {
        if id == 5 {
            AppendMenuW(m, MF_SEPARATOR, 0, null());
        }
        AppendMenuW(
            m,
            if on { MF_CHECKED } else { MF_STRING },
            id,
            wide(label).as_ptr(),
        );
    }
    let mut p = zeroed();
    GetCursorPos(&mut p);
    SetForegroundWindow(hwnd);
    let cmd = TrackPopupMenu(
        m,
        TPM_RETURNCMD | TPM_RIGHTBUTTON,
        p.x,
        p.y,
        0,
        hwnd,
        null(),
    );
    DestroyMenu(m);
    match cmd {
        1 => toggle(ws[PANEL]),
        2 => toggle(ws[DOCK]),
        3 => {
            PIN.set(!PIN.get());
            save();
            arrange()
        }
        4 => {
            GLASS.set(!GLASS.get());
            save();
            tint()
        }
        5 => open("https://github.com/sbrhere/windOS"),
        6 => {
            PostQuitMessage(0);
        }
        _ => (),
    }
}
unsafe fn click(hwnd: HWND, k: usize, i: usize) {
    match k {
        BAR => match i {
            0 => menu(hwnd),
            1 => launch(0),
            2 => launch(5),
            _ => launch(6),
        },
        DOCK => launch(i),
        _ => match i {
            0..=4 => open(
                [
                    "ms-settings:network",
                    "ms-settings:bluetooth",
                    "ms-settings:display",
                    "ms-settings:sound",
                    "ms-settings:personalization",
                ][i],
            ),
            5 => open(&format!(
                r"{}\System32\taskmgr.exe",
                std::env::var("SystemRoot").unwrap_or_default()
            )),
            6..=10 => {
                let vk = KEYS[i - 6] as u8;
                keybd_event(vk, 0, KEYEVENTF_EXTENDEDKEY, 0);
                keybd_event(vk, 0, KEYEVENTF_EXTENDEDKEY | KEYEVENTF_KEYUP, 0);
            }
            11 => {
                GLASS.set(!GLASS.get());
                save();
                tint()
            }
            12 => PostQuitMessage(0),
            _ => toggle(hwnd),
        },
    }
}
unsafe fn hover(hwnd: HWND, k: usize, i: i32) {
    let mut h = HOVER.get();
    if h[k] == i {
        return;
    }
    h[k] = i;
    HOVER.set(h);
    if k == DOCK {
        SetTimer(hwnd, 2, 16, None);
        InvalidateRect(WINDOWS.get()[BAR], null(), 0);
    }
    InvalidateRect(hwnd, null(), 0);
}
unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let ws = WINDOWS.get();
    let Some(k) = ws.iter().position(|h| *h == hwnd) else {
        return DefWindowProcW(hwnd, msg, wp, lp);
    };
    match msg {
        WM_ERASEBKGND => return 1,
        WM_PAINT => paint(hwnd, k),
        WM_RBUTTONUP => menu(hwnd),
        WM_MOUSEMOVE | WM_LBUTTONUP => {
            let mut r = zeroed();
            GetClientRect(hwnd, &mut r);
            let i = hit(
                k,
                logical(r.right),
                logical(lp as i16 as i32),
                logical((lp >> 16) as i16 as i32),
            );
            if msg == WM_MOUSEMOVE {
                let mut track = TRACKMOUSEEVENT {
                    cbSize: size_of::<TRACKMOUSEEVENT>() as _,
                    hwndTrack: hwnd,
                    dwFlags: TME_LEAVE,
                    dwHoverTime: 0,
                };
                TrackMouseEvent(&mut track);
                hover(hwnd, k, i)
            } else if i >= 0 {
                click(hwnd, k, i as usize)
            }
        }
        0x02a3 => hover(hwnd, k, -1), // WM_MOUSELEAVE
        WM_TIMER if wp == 2 => {
            let mut next = GROW.get();
            for (i, n) in next.iter_mut().enumerate() {
                *n = animate(*n, HOVER.get()[DOCK] == i as i32);
            }
            if next == GROW.get() {
                KillTimer(hwnd, 2);
            } else {
                GROW.set(next);
                InvalidateRect(hwnd, null(), 0);
            }
        }
        WM_TIMER if wp == 1 => {
            InvalidateRect(hwnd, null(), 0);
            SetTimer(hwnd, 1, 60000, None);
        }
        WM_TIMECHANGE if k == BAR => {
            InvalidateRect(hwnd, null(), 0);
            SetTimer(hwnd, 1, 1000 * (60 - now().wSecond as u32), None);
        }
        WM_HOTKEY => toggle(ws[DOCK]),
        WM_CLOSE => PostQuitMessage(0),
        WM_DISPLAYCHANGE | WM_DPICHANGED | WM_SETTINGCHANGE if k == BAR && !BUSY.get() => {
            SCALE.set(GetDpiForSystem() as i32);
            arrange()
        }
        APPBAR if wp == ABN_POSCHANGED as usize && !BUSY.get() => arrange(),
        APPBAR if wp == ABN_FULLSCREENAPP as usize => {
            if lp != 0 {
                ShowWindow(ws[PANEL], SW_HIDE);
            }
            for (j, h) in ws[..2].iter().enumerate() {
                SetWindowPos(
                    *h,
                    if lp != 0 || j == DOCK && !PIN.get() {
                        HWND_NOTOPMOST
                    } else {
                        HWND_TOPMOST
                    },
                    0,
                    0,
                    0,
                    0,
                    SWP_NOACTIVATE | SWP_NOSIZE | SWP_NOMOVE,
                );
            }
        }
        _ if msg == TASKBAR.get() && k == BAR => {
            appbar(ABM_NEW);
            arrange()
        }
        _ => return DefWindowProcW(hwnd, msg, wp, lp),
    }
    0
}
pub unsafe fn run() {
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    SCALE.set(GetDpiForSystem() as i32);
    let class = w!("windOS.Desktop.1");
    if !FindWindowW(class, w!("windOS")).is_null() {
        return;
    }
    let instance = GetModuleHandleW(null());
    let mut wc: WNDCLASSW = zeroed();
    wc.hInstance = instance;
    wc.lpszClassName = class;
    wc.lpfnWndProc = Some(proc);
    wc.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
    if RegisterClassW(&wc) == 0 {
        return;
    }
    let mut ws = [null_mut(); 3];
    for (i, title) in ["windOS", "windOS Dock", "windOS Controls"]
        .iter()
        .enumerate()
    {
        ws[i] = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_LAYERED,
            class,
            wide(title).as_ptr(),
            WS_POPUP,
            0,
            0,
            1,
            1,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if ws[i].is_null() {
            MessageBoxW(
                null_mut(),
                w!("Window creation failed."),
                class,
                MB_ICONERROR,
            );
            return;
        }
    }
    if let Some(path) = prefs() {
        if let Ok(b) = std::fs::read(path) {
            if let [g, p] = b.as_slice() {
                GLASS.set(*g != 0);
                PIN.set(*p != 0);
            }
        }
    }
    WINDOWS.set(ws);
    TASKBAR.set(RegisterWindowMessageW(w!("TaskbarCreated")));
    appbar(ABM_NEW);
    if !REGISTERED.get() {
        MessageBoxW(
            null_mut(),
            w!("Unable to reserve the desktop bar."),
            class,
            MB_ICONERROR,
        );
        return;
    }
    arrange();
    tint();
    for h in &ws[..2] {
        ShowWindow(*h, SW_SHOWNOACTIVATE);
    }
    SetTimer(ws[BAR], 1, 1000 * (60 - now().wSecond as u32), None);
    RegisterHotKey(ws[BAR], 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, 0x57);
    let mut msg = zeroed();
    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
    UnregisterHotKey(ws[BAR], 1);
    BUSY.set(true);
    appbar(ABM_REMOVE);
    for h in ws {
        DestroyWindow(h);
    }
}
unsafe fn now() -> SYSTEMTIME {
    let mut s = zeroed();
    GetLocalTime(&mut s);
    s
}

fn prefs() -> Option<std::path::PathBuf> {
    Some(
        std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
            .join("windOS")
            .join("desktop.prefs"),
    )
}
fn save() {
    if let Some(path) = prefs() {
        if std::fs::create_dir_all(path.parent().unwrap()).is_ok() {
            let _ = std::fs::write(path, [GLASS.get() as u8, PIN.get() as u8]);
        }
    }
}
