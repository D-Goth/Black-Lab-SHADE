use shade_core::player::Kind;
use shade_win::bus;
use tiny_skia::Pixmap;
use windows::Foundation::{TimeSpan, TypedEventHandler};
use windows::Media::*;
use windows::Storage::Streams::{DataWriter, InMemoryRandomAccessStream, RandomAccessStreamReference};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::WinRT::ISystemMediaTransportControlsInterop;
use windows::core::{HSTRING, Result, factory};

use super::moteur::State;
use super::{KEYS, SEEK};

// [LTO-01]
pub struct Keys(SystemMediaTransportControls);

fn span(s: f64) -> TimeSpan {
    TimeSpan { Duration: (s.max(0.0) * 1e7) as i64 }
}

impl Keys {
    pub fn new(main: HWND) -> Result<Self> {
        let h = main.0 as isize;
        let f = factory::<SystemMediaTransportControls, ISystemMediaTransportControlsInterop>()?;
        let c: SystemMediaTransportControls = unsafe { f.GetForWindow(main) }?;
        c.SetIsPlayEnabled(true)?;
        c.SetIsPauseEnabled(true)?;
        c.ButtonPressed(&TypedEventHandler::<_, SystemMediaTransportControlsButtonPressedEventArgs>::new(move |_, e| {
            if let Some(e) = e.as_ref() {
                bus::post(h, KEYS, e.Button()?.0 as usize, 0);
            }
            Ok(())
        }))?;
        c.PlaybackPositionChangeRequested(&TypedEventHandler::<_, PlaybackPositionChangeRequestedEventArgs>::new(move |_, e| {
            if let Some(e) = e.as_ref() {
                bus::post(h, SEEK, (e.RequestedPlaybackPosition()?.Duration / 10_000).max(0) as usize, 0);
            }
            Ok(())
        }))?;
        c.SetIsEnabled(true)?;
        Ok(Self(c))
    }

    // [LTO-02]
    pub fn tell(&self, s: State, near: bool, more: bool) {
        let _ = self.0.SetPlaybackStatus(match s {
            State::Playing => MediaPlaybackStatus::Playing,
            State::Paused => MediaPlaybackStatus::Paused,
            State::Loading => MediaPlaybackStatus::Changing,
            _ => MediaPlaybackStatus::Stopped,
        });
        let _ = self.0.SetIsPreviousEnabled(near);
        let _ = self.0.SetIsNextEnabled(more);
    }

    pub fn time(&self, t: f64, d: f64) {
        let go = || {
            let p = SystemMediaTransportControlsTimelineProperties::new()?;
            p.SetEndTime(span(d))?;
            p.SetMaxSeekTime(span(d))?;
            p.SetPosition(span(t))?;
            self.0.UpdateTimelineProperties(&p)
        };
        let _ = go();
    }

    // [LTO-03]
    pub fn name(&self, kind: Kind, title: &str, artist: &str, album: &str, cover: Option<&Pixmap>) {
        let go = || {
            let u = self.0.DisplayUpdater()?;
            u.ClearAll()?;
            if kind == Kind::Audio {
                u.SetType(MediaPlaybackType::Music)?;
                let m = u.MusicProperties()?;
                m.SetTitle(&HSTRING::from(title))?;
                m.SetArtist(&HSTRING::from(artist))?;
                m.SetAlbumTitle(&HSTRING::from(album))?;
            } else {
                u.SetType(MediaPlaybackType::Video)?;
                u.VideoProperties()?.SetTitle(&HSTRING::from(title))?;
            }
            if let Some(b) = cover.and_then(|c| c.encode_png().ok()) {
                let s = InMemoryRandomAccessStream::new()?;
                let w = DataWriter::CreateDataWriter(&s)?;
                w.WriteBytes(&b)?;
                w.StoreAsync()?.join()?;
                w.DetachStream()?;
                u.SetThumbnail(&RandomAccessStreamReference::CreateFromStream(&s)?)?;
            }
            u.Update()
        };
        let _: Result<()> = go();
    }
}
