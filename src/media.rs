use super::Action;
use std::sync::{
    mpsc::{self, Sender},
    Mutex,
};
use windows::{
    core::Result,
    Foundation::TypedEventHandler,
    Media::Control::{
        GlobalSystemMediaTransportControlsSessionManager as Manager,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
    },
    Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED},
};
use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_APP};

pub const UPDATE: u32 = WM_APP + 1;
pub static NOW: Mutex<Option<Track>> = Mutex::new(None);
pub struct Track {
    pub title: String,
    pub artist: String,
    pub playing: bool,
}
pub enum Event {
    Bind,
    Refresh,
    Control(Action),
}

pub fn start(hwnd: usize) -> Sender<Event> {
    let (tx, rx) = mpsc::channel();
    let bus = tx.clone();
    std::thread::spawn(move || {
        if listen(hwnd, bus, rx).is_err() {
            publish(
                hwnd,
                Some(Track {
                    title: "Media unavailable".into(),
                    artist: "Restart to retry".into(),
                    playing: false,
                }),
            );
        }
    });
    tx
}
fn publish(hwnd: usize, track: Option<Track>) {
    *NOW.lock().unwrap() = track;
    unsafe {
        PostMessageW(hwnd as _, UPDATE, 0, 0);
    }
}
fn listen(hwnd: usize, tx: Sender<Event>, rx: mpsc::Receiver<Event>) -> Result<()> {
    unsafe {
        RoInitialize(RO_INIT_MULTITHREADED)?;
    }
    let manager = Manager::RequestAsync()?.get()?;
    let bus = tx.clone();
    let _token = manager.CurrentSessionChanged(&TypedEventHandler::new(move |_, _| {
        let _ = bus.send(Event::Bind);
        Ok(())
    }))?;
    let mut session = None::<windows::Media::Control::GlobalSystemMediaTransportControlsSession>;
    let (mut info, mut meta) = (None, None);
    let _ = tx.send(Event::Bind);
    for event in rx {
        if matches!(event, Event::Bind) {
            if let Some(s) = session.take() {
                if let Some(t) = info.take() {
                    let _ = s.RemovePlaybackInfoChanged(t);
                }
                if let Some(t) = meta.take() {
                    let _ = s.RemoveMediaPropertiesChanged(t);
                }
            }
            session = manager.GetCurrentSession().ok();
            if let Some(s) = &session {
                let b = tx.clone();
                info = s
                    .PlaybackInfoChanged(&TypedEventHandler::new(move |_, _| {
                        let _ = b.send(Event::Refresh);
                        Ok(())
                    }))
                    .ok();
                let b = tx.clone();
                meta = s
                    .MediaPropertiesChanged(&TypedEventHandler::new(move |_, _| {
                        let _ = b.send(Event::Refresh);
                        Ok(())
                    }))
                    .ok();
            }
        }
        let Some(s) = &session else {
            publish(hwnd, None);
            continue;
        };
        if let Event::Control(a) = event {
            let _ = match a {
                Action::Prev => s.TrySkipPreviousAsync(),
                Action::Next => s.TrySkipNextAsync(),
                Action::Play => s.TryTogglePlayPauseAsync(),
                _ => continue,
            }
            .and_then(|op| op.get());
        }
        let playing =
            s.GetPlaybackInfo().and_then(|p| p.PlaybackStatus()).ok() == Some(Status::Playing);
        let p = s.TryGetMediaPropertiesAsync().and_then(|op| op.get()).ok();
        let mut title = p
            .as_ref()
            .and_then(|v| v.Title().ok())
            .unwrap_or_default()
            .to_string();
        if title.trim().is_empty() {
            title = "Media session".into()
        }
        let artist = p
            .and_then(|v| v.Artist().ok())
            .unwrap_or_default()
            .to_string();
        publish(
            hwnd,
            Some(Track {
                title,
                artist,
                playing,
            }),
        );
    }
    Ok(())
}
