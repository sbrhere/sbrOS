use crate::{hit, media, Action};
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
static OPEN: AtomicBool = AtomicBool::new(false);
static BUS: OnceLock<Sender<media::Event>> = OnceLock::new();
const INK: u32 = 0x151210;
const PAPER: u32 = 0xeef5fa;
const ACCENT: u32 = 0x8abcf6;
const MUTED: u32 = 0xaaa29f;

pub fn run() {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_SYSTEM_AWARE);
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
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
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
        resize(h, true);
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
    let (width, height) = if OPEN.load(Relaxed) {
        (338, 120)
    } else {
        (216, 36)
    };
    let mut r = zeroed();
    GetWindowRect(h, &mut r);
    let mut area: RECT = zeroed();
    SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut area as *mut _ as _, 0);
    let (x, y) = if center {
        ((area.left + area.right - width) / 2, area.top + 8)
    } else {
        (
            ((r.left + r.right - width) / 2).clamp(area.left, (area.right - width).max(area.left)),
            r.top.clamp(area.top, (area.bottom - height).max(area.top)),
        )
    };
    SetWindowPos(
        h,
        HWND_TOPMOST,
        x,
        y,
        width,
        height,
        SWP_SHOWWINDOW | SWP_NOACTIVATE,
    );
    let region = CreateRoundRectRgn(0, 0, width + 1, height + 1, 36, 36);
    if SetWindowRgn(h, region, 1) == 0 {
        DeleteObject(region);
    }
    InvalidateRect(h, null_mut(), 0);
}
unsafe extern "system" fn proc(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_APP_CENTER => resize(h, true),
        WM_PAINT => paint(h),
        WM_ERASEBKGND => return 1,
        WM_TIMER | media::UPDATE => {
            if msg == WM_TIMER {
                SetTimer(h, 1, 60000, None);
            }
            InvalidateRect(h, null_mut(), 0);
        }
        WM_LBUTTONDOWN => {
            let x = lp as i16 as i32;
            let y = (lp >> 16) as i16 as i32;
            let mut pt = POINT { x, y };
            ClientToScreen(h, &mut pt);
            if DragDetect(h, pt) != 0 {
                SendMessageW(h, WM_NCLBUTTONDOWN, HTCAPTION as usize, 0);
            } else {
                match hit(OPEN.load(Relaxed), x, y) {
                    Action::Toggle => {
                        OPEN.fetch_xor(true, Relaxed);
                        resize(h, false);
                    }
                    Action::Exit => {
                        DestroyWindow(h);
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
            AppendMenuW(menu, MF_STRING, 1, w!("Recenter"));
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
            if cmd == 1 {
                resize(h, true)
            } else if cmd == 2 {
                DestroyWindow(h);
            }
        }
        WM_DESTROY => {
            KillTimer(h, 1);
            PostQuitMessage(0);
        }
        _ => return DefWindowProcW(h, msg, wp, lp),
    }
    0
}
const WM_APP_CENTER: u32 = WM_APP + 2;
unsafe fn label(dc: HDC, s: &str, x: i32, y: i32, width: i32, size: i32, color: u32) {
    let font = CreateFontW(
        -size,
        0,
        0,
        0,
        if size >= 15 { 600 } else { 400 },
        0,
        0,
        0,
        1,
        0,
        0,
        5,
        0,
        w!("Segoe UI"),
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
    DrawTextW(
        dc,
        buf.as_mut_ptr(),
        buf.len() as i32,
        &mut rect,
        DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX | DT_CENTER,
    );
    SelectObject(dc, old);
    DeleteObject(font);
}
unsafe fn pill(dc: HDC, x: i32, y: i32, width: i32, height: i32, color: u32) {
    SetDCBrushColor(dc, color);
    RoundRect(dc, x, y, x + width, y + height, height, height);
}
unsafe fn paint(h: HWND) {
    let mut ps = zeroed();
    let out = BeginPaint(h, &mut ps);
    let mut rect = zeroed();
    GetClientRect(h, &mut rect);
    let (wd, ht) = (rect.right, rect.bottom);
    let dc = CreateCompatibleDC(out);
    let bmp = CreateCompatibleBitmap(out, wd, ht);
    let prev = SelectObject(dc, bmp);
    SelectObject(dc, GetStockObject(NULL_PEN));
    SelectObject(dc, GetStockObject(DC_BRUSH));
    SetBkMode(dc, TRANSPARENT as i32);
    SetDCBrushColor(dc, INK);
    Rectangle(dc, 0, 0, wd + 1, ht + 1);
    let open = OPEN.load(Relaxed);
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
    for (i, n) in [7, 16, 11, 19, 8].iter().enumerate() {
        let height = if playing { *n } else { [4, 8, 12, 8, 4][i] };
        pill(
            dc,
            14 + i as i32 * 5,
            if open { 30 } else { 18 } - height / 2,
            3,
            height,
            ACCENT,
        );
    }
    if open {
        label(dc, title, 46, 22, 246, 17, PAPER);
        label(dc, subtitle, 46, 45, 246, 13, MUTED);
        label(dc, "×", 295, 21, 34, 20, MUTED);
        let color = if now.is_some() { ACCENT } else { 0x453e3a };
        pill(dc, 148, 67, 43, 43, color);
        for (x, dir) in [(111, -1), (227, 1)] {
            SetDCBrushColor(dc, if now.is_some() { PAPER } else { MUTED });
            let points = [
                POINT {
                    x: x + dir * 6,
                    y: 88,
                },
                POINT {
                    x: x - dir * 5,
                    y: 81,
                },
                POINT {
                    x: x - dir * 5,
                    y: 95,
                },
            ];
            Polygon(dc, points.as_ptr(), 3);
            Rectangle(dc, x + dir * 7 - 1, 81, x + dir * 7 + 2, 96);
        }
        SetDCBrushColor(dc, INK);
        if playing {
            Rectangle(dc, 163, 81, 168, 97);
            Rectangle(dc, 171, 81, 176, 97);
        } else {
            Polygon(
                dc,
                [
                    POINT { x: 165, y: 80 },
                    POINT { x: 165, y: 96 },
                    POINT { x: 178, y: 88 },
                ]
                .as_ptr(),
                3,
            );
        }
    } else {
        label(dc, title, 43, 18, 144, 14, PAPER);
        pill(dc, 194, 15, 6, 6, if playing { ACCENT } else { MUTED });
    }
    drop(now);
    BitBlt(out, 0, 0, wd, ht, dc, 0, 0, SRCCOPY);
    SelectObject(dc, prev);
    DeleteObject(bmp);
    DeleteDC(dc);
    EndPaint(h, &ps);
}
