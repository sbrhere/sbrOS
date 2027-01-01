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
static STEP: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
static OPEN: AtomicBool = AtomicBool::new(false);
static BUS: OnceLock<Sender<media::Event>> = OnceLock::new();
const INK: u32 = 0x100e0e;
const PAPER: u32 = 0xeef5fa;
const ACCENT: u32 = 0xabceff;
const MUTED: u32 = 0xb2adab;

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
    let (width, height) = crate::dimensions(STEP.load(Relaxed));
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
    let region = CreateRoundRectRgn(0, 0, width + 1, height + 1, height.min(52), height.min(52));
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
        WM_TIMER if wp == 2 => {
            let goal = if OPEN.load(Relaxed) { 12 } else { 0 };
            let old = STEP.load(Relaxed);
            let next = old + (goal - old).signum();
            STEP.store(next, Relaxed);
            resize(h, false);
            if next == goal {
                KillTimer(h, 2);
                refresh_timer(h);
            }
        }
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
            let mut pt = POINT { x, y };
            ClientToScreen(h, &mut pt);
            if DragDetect(h, pt) != 0 {
                SendMessageW(h, WM_NCLBUTTONDOWN, HTCAPTION as usize, 0);
            } else {
                match hit(OPEN.load(Relaxed), x, y) {
                    Action::Toggle => {
                        OPEN.fetch_xor(true, Relaxed);
                        SetTimer(h, 2, 15, None);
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
            for id in 1..=3 {
                KillTimer(h, id);
            }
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

    let now = media::NOW.lock().unwrap();
    // A quiet wash sampled from the cover, strongest at the left edge.
    if let Some(p) = now.as_ref().and_then(|v| v.cover.as_ref()) {
        let mut rgb = [0u32; 3];
        for pixel in p.chunks_exact(4).step_by(32) {
            for i in 0..3 {
                rgb[i] += pixel[2 - i] as u32;
            }
        }
        for x in 0..wd / 2 {
            let mut shade = INK;
            for (i, c) in rgb.iter().enumerate() {
                shade += (c * (wd - 2 * x) as u32 / (288 * wd as u32 * 6)) << (8 * i);
            }
            SetDCBrushColor(dc, shade);
            Rectangle(dc, x, 0, x + 2, ht + 1);
        }
    }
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

    let step = STEP.load(Relaxed);
    let cx = wd / 2;
    let big = ht >= 106;
    let side = 24 + step * 3;
    let left = 7 + step;
    let top = 7 + step * 2 / 3;
    let radius = side / 3;
    let clip = CreateRoundRectRgn(left, top, left + side + 1, top + side + 1, radius, radius);
    SelectClipRgn(dc, clip);
    if let Some(pixels) = now.as_ref().and_then(|v| v.cover.as_ref()) {
        let mut info: BITMAPINFO = zeroed();
        info.bmiHeader = BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: 96,
            biHeight: -96,
            biPlanes: 1,
            biBitCount: 32,
            ..zeroed()
        };
        SetStretchBltMode(dc, HALFTONE);
        SetBrushOrgEx(dc, 0, 0, null_mut());
        StretchDIBits(
            dc,
            left,
            top,
            side,
            side,
            0,
            0,
            96,
            96,
            pixels.as_ptr() as _,
            &info,
            DIB_RGB_COLORS,
            SRCCOPY,
        );
    } else {
        for j in 0..side {
            let v = (side - j) as u32;
            SetDCBrushColor(dc, 0x25151c + v * 0x010204);
            Rectangle(dc, left, top + j, left + side + 1, top + j + 2);
        }
        label(dc, "♫", left, top + side / 2, side, side / 2 + 4, PAPER);
    }
    SelectClipRgn(dc, null_mut());
    DeleteObject(clip);
    let mid = top + side / 2;
    for (i, n) in [6, 12, 19, 10, 15, 7].iter().enumerate() {
        let len = if playing { *n } else { 4 };
        pill(
            dc,
            wd - 35 - i32::from(big) * 6 + i as i32 * 4,
            mid - len / 2,
            3,
            len,
            if playing { ACCENT } else { MUTED },
        );
    }
    if !big {
        label(
            dc,
            title,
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
            if long { 15 } else { 16 },
            PAPER,
        );
        label(
            dc,
            subtitle,
            88,
            mid + if long { 20 } else { 11 },
            wd - 142,
            13,
            MUTED,
        );
        let timeline = now.as_ref().and_then(|v| v.timeline);
        if let Some((position, total, stamp)) = timeline {
            let pos = (position
                + if playing {
                    stamp.elapsed().as_secs()
                } else {
                    0
                })
            .min(total);
            let time = |t: u64| format!("{}:{:02}", t / 60, t % 60);
            label(dc, &time(pos), 11, 91, 48, 12, MUTED);
            label(dc, &time(total), wd - 59, 91, 48, 12, MUTED);
            pill(dc, 63, 89, wd - 126, 5, 0x3d3939);
            let fill = ((wd - 126) as u64 * pos / total) as i32;
            if fill > 0 {
                pill(dc, 63, 89, fill, 5, PAPER);
            }
        } else {
            pill(dc, 20, 90, wd - 40, 2, 0x302d2d);
        }
        let color = if now.is_some() { PAPER } else { 0x666263 };
        let y = 125;
        for (x, d) in [(cx - 62, -1), (cx + 62, 1)] {
            SetDCBrushColor(dc, color);
            for off in [-5, 5] {
                let a = x + off;
                Polygon(
                    dc,
                    [
                        POINT { x: a + 6 * d, y },
                        POINT {
                            x: a - 5 * d,
                            y: y - 7,
                        },
                        POINT {
                            x: a - 5 * d,
                            y: y + 7,
                        },
                    ]
                    .as_ptr(),
                    3,
                );
            }
        }
        pill(dc, cx - 21, y - 21, 43, 43, color);
        if playing {
            for x in [cx - 6, cx + 2] {
                pill(dc, x, y - 8, 6, 17, INK);
            }
        } else {
            SetDCBrushColor(dc, INK);
            Polygon(
                dc,
                [
                    POINT {
                        x: cx - 5,
                        y: y - 9,
                    },
                    POINT {
                        x: cx - 5,
                        y: y + 9,
                    },
                    POINT { x: cx + 10, y },
                ]
                .as_ptr(),
                3,
            );
        }
    }
    drop(now);
    BitBlt(out, 0, 0, wd, ht, dc, 0, 0, SRCCOPY);
    SelectObject(dc, prev);
    DeleteObject(bmp);
    DeleteDC(dc);
    EndPaint(h, &ps);
}

unsafe fn refresh_timer(h: HWND) {
    let ticking = OPEN.load(Relaxed)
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
