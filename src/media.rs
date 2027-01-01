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
    pub cover: Option<Vec<u8>>,
    pub timeline: Option<(u64, u64, std::time::Instant)>,
}
pub enum Event {
    Bind,
    Refresh,
    Time,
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
                    cover: None,
                    timeline: None,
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
    let (mut info, mut meta, mut timeline_token) = (None, None, None);
    let _ = tx.send(Event::Bind);
    for event in rx {
        if matches!(event, Event::Bind) {
            if let Some(s) = session.take() {
                if let Some(t) = timeline_token.take() {
                    let _ = s.RemoveTimelinePropertiesChanged(t);
                }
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
                timeline_token = s
                    .TimelinePropertiesChanged(&TypedEventHandler::new(move |_, _| {
                        let _ = b.send(Event::Time);
                        Ok(())
                    }))
                    .ok();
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
        let timeline = s.GetTimelineProperties().ok().and_then(|v| {
            let length = v.EndTime().ok()?.Duration;
            let position = v.Position().ok()?.Duration.max(0);
            (length >= 10000000 && length < 864000000000).then(|| {
                (
                    (position / 10000000) as u64,
                    (length / 10000000) as u64,
                    std::time::Instant::now(),
                )
            })
        });
        if matches!(event, Event::Time) {
            if let Some(t) = NOW.lock().unwrap().as_mut() {
                t.timeline = timeline;
            }
            unsafe {
                PostMessageW(hwnd as _, UPDATE, 1, 0);
            }
            continue;
        }
        let p = s.TryGetMediaPropertiesAsync().and_then(|op| op.get()).ok();
        let mut title = p
            .as_ref()
            .and_then(|v| v.Title().ok())
            .unwrap_or_default()
            .to_string();
        if title.trim().is_empty() {
            title = "Media session".into()
        }
        let cover = p
            .as_ref()
            .and_then(|p| art(p).ok())
            .filter(|v| v.len() == 96 * 96 * 4);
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
                cover,
                timeline,
            }),
        );
    }
    Ok(())
}

fn art(
    p: &windows::Media::Control::GlobalSystemMediaTransportControlsSessionMediaProperties,
) -> Result<Vec<u8>> {
    use windows::Graphics::Imaging::*;
    let stream = p.Thumbnail()?.OpenReadAsync()?.get()?;
    let decoder = BitmapDecoder::CreateAsync(&stream)?.get()?;
    let t = BitmapTransform::new()?;
    let w = decoder.PixelWidth()?;
    let h = decoder.PixelHeight()?;
    let side = w.min(h).max(1);
    let sw = (96u64 * w as u64 / side as u64).clamp(96, 4096) as u32;
    let sh = (96u64 * h as u64 / side as u64).clamp(96, 4096) as u32;
    t.SetScaledWidth(sw)?;
    t.SetScaledHeight(sh)?;
    t.SetBounds(BitmapBounds {
        X: (sw - 96) / 2,
        Y: (sh - 96) / 2,
        Width: 96,
        Height: 96,
    })?;
    let data = decoder
        .GetPixelDataTransformedAsync(
            BitmapPixelFormat::Bgra8,
            BitmapAlphaMode::Ignore,
            &t,
            ExifOrientationMode::IgnoreExifOrientation,
            ColorManagementMode::DoNotColorManage,
        )?
        .get()?;
    Ok(data.DetachPixelData()?.to_vec())
}
