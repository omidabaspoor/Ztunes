extern crate self as encore_core;

use std::sync::Arc;

pub mod host {
    pub trait MediaControls: Send + Sync {
        fn set_metadata(
            &self,
            title: &str,
            artist: &str,
            album: Option<&str>,
            cover: Option<&str>,
        );
        fn set_album(&self, album: &str);
        fn set_duration(&self, secs: f64, speed: f64);
        fn set_playback(&self, playing: bool, pos: f64, speed: f64);
        fn set_volume(&self, volume: i64);
    }
}

pub mod state {
    #[derive(Default)]
    pub struct Player;

    impl Player {
        pub fn pause(&self) -> Result<(), String> {
            Ok(())
        }

        pub fn speed(&self) -> f64 {
            1.0
        }
    }

    #[derive(Default)]
    pub struct AppState {
        pub player: Player,
    }

    impl AppState {
        pub async fn resume_or_toggle(self: &std::sync::Arc<Self>) {}

        pub fn current_position(&self) -> f64 {
            0.0
        }
    }
}

pub mod api {
    use std::sync::Arc;

    use crate::state::AppState;

    pub async fn next_track(_state: &Arc<AppState>) -> Result<(), String> {
        Ok(())
    }

    pub async fn prev_track(_state: &Arc<AppState>) -> Result<(), String> {
        Ok(())
    }

    pub async fn seek(_state: &Arc<AppState>, _position: f64) -> Result<(), String> {
        Ok(())
    }
}

pub mod rt {
    pub fn spawn<F>(future: F)
    where
        F: std::future::Future<Output = ()> + Send + 'static,
    {
        drop(future);
    }
}

#[path = "../../src/native_media.rs"]
mod native_media;

fn main() {
    let state = Arc::new(std::sync::RwLock::new(None));
    let _ = native_media::spawn(1, state);
}
