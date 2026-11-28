use std::path::PathBuf;
use std::sync::{
    atomic::{AtomicU64, Ordering},
    mpsc, Arc, RwLock,
};

use encore_core::host::Host;
use encore_core::js::{InProcEngine, JsEngine};
use encore_core::state::AppState;
use innertube::{BrowseItem, SongItem};

#[derive(Clone, Debug)]
pub struct CardRow {
    pub kind: String,
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub payload: String,
    pub artwork: Option<String>,
    pub palette: usize,
    pub round: bool,
}

#[derive(Clone, Debug, Default)]
pub struct TrackRow {
    pub id: String,
    pub title: String,
    pub artists: String,
    pub duration: String,
    pub payload: String,
    pub explicit: bool,
    pub saved: bool,
    pub played: bool,
    pub progress: f32,
    pub progress_label: String,
}

#[derive(Clone, Debug)]
pub struct QueueRow {
    pub index: usize,
    pub title: String,
    pub artists: String,
    pub duration: String,
    pub heading: String,
    pub current: bool,
    pub unavailable: bool,
    pub queued: bool,
    pub autoplay: bool,
}

#[derive(Clone, Debug, Default)]
pub struct QueueData {
    pub items: Vec<QueueRow>,
    pub shuffle: bool,
    pub repeat: String,
    pub source_name: String,
    pub prev_track: String,
    pub autoplay: bool,
}

#[derive(Clone, Debug)]
pub struct SearchSong {
    pub id: String,
    pub title: String,
    pub artists: String,
    pub duration: String,
    pub payload: String,
}

#[derive(Clone, Debug)]
pub struct SearchSuggestionRow {
    pub text: String,
    pub history: bool,
}

#[derive(Clone, Debug)]
pub struct LyricRow {
    pub text: String,
    pub secondary: String,
    pub time_ms: i64,
    pub end_time_ms: i64,
}

#[derive(Clone, Debug)]
pub struct ChapterRow {
    pub title: String,
    pub start_label: String,
    pub duration_label: String,
    pub start_secs: f32,
    pub artwork: Option<String>,
    pub url: String,
}

#[derive(Clone, Debug, Default)]
pub struct ChaptersData {
    pub status: String,
    pub source: String,
    pub rows: Vec<ChapterRow>,
}

#[derive(Clone, Debug, Default)]
pub struct LyricsData {
    pub video_id: String,
    pub status: String,
    pub source: String,
    pub synced: bool,
    pub lines: Vec<LyricRow>,
}

#[derive(Clone, Debug, Default)]
pub struct EpisodeData {
    pub id: String,
    pub show_id: String,
    pub show_title: String,
    pub title: String,
    pub meta: String,
    pub description: String,
    pub thumbnail: Option<String>,
    pub payload: String,
    pub duration_secs: f32,
    pub progress: f32,
    pub saved: bool,
    pub played: bool,
}

#[derive(Clone, Debug, Default)]
pub struct LocalData {
    pub notice: String,
    pub folders: Vec<String>,
    pub tracks: Vec<TrackRow>,
}

#[derive(Clone, Debug)]
pub struct DownloadRow {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub status: String,
}

#[derive(Clone, Debug, Default)]
pub struct DownloadTrackRow {
    pub id: String,
    pub title: String,
    pub artists: String,
    pub duration: String,
    pub payload: String,
    pub state: String,
    pub status: String,
    pub error: String,
    pub attempts: i64,
    pub progress: f32,
}

#[derive(Clone, Debug, Default)]
pub struct DownloadsData {
    pub notice: String,
    pub summary: String,
    pub offline: bool,
    pub quality: String,
    pub directory: String,
    pub allow_metered: bool,
    pub auto_cache: bool,
    pub auto_cache_limit: usize,
    pub auto_cache_count: i64,
    pub rows: Vec<DownloadRow>,
}

#[derive(Clone, Debug)]
pub struct DeviceRow {
    pub name: String,
    pub description: String,
    pub selected: bool,
    pub active: bool,
}

#[derive(Clone, Debug, Default)]
pub struct DevicesData {
    pub notice: String,
    pub rows: Vec<DeviceRow>,
}

#[derive(Clone, Debug)]
pub struct EqBandRow {
    pub label: String,
    pub value: f32,
}

#[derive(Clone, Debug, Default)]
pub struct EqualizerData {
    pub notice: String,
    pub enabled: bool,
    pub preset: String,
    pub preamp: f32,
    pub bands: Vec<EqBandRow>,
}

#[derive(Clone, Debug, Default)]
pub struct SleepTimerData {
    pub mode: String,
    pub remaining: f32,
    pub fade_secs: f32,
}

#[derive(Clone, Debug, Default)]
pub struct AccountChoiceRow {
    pub id: String,
    pub name: String,
    pub secondary: String,
    pub thumbnail: Option<String>,
    pub active: bool,
}

#[derive(Clone, Debug, Default)]
pub struct AccountData {
    pub signed_in: bool,
    pub selection_required: bool,
    pub can_switch: bool,
    pub name: String,
    pub secondary: String,
    pub thumbnail: Option<String>,
    pub choices_notice: String,
    pub identities: Vec<AccountChoiceRow>,
    pub saved_accounts: Vec<AccountChoiceRow>,
}

#[derive(Clone, Debug)]
pub struct HistoryRow {
    pub heading: String,
    pub track: TrackRow,
}

#[derive(Clone, Debug, Default)]
pub struct HistoryData {
    pub notice: String,
    pub rows: Vec<HistoryRow>,
}

#[derive(Clone, Debug, Default)]
pub struct LibraryFolderRow {
    pub id: String,
    pub name: String,
    pub parent_id: String,
    pub depth: usize,
    pub item_count: usize,
}

#[derive(Clone, Debug, Default)]
pub struct LibraryPageData {
    pub filter: String,
    pub folder_id: String,
    pub notice: String,
    pub folders: Vec<LibraryFolderRow>,
    pub cards: Vec<CardRow>,
}

#[derive(Clone, Debug, Default)]
pub struct StatsData {
    pub notice: String,
    pub listening: String,
    pub plays: i64,
    pub songs: i64,
    pub artists: i64,
    pub episodes: i64,
    pub streak: i64,
    pub best_streak: i64,
    pub top_tracks: Vec<TrackRow>,
    pub top_cards: Vec<CardRow>,
}

#[derive(Clone, Debug, Default)]
pub struct BrowseData {
    pub notice: String,
    pub first_title: String,
    pub first_cards: Vec<CardRow>,
    pub second_title: String,
    pub second_cards: Vec<CardRow>,
}

#[derive(Clone, Debug, Default)]
pub struct DiscoverData {
    pub notice: String,
    pub first_title: String,
    pub first_cards: Vec<CardRow>,
    pub second_title: String,
    pub second_cards: Vec<CardRow>,
    pub third_title: String,
    pub third_cards: Vec<CardRow>,
}

#[derive(Clone, Debug)]
pub struct SettingsData {
    pub quality: String,
    pub proxy_mode: String,
    pub proxy: String,
    pub autoplay: bool,
    pub normalize_volume: bool,
    pub crossfade: bool,
    pub music_videos: bool,
    pub hide_videos: bool,
    pub enable_history: bool,
    pub close_to_tray: bool,
    pub reduce_motion: bool,
    pub podcast_sponsorblock: bool,
    pub podcast_country: String,
    pub podcast_index: bool,
}

impl Default for SettingsData {
    fn default() -> Self {
        Self {
            quality: "AUTO".into(),
            proxy_mode: "auto".into(),
            proxy: String::new(),
            autoplay: true,
            normalize_volume: false,
            crossfade: false,
            music_videos: false,
            hide_videos: false,
            enable_history: true,
            close_to_tray: false,
            reduce_motion: false,
            podcast_sponsorblock: true,
            podcast_country: "US".into(),
            podcast_index: false,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct HomeData {
    pub notice: String,
    pub shortcuts: Vec<CardRow>,
    pub first_title: String,
    pub first_cards: Vec<CardRow>,
    pub second_title: String,
    pub second_cards: Vec<CardRow>,
}

#[derive(Clone, Debug)]
pub struct EntityData {
    pub kind: String,
    pub context_kind: String,
    pub id: String,
    pub thumbnail: Option<String>,
    pub source_id: Option<String>,
    pub continuation: Option<String>,
    pub title: String,
    pub subtitle: String,
    pub meta: String,
    pub description: String,
    pub saved: bool,
    pub tracks: Vec<TrackRow>,
    pub section_title: String,
    pub cards: Vec<CardRow>,
}

#[derive(Clone)]
struct SearchContinuation {
    typed_query: String,
    result_query: String,
    filter: String,
    continuation: String,
}

#[derive(Clone)]
struct EntityPlayback {
    songs: Vec<SongItem>,
    track_rows: Vec<TrackRow>,
    resume_index: usize,
    source_id: Option<String>,
    source_name: String,
    continuation: Option<String>,
    context: encore_core::polish::context::PlayContext,
}

#[derive(Debug)]
pub enum BackendMessage {
    Ready,
    Failed(String),
    OperationFailed(String),
    OperationSucceeded(String),
    Event {
        name: String,
        json: String,
    },
    NowArtworkUpdated {
        video_id: String,
        path: Option<String>,
    },
    InitialData {
        library: Vec<CardRow>,
        home: HomeData,
        notice: Option<String>,
    },
    BrowseUpdated(BrowseData),
    PodcastsUpdated(DiscoverData),
    AudiobooksUpdated(DiscoverData),
    SettingsUpdated(SettingsData),
    QueueUpdated(QueueData),
    SearchStarted(String),
    SearchFinished {
        query: String,
        filter: String,
        result_query: String,
        correction: String,
        songs: Vec<SearchSong>,
        cards: Vec<CardRow>,
        append: bool,
        has_more: bool,
    },
    SearchPreviewUpdated {
        query: String,
        songs: Vec<SearchSong>,
        cards: Vec<CardRow>,
    },
    SearchLyricsUpdated {
        query: String,
        songs: Vec<SearchSong>,
    },
    SearchPodcastsFinished {
        query: String,
        cards: Vec<CardRow>,
    },
    SearchPodcastsFailed {
        query: String,
        error: String,
    },
    SearchSuggestionsUpdated {
        query: String,
        suggestions: Vec<SearchSuggestionRow>,
    },
    SearchFailed {
        query: String,
        error: String,
    },
    LyricsStarted(String),
    LyricsUpdated(LyricsData),
    ChaptersStarted(String),
    ChaptersUpdated {
        video_id: String,
        data: ChaptersData,
    },
    EpisodeStarted(String),
    EpisodeUpdated(EpisodeData),
    EpisodeFailed {
        id: String,
        error: String,
    },
    LocalUpdated(LocalData),
    DownloadsUpdated(DownloadsData),
    DownloadTracksUpdated {
        collection_id: String,
        tracks: Vec<DownloadTrackRow>,
    },
    DevicesUpdated(DevicesData),
    EqualizerUpdated(EqualizerData),
    SleepTimerUpdated(SleepTimerData),
    AccountUpdated(AccountData),
    HistoryUpdated(HistoryData),
    LibraryPageUpdated(LibraryPageData),
    StatsUpdated(StatsData),
    EntitySavedUpdated(bool),
    EntityTracksUpdated {
        tracks: Vec<TrackRow>,
        has_more: bool,
    },
    PlaylistDeleted,
    EntityStarted {
        kind: String,
        title: String,
    },
    EntityFinished(EntityData),
    EntityFailed {
        kind: String,
        title: String,
        error: String,
    },
}

struct NativeHost {
    tx: mpsc::Sender<BackendMessage>,
    data_dir: PathBuf,
    cache_dir: PathBuf,
}

impl Host for NativeHost {
    fn emit_json(&self, event: &str, json: String) {
        if event == "now-playing" {
            if let Ok(value) = serde_json::from_str::<serde_json::Value>(&json) {
                spawn_now_artwork(&value, self.tx.clone());
            }
        }
        let _ = self.tx.send(BackendMessage::Event { name: event.to_owned(), json });
    }

    fn data_dir(&self) -> PathBuf {
        self.data_dir.clone()
    }

    fn cache_dir(&self) -> PathBuf {
        self.cache_dir.clone()
    }

    fn download_dir(&self) -> Option<PathBuf> {
        user_home().map(|home| home.join("Downloads"))
    }

    // The native app has no hidden browser. player.js executes in-process in QuickJS. The core's
    // default desktop feature still keeps BotGuard's V8 runtime for PoToken minting.
    fn js_engine(&self) -> Option<Arc<dyn JsEngine>> {
        Some(Arc::new(InProcEngine::quickjs()))
    }
}

#[derive(Clone)]
pub struct Backend {
    state: Arc<RwLock<Option<Arc<AppState>>>>,
    signin: Arc<crate::native_signin::NativeSignInManager>,
    entity_playback: Arc<RwLock<Option<EntityPlayback>>>,
    entity_request: Arc<AtomicU64>,
    search_continuation: Arc<RwLock<Option<SearchContinuation>>>,
    search_request: Arc<AtomicU64>,
    tx: mpsc::Sender<BackendMessage>,
}

impl Backend {
    pub fn start(
        #[cfg(target_os = "windows")] media_hwnd: Option<isize>,
    ) -> (Self, mpsc::Receiver<BackendMessage>) {
        let (tx, rx) = mpsc::channel();
        #[cfg(target_os = "windows")]
        let owner_hwnd = media_hwnd;
        #[cfg(not(target_os = "windows"))]
        let owner_hwnd = None;
        let signin = crate::native_signin::NativeSignInManager::new(owner_hwnd);
        let backend = Backend {
            state: Arc::new(RwLock::new(None)),
            signin: signin.clone(),
            entity_playback: Arc::new(RwLock::new(None)),
            entity_request: Arc::new(AtomicU64::new(0)),
            search_continuation: Arc::new(RwLock::new(None)),
            search_request: Arc::new(AtomicU64::new(0)),
            tx: tx.clone(),
        };
        let state_slot = backend.state.clone();

        std::thread::Builder::new()
            .name("ztunes-core-boot".into())
            .spawn(move || {
                let (data_dir, cache_dir) = app_dirs();
                let host = Arc::new(NativeHost { tx: tx.clone(), data_dir, cache_dir });
                let runtime = encore_core::rt::handle();
                let _entered = runtime.enter();
                #[cfg(target_os = "windows")]
                let boot = boot_core(host, state_slot.clone(), media_hwnd);
                #[cfg(not(target_os = "windows"))]
                let boot = boot_core(host);
                match boot {
                    Ok(booted) => {
                        let state = booted.state.clone();
                        *state_slot.write().unwrap_or_else(|e| e.into_inner()) =
                            Some(state.clone());
                        spawn_session_healer(state.clone(), signin);
                        let _ = tx.send(BackendMessage::Ready);
                        spawn_snapshot(state.clone(), tx.clone());
                        spawn_queue_snapshot(state.clone(), tx.clone());
                        spawn_browse(state.clone(), tx.clone());
                        spawn_settings(state.clone(), tx.clone());
                        spawn_account(state.clone(), tx.clone());
                        spawn_initial_data(state, tx);
                    }
                    Err(error) => {
                        let _ = tx.send(BackendMessage::Failed(error.to_string()));
                    }
                }
            })
            .expect("start Ztunes core boot thread");

        (backend, rx)
    }

    pub fn refresh_initial_data(&self) {
        let Some(state) = self.state() else { return };
        spawn_initial_data(state, self.tx.clone());
    }

    pub fn refresh_queue(&self) {
        let Some(state) = self.state() else { return };
        spawn_queue_snapshot(state, self.tx.clone());
    }

    pub fn refresh_browse(&self) {
        let Some(state) = self.state() else { return };
        spawn_browse(state, self.tx.clone());
    }

    pub fn refresh_podcasts(&self) {
        let Some(state) = self.state() else { return };
        spawn_podcasts(state, self.tx.clone());
    }

    pub fn refresh_audiobooks(&self) {
        let Some(state) = self.state() else { return };
        spawn_audiobooks(state, self.tx.clone());
    }

    pub fn refresh_settings(&self) {
        let Some(state) = self.state() else { return };
        spawn_settings(state, self.tx.clone());
    }

    pub fn refresh_local(&self) {
        let Some(state) = self.state() else { return };
        spawn_local(state, self.tx.clone());
    }

    #[cfg(target_os = "windows")]
    pub fn add_local_folder(&self, path: String) {
        let Some(state) = self.state() else { return };
        let tx = self.tx.clone();
        encore_core::rt::spawn(async move {
            match encore_core::api::add_local_folder(&state, path).await {
                Ok(library) => {
                    let _ = tx.send(BackendMessage::LocalUpdated(local_data(library)));
                }
                Err(error) => {
                    let _ = tx.send(BackendMessage::OperationFailed(error));
                }
            }
        });
    }

    pub fn remove_local_folder(&self, path: String) {
        let Some(state) = self.state() else { return };
        let tx = self.tx.clone();
        encore_core::rt::spawn(async move {
            match encore_core::api::remove_local_folder(&state, path).await {
                Ok(library) => {
                    let _ = tx.send(BackendMessage::LocalUpdated(local_data(library)));
                }
                Err(error) => {
                    let _ = tx.send(BackendMessage::OperationFailed(error));
                }
            }
        });
    }

    pub fn refresh_downloads(&self) {
        let Some(state) = self.state() else { return };
        let _ = self.tx.send(BackendMessage::DownloadsUpdated(downloads_data(&state)));
    }

    pub fn load_download_tracks(&self, collection_id: String) {
        let Some(state) = self.state() else { return };
        let snapshot =
            encore_core::downloads::mgr().map(|manager| manager.snapshot()).unwrap_or_default();
        let active: std::collections::HashMap<String, f32> = snapshot
            .get("active")
            .and_then(serde_json::Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|row| {
                let id = row.get("videoId")?.as_str()?.to_owned();
                let complete = row.get("done").and_then(serde_json::Value::as_u64).unwrap_or(0);
                let total = row.get("total").and_then(serde_json::Value::as_u64).unwrap_or(0);
                Some((id, if total > 0 { complete as f32 / total as f32 } else { 0.0 }))
            })
            .collect();
        let tracks = encore_core::downloads::store::collection_track_statuses(
            &state.db.conn(),
            &collection_id,
        )
        .into_iter()
        .map(|row| {
            let progress = active.get(&row.video_id).copied().unwrap_or_else(|| {
                if row.state == "done" {
                    1.0
                } else {
                    0.0
                }
            });
            let state = if active.contains_key(&row.video_id) {
                "downloading".to_owned()
            } else {
                row.state
            };
            let status = match state.as_str() {
                "done" => format!("Downloaded · {}", format_bytes(row.bytes)),
                "downloading" => format!("Downloading · {}%", (progress * 100.0).round() as u32),
                "failed" => format!("Failed after {} attempts", row.attempts),
                "queued" if row.attempts > 0 => {
                    format!("Waiting to retry · attempt {}", row.attempts)
                }
                _ => "Queued".into(),
            };
            DownloadTrackRow {
                id: row.video_id,
                title: row.song.title.clone(),
                artists: row.song.artists.clone(),
                duration: row.song.duration.clone().unwrap_or_default(),
                payload: serde_json::to_string(&row.song).unwrap_or_default(),
                state,
                status,
                error: row.error.as_deref().map(compact_download_error).unwrap_or_default(),
                attempts: row.attempts,
                progress: progress.clamp(0.0, 1.0),
            }
        })
        .collect();
        let _ = self.tx.send(BackendMessage::DownloadTracksUpdated { collection_id, tracks });
    }

    pub fn retry_download_track(&self, collection_id: String, video_id: String) {
        let Some(manager) = encore_core::downloads::mgr() else {
            let _ = self.tx.send(BackendMessage::OperationFailed(
                "The downloads manager is still starting.".into(),
            ));
            return;
        };
        if manager.retry_track(&video_id) {
            let _ = self.tx.send(BackendMessage::OperationSucceeded(
                "The failed track was returned to the download queue.".into(),
            ));
        }
        self.load_download_tracks(collection_id);
        self.refresh_downloads();
    }

    pub fn remove_download_track(&self, collection_id: String, video_id: String) {
        let Some(manager) = encore_core::downloads::mgr() else {
            let _ = self.tx.send(BackendMessage::OperationFailed(
                "The downloads manager is still starting.".into(),
            ));
            return;
        };
        match manager.remove_track(&collection_id, &video_id) {
            Ok(()) => {
                let _ = self.tx.send(BackendMessage::OperationSucceeded(
                    "Removed the track from this download.".into(),
                ));
                self.load_download_tracks(collection_id);
                self.refresh_downloads();
            }
            Err(error) => {
                let _ = self.tx.send(BackendMessage::OperationFailed(error));
            }
        }
    }

    pub fn download_entity(&self) {
        let Some(state) = self.state() else { return };
        let Some(manager) = encore_core::downloads::mgr().cloned() else {
            let _ = self.tx.send(BackendMessage::OperationFailed(
                "The downloads manager is still starting.".into(),
            ));
            return;
        };
        let Some(playback) =
            self.entity_playback.read().unwrap_or_else(|error| error.into_inner()).clone()
        else {
            let _ = self.tx.send(BackendMessage::OperationFailed(
                "Open an album, playlist, podcast, or audiobook first.".into(),
            ));
            return;
        };
        let tx = self.tx.clone();
        encore_core::rt::spawn(async move {
            let collection = encore_core::downloads::store::Collection {
                id: playback.context.id,
                kind: playback.context.kind,
                title: playback.context.title,
                subtitle: playback.context.subtitle,
                thumbnail: playback.context.thumbnail,
            };
            match manager.add(collection, Some(playback.songs)).await {
                Ok(()) => {
                    let _ =
                        tx.send(BackendMessage::OperationSucceeded("Added to Downloads".into()));
                    let _ = tx.send(BackendMessage::DownloadsUpdated(downloads_data(&state)));
                }
                Err(error) => {
                    let _ = tx.send(BackendMessage::OperationFailed(error));
                }
            }
        });
    }

    pub fn remove_download(&self, id: String) {
        if let Some(manager) = encore_core::downloads::mgr() {
            manager.remove(&id);
        }
        self.refresh_downloads();
    }

    pub fn remove_all_downloads(&self) {
        if let Some(manager) = encore_core::downloads::mgr() {
            manager.remove_all();
        }
        self.refresh_downloads();
    }

    pub fn retry_downloads(&self) {
        if let Some(manager) = encore_core::downloads::mgr() {
            manager.retry();
        }
        self.refresh_downloads();
    }

    pub fn set_offline_mode(&self, offline: bool) {
        encore_core::downloads::set_offline_mode(offline);
        self.refresh_downloads();
    }

    pub fn set_download_quality(&self, quality: String) {
        let Some(state) = self.state() else { return };
        let quality = match quality.as_str() {
            "LOW" | "MEDIUM" | "HIGH" => quality,
            _ => "HIGH".into(),
        };
        state.db.set_setting(encore_core::downloads::SET_QUALITY, &quality);
        self.refresh_downloads();
    }

    pub fn set_download_metered(&self, allowed: bool) {
        if let Some(manager) = encore_core::downloads::mgr() {
            manager.set_allow_metered(allowed);
        }
        self.refresh_downloads();
    }

    pub fn set_auto_cache(&self, enabled: bool) {
        if let Some(manager) = encore_core::downloads::mgr() {
            manager.set_auto_cache(enabled);
        }
        self.refresh_downloads();
    }

    pub fn set_auto_cache_limit(&self, limit: usize) {
        if let Some(manager) = encore_core::downloads::mgr() {
            manager.set_auto_cache_limit(limit);
        }
        self.refresh_downloads();
    }

    #[cfg(target_os = "windows")]
    pub fn move_downloads(&self, path: String) {
        let Some(state) = self.state() else { return };
        let Some(manager) = encore_core::downloads::mgr().cloned() else {
            let _ = self.tx.send(BackendMessage::OperationFailed(
                "The downloads manager is still starting.".into(),
            ));
            return;
        };
        let tx = self.tx.clone();
        std::thread::Builder::new()
            .name("ztunes-move-downloads".into())
            .spawn(move || match manager.move_to(PathBuf::from(path)) {
                Ok(()) => {
                    let _ = tx.send(BackendMessage::OperationSucceeded(
                        "Download location updated".into(),
                    ));
                    let _ = tx.send(BackendMessage::DownloadsUpdated(downloads_data(&state)));
                }
                Err(error) => {
                    let _ = tx.send(BackendMessage::OperationFailed(error));
                }
            })
            .ok();
    }

    pub fn refresh_account(&self) {
        let Some(state) = self.state() else { return };
        spawn_account(state, self.tx.clone());
    }

    pub fn start_sign_in(&self, add_account: bool, account_hint: Option<String>) {
        let Some(state) = self.state() else {
            let _ = self.tx.send(BackendMessage::OperationFailed(
                "The music core is still starting.".into(),
            ));
            return;
        };
        self.signin.open_login(state, add_account, account_hint);
    }

    pub fn cancel_sign_in(&self) {
        self.signin.cancel_login();
    }

    pub fn sign_out(&self) {
        self.signin.cancel_login();
        let Some(state) = self.state() else { return };
        let tx = self.tx.clone();
        encore_core::rt::spawn(async move {
            match encore_core::api::sign_out(&state).await {
                Ok(()) => {
                    let _ = tx.send(BackendMessage::OperationSucceeded("Signed out".into()));
                    spawn_account(state.clone(), tx.clone());
                    spawn_initial_data(state, tx);
                }
                Err(error) => {
                    let _ = tx.send(BackendMessage::OperationFailed(error));
                }
            }
        });
    }

    pub fn switch_account_identity(&self, selection_key: String) {
        let Some(state) = self.state() else { return };
        let tx = self.tx.clone();
        encore_core::rt::spawn(async move {
            match encore_core::api::switch_account(&state, selection_key).await {
                Ok(_) => {
                    let _ = tx.send(BackendMessage::OperationSucceeded(
                        "YouTube identity switched".into(),
                    ));
                    spawn_account(state.clone(), tx.clone());
                    spawn_initial_data(state.clone(), tx.clone());
                    spawn_settings(state, tx);
                }
                Err(error) => {
                    let _ = tx.send(BackendMessage::OperationFailed(error));
                }
            }
        });
    }

    pub fn switch_google_account(&self, id: String) {
        let Some(state) = self.state() else { return };
        let tx = self.tx.clone();
        encore_core::rt::spawn(async move {
            match encore_core::api::switch_google_account(&state, id).await {
                Ok(_) => {
                    let _ = tx
                        .send(BackendMessage::OperationSucceeded("Google account switched".into()));
                    spawn_account(state.clone(), tx.clone());
                    spawn_initial_data(state.clone(), tx.clone());
                    spawn_settings(state, tx);
                }
                Err(error) => {
                    let _ = tx.send(BackendMessage::OperationFailed(error));
                }
            }
        });
    }

    pub fn remove_google_account(&self, id: String) {
        let Some(state) = self.state() else { return };
        let tx = self.tx.clone();
        encore_core::rt::spawn(async move {
            match encore_core::api::remove_google_account(&state, id).await {
                Ok(()) => {
                    let _ = tx.send(BackendMessage::OperationSucceeded(
                        "Saved Google account removed".into(),
                    ));
                    spawn_account(state.clone(), tx.clone());
                    spawn_initial_data(state.clone(), tx.clone());
                    spawn_settings(state, tx);
                }
                Err(error) => {
                    let _ = tx.send(BackendMessage::OperationFailed(error));
                }
            }
        });
    }

    pub fn refresh_library_page(&self, filter: String, sort: String, folder_id: String) {
        let Some(state) = self.state() else { return };
        let tx = self.tx.clone();
        encore_core::rt::spawn(async move {
            let folder_id = if folder_id.is_empty() { "__all__".into() } else { folder_id };
            let result = match filter.as_str() {
                "Albums" => encore_core::api::get_library_albums(&state).await,
                "Artists" => encore_core::api::get_library_artists(&state).await,
                _ => encore_core::api::get_library(&state).await,
            };
            let raw_folders = if filter == "Playlists" {
                encore_core::library::lib_folders(&state).await
            } else {
                Ok(Vec::new())
            };
            let data = match (result, raw_folders) {
                (Ok(mut items), Ok(raw_folders)) => {
                    if filter == "Playlists" {
                        let assigned: std::collections::HashSet<&str> = raw_folders
                            .iter()
                            .flat_map(|folder| folder.items.iter().map(String::as_str))
                            .collect();
                        if folder_id == "__root__" {
                            items.retain(|item| !assigned.contains(item.id.as_str()));
                        } else if folder_id != "__all__" {
                            if let Some(folder) =
                                raw_folders.iter().find(|folder| folder.id == folder_id)
                            {
                                let wanted: std::collections::HashSet<&str> =
                                    folder.items.iter().map(String::as_str).collect();
                                items.retain(|item| wanted.contains(item.id.as_str()));
                            } else {
                                items.clear();
                            }
                        }
                    }
                    if sort == "A–Z" {
                        items.sort_by_cached_key(|item| item.title.to_lowercase());
                    } else if sort == "Z–A" {
                        items.sort_by_cached_key(|item| {
                            std::cmp::Reverse(item.title.to_lowercase())
                        });
                    }
                    let cards = items
                        .into_iter()
                        .enumerate()
                        .map(|(index, item)| card_from_browse(item, index))
                        .collect();
                    let cards = cache_cards(cards).await;
                    let notice = if !cards.is_empty() {
                        String::new()
                    } else if filter == "Playlists" && folder_id == "__root__" {
                        "No playlists are at the Library root.".into()
                    } else if filter == "Playlists" && folder_id != "__all__" {
                        "This folder has no playlists.".into()
                    } else if state.it.is_logged_in() {
                        format!("No {} are saved in your library.", filter.to_ascii_lowercase())
                    } else {
                        format!(
                            "Sign in to load account {}. Local playlists and liked songs remain available.",
                            filter.to_ascii_lowercase()
                        )
                    };
                    LibraryPageData {
                        filter: filter.clone(),
                        folder_id,
                        notice,
                        folders: library_folder_rows(&raw_folders),
                        cards,
                    }
                }
                (Err(error), _) | (_, Err(error)) => LibraryPageData {
                    filter,
                    folder_id,
                    notice: format!("Could not load this library view: {error}"),
                    folders: Vec::new(),
                    cards: Vec::new(),
                },
            };
            let _ = tx.send(BackendMessage::LibraryPageUpdated(data));
        });
    }

    pub fn create_library_folder(
        &self,
        name: String,
        parent_id: String,
        sort: String,
        view_id: String,
    ) {
        let Some(state) = self.state() else { return };
        let backend = self.clone();
        encore_core::rt::spawn(async move {
            let parent_id = concrete_folder_id(parent_id);
            match encore_core::library::lib_folder_create(&state, Some(name), parent_id).await {
                Ok(_) => {
                    let _ = backend
                        .tx
                        .send(BackendMessage::OperationSucceeded("Folder created".into()));
                    backend.refresh_library_page("Playlists".into(), sort, view_id);
                    backend.refresh_initial_data();
                }
                Err(error) => {
                    let _ = backend.tx.send(BackendMessage::OperationFailed(error));
                }
            }
        });
    }

    pub fn rename_library_folder(&self, id: String, name: String, sort: String, view_id: String) {
        let Some(state) = self.state() else { return };
        let backend = self.clone();
        encore_core::rt::spawn(async move {
            match encore_core::library::lib_folder_rename(&state, id, name).await {
                Ok(_) => {
                    let _ = backend
                        .tx
                        .send(BackendMessage::OperationSucceeded("Folder renamed".into()));
                    backend.refresh_library_page("Playlists".into(), sort, view_id);
                }
                Err(error) => {
                    let _ = backend.tx.send(BackendMessage::OperationFailed(error));
                }
            }
        });
    }

    pub fn delete_library_folder(&self, id: String, sort: String, view_id: String) {
        let Some(state) = self.state() else { return };
        let backend = self.clone();
        encore_core::rt::spawn(async move {
            match encore_core::library::lib_folder_delete(&state, id).await {
                Ok(_) => {
                    let _ = backend.tx.send(BackendMessage::OperationSucceeded(
                        "Folder deleted; its contents were moved up one level.".into(),
                    ));
                    backend.refresh_library_page("Playlists".into(), sort, view_id);
                    backend.refresh_initial_data();
                }
                Err(error) => {
                    let _ = backend.tx.send(BackendMessage::OperationFailed(error));
                }
            }
        });
    }

    pub fn move_library_playlist(
        &self,
        item_id: String,
        folder_id: String,
        sort: String,
        view_id: String,
    ) {
        if item_id == encore_core::library::LIKED_ID || item_id == encore_core::state::ON_REPEAT_ID
        {
            let _ = self.tx.send(BackendMessage::OperationFailed(
                "This automatic playlist cannot be moved into a folder.".into(),
            ));
            return;
        }
        let Some(state) = self.state() else { return };
        let backend = self.clone();
        encore_core::rt::spawn(async move {
            let folder_id = concrete_folder_id(folder_id);
            match encore_core::library::lib_folder_set_item(&state, item_id, folder_id, None).await
            {
                Ok(_) => {
                    let _ = backend
                        .tx
                        .send(BackendMessage::OperationSucceeded("Playlist moved".into()));
                    backend.refresh_library_page("Playlists".into(), sort, view_id);
                    backend.refresh_initial_data();
                }
                Err(error) => {
                    let _ = backend.tx.send(BackendMessage::OperationFailed(error));
                }
            }
        });
    }

    pub fn refresh_history(&self) {
        let Some(state) = self.state() else { return };
        let tx = self.tx.clone();
        encore_core::rt::spawn(async move {
            let data = match encore_core::api::get_history(&state).await {
                Ok(groups) => {
                    let mut rows = Vec::new();
                    for group in groups {
                        for (index, song) in group.items.into_iter().enumerate() {
                            let mut track = track_rows(std::slice::from_ref(&song))
                                .into_iter()
                                .next()
                                .unwrap_or_else(|| TrackRow {
                                    id: song.video_id.clone(),
                                    title: song.title.clone(),
                                    artists: song.artists.clone(),
                                    duration: song.duration.clone().unwrap_or_default(),
                                    payload: serde_json::to_string(&song).unwrap_or_default(),
                                    explicit: song.explicit,
                                    saved: false,
                                    played: false,
                                    progress: 0.0,
                                    progress_label: String::new(),
                                });
                            track.progress_label = String::new();
                            rows.push(HistoryRow {
                                heading: if index == 0 {
                                    group.title.clone()
                                } else {
                                    String::new()
                                },
                                track,
                            });
                        }
                    }
                    HistoryData {
                        notice: if rows.is_empty() {
                            if state.it.is_logged_in() {
                                "Your YouTube Music play history is empty.".into()
                            } else {
                                "Sign in to load your YouTube Music play history.".into()
                            }
                        } else {
                            String::new()
                        },
                        rows,
                    }
                }
                Err(error) => HistoryData {
                    notice: format!("Could not load play history: {error}"),
                    ..Default::default()
                },
            };
            let _ = tx.send(BackendMessage::HistoryUpdated(data));
        });
    }

    pub fn refresh_stats(&self, period: String) {
        let Some(state) = self.state() else { return };
        let tx = self.tx.clone();
        encore_core::rt::spawn(async move {
            let days = match period.as_str() {
                "4 weeks" => 28,
                "6 months" => 183,
                "1 year" => 365,
                _ => 0,
            };
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|duration| duration.as_secs() as i64)
                .unwrap_or_default();
            let since = if days == 0 { 0 } else { now.saturating_sub(days * 86_400) };
            let stats = encore_core::api::listening_stats(&state, since);
            let top_tracks = stats
                .top_songs
                .iter()
                .map(|top| {
                    let song = &top.song;
                    TrackRow {
                        id: song.video_id.clone(),
                        title: song.title.clone(),
                        artists: song.artists.clone(),
                        duration: song.duration.clone().unwrap_or_default(),
                        payload: serde_json::to_string(song).unwrap_or_default(),
                        explicit: song.explicit,
                        saved: false,
                        played: false,
                        progress: 0.0,
                        progress_label: format!(
                            "{} plays · {} listened",
                            top.plays,
                            listening_time(top.secs)
                        ),
                    }
                })
                .collect();
            let mut top_cards = Vec::new();
            for artist in stats.top_artists {
                top_cards.push(CardRow {
                    kind: "artist".into(),
                    id: artist.id.unwrap_or_default(),
                    title: artist.name,
                    subtitle: format!("{} plays · {}", artist.plays, listening_time(artist.secs)),
                    payload: String::new(),
                    artwork: artist.thumbnail,
                    palette: top_cards.len(),
                    round: true,
                });
            }
            for album in stats.top_albums {
                top_cards.push(CardRow {
                    kind: "album".into(),
                    id: album.id,
                    title: album.title,
                    subtitle: format!("{} · {}", album.artist, listening_time(album.secs)),
                    payload: String::new(),
                    artwork: album.thumbnail,
                    palette: top_cards.len(),
                    round: false,
                });
            }
            let top_cards = cache_cards(top_cards).await;
            let data = StatsData {
                notice: if stats.plays == 0 {
                    "Your listening activity will appear here after you play something.".into()
                } else {
                    String::new()
                },
                listening: listening_time(stats.secs),
                plays: stats.plays,
                songs: stats.songs,
                artists: stats.artists,
                episodes: stats.episodes,
                streak: stats.streak,
                best_streak: stats.best_streak,
                top_tracks,
                top_cards,
            };
            let _ = tx.send(BackendMessage::StatsUpdated(data));
        });
    }

    pub fn clear_listening_history(&self) {
        let Some(state) = self.state() else { return };
        encore_core::api::clear_listening_history(&state);
        let _ =
            self.tx.send(BackendMessage::OperationSucceeded("Listening history cleared".into()));
        self.refresh_stats("All time".into());
    }

    pub fn refresh_equalizer(&self) {
        let Some(state) = self.state() else { return };
        let tx = self.tx.clone();
        encore_core::rt::spawn(async move {
            let data = match encore_core::audio::audio_settings(&state).await {
                Ok(settings) => equalizer_data(settings.eq),
                Err(error) => EqualizerData {
                    notice: format!("Could not read the equalizer: {error}"),
                    ..Default::default()
                },
            };
            let _ = tx.send(BackendMessage::EqualizerUpdated(data));
        });
    }

    pub fn set_equalizer_enabled(&self, enabled: bool) {
        let Some(state) = self.state() else { return };
        let tx = self.tx.clone();
        encore_core::rt::spawn(async move {
            match encore_core::audio::audio_settings(&state).await {
                Ok(settings) => {
                    match encore_core::audio::set_eq(&state, enabled, settings.eq.gains, true).await
                    {
                        Ok(eq) => {
                            let _ = tx.send(BackendMessage::EqualizerUpdated(equalizer_data(eq)));
                        }
                        Err(error) => {
                            let _ = tx.send(BackendMessage::OperationFailed(error));
                        }
                    }
                }
                Err(error) => {
                    let _ = tx.send(BackendMessage::OperationFailed(error));
                }
            }
        });
    }

    pub fn cycle_equalizer_preset(&self) {
        let Some(state) = self.state() else { return };
        let tx = self.tx.clone();
        encore_core::rt::spawn(async move {
            let current = encore_core::audio::audio_settings(&state)
                .await
                .ok()
                .and_then(|settings| settings.eq.preset.map(str::to_owned));
            let info = encore_core::audio::audio_eq_info();
            if info.presets.is_empty() {
                return;
            }
            let index = current
                .as_deref()
                .and_then(|name| info.presets.iter().position(|preset| preset.name == name))
                .map(|index| (index + 1) % info.presets.len())
                .unwrap_or(0);
            match encore_core::audio::set_eq_preset(&state, info.presets[index].name.to_owned())
                .await
            {
                Ok(eq) => {
                    let _ = tx.send(BackendMessage::EqualizerUpdated(equalizer_data(eq)));
                }
                Err(error) => {
                    let _ = tx.send(BackendMessage::OperationFailed(error));
                }
            }
        });
    }

    pub fn adjust_equalizer_band(&self, index: usize, delta: f64) {
        let Some(state) = self.state() else { return };
        let tx = self.tx.clone();
        encore_core::rt::spawn(async move {
            let Ok(settings) = encore_core::audio::audio_settings(&state).await else { return };
            let mut gains = settings.eq.gains;
            let Some(gain) = gains.get_mut(index) else { return };
            *gain += delta;
            match encore_core::audio::set_eq(&state, true, gains, true).await {
                Ok(eq) => {
                    let _ = tx.send(BackendMessage::EqualizerUpdated(equalizer_data(eq)));
                }
                Err(error) => {
                    let _ = tx.send(BackendMessage::OperationFailed(error));
                }
            }
        });
    }

    pub fn refresh_sleep_timer(&self) {
        let tx = self.tx.clone();
        encore_core::rt::spawn(async move {
            match encore_core::audio::sleep_timer().await {
                Ok(sleep) => {
                    let _ = tx.send(BackendMessage::SleepTimerUpdated(sleep_timer_data(sleep)));
                }
                Err(error) => {
                    let _ = tx.send(BackendMessage::OperationFailed(error));
                }
            }
        });
    }

    pub fn set_sleep_timer(&self, minutes: f64, end_of_track: bool) {
        let Some(state) = self.state() else { return };
        let tx = self.tx.clone();
        encore_core::rt::spawn(async move {
            let minutes = (!end_of_track).then_some(minutes);
            match encore_core::audio::set_sleep_timer(&state, minutes, end_of_track).await {
                Ok(sleep) => {
                    let _ = tx.send(BackendMessage::SleepTimerUpdated(sleep_timer_data(sleep)));
                }
                Err(error) => {
                    let _ = tx.send(BackendMessage::OperationFailed(error));
                }
            }
        });
    }

    pub fn cancel_sleep_timer(&self) {
        let Some(state) = self.state() else { return };
        let tx = self.tx.clone();
        encore_core::rt::spawn(async move {
            match encore_core::audio::cancel_sleep_timer(&state).await {
                Ok(sleep) => {
                    let _ = tx.send(BackendMessage::SleepTimerUpdated(sleep_timer_data(sleep)));
                }
                Err(error) => {
                    let _ = tx.send(BackendMessage::OperationFailed(error));
                }
            }
        });
    }

    pub fn refresh_devices(&self) {
        let Some(state) = self.state() else { return };
        let tx = self.tx.clone();
        encore_core::rt::spawn(async move {
            let data = match encore_core::audio::audio_devices(&state).await {
                Ok(devices) => devices_data(devices),
                Err(error) => DevicesData {
                    notice: format!("Could not read audio devices: {error}"),
                    ..Default::default()
                },
            };
            let _ = tx.send(BackendMessage::DevicesUpdated(data));
        });
    }

    pub fn set_audio_device(&self, name: String) {
        let Some(state) = self.state() else { return };
        let tx = self.tx.clone();
        encore_core::rt::spawn(async move {
            match encore_core::audio::set_audio_device(&state, name).await {
                Ok(devices) => {
                    let _ = tx.send(BackendMessage::DevicesUpdated(devices_data(devices)));
                }
                Err(error) => {
                    let _ = tx.send(BackendMessage::OperationFailed(error));
                }
            }
        });
    }

    pub fn set_episode_saved(&self, id: String, saved: bool) {
        let Some(state) = self.state() else { return };
        let backend = self.clone();
        encore_core::rt::spawn(async move {
            let conn = state.db.podcasts_conn();
            let result = encore_core::podcasts::store::get_episode(&conn, &id)
                .ok_or_else(|| "Episode metadata is not available yet.".to_string())
                .and_then(|episode| {
                    encore_core::podcasts::store::set_saved(&conn, &episode, saved)
                        .map_err(|error| error.to_string())
                });
            match result {
                Ok(()) => {
                    let _ = backend.tx.send(BackendMessage::OperationSucceeded(
                        if saved { "Saved episode" } else { "Removed saved episode" }.into(),
                    ));
                    backend.refresh_entity_progress();
                }
                Err(error) => {
                    let _ = backend.tx.send(BackendMessage::OperationFailed(error));
                }
            }
        });
    }

    pub fn set_episode_played(&self, id: String, played: bool) {
        let Some(state) = self.state() else { return };
        let backend = self.clone();
        encore_core::rt::spawn(async move {
            match encore_core::podcasts::store::set_played(&state.db.podcasts_conn(), &id, played)
                .map_err(|error| error.to_string())
            {
                Ok(()) => {
                    let _ = backend.tx.send(BackendMessage::OperationSucceeded(
                        if played { "Marked played" } else { "Marked unplayed" }.into(),
                    ));
                    backend.refresh_entity_progress();
                }
                Err(error) => {
                    let _ = backend.tx.send(BackendMessage::OperationFailed(error));
                }
            }
        });
    }

    pub fn download_episode(&self, id: String) {
        let Some(state) = self.state() else { return };
        let Some(manager) = encore_core::downloads::mgr().cloned() else {
            let _ = self.tx.send(BackendMessage::OperationFailed(
                "The downloads manager is still starting.".into(),
            ));
            return;
        };
        let song = self
            .entity_playback
            .read()
            .unwrap_or_else(|error| error.into_inner())
            .as_ref()
            .and_then(|playback| playback.songs.iter().find(|song| song.video_id == id).cloned());
        let Some(song) = song else {
            let _ = self
                .tx
                .send(BackendMessage::OperationFailed("Episode is no longer on this page.".into()));
            return;
        };
        let tx = self.tx.clone();
        encore_core::rt::spawn(async move {
            let collection = encore_core::downloads::store::Collection {
                id: song.video_id.clone(),
                kind: "episode".into(),
                title: song.title.clone(),
                subtitle: (!song.artists.is_empty()).then(|| song.artists.clone()),
                thumbnail: song.thumbnail.clone(),
            };
            match manager.add(collection, Some(vec![song])).await {
                Ok(()) => {
                    let _ = tx.send(BackendMessage::OperationSucceeded(
                        "Episode added to Downloads".into(),
                    ));
                    let _ = tx.send(BackendMessage::DownloadsUpdated(downloads_data(&state)));
                }
                Err(error) => {
                    let _ = tx.send(BackendMessage::OperationFailed(error));
                }
            }
        });
    }

    pub fn set_entity_saved(&self, kind: String, id: String, saved: bool) {
        let Some(state) = self.state() else { return };
        let source_id = self
            .entity_playback
            .read()
            .unwrap_or_else(|error| error.into_inner())
            .as_ref()
            .filter(|playback| playback.context.kind == kind && playback.context.id == id)
            .and_then(|playback| playback.source_id.clone());
        let tx = self.tx.clone();
        encore_core::rt::spawn(async move {
            let result = match kind.as_str() {
                "album" => match source_id {
                    Some(playlist_id) => {
                        encore_core::api::set_album_saved(&state, playlist_id, saved).await
                    }
                    None => Err("This album does not expose a library action.".into()),
                },
                "artist" => encore_core::api::subscribe(&state, id.clone(), saved).await,
                "podcast" if saved => {
                    match encore_core::podcasts::api::podcast_show(&state, id.clone(), None).await {
                        Ok(page) => encore_core::podcasts::api::podcast_follow(&state, page.show)
                            .await
                            .map(|_| ()),
                        Err(error) => Err(error),
                    }
                }
                "podcast" => encore_core::podcasts::store::unfollow(&state.db.podcasts_conn(), &id)
                    .map_err(|error| error.to_string()),
                "audiobook" => {
                    match encore_core::audiobooks::api::audiobook_page(&state, id).await {
                        Ok(page) => {
                            encore_core::audiobooks::api::audiobook_save(&state, page.book, saved)
                                .map(|_| ())
                        }
                        Err(error) => Err(error),
                    }
                }
                _ => Err("That library action is not available here yet.".into()),
            };
            match result {
                Ok(()) => {
                    let _ = tx.send(BackendMessage::EntitySavedUpdated(saved));
                }
                Err(error) => {
                    let _ = tx.send(BackendMessage::OperationFailed(error));
                }
            }
        });
    }

    pub fn create_playlist(
        &self,
        title: String,
        description: String,
        local: bool,
        folder_id: String,
    ) {
        let Some(state) = self.state() else { return };
        let backend = self.clone();
        encore_core::rt::spawn(async move {
            match encore_core::api::create_playlist(&state, title.clone(), Some(local)).await {
                Ok(id) => {
                    if !description.trim().is_empty() {
                        let _ = encore_core::api::edit_playlist_details(
                            &state,
                            id.clone(),
                            None,
                            Some(description),
                            None,
                        )
                        .await;
                    }
                    let mut message = "Playlist created".to_owned();
                    if let Some(folder_id) = concrete_folder_id(folder_id) {
                        if let Err(error) = encore_core::library::lib_folder_set_item(
                            &state,
                            id.clone(),
                            Some(folder_id),
                            None,
                        )
                        .await
                        {
                            message = format!(
                                "Playlist created, but it could not be moved into the folder: {error}"
                            );
                        }
                    }
                    let _ = backend.tx.send(BackendMessage::OperationSucceeded(message));
                    backend.refresh_initial_data();
                    backend.load_entity("playlist".into(), id, title);
                }
                Err(error) => {
                    let _ = backend.tx.send(BackendMessage::OperationFailed(error));
                }
            }
        });
    }

    pub fn edit_current_playlist(&self, title: String, description: String) {
        let Some(state) = self.state() else { return };
        let Some(playback) =
            self.entity_playback.read().unwrap_or_else(|error| error.into_inner()).clone()
        else {
            return;
        };
        if !matches!(playback.context.kind.as_str(), "playlist" | "liked") {
            return;
        }
        let backend = self.clone();
        encore_core::rt::spawn(async move {
            match encore_core::api::edit_playlist_details(
                &state,
                playback.context.id.clone(),
                Some(title.clone()),
                Some(description),
                None,
            )
            .await
            {
                Ok(()) => {
                    let _ = backend
                        .tx
                        .send(BackendMessage::OperationSucceeded("Playlist updated".into()));
                    backend.refresh_initial_data();
                    backend.load_entity("playlist".into(), playback.context.id, title);
                }
                Err(error) => {
                    let _ = backend.tx.send(BackendMessage::OperationFailed(error));
                }
            }
        });
    }

    pub fn delete_current_playlist(&self) {
        let Some(state) = self.state() else { return };
        let Some(playback) =
            self.entity_playback.read().unwrap_or_else(|error| error.into_inner()).clone()
        else {
            return;
        };
        if playback.context.kind != "playlist" {
            return;
        }
        let backend = self.clone();
        encore_core::rt::spawn(async move {
            match encore_core::api::delete_playlist(&state, playback.context.id.clone()).await {
                Ok(()) => {
                    *backend.entity_playback.write().unwrap_or_else(|error| error.into_inner()) =
                        None;
                    let _ = backend.tx.send(BackendMessage::PlaylistDeleted);
                    let _ = backend
                        .tx
                        .send(BackendMessage::OperationSucceeded("Playlist deleted".into()));
                    backend.refresh_initial_data();
                }
                Err(error) => {
                    let _ = backend.tx.send(BackendMessage::OperationFailed(error));
                }
            }
        });
    }

    pub fn remove_current_playlist_track(&self, payload: String) {
        let Ok(song) = serde_json::from_str::<SongItem>(&payload) else { return };
        let Some(set_video_id) = song.set_video_id.clone() else {
            let _ = self.tx.send(BackendMessage::OperationFailed(
                "This playlist row does not expose an editable row id.".into(),
            ));
            return;
        };
        let Some(state) = self.state() else { return };
        let Some(playback) =
            self.entity_playback.read().unwrap_or_else(|error| error.into_inner()).clone()
        else {
            return;
        };
        let backend = self.clone();
        encore_core::rt::spawn(async move {
            match encore_core::api::remove_from_playlist(
                &state,
                playback.context.id.clone(),
                song.video_id,
                set_video_id,
            )
            .await
            {
                Ok(()) => {
                    let _ = backend
                        .tx
                        .send(BackendMessage::OperationSucceeded("Removed from playlist".into()));
                    backend.load_entity(
                        "playlist".into(),
                        playback.context.id,
                        playback.context.title,
                    );
                }
                Err(error) => {
                    let _ = backend.tx.send(BackendMessage::OperationFailed(error));
                }
            }
        });
    }

    pub fn move_current_playlist_track(&self, index: usize, direction: i32) {
        let Some(state) = self.state() else { return };
        let Some(playback) =
            self.entity_playback.read().unwrap_or_else(|error| error.into_inner()).clone()
        else {
            return;
        };
        let Some(song) = playback.songs.get(index) else { return };
        let Some(set_video_id) = song.set_video_id.clone() else {
            let _ = self.tx.send(BackendMessage::OperationFailed(
                "This playlist row cannot be reordered.".into(),
            ));
            return;
        };
        let before = if direction < 0 {
            index
                .checked_sub(1)
                .and_then(|target| playback.songs.get(target))
                .and_then(|song| song.set_video_id.clone())
        } else {
            playback.songs.get(index + 2).and_then(|song| song.set_video_id.clone())
        };
        if (direction < 0 && index == 0) || (direction > 0 && index + 1 >= playback.songs.len()) {
            return;
        }
        let backend = self.clone();
        encore_core::rt::spawn(async move {
            match encore_core::api::move_in_playlist(
                &state,
                playback.context.id.clone(),
                set_video_id,
                before,
            )
            .await
            {
                Ok(()) => {
                    backend.load_entity(
                        "playlist".into(),
                        playback.context.id,
                        playback.context.title,
                    );
                }
                Err(error) => {
                    let _ = backend.tx.send(BackendMessage::OperationFailed(error));
                }
            }
        });
    }

    pub fn set_setting(&self, key: String, value: String) {
        let Some(state) = self.state() else { return };
        let tx = self.tx.clone();
        if key == "native_reduce_motion" {
            state.db.set_setting("native_reduce_motion", &value);
            spawn_settings(state, tx);
            return;
        }
        encore_core::rt::spawn(async move {
            match encore_core::api::set_setting(&state, &key, &value).await {
                Ok(()) => spawn_settings(state, tx),
                Err(error) => {
                    let _ = tx.send(BackendMessage::OperationFailed(error));
                }
            }
        });
    }

    pub fn add_payload_to_queue(&self, payload: String, play_next: bool) {
        let Ok(song) = serde_json::from_str::<SongItem>(&payload) else { return };
        let Some(state) = self.state() else { return };
        let tx = self.tx.clone();
        encore_core::rt::spawn(async move {
            let res = if play_next {
                encore_core::api::play_next(&state, vec![song], None).await
            } else {
                encore_core::api::add_to_queue(&state, vec![song], None).await
            };
            match res {
                Ok(()) => {
                    let _ = tx.send(BackendMessage::OperationSucceeded(
                        if play_next { "Playing next" } else { "Added to queue" }.into(),
                    ));
                    spawn_queue_snapshot(state, tx);
                }
                Err(error) => {
                    let _ = tx.send(BackendMessage::OperationFailed(error));
                }
            }
        });
    }

    pub fn add_payload_to_playlist(&self, playlist_id: String, payload: String) {
        let Ok(song) = serde_json::from_str::<SongItem>(&payload) else { return };
        let Some(state) = self.state() else { return };
        let backend = self.clone();
        encore_core::rt::spawn(async move {
            match encore_core::api::add_to_playlist(
                &state,
                playlist_id,
                vec![song.video_id.clone()],
                Some(vec![song]),
            )
            .await
            {
                Ok(()) => {
                    let _ = backend
                        .tx
                        .send(BackendMessage::OperationSucceeded("Added to playlist".into()));
                    backend.refresh_initial_data();
                }
                Err(error) => {
                    let _ = backend.tx.send(BackendMessage::OperationFailed(error));
                }
            }
        });
    }

    pub fn set_podcast_setting(&self, key: String, value: String) {
        let Some(state) = self.state() else { return };
        let update = match key.as_str() {
            "sponsorblock" => serde_json::json!({ "sponsorblock": value == "true" }),
            "country" => serde_json::json!({ "country": value }),
            _ => return,
        };
        encore_core::podcasts::api::podcast_set_settings(&state.db, &update);
        spawn_settings(state, self.tx.clone());
    }

    pub fn set_podcast_index_credentials(&self, key: String, secret: String) {
        let Some(state) = self.state() else { return };
        let key = key.trim();
        let secret = secret.trim();
        if key.is_empty() != secret.is_empty() {
            let _ = self.tx.send(BackendMessage::OperationFailed(
                "Podcast Index requires both an API key and secret.".into(),
            ));
            return;
        }
        let settings = serde_json::json!({
            "podcastindexKey": key,
            "podcastindexSecret": secret,
        });
        let configured =
            encore_core::podcasts::api::podcast_set_settings(&state.db, &settings).podcastindex;
        let _ = self.tx.send(BackendMessage::OperationSucceeded(if configured {
            "Podcast Index credentials saved. The fields remain write-only.".into()
        } else {
            "Podcast Index credentials cleared.".into()
        }));
        spawn_settings(state, self.tx.clone());
    }

    #[cfg(target_os = "windows")]
    pub fn import_podcast_opml(&self, path: String) {
        let Some(state) = self.state() else { return };
        let tx = self.tx.clone();
        encore_core::rt::spawn(async move {
            let result = std::fs::read_to_string(&path)
                .map_err(|error| error.to_string())
                .and_then(|xml| encore_core::podcasts::api::podcast_opml_import(&state, &xml));
            match result {
                Ok(report) => {
                    let _ = tx.send(BackendMessage::OperationSucceeded(format!(
                        "Imported {} of {} podcast feeds ({} already followed)",
                        report.added, report.found, report.already_followed
                    )));
                    spawn_podcasts(state, tx);
                }
                Err(error) => {
                    let _ = tx.send(BackendMessage::OperationFailed(format!(
                        "Could not import OPML: {error}"
                    )));
                }
            }
        });
    }

    #[cfg(target_os = "windows")]
    pub fn export_podcast_opml(&self, path: String) {
        let Some(state) = self.state() else { return };
        let tx = self.tx.clone();
        encore_core::rt::spawn(async move {
            let result = encore_core::podcasts::api::podcast_opml_export(&state.db.podcasts_conn())
                .and_then(|contents| {
                    std::fs::write(&path, contents).map_err(|error| error.to_string())
                });
            match result {
                Ok(()) => {
                    let _ = tx.send(BackendMessage::OperationSucceeded(
                        "Podcast subscriptions exported".into(),
                    ));
                }
                Err(error) => {
                    let _ = tx.send(BackendMessage::OperationFailed(format!(
                        "Could not export OPML: {error}"
                    )));
                }
            }
        });
    }

    pub fn toggle_shuffle(&self) {
        self.spawn_player_command(
            |state| async move { encore_core::api::toggle_shuffle(&state).await },
        );
    }

    pub fn set_repeat(&self, mode: i32) {
        let mode = match mode {
            1 => "all",
            2 => "one",
            _ => "off",
        }
        .to_owned();
        self.spawn_player_command(move |state| async move {
            encore_core::api::set_repeat(&state, mode).await
        });
    }

    pub fn play_queue_index(&self, index: usize) {
        self.spawn_player_command(move |state| async move {
            encore_core::api::play_index(&state, index, None).await
        });
    }

    pub fn remove_queue_index(&self, index: usize) {
        self.spawn_player_command(move |state| async move {
            encore_core::api::remove_from_queue(&state, index).await
        });
    }

    pub fn move_queue_index(&self, from: usize, to: usize) {
        self.spawn_player_command(move |state| async move {
            encore_core::api::move_in_queue(&state, from, to).await
        });
    }

    pub fn clear_queue(&self) {
        self.spawn_player_command(
            |state| async move { encore_core::api::clear_queued(&state).await },
        );
    }

    pub fn back_to_previous(&self) {
        self.spawn_player_command(|state| async move {
            encore_core::api::back_to_previous(&state).await
        });
    }

    pub fn set_autoplay(&self, on: bool) {
        let value = if on { "true" } else { "false" }.to_owned();
        self.spawn_player_command(move |state| async move {
            encore_core::api::set_setting(&state, "autoplay", &value).await
        });
    }

    pub fn rate_current(&self, video_id: String, liked: bool) {
        if video_id.is_empty() {
            return;
        }
        let rating = if liked { innertube::Rating::Like } else { innertube::Rating::Indifferent };
        self.spawn_player_command(move |state| async move {
            encore_core::api::rate(&state, video_id, rating).await
        });
    }

    pub fn search_suggestions(&self, query: String) {
        let query = query.trim().to_owned();
        if query.len() < 2 {
            let _ = self.tx.send(BackendMessage::SearchSuggestionsUpdated {
                query: query.clone(),
                suggestions: Vec::new(),
            });
            let _ = self.tx.send(BackendMessage::SearchPreviewUpdated {
                query,
                songs: Vec::new(),
                cards: Vec::new(),
            });
            return;
        }
        let Some(state) = self.state() else { return };
        let suggestion_state = state.clone();
        let suggestion_query = query.clone();
        let suggestion_tx = self.tx.clone();
        encore_core::rt::spawn(async move {
            let suggestions =
                encore_core::api::search_suggestions(&suggestion_state, suggestion_query.clone())
                    .await
                    .map(|results| {
                        results
                            .queries
                            .into_iter()
                            .take(8)
                            .map(|suggestion| SearchSuggestionRow {
                                text: suggestion.text,
                                history: suggestion.history,
                            })
                            .collect()
                    })
                    .unwrap_or_default();
            let _ = suggestion_tx.send(BackendMessage::SearchSuggestionsUpdated {
                query: suggestion_query,
                suggestions,
            });
        });
        let tx = self.tx.clone();
        encore_core::rt::spawn(async move {
            let Ok(overview) =
                encore_core::search::search_overview(&state, query.clone(), false).await
            else {
                return;
            };
            let mut songs = Vec::new();
            let mut cards = Vec::new();
            for row in overview.dropdown.into_iter().take(10) {
                match row {
                    encore_core::search::DropRow::Song { song } => {
                        if songs.len() < 4 {
                            songs.push(search_song(&song));
                        }
                    }
                    encore_core::search::DropRow::Card { item } => {
                        if cards.len() < 6 {
                            let index = cards.len();
                            cards.push(card_from_browse(item, index));
                        }
                    }
                    encore_core::search::DropRow::Show { show } => {
                        if cards.len() < 6 {
                            cards.push(CardRow {
                                kind: "podcast".into(),
                                id: show.id,
                                title: show.title,
                                subtitle: show.author,
                                payload: String::new(),
                                artwork: show.thumbnail,
                                palette: cards.len(),
                                round: false,
                            });
                        }
                    }
                }
            }
            let cards = cache_cards(cards).await;
            let _ = tx.send(BackendMessage::SearchPreviewUpdated { query, songs, cards });
        });
    }

    pub fn search(&self, query: String) {
        let query = query.trim().to_owned();
        if query.is_empty() {
            return;
        }
        let Some(state) = self.state() else {
            let _ = self.tx.send(BackendMessage::SearchFailed {
                query,
                error: "The music core is still starting".into(),
            });
            return;
        };
        let request = self.search_request.fetch_add(1, Ordering::SeqCst) + 1;
        let latest = self.search_request.clone();
        let continuation_slot = self.search_continuation.clone();
        let tx = self.tx.clone();
        let _ = tx.send(BackendMessage::SearchStarted(query.clone()));
        encore_core::rt::spawn(async move {
            match encore_core::search::search_overview(&state, query.clone(), true).await {
                Ok(result) => {
                    let result_query = result.query.clone();
                    let correction = correction_text(result.correction.as_ref());
                    let continuation = result.songs_continuation.clone();
                    let all_songs = result.songs;
                    let songs = all_songs.iter().take(12).map(search_song).collect();
                    let mut seen = std::collections::HashSet::new();
                    let cards = result
                        .results
                        .top
                        .into_iter()
                        .chain(result.results.artists)
                        .chain(result.results.albums)
                        .chain(result.results.playlists)
                        .filter(|item| item.kind != "song" && item.kind != "episode")
                        .filter(|item| seen.insert(format!("{}:{}", item.kind, item.id)))
                        .take(20)
                        .enumerate()
                        .map(|(index, item)| card_from_browse(item, index))
                        .collect();
                    let cards = cache_cards(cards).await;
                    if latest.load(Ordering::SeqCst) != request {
                        return;
                    }
                    *continuation_slot.write().unwrap_or_else(|error| error.into_inner()) =
                        continuation.clone().map(|continuation| SearchContinuation {
                            typed_query: query.clone(),
                            result_query: result_query.clone(),
                            filter: "All".into(),
                            continuation,
                        });
                    let _ = tx.send(BackendMessage::SearchFinished {
                        query: query.clone(),
                        filter: "All".into(),
                        result_query,
                        correction,
                        songs,
                        cards,
                        append: false,
                        has_more: continuation.is_some(),
                    });
                    let lyric_songs = encore_core::search::search_lyrics(&state, query.clone())
                        .await
                        .into_iter()
                        .map(|result| search_song(&result.song))
                        .collect::<Vec<_>>();
                    if !lyric_songs.is_empty() && latest.load(Ordering::SeqCst) == request {
                        let _ = tx.send(BackendMessage::SearchLyricsUpdated {
                            query,
                            songs: lyric_songs,
                        });
                    }
                }
                Err(error) => {
                    if latest.load(Ordering::SeqCst) == request {
                        let _ = tx.send(BackendMessage::SearchFailed { query, error });
                    }
                }
            }
        });
    }

    pub fn search_filter(&self, query: String, filter: String) {
        let query = query.trim().to_owned();
        if query.is_empty() || filter == "All" || filter == "Podcasts" {
            if filter == "All" {
                self.search(query);
            }
            return;
        }
        let Some(state) = self.state() else { return };
        let api_filter = filter.to_ascii_lowercase();
        let request = self.search_request.fetch_add(1, Ordering::SeqCst) + 1;
        let latest = self.search_request.clone();
        let continuation_slot = self.search_continuation.clone();
        let tx = self.tx.clone();
        let _ = tx.send(BackendMessage::SearchStarted(query.clone()));
        encore_core::rt::spawn(async move {
            match encore_core::search::search_page(&state, query.clone(), api_filter, None).await {
                Ok(page) => {
                    let result_query = page.query.clone();
                    let correction = correction_text(page.correction.as_ref());
                    let continuation = page.continuation.clone();
                    let songs = page.songs.iter().map(search_song).collect();
                    let cards = page
                        .items
                        .into_iter()
                        .enumerate()
                        .map(|(index, item)| card_from_browse(item, index))
                        .collect();
                    let cards = cache_cards(cards).await;
                    if latest.load(Ordering::SeqCst) != request {
                        return;
                    }
                    *continuation_slot.write().unwrap_or_else(|error| error.into_inner()) =
                        continuation.clone().map(|continuation| SearchContinuation {
                            typed_query: query.clone(),
                            result_query: result_query.clone(),
                            filter: filter.clone(),
                            continuation,
                        });
                    let _ = tx.send(BackendMessage::SearchFinished {
                        query,
                        filter,
                        result_query,
                        correction,
                        songs,
                        cards,
                        append: false,
                        has_more: continuation.is_some(),
                    });
                }
                Err(error) => {
                    if latest.load(Ordering::SeqCst) == request {
                        let _ = tx.send(BackendMessage::SearchFailed { query, error });
                    }
                }
            }
        });
    }

    pub fn load_more_search(&self) {
        let continuation =
            self.search_continuation.read().unwrap_or_else(|error| error.into_inner()).clone();
        let Some(current) = continuation else { return };
        let Some(state) = self.state() else { return };
        let request = self.search_request.load(Ordering::SeqCst);
        let latest = self.search_request.clone();
        let continuation_slot = self.search_continuation.clone();
        let tx = self.tx.clone();
        encore_core::rt::spawn(async move {
            let api_filter = if current.filter == "All" {
                "songs".into()
            } else {
                current.filter.to_ascii_lowercase()
            };
            match encore_core::search::search_page(
                &state,
                current.result_query.clone(),
                api_filter,
                Some(current.continuation),
            )
            .await
            {
                Ok(page) => {
                    let result_query = page.query.clone();
                    let next = page.continuation.clone();
                    let songs = page.songs.iter().map(search_song).collect();
                    let cards = page
                        .items
                        .into_iter()
                        .enumerate()
                        .map(|(index, item)| card_from_browse(item, index))
                        .collect();
                    let cards = cache_cards(cards).await;
                    if latest.load(Ordering::SeqCst) != request {
                        return;
                    }
                    *continuation_slot.write().unwrap_or_else(|error| error.into_inner()) =
                        next.clone().map(|continuation| SearchContinuation {
                            typed_query: current.typed_query.clone(),
                            result_query: result_query.clone(),
                            filter: current.filter.clone(),
                            continuation,
                        });
                    let _ = tx.send(BackendMessage::SearchFinished {
                        query: current.typed_query,
                        filter: current.filter,
                        result_query,
                        correction: String::new(),
                        songs,
                        cards,
                        append: true,
                        has_more: next.is_some(),
                    });
                }
                Err(error) => {
                    if latest.load(Ordering::SeqCst) == request {
                        let _ = tx.send(BackendMessage::OperationFailed(format!(
                            "Could not load more search results: {error}"
                        )));
                        let _ = tx.send(BackendMessage::SearchFinished {
                            query: current.typed_query,
                            filter: current.filter,
                            result_query: current.result_query,
                            correction: String::new(),
                            songs: Vec::new(),
                            cards: Vec::new(),
                            append: true,
                            has_more: true,
                        });
                    }
                }
            }
        });
    }

    pub fn search_podcasts(&self, query: String) {
        let query = query.trim().to_owned();
        if query.is_empty() {
            return;
        }
        let Some(state) = self.state() else { return };
        let tx = self.tx.clone();
        encore_core::rt::spawn(async move {
            match encore_core::podcasts::api::podcast_search(
                &state,
                query.clone(),
                Some("shows".into()),
            )
            .await
            {
                Ok(results) => {
                    let cards = results
                        .shows
                        .into_iter()
                        .take(20)
                        .enumerate()
                        .map(|(index, show)| CardRow {
                            kind: "podcast".into(),
                            id: show.id,
                            title: show.title,
                            subtitle: show.author,
                            payload: String::new(),
                            artwork: show.thumbnail,
                            palette: index,
                            round: false,
                        })
                        .collect();
                    let cards = cache_cards(cards).await;
                    let _ = tx.send(BackendMessage::SearchPodcastsFinished { query, cards });
                }
                Err(error) => {
                    let _ = tx.send(BackendMessage::SearchPodcastsFailed { query, error });
                }
            }
        });
    }

    pub fn load_lyrics(&self, video_id: String, title: String, artists: String, duration: f64) {
        if video_id.is_empty() {
            return;
        }
        let Some(state) = self.state() else { return };
        let tx = self.tx.clone();
        let _ = tx.send(BackendMessage::LyricsStarted(video_id.clone()));
        encore_core::rt::spawn(async move {
            let result = encore_core::api::get_lyrics(
                &state,
                video_id.clone(),
                title,
                artists,
                None,
                (duration > 0.0).then_some(duration),
                None,
                None,
            )
            .await;
            let data = match result {
                Ok(Some(lyrics)) => LyricsData {
                    video_id,
                    status: if lyrics.instrumental {
                        "This track is instrumental.".into()
                    } else {
                        String::new()
                    },
                    source: lyrics.source,
                    synced: lyrics.synced,
                    lines: lyrics
                        .lines
                        .into_iter()
                        .map(|line| LyricRow {
                            text: line.text,
                            secondary: line.translation.or(line.romanized).unwrap_or_default(),
                            time_ms: line.time_ms.map(|time| time as i64).unwrap_or(-1),
                            end_time_ms: line.end_time_ms.map(|time| time as i64).unwrap_or(-1),
                        })
                        .collect(),
                },
                Ok(None) => LyricsData {
                    video_id,
                    status: "No lyrics were found for this track.".into(),
                    ..Default::default()
                },
                Err(error) => LyricsData {
                    video_id,
                    status: format!("Could not load lyrics: {error}"),
                    ..Default::default()
                },
            };
            let _ = tx.send(BackendMessage::LyricsUpdated(data));
        });
    }

    pub fn load_episode(&self, id: String) {
        if id.is_empty() {
            return;
        }
        let Some(state) = self.state() else { return };
        let tx = self.tx.clone();
        let _ = tx.send(BackendMessage::EpisodeStarted(id.clone()));
        encore_core::rt::spawn(async move {
            match encore_core::podcasts::api::podcast_episode(&state, id.clone()).await {
                Ok(episode) => {
                    let song = episode.song();
                    let payload = serde_json::to_string(&song).unwrap_or_default();
                    let thumbnail = match episode.thumbnail.as_deref() {
                        Some(url) if url.starts_with("https://") || url.starts_with("http://") => {
                            cache_artwork_url(url).await
                        }
                        Some(path) => Some(path.to_owned()),
                        None => None,
                    };
                    let mut meta = Vec::new();
                    if let Some(published) = episode.published_at {
                        meta.push(published_age(published));
                    }
                    if let Some(duration) = episode.duration_secs {
                        meta.push(encore_core::podcasts::format_duration(duration));
                    }
                    meta.push(if episode.is_video {
                        "Video episode".into()
                    } else {
                        "Podcast episode".into()
                    });
                    let data = EpisodeData {
                        id: episode.id,
                        show_id: episode.show_id.unwrap_or_default(),
                        show_title: episode.show_title,
                        title: episode.title,
                        meta: meta.join(" · "),
                        description: episode
                            .description
                            .as_deref()
                            .map(encore_core::podcasts::sanitize::to_text)
                            .unwrap_or_default(),
                        thumbnail,
                        payload,
                        duration_secs: episode.duration_secs.unwrap_or_default() as f32,
                        progress: episode.progress.fraction.clamp(0.0, 1.0) as f32,
                        saved: episode.saved,
                        played: episode.progress.played,
                    };
                    let _ = tx.send(BackendMessage::EpisodeUpdated(data));
                }
                Err(error) => {
                    let _ = tx.send(BackendMessage::EpisodeFailed { id, error });
                }
            }
        });
    }

    pub fn load_chapters(&self, video_id: String, duration: f64) {
        if video_id.is_empty() {
            return;
        }
        let Some(state) = self.state() else { return };
        let tx = self.tx.clone();
        let _ = tx.send(BackendMessage::ChaptersStarted(video_id.clone()));
        encore_core::rt::spawn(async move {
            let data = match encore_core::podcasts::api::podcast_chapters(
                &state,
                video_id.clone(),
                (duration > 0.0).then_some(duration),
            )
            .await
            {
                Ok(chapters) if chapters.chapters.is_empty() => ChaptersData {
                    status: "No chapters are available for this episode.".into(),
                    ..Default::default()
                },
                Ok(chapters) => ChaptersData {
                    status: if chapters.auto_generated {
                        "These chapters are auto-generated.".into()
                    } else {
                        String::new()
                    },
                    source: chapters.source.map(|source| format!("{source:?}")).unwrap_or_default(),
                    rows: chapters
                        .chapters
                        .into_iter()
                        .map(|chapter| ChapterRow {
                            title: chapter.title,
                            start_label: chapter.start_label,
                            duration_label: chapter.duration_label,
                            start_secs: chapter.start_secs as f32,
                            artwork: chapter.img,
                            url: chapter.url.unwrap_or_default(),
                        })
                        .collect(),
                },
                Err(error) => ChaptersData {
                    status: format!("Could not load chapters: {error}"),
                    ..Default::default()
                },
            };
            let data = cache_chapter_artwork(data).await;
            let _ = tx.send(BackendMessage::ChaptersUpdated { video_id, data });
        });
    }

    pub fn load_entity(&self, kind: String, id: String, title: String) {
        if kind == "song" || kind == "episode" {
            return;
        }
        let Some(state) = self.state() else {
            let _ = self.tx.send(BackendMessage::EntityFailed {
                kind,
                title,
                error: "The music core is still starting".into(),
            });
            return;
        };
        let tx = self.tx.clone();
        let playback_slot = self.entity_playback.clone();
        let request_counter = self.entity_request.clone();
        let request = request_counter.fetch_add(1, Ordering::SeqCst) + 1;
        *playback_slot.write().unwrap_or_else(|e| e.into_inner()) = None;
        let _ = tx.send(BackendMessage::EntityStarted { kind: kind.clone(), title: title.clone() });
        encore_core::rt::spawn(async move {
            let result = load_entity_data(&state, &kind, id, &title).await;
            if request_counter.load(Ordering::SeqCst) != request {
                return;
            }
            match result {
                Ok((entity, songs)) => {
                    let entity = cache_entity_artwork(entity).await;
                    let resume_index = if entity.context_kind == "audiobook" {
                        let conn = state.db.podcasts_conn();
                        let chapters = songs
                            .iter()
                            .filter_map(|song| {
                                encore_core::podcasts::store::get_episode(&conn, &song.video_id)
                            })
                            .collect::<Vec<_>>();
                        encore_core::audiobooks::resume(&chapters).index
                    } else {
                        0
                    };
                    let playback = EntityPlayback {
                        songs,
                        track_rows: entity.tracks.clone(),
                        resume_index,
                        source_id: entity.source_id.clone(),
                        source_name: entity.title.clone(),
                        continuation: entity.continuation.clone(),
                        context: encore_core::polish::context::PlayContext {
                            kind: entity.context_kind.clone(),
                            id: entity.id.clone(),
                            title: entity.title.clone(),
                            subtitle: (!entity.subtitle.is_empty())
                                .then(|| entity.subtitle.clone()),
                            thumbnail: entity.thumbnail.clone(),
                            params: None,
                        },
                    };
                    *playback_slot.write().unwrap_or_else(|e| e.into_inner()) = Some(playback);
                    let _ = tx.send(BackendMessage::EntityFinished(entity));
                }
                Err(error) => {
                    let _ = tx.send(BackendMessage::EntityFailed { kind, title, error });
                }
            }
        });
    }

    pub fn start_radio(&self, kind: String, id: String, title: String) {
        let Some(state) = self.state() else { return };
        let radio_kind = if kind == "mix" { "artist".to_owned() } else { "song".to_owned() };
        encore_core::rt::spawn(async move {
            let _ = encore_core::api::start_radio(&state, radio_kind, id, Some(title), None).await;
        });
    }

    pub fn play_payload(&self, payload: String) {
        let Ok(song) = serde_json::from_str::<SongItem>(&payload) else { return };
        let Some(state) = self.state() else { return };
        encore_core::rt::spawn(async move {
            let _ = encore_core::api::play_single(&state, song, None).await;
        });
    }

    pub fn play_payload_at(&self, payload: String, start: f64) {
        let Ok(song) = serde_json::from_str::<SongItem>(&payload) else { return };
        let Some(state) = self.state() else { return };
        encore_core::rt::spawn(async move {
            if encore_core::api::play_single(&state, song, None).await.is_ok() {
                let _ = encore_core::api::play_index(&state, 0, Some(start.max(0.0))).await;
            }
        });
    }

    pub fn refresh_entity_progress(&self) {
        let Some(state) = self.state() else { return };
        let mut slot = self.entity_playback.write().unwrap_or_else(|error| error.into_inner());
        let Some(playback) = slot.as_mut() else { return };
        if !matches!(playback.context.kind.as_str(), "podcast" | "audiobook") {
            return;
        }
        let conn = state.db.podcasts_conn();
        let episodes = playback
            .songs
            .iter()
            .filter_map(|song| encore_core::podcasts::store::get_episode(&conn, &song.video_id))
            .collect::<Vec<_>>();
        if episodes.len() != playback.songs.len() {
            return;
        }
        playback.track_rows = episode_track_rows(&episodes);
        let _ = self.tx.send(BackendMessage::EntityTracksUpdated {
            tracks: playback.track_rows.clone(),
            has_more: playback.continuation.is_some(),
        });
    }

    pub fn resume_entity(&self) {
        let start = self
            .entity_playback
            .read()
            .unwrap_or_else(|error| error.into_inner())
            .as_ref()
            .map(|playback| playback.resume_index)
            .unwrap_or(0);
        self.play_entity(start);
    }

    pub fn load_more_entity(&self) {
        let Some(snapshot) =
            self.entity_playback.read().unwrap_or_else(|error| error.into_inner()).clone()
        else {
            return;
        };
        let Some(token) = snapshot.continuation.clone() else { return };
        let Some(state) = self.state() else { return };
        let playback_slot = self.entity_playback.clone();
        let tx = self.tx.clone();
        encore_core::rt::spawn(async move {
            let result: Result<(Vec<SongItem>, Vec<TrackRow>, Option<String>), String> =
                if snapshot.context.kind == "podcast" {
                    encore_core::podcasts::api::podcast_show_more(
                        &state,
                        snapshot.context.id.clone(),
                        token.clone(),
                        None,
                    )
                    .await
                    .map(|page| {
                        let rows = episode_track_rows(&page.episodes);
                        let songs = page.episodes.iter().map(|episode| episode.song()).collect();
                        (songs, rows, page.continuation)
                    })
                } else {
                    encore_core::api::get_playlist_more(&state, token.clone(), None).await.map(
                        |page| {
                            let rows = track_rows(&page.items);
                            (page.items, rows, page.continuation)
                        },
                    )
                };
            match result {
                Ok((songs, rows, continuation)) => {
                    let mut slot = playback_slot.write().unwrap_or_else(|error| error.into_inner());
                    let Some(current) = slot.as_mut() else { return };
                    if current.context.key() != snapshot.context.key()
                        || current.continuation.as_deref() != Some(token.as_str())
                    {
                        return;
                    }
                    current.songs.extend(songs);
                    current.track_rows.extend(rows);
                    current.continuation = continuation;
                    let _ = tx.send(BackendMessage::EntityTracksUpdated {
                        tracks: current.track_rows.clone(),
                        has_more: current.continuation.is_some(),
                    });
                }
                Err(error) => {
                    let _ = tx.send(BackendMessage::OperationFailed(error));
                    let _ = tx.send(BackendMessage::EntityTracksUpdated {
                        tracks: snapshot.track_rows,
                        has_more: true,
                    });
                }
            }
        });
    }

    pub fn play_entity(&self, start: usize) {
        let Some(playback) = self.entity_playback.read().unwrap_or_else(|e| e.into_inner()).clone()
        else {
            return;
        };
        if playback.songs.is_empty() {
            return;
        }
        let Some(state) = self.state() else { return };
        encore_core::rt::spawn(async move {
            let _ = encore_core::api::play_playlist(
                &state,
                playback.songs,
                Some(start),
                playback.source_id,
                Some(playback.source_name),
                Some(false),
                playback.continuation,
                Some(playback.context),
                None,
            )
            .await;
        });
    }

    pub fn toggle_playback(&self) {
        self.spawn_player_command(
            |state| async move { encore_core::api::toggle_pause(&state).await },
        );
    }

    pub fn previous_track(&self) {
        self.spawn_player_command(
            |state| async move { encore_core::api::prev_track(&state).await },
        );
    }

    pub fn next_track(&self) {
        self.spawn_player_command(
            |state| async move { encore_core::api::next_track(&state).await },
        );
    }

    pub fn seek(&self, position: f64) {
        self.spawn_player_command(move |state| async move {
            encore_core::api::seek(&state, position).await
        });
    }

    pub fn set_episode_speed(&self, speed: f64) {
        self.spawn_player_command(move |state| async move {
            encore_core::api::set_playback_params(
                &state,
                speed,
                0,
                player::Reverb::default(),
                Some("episode".into()),
            )
            .await
        });
    }

    pub fn set_volume(&self, volume: i64) {
        let Some(state) = self.state() else { return };
        encore_core::rt::spawn(async move {
            if state.player.set_volume(volume).is_ok() {
                state.media_set_volume(volume);
                let _ = encore_core::HostExt::emit(&state.host, "volume", volume);
            }
        });
    }

    fn state(&self) -> Option<Arc<AppState>> {
        self.state.read().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn spawn_player_command<F, Fut>(&self, command: F)
    where
        F: FnOnce(Arc<AppState>) -> Fut + Send + 'static,
        Fut: std::future::Future<Output = Result<(), String>> + Send + 'static,
    {
        let Some(state) = self.state() else { return };
        let tx = self.tx.clone();
        encore_core::rt::spawn(async move {
            if let Err(error) = command(state).await {
                let _ = tx.send(BackendMessage::OperationFailed(error));
            }
        });
    }
}

fn spawn_snapshot(state: Arc<AppState>, tx: mpsc::Sender<BackendMessage>) {
    encore_core::rt::spawn(async move {
        if let Ok(snapshot) = encore_core::api::get_playback(&state).await {
            if let Some(now) = snapshot.get("now") {
                spawn_now_artwork(now, tx.clone());
            }
            if let Ok(json) = serde_json::to_string(&snapshot) {
                let _ = tx.send(BackendMessage::Event { name: "playback-snapshot".into(), json });
            }
        }
    });
}

fn spawn_queue_snapshot(state: Arc<AppState>, tx: mpsc::Sender<BackendMessage>) {
    encore_core::rt::spawn(async move {
        if let Ok(snapshot) = encore_core::api::get_queue(&state).await {
            let _ = tx.send(BackendMessage::QueueUpdated(queue_data(snapshot)));
        }
    });
}

fn queue_data(value: serde_json::Value) -> QueueData {
    let current_index = value.get("currentIndex").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
    let shuffle = value.get("shuffle").and_then(|v| v.as_bool()).unwrap_or(false);
    let repeat = value.get("repeat").and_then(|v| v.as_str()).unwrap_or("off").to_owned();
    let source_name =
        value.get("sourceName").and_then(|v| v.as_str()).unwrap_or_default().to_owned();
    let prev_track = value.get("prevTrack").and_then(|v| v.as_str()).unwrap_or_default().to_owned();
    let autoplay = value.get("autoplay").and_then(|v| v.as_bool()).unwrap_or(true);
    let skip_reasons =
        value.get("skipReasons").and_then(|v| v.as_object()).cloned().unwrap_or_default();
    let songs: Vec<SongItem> = value
        .get("items")
        .cloned()
        .and_then(|items| serde_json::from_value(items).ok())
        .unwrap_or_default();

    let mut queued_started = false;
    let mut context_started = false;
    let mut autoplay_started = false;
    let items = songs
        .into_iter()
        .enumerate()
        .skip(current_index)
        .map(|(index, song)| {
            let current = index == current_index;
            let queued = song.queued || song.queued_end;
            let is_autoplay = song.autoplay || song.reason.is_some();
            let heading = if current {
                "Now playing".to_owned()
            } else if queued {
                if queued_started {
                    String::new()
                } else {
                    queued_started = true;
                    "Next in queue".to_owned()
                }
            } else if is_autoplay {
                if autoplay_started {
                    String::new()
                } else {
                    autoplay_started = true;
                    if song.is_episode {
                        "Next up".into()
                    } else {
                        "Next: Autoplay".into()
                    }
                }
            } else if context_started {
                String::new()
            } else {
                context_started = true;
                if source_name.is_empty() {
                    "Next up".into()
                } else {
                    format!("Next from: {source_name}")
                }
            };
            QueueRow {
                index,
                title: song.title,
                artists: song.artists,
                duration: song.duration.unwrap_or_default(),
                heading,
                current,
                unavailable: song.unavailable || skip_reasons.contains_key(&song.video_id),
                queued,
                autoplay: is_autoplay,
            }
        })
        .collect();

    QueueData { items, shuffle, repeat, source_name, prev_track, autoplay }
}

fn spawn_browse(state: Arc<AppState>, tx: mpsc::Sender<BackendMessage>) {
    encore_core::rt::spawn(async move {
        let result = encore_core::api::get_moods(&state).await;
        let browse = match result {
            Ok(sections) => {
                let mut sections = sections.into_iter();
                let first = sections.next();
                let second = sections.next();
                BrowseData {
                    notice: String::new(),
                    first_title: first
                        .as_ref()
                        .map(|section| section.title.clone())
                        .unwrap_or_default(),
                    first_cards: first
                        .map(|section| {
                            section
                                .items
                                .into_iter()
                                .take(12)
                                .enumerate()
                                .map(|(index, mood)| CardRow {
                                    kind: "mood".into(),
                                    id: mood.params,
                                    title: mood.title,
                                    subtitle: String::new(),
                                    payload: String::new(),
                                    artwork: None,
                                    palette: index,
                                    round: false,
                                })
                                .collect()
                        })
                        .unwrap_or_default(),
                    second_title: second
                        .as_ref()
                        .map(|section| section.title.clone())
                        .unwrap_or_default(),
                    second_cards: second
                        .map(|section| {
                            section
                                .items
                                .into_iter()
                                .take(12)
                                .enumerate()
                                .map(|(index, mood)| CardRow {
                                    kind: "mood".into(),
                                    id: mood.params,
                                    title: mood.title,
                                    subtitle: String::new(),
                                    payload: String::new(),
                                    artwork: None,
                                    palette: index + 4,
                                    round: false,
                                })
                                .collect()
                        })
                        .unwrap_or_default(),
                }
            }
            Err(error) => BrowseData {
                notice: format!("Could not load Browse: {error}"),
                ..Default::default()
            },
        };
        let _ = tx.send(BackendMessage::BrowseUpdated(browse));
    });
}

fn downloads_data(state: &Arc<AppState>) -> DownloadsData {
    let Some(manager) = encore_core::downloads::mgr() else {
        return DownloadsData {
            notice: "The downloads manager is still starting.".into(),
            ..Default::default()
        };
    };
    let conn = state.db.conn();
    let statuses = encore_core::downloads::store::statuses(&conn);
    let (done, bytes, queued, failed) = encore_core::downloads::store::totals(&conn);
    let snapshot = manager.snapshot();
    let active = snapshot
        .get("active")
        .and_then(|value| value.as_array())
        .into_iter()
        .flatten()
        .filter_map(|value| {
            Some((
                value.get("videoId")?.as_str()?.to_owned(),
                (value.get("done")?.as_u64()?, value.get("total")?.as_u64()?),
            ))
        })
        .collect::<std::collections::HashMap<_, _>>();
    DownloadsData {
        notice: if statuses.is_empty() {
            "Albums, playlists, and episodes saved for offline listening will appear here.".into()
        } else {
            String::new()
        },
        summary: format!(
            "{done} downloaded · {} active · {queued} queued · {failed} failed · {}",
            active.len(),
            format_bytes(bytes)
        ),
        offline: encore_core::downloads::offline_mode(),
        quality: snapshot
            .get("quality")
            .and_then(|value| value.as_str())
            .unwrap_or("HIGH")
            .to_owned(),
        directory: snapshot
            .get("dir")
            .and_then(|value| value.as_str())
            .unwrap_or_default()
            .to_owned(),
        allow_metered: snapshot
            .get("network")
            .and_then(|value| value.get("allowMetered"))
            .and_then(|value| value.as_bool())
            .unwrap_or(false),
        auto_cache: snapshot
            .get("autoCache")
            .and_then(|value| value.get("enabled"))
            .and_then(|value| value.as_bool())
            .unwrap_or(false),
        auto_cache_limit: snapshot
            .get("autoCache")
            .and_then(|value| value.get("limit"))
            .and_then(|value| value.as_u64())
            .unwrap_or(50) as usize,
        auto_cache_count: snapshot
            .get("autoCache")
            .and_then(|value| value.get("count"))
            .and_then(|value| value.as_i64())
            .unwrap_or(0),
        rows: statuses
            .into_iter()
            .map(|row| {
                let active_progress = encore_core::downloads::store::members(&conn, &row.id)
                    .into_iter()
                    .find_map(|id| active.get(&id).copied());
                DownloadRow {
                    id: row.id,
                    title: row.title,
                    subtitle: row.subtitle.unwrap_or_else(|| row.kind),
                    status: if let Some((received, total)) = active_progress {
                        if total > 0 {
                            format!("Downloading · {}%", received.saturating_mul(100) / total)
                        } else {
                            "Downloading".into()
                        }
                    } else if row.failed > 0 {
                        format!("{} of {} · {} failed", row.done, row.total, row.failed)
                    } else if row.total > 0 && row.done >= row.total {
                        format!("Downloaded · {}", format_bytes(row.bytes))
                    } else {
                        format!("{} of {} downloaded", row.done, row.total)
                    },
                }
            })
            .collect(),
    }
}

fn equalizer_data(eq: encore_core::audio::EqState) -> EqualizerData {
    let info = encore_core::audio::audio_eq_info();
    let bands = info
        .bands
        .into_iter()
        .zip(eq.gains)
        .map(|(band, value)| EqBandRow {
            label: if band.freq >= 1_000.0 {
                format!("{:.0} kHz", band.freq / 1_000.0)
            } else {
                format!("{:.0} Hz", band.freq)
            },
            value: value as f32,
        })
        .collect();
    EqualizerData {
        notice: String::new(),
        enabled: eq.enabled,
        preset: eq.preset.unwrap_or("Custom").into(),
        preamp: eq.preamp as f32,
        bands,
    }
}

fn sleep_timer_data(sleep: encore_core::audio::SleepState) -> SleepTimerData {
    let mode = match sleep.mode {
        Some(player::sleep::SleepMode::At { .. }) => "timed",
        Some(player::sleep::SleepMode::EndOfTrack) => "endOfTrack",
        None => "off",
    };
    SleepTimerData {
        mode: mode.into(),
        remaining: sleep.remaining.unwrap_or(0.0).max(0.0) as f32,
        fade_secs: sleep.fade_secs.max(0.0) as f32,
    }
}

fn devices_data(devices: encore_core::audio::DevicesState) -> DevicesData {
    let mut rows = Vec::with_capacity(devices.devices.len() + 1);
    rows.push(DeviceRow {
        name: "auto".into(),
        description: "System default".into(),
        selected: devices.selected == "auto",
        active: devices.active == "auto",
    });
    rows.extend(devices.devices.into_iter().filter(|device| device.name != "auto").map(|device| {
        DeviceRow {
            selected: devices.selected == device.name,
            active: devices.active == device.name,
            name: device.name,
            description: device.description,
        }
    }));
    DevicesData {
        notice: if rows.len() == 1 {
            "No additional audio devices are connected.".into()
        } else {
            String::new()
        },
        rows,
    }
}

fn compact_download_error(error: &str) -> String {
    let one_line = error.split_whitespace().collect::<Vec<_>>().join(" ");
    const LIMIT: usize = 180;
    if one_line.chars().count() <= LIMIT {
        one_line
    } else {
        format!("{}…", one_line.chars().take(LIMIT).collect::<String>())
    }
}

fn format_bytes(bytes: i64) -> String {
    let bytes = bytes.max(0) as f64;
    if bytes >= 1024.0 * 1024.0 * 1024.0 {
        format!("{:.1} GB", bytes / (1024.0 * 1024.0 * 1024.0))
    } else if bytes >= 1024.0 * 1024.0 {
        format!("{:.1} MB", bytes / (1024.0 * 1024.0))
    } else if bytes >= 1024.0 {
        format!("{:.1} KB", bytes / 1024.0)
    } else {
        format!("{} B", bytes as u64)
    }
}

fn spawn_local(state: Arc<AppState>, tx: mpsc::Sender<BackendMessage>) {
    encore_core::rt::spawn(async move {
        let data = match encore_core::api::get_local_library(&state).await {
            Ok(library) => local_data(library),
            Err(error) => LocalData {
                notice: format!("Could not scan local files: {error}"),
                ..Default::default()
            },
        };
        let _ = tx.send(BackendMessage::LocalUpdated(data));
    });
}

fn local_data(library: encore_core::local::LocalLibrary) -> LocalData {
    let empty = library.songs.is_empty();
    LocalData {
        notice: if empty && library.folders.is_empty() {
            "Add a folder to play music stored on this PC.".into()
        } else if empty {
            "No supported audio files were found in the watched folders.".into()
        } else {
            String::new()
        },
        folders: library.folders,
        tracks: track_rows(&library.songs),
    }
}

async fn cache_optional_artwork(source: Option<String>) -> Option<String> {
    match source.as_deref() {
        Some(url) if url.starts_with("https://") || url.starts_with("http://") => {
            cache_artwork_url(url).await
        }
        Some(path) if !path.is_empty() => Some(path.to_owned()),
        _ => None,
    }
}

async fn account_choice_rows(
    values: Vec<serde_json::Value>,
    id_key: &str,
    active_key: &str,
) -> Vec<AccountChoiceRow> {
    let rows = values.into_iter().filter_map(|value| {
        let string = |key: &str| {
            value.get(key).and_then(serde_json::Value::as_str).unwrap_or_default().to_owned()
        };
        let id = string(id_key);
        if id.is_empty() {
            return None;
        }
        let handle = string("handle");
        let email = string("email");
        let mut name = string("name");
        if name.is_empty() {
            name = if !email.is_empty() {
                email.clone()
            } else if !handle.is_empty() {
                handle.clone()
            } else {
                "Google account".into()
            };
        }
        let secondary = if !handle.is_empty() { handle } else { email };
        Some(AccountChoiceRow {
            id,
            name,
            secondary,
            thumbnail: value
                .get("thumbnail")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned),
            active: value.get(active_key).and_then(serde_json::Value::as_bool).unwrap_or(false),
        })
    });
    let mut rows: Vec<_> = rows.collect();
    let sources: Vec<_> = rows.iter().map(|row| row.thumbnail.clone()).collect();
    let artwork =
        futures_util::future::join_all(sources.into_iter().map(cache_optional_artwork)).await;
    for (row, artwork) in rows.iter_mut().zip(artwork) {
        row.thumbnail = artwork;
    }
    rows
}

fn spawn_account(state: Arc<AppState>, tx: mpsc::Sender<BackendMessage>) {
    encore_core::rt::spawn(async move {
        match encore_core::api::get_account(&state).await {
            Ok(value) => {
                let signed_in =
                    value.get("signedIn").and_then(serde_json::Value::as_bool).unwrap_or(false);
                let selection_required = value
                    .get("selectionRequired")
                    .and_then(serde_json::Value::as_bool)
                    .unwrap_or(false);
                let can_switch =
                    value.get("canSwitch").and_then(serde_json::Value::as_bool).unwrap_or(false);
                let string = |key: &str| {
                    value
                        .get(key)
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or_default()
                        .to_owned()
                };
                let identities = async {
                    if signed_in || selection_required {
                        encore_core::api::get_account_identities(&state).await
                    } else {
                        Ok(Vec::new())
                    }
                };
                let (identity_result, saved_result) = futures_util::future::join(
                    identities,
                    encore_core::api::get_google_accounts(&state),
                )
                .await;
                let mut notices = Vec::new();
                let identity_values = match identity_result {
                    Ok(values) => values,
                    Err(error) => {
                        notices.push(format!("Could not load YouTube identities: {error}"));
                        Vec::new()
                    }
                };
                let saved_values = match saved_result {
                    Ok(values) => values,
                    Err(error) => {
                        notices.push(format!("Could not load saved Google accounts: {error}"));
                        Vec::new()
                    }
                };
                let thumbnail_source =
                    value.get("thumbnail").and_then(serde_json::Value::as_str).map(str::to_owned);
                let (thumbnail, identities, saved_accounts) = futures_util::future::join3(
                    cache_optional_artwork(thumbnail_source),
                    account_choice_rows(identity_values, "selectionKey", "selected"),
                    account_choice_rows(saved_values, "id", "active"),
                )
                .await;
                let name = if selection_required {
                    "Choose a YouTube identity".into()
                } else if signed_in {
                    let name = string("name");
                    if name.is_empty() {
                        "YouTube Music account".into()
                    } else {
                        name
                    }
                } else {
                    "Not signed in".into()
                };
                let handle = string("handle");
                let email = string("email");
                let secondary = if !handle.is_empty() {
                    handle
                } else if !email.is_empty() {
                    email
                } else if signed_in {
                    "Connected to the recovered account session".into()
                } else {
                    "Account-only library and history are unavailable".into()
                };
                let _ = tx.send(BackendMessage::AccountUpdated(AccountData {
                    signed_in,
                    selection_required,
                    can_switch,
                    name,
                    secondary,
                    thumbnail,
                    choices_notice: notices.join(" "),
                    identities,
                    saved_accounts,
                }));
            }
            Err(error) => {
                let _ = tx.send(BackendMessage::OperationFailed(format!(
                    "Could not read account state: {error}"
                )));
            }
        }
    });
}

fn spawn_session_healer(
    state: Arc<AppState>,
    signin: Arc<crate::native_signin::NativeSignInManager>,
) {
    let rejected = state.it.session_rejected();
    let rotated = state.it.cookie_changed();
    encore_core::rt::spawn(async move {
        if state.it.is_logged_in() {
            if let Some(client) = state.clients.get(innertube::METADATA_CLIENT) {
                let _ = innertube::without_healing(state.it.account_menu(client)).await;
            }
        }
        let mut keepalive = tokio::time::interval(std::time::Duration::from_secs(30 * 60));
        keepalive.tick().await;
        loop {
            tokio::select! {
                _ = rejected.notified() => {
                    let _heal = state.it.begin_heal();
                    innertube::without_healing(signin.refresh_session(state.clone())).await;
                }
                _ = rotated.notified() => state.persist_rotated_cookie(),
                _ = keepalive.tick() => state.keep_session_alive().await,
            }
        }
    });
}

fn spawn_settings(state: Arc<AppState>, tx: mpsc::Sender<BackendMessage>) {
    encore_core::rt::spawn(async move {
        match encore_core::api::get_settings(&state).await {
            Ok(value) => {
                let get = |key: &str| value.get(key).and_then(|value| value.as_str());
                let enabled = |key: &str, default: bool| {
                    get(key).map(|value| value == "true").unwrap_or(default)
                };
                let podcast = encore_core::podcasts::api::podcast_settings(&state.db);
                let reduce_motion = state
                    .db
                    .get_setting("native_reduce_motion")
                    .map(|v| v == "true")
                    .unwrap_or(false);
                let settings = SettingsData {
                    quality: get("quality").unwrap_or("AUTO").to_owned(),
                    proxy_mode: get("proxy_mode")
                        .or_else(|| {
                            get("proxy").filter(|proxy| !proxy.trim().is_empty()).map(|_| "manual")
                        })
                        .unwrap_or("auto")
                        .to_owned(),
                    proxy: get("proxy").unwrap_or_default().to_owned(),
                    autoplay: enabled("autoplay", true),
                    normalize_volume: enabled("normalize_volume", false),
                    crossfade: enabled("crossfade", false),
                    music_videos: enabled("music_videos", false),
                    hide_videos: enabled("hide_videos", false),
                    enable_history: enabled("enable_history", true),
                    close_to_tray: enabled("close_to_tray", false),
                    reduce_motion,
                    podcast_sponsorblock: podcast.sponsorblock,
                    podcast_country: podcast.country,
                    podcast_index: podcast.podcastindex,
                };
                let _ = tx.send(BackendMessage::SettingsUpdated(settings));
            }
            Err(error) => {
                let _ = tx.send(BackendMessage::OperationFailed(format!(
                    "Could not load settings: {error}"
                )));
            }
        }
    });
}

fn spawn_podcasts(state: Arc<AppState>, tx: mpsc::Sender<BackendMessage>) {
    encore_core::rt::spawn(async move {
        let shelves = encore_core::smart::podhome::podcast_home(&state).await;
        let data = discover_data(shelves, "No podcast shelves are available right now.");
        let data = cache_discover_artwork(data).await;
        let _ = tx.send(BackendMessage::PodcastsUpdated(data));
    });
}

fn spawn_audiobooks(state: Arc<AppState>, tx: mpsc::Sender<BackendMessage>) {
    encore_core::rt::spawn(async move {
        let shelves = encore_core::audiobooks::api::audiobook_home(&state).await;
        let data = discover_data(
            shelves,
            "Could not load audiobooks. Check your connection and try again.",
        );
        let data = cache_discover_artwork(data).await;
        let _ = tx.send(BackendMessage::AudiobooksUpdated(data));
    });
}

fn discover_data(
    shelves: Vec<encore_core::smart::home::Shelf>,
    empty_notice: &str,
) -> DiscoverData {
    let mut shelves = shelves.into_iter().filter(|shelf| !shelf.items.is_empty());
    let first = shelves.next();
    let second = shelves.next();
    let third = shelves.next();
    let title = |shelf: &encore_core::smart::home::Shelf| {
        if shelf.title.is_empty() && shelf.id == "shortcuts" {
            "Continue listening".to_owned()
        } else {
            shelf.title.clone()
        }
    };
    let cards = |shelf: encore_core::smart::home::Shelf, offset: usize| {
        shelf
            .items
            .iter()
            .take(8)
            .enumerate()
            .map(|(index, item)| card_from_shelf(item, index + offset))
            .collect()
    };
    let empty = first.is_none() && second.is_none() && third.is_none();
    DiscoverData {
        notice: if empty { empty_notice.into() } else { String::new() },
        first_title: first.as_ref().map(&title).unwrap_or_default(),
        first_cards: first.map(|shelf| cards(shelf, 0)).unwrap_or_default(),
        second_title: second.as_ref().map(&title).unwrap_or_default(),
        second_cards: second.map(|shelf| cards(shelf, 3)).unwrap_or_default(),
        third_title: third.as_ref().map(&title).unwrap_or_default(),
        third_cards: third.map(|shelf| cards(shelf, 6)).unwrap_or_default(),
    }
}

fn spawn_initial_data(state: Arc<AppState>, tx: mpsc::Sender<BackendMessage>) {
    encore_core::rt::spawn(async move {
        let home = encore_core::smart::home::home(&state).await;
        let library = encore_core::api::get_library(&state).await;
        let notice = library.as_ref().err().map(|e| format!("Library: {e}"));
        let library = library
            .unwrap_or_default()
            .into_iter()
            .enumerate()
            .map(|(index, item)| card_from_browse(item, index))
            .collect();
        let home = home_from_shelves(home);
        let (library, home) =
            futures_util::future::join(cache_cards(library), cache_home_artwork(home)).await;
        let _ = tx.send(BackendMessage::InitialData { library, home, notice });
    });
}

fn home_from_shelves(shelves: Vec<encore_core::smart::home::Shelf>) -> HomeData {
    let notice = shelves
        .iter()
        .find(|shelf| shelf.layout == "notice")
        .map(|shelf| shelf.title.clone())
        .unwrap_or_default();
    let shortcuts = shelves
        .iter()
        .find(|shelf| shelf.layout == "shortcuts")
        .map(|shelf| {
            shelf
                .items
                .iter()
                .take(8)
                .enumerate()
                .map(|(index, item)| card_from_shelf(item, index))
                .collect()
        })
        .unwrap_or_default();

    let mut rows =
        shelves.iter().filter(|shelf| shelf.layout != "shortcuts" && !shelf.items.is_empty());
    let first = rows.next();
    let second = rows.next();
    HomeData {
        notice,
        shortcuts,
        first_title: first.map(|s| s.title.clone()).unwrap_or_default(),
        first_cards: first
            .map(|shelf| {
                shelf
                    .items
                    .iter()
                    .take(5)
                    .enumerate()
                    .map(|(index, item)| card_from_shelf(item, index))
                    .collect()
            })
            .unwrap_or_default(),
        second_title: second.map(|s| s.title.clone()).unwrap_or_default(),
        second_cards: second
            .map(|shelf| {
                shelf
                    .items
                    .iter()
                    .take(5)
                    .enumerate()
                    .map(|(index, item)| card_from_shelf(item, index + 5))
                    .collect()
            })
            .unwrap_or_default(),
    }
}

fn card_from_shelf(item: &encore_core::smart::home::ShelfItem, index: usize) -> CardRow {
    CardRow {
        kind: item.kind.clone(),
        id: item.id.clone(),
        title: item.title.clone(),
        subtitle: item.subtitle.clone().unwrap_or_default(),
        payload: item
            .song
            .as_ref()
            .and_then(|song| serde_json::to_string(song).ok())
            .unwrap_or_default(),
        artwork: item.thumbnail.clone(),
        palette: index,
        round: item.kind == "artist",
    }
}

fn concrete_folder_id(id: String) -> Option<String> {
    let id = id.trim();
    if id.is_empty() || matches!(id, "__all__" | "__root__") {
        None
    } else {
        Some(id.to_owned())
    }
}

fn library_folder_rows(folders: &[encore_core::library::Folder]) -> Vec<LibraryFolderRow> {
    fn append_children(
        rows: &mut Vec<LibraryFolderRow>,
        folders: &[encore_core::library::Folder],
        parent: Option<&str>,
        depth: usize,
    ) {
        let mut children: Vec<_> =
            folders.iter().filter(|folder| folder.parent_id.as_deref() == parent).collect();
        children.sort_by_key(|folder| folder.position);
        for folder in children {
            rows.push(LibraryFolderRow {
                id: folder.id.clone(),
                name: folder.name.clone(),
                parent_id: folder.parent_id.clone().unwrap_or_default(),
                depth,
                item_count: folder.items.len(),
            });
            append_children(rows, folders, Some(&folder.id), depth + 1);
        }
    }

    let mut rows = Vec::with_capacity(folders.len());
    append_children(&mut rows, folders, None, 0);
    rows
}

fn card_from_browse(item: BrowseItem, index: usize) -> CardRow {
    CardRow {
        kind: item.kind.to_owned(),
        id: item.id,
        title: item.title,
        subtitle: item.subtitle.unwrap_or_default(),
        payload: String::new(),
        artwork: item.thumbnail,
        palette: index,
        round: item.kind == "artist",
    }
}

async fn cache_chapter_artwork(mut data: ChaptersData) -> ChaptersData {
    let sources: Vec<Option<String>> = data.rows.iter().map(|row| row.artwork.clone()).collect();
    let downloads = sources.into_iter().map(|artwork| async move {
        match artwork.as_deref() {
            Some(url) if url.starts_with("https://") || url.starts_with("http://") => {
                cache_artwork_url(url).await
            }
            Some(path) => Some(path.to_owned()),
            None => None,
        }
    });
    let local = futures_util::future::join_all(downloads).await;
    for (row, artwork) in data.rows.iter_mut().zip(local) {
        row.artwork = artwork;
    }
    data
}

async fn cache_cards(mut rows: Vec<CardRow>) -> Vec<CardRow> {
    let sources: Vec<Option<String>> = rows.iter().map(|row| row.artwork.clone()).collect();
    let downloads = sources.into_iter().map(|artwork| async move {
        match artwork.as_deref() {
            Some(url) if url.starts_with("https://") || url.starts_with("http://") => {
                cache_artwork_url(url).await
            }
            Some(path) => Some(path.to_owned()),
            None => None,
        }
    });
    let local = futures_util::future::join_all(downloads).await;
    for (row, local) in rows.iter_mut().zip(local) {
        row.artwork = local;
    }
    rows
}

async fn cache_discover_artwork(mut data: DiscoverData) -> DiscoverData {
    let (first, second, third) = futures_util::future::join3(
        cache_cards(data.first_cards),
        cache_cards(data.second_cards),
        cache_cards(data.third_cards),
    )
    .await;
    data.first_cards = first;
    data.second_cards = second;
    data.third_cards = third;
    data
}

async fn cache_home_artwork(mut data: HomeData) -> HomeData {
    let (shortcuts, first, second) = futures_util::future::join3(
        cache_cards(data.shortcuts),
        cache_cards(data.first_cards),
        cache_cards(data.second_cards),
    )
    .await;
    data.shortcuts = shortcuts;
    data.first_cards = first;
    data.second_cards = second;
    data
}

async fn cache_entity_artwork(mut entity: EntityData) -> EntityData {
    entity.thumbnail = match entity.thumbnail.as_deref() {
        Some(url) if url.starts_with("https://") || url.starts_with("http://") => {
            cache_artwork_url(url).await
        }
        Some(path) => Some(path.to_owned()),
        None => None,
    };
    entity.cards = cache_cards(entity.cards).await;
    entity
}

fn spawn_now_artwork(value: &serde_json::Value, tx: mpsc::Sender<BackendMessage>) {
    let Some(video_id) = value.get("videoId").and_then(|value| value.as_str()).map(str::to_owned)
    else {
        return;
    };
    let artwork = value.get("thumbnail").and_then(|value| value.as_str()).map(str::to_owned);
    encore_core::rt::spawn(async move {
        let path = match artwork.as_deref() {
            Some(url) if url.starts_with("https://") || url.starts_with("http://") => {
                cache_artwork_url(url).await
            }
            Some(path) => Some(path.to_owned()),
            None => None,
        };
        let _ = tx.send(BackendMessage::NowArtworkUpdated { video_id, path });
    });
}

async fn cache_artwork_url(url: &str) -> Option<String> {
    let cache_dir = app_dirs().1.join("artwork");
    let path = cache_dir.join(format!("{:016x}.img", fnv1a(url.as_bytes())));
    if path.is_file() {
        return Some(path.to_string_lossy().into_owned());
    }
    let response = encore_core::http::client().get(url).send().await.ok()?;
    if !response.status().is_success()
        || response.content_length().is_some_and(|size| size > 12 * 1024 * 1024)
    {
        return None;
    }
    let bytes = response.bytes().await.ok()?;
    if bytes.is_empty() || bytes.len() > 12 * 1024 * 1024 {
        return None;
    }
    std::fs::create_dir_all(&cache_dir).ok()?;
    let temp = path.with_extension(format!("{}.tmp", std::process::id()));
    std::fs::write(&temp, &bytes).ok()?;
    if std::fs::rename(&temp, &path).is_err() && !path.is_file() {
        let _ = std::fs::remove_file(&temp);
        return None;
    }
    let _ = std::fs::remove_file(&temp);
    Some(path.to_string_lossy().into_owned())
}

fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325_u64, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
    })
}

fn search_song(song: &SongItem) -> SearchSong {
    SearchSong {
        id: song.video_id.clone(),
        title: song.title.clone(),
        artists: song.artists.clone(),
        duration: song.duration.clone().unwrap_or_default(),
        payload: serde_json::to_string(song).unwrap_or_default(),
    }
}

fn correction_text(correction: Option<&encore_core::search::Correction>) -> String {
    use encore_core::search::CorrectionKind;
    let Some(correction) = correction else { return String::new() };
    match correction.kind {
        CorrectionKind::Spelling => format!("Showing corrected results for “{}”", correction.query),
        CorrectionKind::Completion => format!("Showing results for “{}”", correction.query),
        CorrectionKind::Relaxed => {
            format!("No exact match · showing results for “{}”", correction.query)
        }
        CorrectionKind::Library => "Showing matches from your library and listening history".into(),
        CorrectionKind::Offline => "Offline results from your library and downloads".into(),
    }
}

fn published_age(published: i64) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs() as i64)
        .unwrap_or_default();
    let days = now.saturating_sub(published) / 86_400;
    match days {
        0 => "Today".into(),
        1 => "Yesterday".into(),
        2..=30 => format!("{days} days ago"),
        31..=364 => format!("{} months ago", days / 30),
        _ => format!("{} years ago", days / 365),
    }
}

fn listening_time(secs: i64) -> String {
    let secs = secs.max(0);
    if secs >= 3_600 {
        let hours = secs / 3_600;
        let minutes = (secs % 3_600) / 60;
        format!("{hours}h {minutes}m")
    } else if secs >= 60 {
        format!("{}m", secs / 60)
    } else {
        format!("{secs}s")
    }
}

fn track_rows(items: &[SongItem]) -> Vec<TrackRow> {
    items
        .iter()
        .map(|song| TrackRow {
            id: song.video_id.clone(),
            title: song.title.clone(),
            artists: song.artists.clone(),
            duration: song.duration.clone().unwrap_or_default(),
            payload: serde_json::to_string(song).unwrap_or_default(),
            explicit: song.explicit,
            saved: false,
            played: false,
            progress: 0.0,
            progress_label: String::new(),
        })
        .collect()
}

fn episode_track_rows(episodes: &[encore_core::podcasts::Episode]) -> Vec<TrackRow> {
    episodes
        .iter()
        .map(|episode| {
            let progress = episode.progress.fraction.clamp(0.0, 1.0) as f32;
            let progress_label = if episode.progress.played {
                "Played".into()
            } else if episode.progress.position_secs > 0.0 {
                format!("{}% listened", (progress * 100.0).round() as u32)
            } else {
                String::new()
            };
            let song = episode.song();
            let payload = serde_json::to_string(&song).unwrap_or_default();
            TrackRow {
                id: episode.id.clone(),
                title: song.title,
                artists: song.artists,
                duration: song.duration.unwrap_or_default(),
                payload,
                explicit: false,
                saved: episode.saved,
                played: episode.progress.played,
                progress,
                progress_label,
            }
        })
        .collect()
}

async fn load_entity_data(
    state: &Arc<AppState>,
    kind: &str,
    id: String,
    fallback_title: &str,
) -> Result<(EntityData, Vec<SongItem>), String> {
    match kind {
        "album" => {
            let entity_id = id.clone();
            let page = encore_core::api::get_album(state, id).await?;
            let songs = page.items.clone();
            let section = page.sections.first().cloned();
            let cards = section
                .as_ref()
                .map(|section| {
                    section
                        .items
                        .iter()
                        .cloned()
                        .take(5)
                        .enumerate()
                        .map(|(index, item)| card_from_browse(item, index))
                        .collect()
                })
                .unwrap_or_default();
            Ok((
                EntityData {
                    kind: "album".into(),
                    context_kind: "album".into(),
                    id: entity_id,
                    thumbnail: page.thumbnail,
                    source_id: page.playlist_id,
                    continuation: page.continuation,
                    title: page.title.unwrap_or_else(|| fallback_title.into()),
                    subtitle: page.artist.unwrap_or_default(),
                    meta: [page.subtitle, page.second_subtitle]
                        .into_iter()
                        .flatten()
                        .collect::<Vec<_>>()
                        .join(" · "),
                    description: page.description.unwrap_or_default(),
                    saved: page.in_library,
                    tracks: track_rows(&songs),
                    section_title: section.as_ref().map(|s| s.title.clone()).unwrap_or_default(),
                    cards,
                },
                songs,
            ))
        }
        "artist" | "mix" => {
            let entity_id = id.clone();
            let page = encore_core::api::get_artist(state, id).await?;
            let songs = page.top_songs.clone();
            let section = page.sections.first().cloned();
            let cards = section
                .as_ref()
                .map(|section| {
                    section
                        .items
                        .iter()
                        .cloned()
                        .take(5)
                        .enumerate()
                        .map(|(index, item)| card_from_browse(item, index))
                        .collect()
                })
                .unwrap_or_default();
            Ok((
                EntityData {
                    kind: "artist".into(),
                    context_kind: "artist".into(),
                    id: entity_id,
                    thumbnail: page.avatar.or(page.thumbnail),
                    source_id: page.top_songs_id,
                    continuation: None,
                    title: page.name.unwrap_or_else(|| fallback_title.into()),
                    subtitle: page.monthly_listeners.or(page.subscribers).unwrap_or_default(),
                    meta: if page.subscribed { "Following".into() } else { String::new() },
                    description: page.description.unwrap_or_default(),
                    saved: page.subscribed,
                    tracks: track_rows(&songs),
                    section_title: section.as_ref().map(|s| s.title.clone()).unwrap_or_default(),
                    cards,
                },
                songs,
            ))
        }
        "playlist" | "liked" => {
            let entity_id = id.clone();
            let source_id = (id != encore_core::state::ON_REPEAT_ID).then(|| id.clone());
            let page = encore_core::api::get_playlist(state, id, None, None).await?;
            let songs = page.items.clone();
            Ok((
                EntityData {
                    kind: "playlist".into(),
                    context_kind: kind.into(),
                    id: entity_id,
                    thumbnail: page.cover.or(page.thumbnail),
                    source_id,
                    continuation: page.continuation,
                    title: page.title.unwrap_or_else(|| fallback_title.into()),
                    subtitle: page.subtitle.unwrap_or_default(),
                    meta: format!("{} songs", songs.len()),
                    description: page.description.unwrap_or_default(),
                    saved: page.owned,
                    tracks: track_rows(&songs),
                    section_title: String::new(),
                    cards: Vec::new(),
                },
                songs,
            ))
        }
        "podcast" => {
            let page = encore_core::podcasts::api::podcast_show(state, id, None).await?;
            let songs: Vec<SongItem> = page.episodes.iter().map(|episode| episode.song()).collect();
            let tracks = episode_track_rows(&page.episodes);
            let episode_count = page
                .show
                .episode_count
                .map(|count| format!("{count} episodes"))
                .unwrap_or_else(|| format!("{} episodes", songs.len()));
            Ok((
                EntityData {
                    kind: "podcast".into(),
                    context_kind: "podcast".into(),
                    id: page.show.id.clone(),
                    thumbnail: page.show.thumbnail,
                    source_id: Some(page.show.id),
                    continuation: page.continuation,
                    title: page.show.title,
                    subtitle: page.show.author,
                    meta: episode_count,
                    description: page.show.description.unwrap_or_default(),
                    saved: page.show.followed,
                    tracks,
                    section_title: String::new(),
                    cards: Vec::new(),
                },
                songs,
            ))
        }
        "audiobook" => {
            let page = encore_core::audiobooks::api::audiobook_page(state, id).await?;
            let songs: Vec<SongItem> = page.chapters.iter().map(|chapter| chapter.song()).collect();
            let tracks = episode_track_rows(&page.chapters);
            let chapter_count = page
                .book
                .chapter_count
                .map(|count| format!("{count} chapters"))
                .unwrap_or_else(|| format!("{} chapters", songs.len()));
            let meta = page.book.progress.map_or(chapter_count.clone(), |progress| {
                format!("{chapter_count} · {}% listened", (progress * 100.0).round() as u32)
            });
            Ok((
                EntityData {
                    kind: "audiobook".into(),
                    context_kind: "audiobook".into(),
                    id: page.book.id.clone(),
                    thumbnail: page.book.thumbnail,
                    source_id: Some(encore_core::audiobooks::show_id(&page.book.id)),
                    continuation: None,
                    title: page.book.title,
                    subtitle: page.book.author,
                    meta,
                    description: page.book.description.unwrap_or_default(),
                    saved: page.book.saved,
                    tracks,
                    section_title: String::new(),
                    cards: Vec::new(),
                },
                songs,
            ))
        }
        "audiobook_genre" => {
            let books =
                encore_core::audiobooks::api::audiobook_genre(state, id.clone(), None).await?;
            let cards = books
                .into_iter()
                .take(40)
                .enumerate()
                .map(|(index, book)| CardRow {
                    kind: "audiobook".into(),
                    id: book.id,
                    title: book.title,
                    subtitle: book.author,
                    payload: String::new(),
                    artwork: book.thumbnail,
                    palette: index,
                    round: false,
                })
                .collect();
            Ok((
                EntityData {
                    kind: "grid".into(),
                    context_kind: "audiobook_genre".into(),
                    id,
                    thumbnail: None,
                    source_id: None,
                    continuation: None,
                    title: fallback_title.into(),
                    subtitle: "Audiobooks".into(),
                    meta: String::new(),
                    description: String::new(),
                    saved: false,
                    tracks: Vec::new(),
                    section_title: String::new(),
                    cards,
                },
                Vec::new(),
            ))
        }
        "podcast_category" => {
            let shows = encore_core::smart::podhome::podcast_category(state, id.clone()).await;
            let cards = shows
                .iter()
                .take(30)
                .enumerate()
                .map(|(index, show)| card_from_shelf(show, index))
                .collect();
            Ok((
                EntityData {
                    kind: "grid".into(),
                    context_kind: "podcast_category".into(),
                    id,
                    thumbnail: None,
                    source_id: None,
                    continuation: None,
                    title: fallback_title.into(),
                    subtitle: "Podcasts".into(),
                    meta: String::new(),
                    description: String::new(),
                    saved: false,
                    tracks: Vec::new(),
                    section_title: String::new(),
                    cards,
                },
                Vec::new(),
            ))
        }
        "mood" => {
            let entity_id = id.clone();
            let items = encore_core::api::get_browse_grid(
                state,
                encore_core::api::MOODS_CATEGORY_ID.into(),
                Some(id),
            )
            .await?;
            let cards = items
                .into_iter()
                .take(30)
                .enumerate()
                .map(|(index, item)| card_from_browse(item, index))
                .collect();
            Ok((
                EntityData {
                    kind: "grid".into(),
                    context_kind: "mood".into(),
                    id: entity_id,
                    thumbnail: None,
                    source_id: None,
                    continuation: None,
                    title: fallback_title.into(),
                    subtitle: "Moods & genres".into(),
                    meta: String::new(),
                    description: String::new(),
                    saved: false,
                    tracks: Vec::new(),
                    section_title: String::new(),
                    cards,
                },
                Vec::new(),
            ))
        }
        "daily_mix" => {
            let songs = encore_core::smart::home::mix_tracks(state, &id, 50).await?;
            Ok((
                EntityData {
                    kind: "playlist".into(),
                    context_kind: "daily_mix".into(),
                    id,
                    thumbnail: None,
                    source_id: None,
                    continuation: None,
                    title: fallback_title.into(),
                    subtitle: "Made for you".into(),
                    meta: format!("{} songs", songs.len()),
                    description: "A personal mix from your recovered Ztunes taste profile.".into(),
                    saved: false,
                    tracks: track_rows(&songs),
                    section_title: String::new(),
                    cards: Vec::new(),
                },
                songs,
            ))
        }
        other => Err(format!("Native {other} page wiring is not complete yet")),
    }
}

#[cfg(not(target_os = "windows"))]
fn boot_core(host: Arc<dyn Host>) -> Result<encore_core::boot::Booted, encore_core::boot::Fatal> {
    encore_core::boot::start_core(host)
}

#[cfg(target_os = "windows")]
fn boot_core(
    host: Arc<dyn Host>,
    state_slot: Arc<RwLock<Option<Arc<AppState>>>>,
    media_hwnd: Option<isize>,
) -> Result<encore_core::boot::Booted, encore_core::boot::Fatal> {
    // Keep normal Windows routing (including external TUN adapters). Automatic/manual browser
    // proxy mode is a separate, consent-based layer applied before the shared HTTP client exists.
    let data_dir = host.data_dir();
    std::fs::create_dir_all(&data_dir).ok();
    let db = encore_core::boot::open_db(&data_dir)?;
    let detected = crate::windows_proxy::detect(&db);
    let proxy = encore_core::boot::resolve_proxy_with(&db, detected);
    let media = media_hwnd.and_then(|hwnd| crate::native_media::spawn(hwnd, state_slot));
    let mut booted = encore_core::boot::assemble(host, db, proxy.as_deref(), media)?;
    encore_core::boot::start_services(&booted);
    encore_core::boot::start_playback(&mut booted);
    Ok(booted)
}

fn user_home() -> Option<PathBuf> {
    std::env::var_os(if cfg!(target_os = "windows") { "USERPROFILE" } else { "HOME" })
        .map(PathBuf::from)
}

fn app_dirs() -> (PathBuf, PathBuf) {
    #[cfg(target_os = "windows")]
    {
        let data = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .or_else(user_home)
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Ztunes");
        let cache = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| data.clone())
            .join("Ztunes")
            .join("Cache");
        return (data, cache);
    }

    #[cfg(not(target_os = "windows"))]
    {
        let home = user_home().unwrap_or_else(|| PathBuf::from("."));
        let data = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".local/share"))
            .join("ztunes");
        let cache = std::env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".cache"))
            .join("ztunes");
        (data, cache)
    }
}
