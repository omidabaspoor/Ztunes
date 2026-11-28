//! Windows System Media Transport Controls for the native Slint host.
//!
//! The recovered core owns metadata/playback state through its `MediaControls` seam. Souvlaki's
//! Windows object stays on a dedicated thread; button presses route back into the same `AppState`
//! methods used by the native player controls.

use std::sync::{mpsc, Arc, RwLock};
use std::time::Duration;

use encore_core::host::MediaControls as CoreMediaControls;
use encore_core::state::AppState;
use souvlaki::{
    MediaControlEvent, MediaControls, MediaMetadata, MediaPlayback, MediaPosition, PlatformConfig,
    SeekDirection,
};

enum Update {
    Metadata { title: String, artist: String, album: Option<String>, cover: Option<String> },
    Album(String),
    Duration(f64),
    Playback { playing: bool, position: f64 },
    Volume(i64),
}

pub struct NativeMedia {
    tx: mpsc::Sender<Update>,
}

impl CoreMediaControls for NativeMedia {
    fn set_metadata(&self, title: &str, artist: &str, album: Option<&str>, cover: Option<&str>) {
        let _ = self.tx.send(Update::Metadata {
            title: title.to_owned(),
            artist: artist.to_owned(),
            album: album.map(str::to_owned),
            cover: cover.map(str::to_owned),
        });
    }

    fn set_album(&self, album: &str) {
        let _ = self.tx.send(Update::Album(album.to_owned()));
    }

    fn set_duration(&self, secs: f64, speed: f64) {
        let _ = self.tx.send(Update::Duration(secs / speed.max(0.01)));
    }

    fn set_playback(&self, playing: bool, pos: f64, speed: f64) {
        let _ = self.tx.send(Update::Playback { playing, position: pos / speed.max(0.01) });
    }

    fn set_volume(&self, volume: i64) {
        let _ = self.tx.send(Update::Volume(volume));
    }
}

pub fn spawn(
    hwnd: isize,
    state: Arc<RwLock<Option<Arc<AppState>>>>,
) -> Option<Box<dyn CoreMediaControls>> {
    if hwnd == 0 {
        return None;
    }
    let (tx, rx) = mpsc::channel();
    std::thread::Builder::new()
        .name("ztunes-smtc".into())
        .spawn(move || run(hwnd, state, rx))
        .ok()?;
    Some(Box::new(NativeMedia { tx }))
}

fn run(hwnd: isize, state: Arc<RwLock<Option<Arc<AppState>>>>, rx: mpsc::Receiver<Update>) {
    let config = PlatformConfig {
        dbus_name: "ztunes",
        display_name: "Ztunes",
        hwnd: Some(hwnd as *mut std::ffi::c_void),
    };
    let mut controls = match MediaControls::new(config) {
        Ok(controls) => controls,
        Err(error) => {
            tracing::warn!(?error, "Windows media controls unavailable");
            return;
        }
    };
    if let Err(error) = controls.attach(move |event| handle_event(state.clone(), event)) {
        tracing::warn!(?error, "Windows media controls attach failed");
        return;
    }

    let mut title = String::new();
    let mut artist = String::new();
    let mut album = None;
    let mut cover = None;
    let mut duration = None;

    while let Ok(update) = rx.recv() {
        match update {
            Update::Metadata {
                title: next_title,
                artist: next_artist,
                album: next_album,
                cover: next_cover,
            } => {
                title = next_title;
                artist = next_artist;
                album = next_album;
                cover = next_cover;
                duration = None;
                apply_metadata(&mut controls, &title, &artist, &album, &cover, duration);
            }
            Update::Album(next_album) => {
                album = Some(next_album);
                apply_metadata(&mut controls, &title, &artist, &album, &cover, duration);
            }
            Update::Duration(seconds) => {
                duration = Some(seconds.max(0.0));
                apply_metadata(&mut controls, &title, &artist, &album, &cover, duration);
            }
            Update::Playback { playing, position } => {
                let progress = Some(MediaPosition(Duration::from_secs_f64(position.max(0.0))));
                let playback = if playing {
                    MediaPlayback::Playing { progress }
                } else {
                    MediaPlayback::Paused { progress }
                };
                let _ = controls.set_playback(playback);
            }
            // SMTC has no per-app volume surface. Keep the core seam complete without inventing
            // a second Windows mixer path.
            Update::Volume(volume) => {
                let _ = volume;
            }
        }
    }
}

fn apply_metadata(
    controls: &mut MediaControls,
    title: &str,
    artist: &str,
    album: &Option<String>,
    cover: &Option<String>,
    duration: Option<f64>,
) {
    let _ = controls.set_metadata(MediaMetadata {
        title: Some(title),
        artist: Some(artist),
        album: album.as_deref(),
        cover_url: cover.as_deref(),
        duration: duration.map(Duration::from_secs_f64),
    });
}

fn handle_event(state: Arc<RwLock<Option<Arc<AppState>>>>, event: MediaControlEvent) {
    encore_core::rt::spawn(async move {
        let Some(state) = state.read().unwrap_or_else(|error| error.into_inner()).clone() else {
            return;
        };
        match event {
            MediaControlEvent::Play | MediaControlEvent::Toggle => state.resume_or_toggle().await,
            MediaControlEvent::Pause | MediaControlEvent::Stop => {
                let _ = state.player.pause();
            }
            MediaControlEvent::Next => {
                let _ = encore_core::api::next_track(&state).await;
            }
            MediaControlEvent::Previous => {
                let _ = encore_core::api::prev_track(&state).await;
            }
            MediaControlEvent::SetPosition(MediaPosition(position)) => {
                let _ =
                    encore_core::api::seek(&state, position.as_secs_f64() * state.player.speed())
                        .await;
            }
            MediaControlEvent::SeekBy(direction, amount) => {
                let amount = amount.as_secs_f64() * state.player.speed();
                let delta =
                    if matches!(direction, SeekDirection::Forward) { amount } else { -amount };
                let _ = encore_core::api::seek(&state, (state.current_position() + delta).max(0.0))
                    .await;
            }
            MediaControlEvent::Seek(direction) => {
                let delta = if matches!(direction, SeekDirection::Forward) { 10.0 } else { -10.0 }
                    * state.player.speed();
                let _ = encore_core::api::seek(&state, (state.current_position() + delta).max(0.0))
                    .await;
            }
            _ => {}
        }
    });
}
