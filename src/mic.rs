//! Observe WASAPI capture session states only. No audio client, stream or samples.
use std::{
    sync::{
        mpsc::{sync_channel, SyncSender},
        OnceLock,
    },
    time::Duration,
};
use windows::{
    core::{implement, Result, GUID, PCWSTR},
    Win32::{Foundation::BOOL, Media::Audio::*, System::Com::*},
};
use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};
pub const STATUS: u32 = WM_APP + 18;
static SIGNAL: OnceLock<SyncSender<()>> = OnceLock::new();
pub fn refresh() {
    if let Some(tx) = SIGNAL.get() {
        let _ = tx.try_send(());
    }
}
#[implement(IAudioSessionNotification, IAudioSessionEvents)]
struct Watch;
impl IAudioSessionNotification_Impl for Watch_Impl {
    fn OnSessionCreated(&self, _: Option<&IAudioSessionControl>) -> Result<()> {
        refresh();
        Ok(())
    }
}
impl IAudioSessionEvents_Impl for Watch_Impl {
    fn OnStateChanged(&self, _: AudioSessionState) -> Result<()> {
        refresh();
        Ok(())
    }
    fn OnSessionDisconnected(&self, _: AudioSessionDisconnectReason) -> Result<()> {
        refresh();
        Ok(())
    }
    fn OnDisplayNameChanged(&self, _: &PCWSTR, _: *const GUID) -> Result<()> {
        Ok(())
    }
    fn OnIconPathChanged(&self, _: &PCWSTR, _: *const GUID) -> Result<()> {
        Ok(())
    }
    fn OnSimpleVolumeChanged(&self, _: f32, _: BOOL, _: *const GUID) -> Result<()> {
        Ok(())
    }
    fn OnChannelVolumeChanged(&self, _: u32, _: *const f32, _: u32, _: *const GUID) -> Result<()> {
        Ok(())
    }
    fn OnGroupingParamChanged(&self, _: *const GUID, _: *const GUID) -> Result<()> {
        Ok(())
    }
}
struct Subscriptions {
    managers: Vec<IAudioSessionManager2>,
    sessions: Vec<IAudioSessionControl>,
    notice: IAudioSessionNotification,
    events: IAudioSessionEvents,
}
impl Drop for Subscriptions {
    fn drop(&mut self) {
        unsafe {
            for s in &self.sessions {
                let _ = s.UnregisterAudioSessionNotification(&self.events);
            }
            for m in &self.managers {
                let _ = m.UnregisterSessionNotification(&self.notice);
            }
        }
    }
}
impl Subscriptions {
    unsafe fn observe() -> Result<Self> {
        let mut set = Self {
            managers: vec![],
            sessions: vec![],
            notice: Watch.into(),
            events: Watch.into(),
        };
        let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let devices = e.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE)?;
        for i in 0..devices.GetCount()? {
            let Ok(m) = devices
                .Item(i)
                .and_then(|d| d.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None))
            else {
                continue;
            };
            if m.RegisterSessionNotification(&set.notice).is_ok() {
                set.managers.push(m.clone());
            }
            let Ok(list) = m.GetSessionEnumerator() else {
                continue;
            };
            for j in 0..list.GetCount().unwrap_or(0) {
                if let Ok(s) = list.GetSession(j) {
                    let _ = s.RegisterAudioSessionNotification(&set.events);
                    set.sessions.push(s);
                }
            }
        }
        Ok(set)
    }
    fn active(&self) -> bool {
        self.sessions
            .iter()
            .any(|s| unsafe { s.GetState().ok() == Some(AudioSessionStateActive) })
    }
}
pub fn start(hwnd: usize) {
    let (tx, rx) = sync_channel(1);
    if SIGNAL.set(tx).is_err() {
        return;
    }
    std::thread::spawn(move || unsafe {
        if CoInitializeEx(None, COINIT_MULTITHREADED).is_err() {
            return;
        }
        let mut set = Subscriptions::observe().ok();
        loop {
            let active = set.as_ref().is_some_and(Subscriptions::active);
            PostMessageW(hwnd as _, STATUS, active as usize, 0);
            if rx.recv().is_err() {
                break;
            }
            // Let the audio service finish publishing a newly created session.
            std::thread::sleep(Duration::from_millis(80));
            let _ = rx.try_recv();
            if let Ok(next) = Subscriptions::observe() {
                set = Some(next)
            }
        }
    });
}
