use crate::controls::Control;
use std::{cell::RefCell, ptr::null};
use windows::{
    core::Result,
    Win32::{
        Media::Audio::{
            eMultimedia, eRender, Endpoints::IAudioEndpointVolume, IMMDeviceEnumerator,
            MMDeviceEnumerator,
        },
        System::Com::{CoCreateInstance, CLSCTX_ALL},
    },
};
use windows_sys::{
    w,
    Win32::{
        Foundation::HWND,
        System::Power::*,
        UI::{Shell::ShellExecuteW, WindowsAndMessaging::*},
    },
};
#[derive(Default)]
struct State {
    endpoint: Option<IAudioEndpointVolume>,
    volume: Option<(u8, bool)>,
    battery: String,
}
thread_local! {static STATE:RefCell<State>=RefCell::new(State::default());}

fn endpoint() -> Result<IAudioEndpointVolume> {
    unsafe {
        let list: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let device = list.GetDefaultAudioEndpoint(eRender, eMultimedia)?;
        device.Activate(CLSCTX_ALL, None)
    }
}
pub fn battery() -> String {
    let mut info: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
    if unsafe { GetSystemPowerStatus(&mut info) } == 0 {
        return "Power settings".into();
    }
    if info.BatteryFlag & 128 != 0 || info.BatteryLifePercent > 100 {
        return if info.ACLineStatus == 1 {
            "AC power".into()
        } else {
            "Power settings".into()
        };
    }
    let status = if info.BatteryFlag & 8 != 0 {
        "Charging"
    } else if info.ACLineStatus == 1 {
        "Plugged in"
    } else {
        "Battery"
    };
    format!("{}  ·  {}%", status, info.BatteryLifePercent)
}
pub fn refresh() {
    let e = endpoint().ok();
    let volume = e.as_ref().and_then(|a| unsafe {
        Some((
            (a.GetMasterVolumeLevelScalar().ok()?.clamp(0., 1.) * 100.).round() as u8,
            a.GetMute().ok()?.as_bool(),
        ))
    });
    STATE.set(State {
        endpoint: e,
        volume,
        battery: battery(),
    });
}
pub fn release() {
    STATE.set(State::default());
}
pub fn snapshot() -> (Option<(u8, bool)>, String) {
    STATE.with_borrow(|s| (s.volume, s.battery.clone()))
}
pub fn act(hwnd: HWND, c: Control) {
    use Control::*;
    if matches!(c, Mute | Level(_)) {
        let (ep, vol) = STATE.with_borrow(|s| (s.endpoint.clone(), s.volume));
        if let (Some(ep), Some((old, muted))) = (ep, vol) {
            let changed = unsafe {
                match c {
                    Mute => ep.SetMute(!muted, null()).map(|_| (old, !muted)),
                    Level(n) => ep
                        .SetMasterVolumeLevelScalar(n as f32 / 100., null())
                        .map(|_| (n, muted)),
                    _ => return,
                }
            };
            if let Ok(v) = changed {
                STATE.with_borrow_mut(|s| s.volume = Some(v));
            } else {
                refresh();
            }
        }
        return;
    }
    let uri = match c {
        Wifi => w!("ms-settings:network-wifi"),
        Bluetooth => w!("ms-settings:bluetooth"),
        Display => w!("ms-settings:display"),
        Power => w!("ms-settings:powersleep"),
        _ => return,
    };
    unsafe {
        if ShellExecuteW(hwnd, w!("open"), uri, null(), null(), SW_SHOWNORMAL) as isize <= 32 {
            MessageBoxW(
                hwnd,
                w!("This settings page is unavailable."),
                w!("Simo Island"),
                MB_OK,
            );
        }
    }
}

use windows::core::implement;
use windows::Win32::Media::Audio::{
    Endpoints::{IAudioEndpointVolumeCallback, IAudioEndpointVolumeCallback_Impl},
    AUDIO_VOLUME_NOTIFICATION_DATA,
};
pub const VOLUME: u32 = WM_APP + 22;
#[implement(IAudioEndpointVolumeCallback)]
struct Listener(usize);
impl IAudioEndpointVolumeCallback_Impl for Listener_Impl {
    fn OnNotify(&self, p: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> Result<()> {
        unsafe {
            if let Some(data) = p.as_ref() {
                PostMessageW(
                    self.0 as _,
                    VOLUME,
                    (data.fMasterVolume.clamp(0., 1.) * 100.).round() as usize,
                    data.bMuted.as_bool() as isize,
                );
            }
        }
        Ok(())
    }
}
struct Watch(IAudioEndpointVolume, IAudioEndpointVolumeCallback);
impl Drop for Watch {
    fn drop(&mut self) {
        unsafe {
            let _ = self.0.UnregisterControlChangeNotify(&self.1);
        }
    }
}
thread_local! {static WATCH:RefCell<Option<Watch>>=const{RefCell::new(None)};}
pub fn listen(h: HWND) {
    let next = endpoint().ok().and_then(|ep| {
        let cb: IAudioEndpointVolumeCallback = Listener(h as usize).into();
        unsafe {
            ep.RegisterControlChangeNotify(&cb).ok()?;
        }
        Some(Watch(ep, cb))
    });
    WATCH.set(next);
}
pub fn plugged() -> Option<bool> {
    let mut info: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
    if unsafe { GetSystemPowerStatus(&mut info) } == 0 {
        return None;
    }
    match info.ACLineStatus {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    }
}

pub fn stop() {
    WATCH.set(None);
}
pub fn level_changed(value: u8, muted: bool) {
    STATE.with_borrow_mut(|s| s.volume = Some((value, muted)));
}
