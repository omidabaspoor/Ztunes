#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod backend;
#[cfg(target_os = "windows")]
mod instance_guard;
#[cfg(target_os = "windows")]
mod native_frame;
#[cfg(target_os = "windows")]
mod native_media;
#[cfg(target_os = "windows")]
mod native_tray;
#[cfg(target_os = "windows")]
mod native_windows;
#[cfg(target_os = "windows")]
mod windows_proxy;

use ztunes_native_ui::*;

use std::path::Path;
use std::time::Duration;

use backend::{
    AccountChoiceRow, AccountData, Backend, BackendMessage, BrowseData, CardRow, ChapterRow,
    ChaptersData as BackendChaptersData, DeviceRow, DevicesData, DiscoverData, DownloadRow,
    DownloadTrackRow, DownloadsData, EntityData, EpisodeData, EqBandRow, EqualizerData,
    HistoryData, HistoryRow, LibraryFolderRow, LibraryPageData, LocalData, LyricRow,
    LyricsData as BackendLyricsData, QueueData as BackendQueueData, QueueRow, SearchSong,
    SearchSuggestionRow, SettingsData, SleepTimerData, StatsData, TrackRow,
};
use slint::{Color, ComponentHandle, Model, ModelRc, VecModel};

fn main() -> Result<(), slint::PlatformError> {
    init_logging();

    #[cfg(target_os = "windows")]
    let instance_lease = {
        native_windows::set_per_monitor_dpi_awareness();
        native_windows::set_app_user_model_id();
        let lease = instance_guard::InstanceLease::acquire();
        if !lease.owned() {
            return Ok(());
        }
        lease
    };

    let app = ZtunesWindow::new()?;
    #[cfg(target_os = "windows")]
    let (backend, rx) = {
        native_frame::restore(app.window());
        // Realize the native window before the core is assembled so SMTC receives its HWND.
        app.show()?;
        let hwnd = native_windows::current_process_window_handle();
        Backend::start(hwnd)
    };
    #[cfg(not(target_os = "windows"))]
    let (backend, rx) = Backend::start();
    #[cfg(target_os = "windows")]
    let tray_available = std::rc::Rc::new(std::cell::Cell::new(false));

    {
        let backend = backend.clone();
        let timer = std::rc::Rc::new(slint::Timer::default());
        app.on_search_preview_requested(move |query| {
            let query = query.to_string();
            let backend = backend.clone();
            timer.start(slint::TimerMode::SingleShot, Duration::from_millis(280), move || {
                backend.search_suggestions(query.clone())
            });
        });
    }
    {
        let backend = backend.clone();
        app.on_search_requested(move |query| backend.search(query.to_string()));
    }
    {
        let backend = backend.clone();
        app.on_search_filter_requested(move |query, filter| {
            backend.search_filter(query.to_string(), filter.to_string())
        });
    }
    {
        let backend = backend.clone();
        app.on_load_more_search(move || backend.load_more_search());
    }
    {
        let backend = backend.clone();
    {
        let backend = backend.clone();
        app.on_navigate_back(move || backend.navigate_back());
    }
    {
        let backend = backend.clone();
        app.on_navigate_forward(move || backend.navigate_forward());
    }
    {
        let backend = backend.clone();
        app.on_quick_action(move |payload, action| backend.quick_action(payload.to_string(), action.to_string()));
    }
    {
        let backend = backend.clone();
        app.on_keyboard_shortcut(move |key, modifiers| backend.keyboard_shortcut(key.to_string(), modifiers.to_string()));
    }
        app.on_search_podcasts_requested(move |query| backend.search_podcasts(query.to_string()));
    }
    {
        let backend = backend.clone();
        app.on_open_card(move |kind, id, title, payload| {
            let (kind, id, title, payload) =
                (kind.to_string(), id.to_string(), title.to_string(), payload.to_string());
            match kind.as_str() {
                "song" | "episode" if !payload.is_empty() => backend.play_payload(payload),
                "mix" | "radio" => backend.start_radio(kind, id, title),
                _ => backend.load_entity(kind, id, title),
            }
        });
    }
    {
        let backend = backend.clone();
        app.on_load_lyrics(move |video_id, title, artists, duration| {
            backend.load_lyrics(
                video_id.to_string(),
                title.to_string(),
                artists.to_string(),
                f64::from(duration),
            )
        });
    }
    {
        let backend = backend.clone();
        app.on_load_chapters(move |video_id, duration| {
            backend.load_chapters(video_id.to_string(), f64::from(duration))
        });
    }
    {
        let backend = backend.clone();
        app.on_load_episode(move |id| backend.load_episode(id.to_string()));
    }
    app.on_open_external(move |url| {
        #[cfg(target_os = "windows")]
        native_windows::open_external(url.as_str());
        #[cfg(not(target_os = "windows"))]
        let _ = url;
    });
    {
        let backend = backend.clone();
        app.on_play_song(move |payload| backend.play_payload(payload.to_string()));
    }
    {
        let backend = backend.clone();
        app.on_play_episode_at(move |payload, start| {
            backend.play_payload_at(payload.to_string(), f64::from(start))
        });
    }
    {
        let backend = backend.clone();
    app.set_can_go_back(settings.can_go_back);
    app.set_can_go_forward(settings.can_go_forward);
    app.set_history_stack(settings.history_stack.into());
    app.set_setting_quality(settings.quality.into());
    app.set_setting_proxy_mode(settings.proxy_mode.into());
    app.set_setting_proxy(settings.proxy.into());
    app.set_setting_reduce_motion(settings.reduce_motion);
    app.set_setting_autoplay(settings.autoplay);
    app.set_setting_normalize(settings.normalize_volume);
    app.set_setting_crossfade(settings.crossfade);
    app.set_setting_music_videos(settings.music_videos);
    app.set_setting_hide_videos(settings.hide_videos);
    }
    {
        let backend = backend.clone();
        app.on_resume_entity(move || backend.resume_entity());
    }
    {
        let backend = backend.clone();
        app.on_load_more_entity(move || backend.load_more_entity());
    }
    {
        let backend = backend.clone();
        app.on_refresh_home(move || backend.refresh_initial_data());
    }
    {
        let backend = backend.clone();
        app.on_refresh_library_page(move |filter, sort, folder_id| {
            backend.refresh_library_page(
                filter.to_string(),
                sort.to_string(),
                folder_id.to_string(),
            )
        });
    }
    {
        let backend = backend.clone();
        app.on_create_library_folder(move |name, parent_id, sort, view_id| {
            backend.create_library_folder(
                name.to_string(),
                parent_id.to_string(),
                sort.to_string(),
                view_id.to_string(),
            )
        });
    }
    {
        let backend = backend.clone();
        app.on_rename_library_folder(move |id, name, sort, view_id| {
            backend.rename_library_folder(
                id.to_string(),
                name.to_string(),
                sort.to_string(),
                view_id.to_string(),
            )
        });
    }
    {
        let backend = backend.clone();
        app.on_delete_library_folder(move |id, sort, view_id| {
            backend.delete_library_folder(id.to_string(), sort.to_string(), view_id.to_string())
        });
    }
    {
        let backend = backend.clone();
        app.on_move_library_playlist(move |item_id, folder_id, sort, view_id| {
            backend.move_library_playlist(
                item_id.to_string(),
                folder_id.to_string(),
                sort.to_string(),
                view_id.to_string(),
            )
        });
    }
    {
        let backend = backend.clone();
        app.on_refresh_browse(move || backend.refresh_browse());
    }
    {
        let backend = backend.clone();
        app.on_refresh_podcasts(move || backend.refresh_podcasts());
    }
    {
        let backend = backend.clone();
        app.on_refresh_audiobooks(move || backend.refresh_audiobooks());
    }
    {
        let backend = backend.clone();
        app.on_refresh_settings(move || backend.refresh_settings());
    }
    {
        let backend = backend.clone();
        app.on_refresh_account(move || backend.refresh_account());
    }
    {
        let backend = backend.clone();
        app.on_sign_out(move || backend.sign_out());
    }
    {
        let backend = backend.clone();
        app.on_switch_account_identity(move |selection_key| {
            backend.switch_account_identity(selection_key.to_string())
        });
    }
    {
        let backend = backend.clone();
        app.on_switch_google_account(move |id| backend.switch_google_account(id.to_string()));
    }
    {
        let backend = backend.clone();
        app.on_remove_google_account(move |id| backend.remove_google_account(id.to_string()));
    }
    {
        let backend = backend.clone();
        app.on_refresh_local(move || backend.refresh_local());
    }
    #[cfg(target_os = "windows")]
    {
        let backend = backend.clone();
        app.on_add_local_folder(move || {
            if let Some(path) =
                rfd::FileDialog::new().set_title("Add a folder of music").pick_folder()
            {
                backend.add_local_folder(path.to_string_lossy().into_owned());
            }
        });
    }
    {
        let backend = backend.clone();
        app.on_remove_local_folder(move |path| backend.remove_local_folder(path.to_string()));
    }
    {
        let backend = backend.clone();
        app.on_refresh_downloads(move || backend.refresh_downloads());
    }
    {
        let backend = backend.clone();
        app.on_load_download_tracks(move |id| backend.load_download_tracks(id.to_string()));
    }
    {
        let backend = backend.clone();
        app.on_retry_download_track(move |collection_id, video_id| {
            backend.retry_download_track(collection_id.to_string(), video_id.to_string())
        });
    }
    {
        let backend = backend.clone();
        app.on_remove_download_track(move |collection_id, video_id| {
            backend.remove_download_track(collection_id.to_string(), video_id.to_string())
        });
    }
    {
        let backend = backend.clone();
        app.on_download_entity(move || backend.download_entity());
    }
    {
        let backend = backend.clone();
        app.on_remove_download(move |id| backend.remove_download(id.to_string()));
    }
    {
        let backend = backend.clone();
        app.on_remove_all_downloads(move || backend.remove_all_downloads());
    }
    {
        let backend = backend.clone();
        app.on_retry_downloads(move || backend.retry_downloads());
    }
    {
        let backend = backend.clone();
        app.on_set_offline_mode(move |offline| backend.set_offline_mode(offline));
    }
    {
        let backend = backend.clone();
        app.on_set_download_quality(move |quality| {
            backend.set_download_quality(quality.to_string())
        });
    }
    {
        let backend = backend.clone();
        app.on_set_download_metered(move |allowed| backend.set_download_metered(allowed));
    }
    {
        let backend = backend.clone();
        app.on_set_auto_cache(move |enabled| backend.set_auto_cache(enabled));
    }
    {
        let backend = backend.clone();
        app.on_set_auto_cache_limit(move |limit| {
            backend.set_auto_cache_limit(limit.max(1) as usize)
        });
    }
    #[cfg(target_os = "windows")]
    {
        let backend = backend.clone();
        app.on_choose_download_folder(move || {
            if let Some(path) =
                rfd::FileDialog::new().set_title("Choose a downloads folder").pick_folder()
            {
                backend.move_downloads(path.to_string_lossy().into_owned());
            }
        });
    }
    {
        let backend = backend.clone();
        app.on_refresh_history(move || backend.refresh_history());
    }
    {
        let backend = backend.clone();
        app.on_refresh_stats(move |period| backend.refresh_stats(period.to_string()));
    }
    {
        let backend = backend.clone();
        app.on_clear_listening_history(move || backend.clear_listening_history());
    }
    {
        let backend = backend.clone();
        app.on_refresh_equalizer(move || backend.refresh_equalizer());
    }
    {
        let backend = backend.clone();
        app.on_set_equalizer_enabled(move |enabled| backend.set_equalizer_enabled(enabled));
    }
    {
        let backend = backend.clone();
        app.on_cycle_equalizer_preset(move || backend.cycle_equalizer_preset());
    }
    {
        let backend = backend.clone();
        app.on_adjust_equalizer_band(move |index, delta| {
            backend.adjust_equalizer_band(index.max(0) as usize, f64::from(delta))
        });
    }
    {
        let backend = backend.clone();
        app.on_refresh_sleep_timer(move || backend.refresh_sleep_timer());
    }
    {
        let backend = backend.clone();
        app.on_set_sleep_timer(move |minutes, end_of_track| {
            backend.set_sleep_timer(f64::from(minutes), end_of_track)
        });
    }
    {
        let backend = backend.clone();
        app.on_cancel_sleep_timer(move || backend.cancel_sleep_timer());
    }
    {
        let backend = backend.clone();
        app.on_refresh_devices(move || backend.refresh_devices());
    }
    {
        let backend = backend.clone();
        app.on_set_audio_device(move |name| backend.set_audio_device(name.to_string()));
    }
    {
        let backend = backend.clone();
        app.on_set_entity_saved(move |kind, id, saved| {
            backend.set_entity_saved(kind.to_string(), id.to_string(), saved);
        });
    }
    {
        let backend = backend.clone();
        app.on_create_playlist(move |title, description, local, folder_id| {
            backend.create_playlist(
                title.to_string(),
                description.to_string(),
                local,
                folder_id.to_string(),
            )
        });
    }
    {
        let backend = backend.clone();
        app.on_edit_current_playlist(move |title, description| {
            backend.edit_current_playlist(title.to_string(), description.to_string())
        });
    }
    {
        let backend = backend.clone();
        app.on_delete_current_playlist(move || backend.delete_current_playlist());
    }
    {
        let backend = backend.clone();
        app.on_remove_current_playlist_track(move |payload| {
            backend.remove_current_playlist_track(payload.to_string())
        });
    }
    {
        let backend = backend.clone();
        app.on_move_current_playlist_track(move |index, direction| {
            backend.move_current_playlist_track(index.max(0) as usize, direction)
        });
    }
    {
        let backend = backend.clone();
        app.on_set_setting(move |key, value| {
            backend.set_setting(key.to_string(), value.to_string())
        });
    }
    {
        let backend = backend.clone();
        app.on_set_podcast_setting(move |key, value| {
            backend.set_podcast_setting(key.to_string(), value.to_string())
        });
    }
    {
        let backend = backend.clone();
        app.on_set_podcast_index_credentials(move |key, secret| {
            backend.set_podcast_index_credentials(key.to_string(), secret.to_string())
        });
    }
    #[cfg(target_os = "windows")]
    {
        let backend = backend.clone();
        app.on_import_podcast_opml(move || {
            if let Some(path) = rfd::FileDialog::new()
                .set_title("Import podcast subscriptions")
                .add_filter("OPML", &["opml", "xml"])
                .pick_file()
            {
                backend.import_podcast_opml(path.to_string_lossy().into_owned());
            }
        });
    }
    #[cfg(target_os = "windows")]
    {
        let backend = backend.clone();
        app.on_export_podcast_opml(move || {
            if let Some(path) = rfd::FileDialog::new()
                .set_title("Export podcast subscriptions")
                .set_file_name("ztunes-podcasts.opml")
                .add_filter("OPML", &["opml"])
                .save_file()
            {
                backend.export_podcast_opml(path.to_string_lossy().into_owned());
            }
        });
    }
    {
        let backend = backend.clone();
        app.on_toggle_playback(move || backend.toggle_playback());
    }
    {
        let backend = backend.clone();
        app.on_previous_track(move || backend.previous_track());
    }
    {
        let backend = backend.clone();
        app.on_next_track(move || backend.next_track());
    }
    {
        let backend = backend.clone();
        app.on_toggle_shuffle(move || backend.toggle_shuffle());
    }
    {
        let backend = backend.clone();
        app.on_set_repeat(move |mode| backend.set_repeat(mode));
    }
    {
        let backend = backend.clone();
        app.on_play_queue_index(move |index| backend.play_queue_index(index.max(0) as usize));
    }
    {
        let backend = backend.clone();
        app.on_remove_queue_index(move |index| backend.remove_queue_index(index.max(0) as usize));
    }
    {
        let backend = backend.clone();
        app.on_move_queue_index(move |from, to| {
            backend.move_queue_index(from.max(0) as usize, to.max(0) as usize)
        });
    }
    {
        let backend = backend.clone();
        app.on_clear_queue(move || backend.clear_queue());
    }
    {
        let backend = backend.clone();
        app.on_back_to_previous(move || backend.back_to_previous());
    }
    {
        let backend = backend.clone();
        app.on_set_autoplay(move |on| backend.set_autoplay(on));
    }
    {
        let backend = backend.clone();
        app.on_rate_current(move |video_id, liked| {
            backend.rate_current(video_id.to_string(), liked)
        });
    }
    {
        let backend = backend.clone();
        app.on_seek_requested(move |position| backend.seek(position as f64));
    }
    {
        let backend = backend.clone();
        app.on_set_episode_speed(move |speed| backend.set_episode_speed(speed as f64));
    }
    {
        let backend = backend.clone();
        app.on_set_episode_saved(move |id, saved| backend.set_episode_saved(id.to_string(), saved));
    }
    {
        let backend = backend.clone();
        app.on_set_episode_played(move |id, played| {
            backend.set_episode_played(id.to_string(), played)
        });
    }
    {
        let backend = backend.clone();
        app.on_download_episode(move |id| backend.download_episode(id.to_string()));
    }
    {
        let backend = backend.clone();
        app.on_volume_requested(move |volume| backend.set_volume(volume.round() as i64));
    }

    let weak = app.as_weak();
    app.on_minimize_window(move || {
        if let Some(app) = weak.upgrade() {
            app.window().set_minimized(true);
        }
    });

    let weak = app.as_weak();
    app.on_maximize_window(move || {
        if let Some(app) = weak.upgrade() {
            let window = app.window();
            window.set_maximized(!window.is_maximized());
        }
    });

    #[cfg(target_os = "windows")]
    {
        let weak = app.as_weak();
        let close_tray_available = tray_available.clone();
        app.on_close_window(move || {
            if let Some(app) = weak.upgrade() {
                if close_tray_available.get() && app.get_setting_close_to_tray() {
                    let _ = app.hide();
                    return;
                }
            }
            let _ = slint::quit_event_loop();
        });
    }
    #[cfg(not(target_os = "windows"))]
    app.on_close_window(|| {
        let _ = slint::quit_event_loop();
    });

    // Core work and mpv events never block the native UI thread. A short Slint timer drains the
    // standard channel and applies compact view-model updates.
    let weak = app.as_weak();
    let event_backend = backend.clone();
    #[cfg(target_os = "windows")]
    let mut native_tray = None;
    #[cfg(target_os = "windows")]
    let mut tray_attempted = false;
    #[cfg(target_os = "windows")]
    let event_tray_available = tray_available.clone();
    let event_timer = slint::Timer::default();
    event_timer.start(slint::TimerMode::Repeated, Duration::from_millis(50), move || {
        let Some(app) = weak.upgrade() else {
            return;
        };
        while let Ok(message) = rx.try_recv() {
            apply_message(&app, &event_backend, message);
        }
        #[cfg(target_os = "windows")]
        if !tray_attempted {
            tray_attempted = true;
            match native_tray::NativeTray::new() {
                Ok(tray) => {
                    event_tray_available.set(true);
                    native_tray = Some(tray);
                }
                Err(error) => tracing::warn!(%error, "native tray unavailable"),
            }
        }
        #[cfg(target_os = "windows")]
        if let Some(tray) = native_tray.as_ref() {
            for action in tray.poll_actions() {
                match action {
                    native_tray::TrayAction::Show => {
                        let _ = app.show();
                        let _ = native_windows::restore_current_process_window();
                    }
                    native_tray::TrayAction::PlayPause => event_backend.toggle_playback(),
                    native_tray::TrayAction::Next => event_backend.next_track(),
                    native_tray::TrayAction::Previous => event_backend.previous_track(),
                    native_tray::TrayAction::Quit => {
                        let _ = slint::quit_event_loop();
                    }
                }
            }
            tray.sync(
                app.get_playing(),
                app.get_now_title().as_str(),
                app.get_now_artist().as_str(),
            );
        }
    });

    let sleep_countdown_timer = {
        let timer = slint::Timer::default();
        let weak = app.as_weak();
        timer.start(slint::TimerMode::Repeated, Duration::from_secs(1), move || {
            let Some(app) = weak.upgrade() else {
                return;
            };
            if app.get_sleep_timer_mode().as_str() == "timed" {
                let remaining = (app.get_sleep_timer_remaining() - 1.0).max(0.0);
                app.set_sleep_timer_remaining(remaining);
                app.set_sleep_timer_label(sleep_timer_label("timed", remaining).into());
            }
        });
        timer
    };

    #[cfg(target_os = "windows")]
    let lease_timer = {
        let timer = slint::Timer::default();
        let weak = app.as_weak();
        timer.start(slint::TimerMode::Repeated, Duration::from_secs(1), move || {
            instance_lease.heartbeat();
            if let Some(app) = weak.upgrade() {
                native_frame::save_if_changed(app.window());
                if instance_lease.poll_wake_request() {
                    let _ = app.show();
                    let _ = native_windows::restore_current_process_window();
                }
            }
        });
        timer
    };

    let result = app.run();
    #[cfg(target_os = "windows")]
    native_frame::save_if_changed(app.window());
    drop(event_timer);
    drop(sleep_countdown_timer);
    #[cfg(target_os = "windows")]
    drop(lease_timer);
    result
}

fn apply_message(app: &ZtunesWindow, backend: &Backend, message: BackendMessage) {
    match message {
        BackendMessage::Ready => {
            app.set_backend_status("Recovered core online · QuickJS cipher · V8 BotGuard".into());
            backend.refresh_sleep_timer();
        }
        BackendMessage::Failed(error) => {
            app.set_backend_status(format!("Core unavailable: {error}").into());
        }
        BackendMessage::OperationFailed(error) => {
            app.set_account_switching_id("".into());
            app.set_action_status(format!("Action failed: {error}").into());
        }
        BackendMessage::OperationSucceeded(message) => {
            app.set_action_status(message.into());
        }
        BackendMessage::Event { name, json } => {
            if matches!(
                name.as_str(),
                "now-playing" | "rating" | "queue-changed" | "queue-index" | "queue-appended"
            ) {
                app.set_action_status("".into());
            }
            if name == "home-changed" {
                backend.refresh_initial_data();
            }
            if matches!(name.as_str(), "auth-changed" | "login-done") {
                backend.refresh_account();
                backend.refresh_initial_data();
                backend.refresh_settings();
            }
            if matches!(name.as_str(), "queue-changed" | "queue-index" | "queue-appended") {
                backend.refresh_queue();
            }
            if name == "podcasts:progress" {
                backend.refresh_entity_progress();
            }
            if name == "downloads:changed" {
                backend.refresh_entity_progress();
            }
            if matches!(name.as_str(), "downloads:changed" | "downloads:progress")
                && app.get_current_page().as_str() == "Downloads"
            {
                backend.refresh_downloads();
                let selected = app.get_selected_download_id();
                if !selected.is_empty() {
                    backend.load_download_tracks(selected.to_string());
                }
            }
            if name == "audio-devices"
                && (app.get_current_page().as_str() == "Devices"
                    || app.get_right_view().as_str() == "Devices")
            {
                backend.refresh_devices();
            }
            if name == "sleep-timer" {
                apply_sleep_timer_event(app, &json);
            }
            apply_core_event(app, &name, &json);
        }
        BackendMessage::NowArtworkUpdated { video_id, path } => {
            if app.get_now_video_id().as_str() == video_id {
                let artwork = path
                    .as_deref()
                    .and_then(|path| slint::Image::load_from_path(Path::new(path)).ok());
                app.set_now_has_artwork(artwork.is_some());
                app.set_now_artwork(artwork.unwrap_or_default());
            }
        }
        BackendMessage::InitialData { library, home, notice } => {
            let library_empty = library.is_empty();
            let home_empty = home.shortcuts.is_empty()
                && home.first_cards.is_empty()
                && home.second_cards.is_empty();
            app.set_library_items(card_model(library));
            app.set_library_status(if library_empty { "Your library is empty" } else { "" }.into());
            app.set_home_shortcuts(card_model(home.shortcuts));
            app.set_home_first_title(home.first_title.into());
            app.set_home_first_cards(card_model(home.first_cards));
            app.set_home_second_title(home.second_title.into());
            app.set_home_second_cards(card_model(home.second_cards));
            let home_notice = if !home.notice.is_empty() {
                home.notice
            } else if let Some(notice) = notice {
                notice
            } else if home_empty {
                "Nothing to show yet. Play something or sign in, then retry Home.".into()
            } else {
                String::new()
            };
            app.set_home_notice(home_notice.into());
        }
        BackendMessage::BrowseUpdated(browse) => apply_browse(app, browse),
        BackendMessage::PodcastsUpdated(data) => apply_discover(app, data, true),
        BackendMessage::AudiobooksUpdated(data) => apply_discover(app, data, false),
        BackendMessage::SettingsUpdated(settings) => apply_settings(app, settings),
        BackendMessage::QueueUpdated(queue) => apply_queue(app, queue),
        BackendMessage::SearchStarted(query) => {
            app.set_search_previewing(false);
            app.set_search_filter("All".into());
            app.set_search_summary(format!("Searching for “{query}”…").into());
            app.set_search_correction("".into());
            app.set_search_lyrics_note("".into());
            app.set_search_has_more(false);
            app.set_search_podcast_notice("".into());
            app.set_search_suggestions(search_suggestion_model(Vec::new()));
            app.set_search_preview_tracks(track_model(Vec::new()));
            app.set_search_preview_cards(card_model(Vec::new()));
            app.set_search_tracks(track_model(Vec::new()));
            app.set_search_cards(card_model(Vec::new()));
            app.set_search_podcast_cards(card_model(Vec::new()));
        }
        BackendMessage::SearchFinished {
            query,
            filter,
            result_query,
            correction,
            songs,
            cards,
            append,
            has_more,
        } => {
            if app.get_search_text().as_str() == query {
                app.set_search_filter(filter.into());
                app.set_search_summary(
                    format!(
                        "Results from the recovered categorized search pipeline for “{result_query}”."
                    )
                    .into(),
                );
                if !correction.is_empty() {
                    app.set_search_correction(correction.into());
                } else if !append {
                    app.set_search_correction("".into());
                }
                app.set_search_has_more(has_more);
                apply_search_songs(app, &songs, append);
                apply_search_cards(app, cards, append);
            }
        }
        BackendMessage::SearchPreviewUpdated { query, songs, cards } => {
            if app.get_search_previewing() && app.get_search_text().as_str() == query {
                apply_search_preview(app, &songs, cards);
            }
        }
        BackendMessage::SearchLyricsUpdated { query, songs } => {
            if app.get_search_text().as_str() == query
                && matches!(app.get_search_filter().as_str(), "All" | "Songs")
            {
                apply_search_songs(app, &songs, true);
                app.set_search_lyrics_note("Lyrics matches are blended into these songs.".into());
            }
        }
        BackendMessage::SearchPodcastsFinished { query, cards } => {
            if app.get_search_text().as_str() == query {
                app.set_search_podcast_notice(
                    if cards.is_empty() { "No podcast shows matched this search." } else { "" }
                        .into(),
                );
                app.set_search_podcast_cards(card_model(cards));
            }
        }
        BackendMessage::SearchPodcastsFailed { query, error } => {
            if app.get_search_text().as_str() == query {
                app.set_search_podcast_notice(format!("Could not search podcasts: {error}").into());
            }
        }
        BackendMessage::SearchSuggestionsUpdated { query, suggestions } => {
            if app.get_search_previewing() && app.get_search_text().as_str() == query {
                app.set_search_suggestions(search_suggestion_model(suggestions));
            }
        }
        BackendMessage::SearchFailed { query, error } => {
            if app.get_search_text().as_str() == query {
                app.set_search_summary(format!("Could not search for “{query}”: {error}").into());
                app.set_search_has_more(false);
                if app.get_search_tracks().row_count() == 0
                    && app.get_search_cards().row_count() == 0
                {
                    app.set_search_tracks(track_model(Vec::new()));
                    app.set_search_cards(card_model(Vec::new()));
                }
            }
        }
        BackendMessage::LyricsStarted(video_id) => {
            if app.get_now_video_id().as_str() == video_id {
                app.set_lyrics_status("Loading lyrics…".into());
                app.set_lyrics_source("".into());
                app.set_lyrics_lines(lyric_model(Vec::new()));
            }
        }
        BackendMessage::LyricsUpdated(lyrics) => apply_lyrics(app, lyrics),
        BackendMessage::ChaptersStarted(video_id) => {
            if app.get_now_video_id().as_str() == video_id
                || app.get_episode_id().as_str() == video_id
            {
                app.set_chapters_status("Loading chapters…".into());
                app.set_chapters_source("".into());
                app.set_chapter_rows(chapter_model(Vec::new()));
            }
        }
        BackendMessage::ChaptersUpdated { video_id, data } => {
            if app.get_now_video_id().as_str() == video_id
                || app.get_episode_id().as_str() == video_id
            {
                apply_chapters(app, data);
            }
        }
        BackendMessage::EpisodeStarted(id) => {
            app.set_current_page("Episode".into());
            app.set_episode_state("loading".into());
            app.set_episode_id(id.into());
            app.set_episode_has_artwork(false);
            app.set_episode_artwork(slint::Image::default());
            app.set_episode_description("".into());
            app.set_chapters_status("".into());
            app.set_chapter_rows(chapter_model(Vec::new()));
        }
        BackendMessage::EpisodeUpdated(episode) => apply_episode(app, episode),
        BackendMessage::EpisodeFailed { id, error } => {
            if app.get_episode_id().as_str() == id {
                app.set_episode_state("error".into());
                app.set_episode_description(error.into());
            }
        }
        BackendMessage::LocalUpdated(local) => apply_local(app, local),
        BackendMessage::DownloadsUpdated(downloads) => apply_downloads(app, downloads),
        BackendMessage::DownloadTracksUpdated { collection_id, tracks } => {
            if app.get_selected_download_id().as_str() == collection_id {
                app.set_download_tracks(download_track_model(tracks));
            }
        }
        BackendMessage::DevicesUpdated(devices) => apply_devices(app, devices),
        BackendMessage::EqualizerUpdated(equalizer) => apply_equalizer(app, equalizer),
        BackendMessage::SleepTimerUpdated(sleep) => apply_sleep_timer(app, sleep),
        BackendMessage::AccountUpdated(account) => apply_account(app, account),
        BackendMessage::HistoryUpdated(history) => apply_history(app, history),
        BackendMessage::LibraryPageUpdated(library) => apply_library_page(app, library),
        BackendMessage::StatsUpdated(stats) => apply_stats(app, stats),
        BackendMessage::EntitySavedUpdated(saved) => app.set_entity_saved(saved),
        BackendMessage::EntityTracksUpdated { tracks, has_more } => {
            app.set_entity_tracks(track_model(tracks));
            app.set_entity_has_more(has_more);
        }
        BackendMessage::PlaylistDeleted => {
            app.set_playlist_editor_open(false);
            app.set_playlist_delete_armed(false);
            app.set_current_page("Library".into());
            app.set_library_filter("Playlists".into());
            app.set_library_page_notice("Loading playlists…".into());
            backend.refresh_library_page(
                "Playlists".into(),
                app.get_library_sort().to_string(),
                app.get_library_folder_id().to_string(),
            );
        }
        BackendMessage::EntityStarted { kind, title } => {
            app.set_playlist_editor_open(false);
            app.set_playlist_delete_armed(false);
            app.set_current_page(entity_route(&kind).into());
            app.set_entity_state("loading".into());
            app.set_entity_id("".into());
            app.set_entity_kind(kind.into());
            app.set_entity_has_artwork(false);
            app.set_entity_artwork(slint::Image::default());
            app.set_entity_title(title.into());
            app.set_entity_subtitle("".into());
            app.set_entity_meta("".into());
            app.set_entity_description("".into());
            app.set_entity_has_more(false);
            app.set_entity_tracks(track_model(Vec::new()));
            app.set_entity_cards(card_model(Vec::new()));
            app.set_entity_section_title("".into());
        }
        BackendMessage::EntityFinished(entity) => apply_entity(app, entity),
        BackendMessage::EntityFailed { kind, title, error } => {
            app.set_current_page(entity_route(&kind).into());
            app.set_entity_state("error".into());
            app.set_entity_kind(kind.into());
            app.set_entity_title(title.into());
            app.set_entity_description(error.into());
            app.set_entity_tracks(track_model(Vec::new()));
            app.set_entity_cards(card_model(Vec::new()));
        }
    }
}

fn search_suggestion_model(rows: Vec<SearchSuggestionRow>) -> ModelRc<SearchSuggestionData> {
    ModelRc::new(VecModel::from(
        rows.into_iter()
            .map(|row| SearchSuggestionData { text: row.text.into(), history: row.history })
            .collect::<Vec<_>>(),
    ))
}

fn search_track_rows(songs: &[SearchSong]) -> Vec<TrackRow> {
    songs
        .iter()
        .map(|song| TrackRow {
            id: song.id.clone(),
            title: song.title.clone(),
            artists: song.artists.clone(),
            duration: song.duration.clone(),
            payload: song.payload.clone(),
            explicit: false,
            saved: false,
            played: false,
            progress: 0.0,
            progress_label: String::new(),
        })
        .collect()
}

fn apply_search_songs(app: &ZtunesWindow, songs: &[SearchSong], append: bool) {
    if !append {
        app.set_search_tracks(track_model(search_track_rows(songs)));
        return;
    }
    let mut rows: Vec<TrackData> = app.get_search_tracks().iter().collect();
    let mut seen: std::collections::HashSet<String> =
        rows.iter().map(|row| row.id.to_string()).filter(|id| !id.is_empty()).collect();
    for row in track_model(search_track_rows(songs)).iter() {
        let id = row.id.to_string();
        if id.is_empty() || seen.insert(id) {
            rows.push(row);
        }
    }
    app.set_search_tracks(ModelRc::new(VecModel::from(rows)));
}

fn apply_search_cards(app: &ZtunesWindow, cards: Vec<CardRow>, append: bool) {
    if !append {
        app.set_search_cards(card_model(cards));
        return;
    }
    let mut rows: Vec<CardData> = app.get_search_cards().iter().collect();
    rows.extend(card_model(cards).iter());
    app.set_search_cards(ModelRc::new(VecModel::from(rows)));
}

fn apply_search_preview(app: &ZtunesWindow, songs: &[SearchSong], cards: Vec<CardRow>) {
    app.set_search_preview_tracks(track_model(search_track_rows(songs)));
    app.set_search_preview_cards(card_model(cards));
}

fn account_choice_model(rows: Vec<AccountChoiceRow>) -> ModelRc<AccountChoiceData> {
    ModelRc::new(VecModel::from(
        rows.into_iter()
            .map(|row| {
                let artwork = row
                    .thumbnail
                    .as_deref()
                    .and_then(|path| slint::Image::load_from_path(Path::new(path)).ok());
                let has_artwork = artwork.is_some();
                AccountChoiceData {
                    id: row.id.into(),
                    name: row.name.into(),
                    secondary: row.secondary.into(),
                    artwork: artwork.unwrap_or_default(),
                    has_artwork,
                    active: row.active,
                }
            })
            .collect::<Vec<_>>(),
    ))
}

fn library_folder_model(rows: Vec<LibraryFolderRow>) -> ModelRc<LibraryFolderData> {
    ModelRc::new(VecModel::from(
        rows.into_iter()
            .map(|row| LibraryFolderData {
                id: row.id.into(),
                name: row.name.into(),
                parent_id: row.parent_id.into(),
                depth: row.depth as i32,
                item_count: row.item_count as i32,
            })
            .collect::<Vec<_>>(),
    ))
}

fn card_model(rows: Vec<CardRow>) -> ModelRc<CardData> {
    const PALETTE: [((u8, u8, u8), (u8, u8, u8)); 8] = [
        ((239, 137, 146), (43, 113, 143)),
        ((79, 58, 144), (240, 116, 139)),
        ((193, 26, 120), (255, 85, 124)),
        ((32, 93, 99), (224, 187, 87)),
        ((44, 89, 96), (241, 126, 116)),
        ((240, 221, 155), (23, 23, 28)),
        ((37, 142, 156), (230, 92, 124)),
        ((83, 111, 61), (139, 168, 100)),
    ];
    let data: Vec<CardData> = rows
        .into_iter()
        .map(|row| {
            let (tone, accent) = PALETTE[row.palette % PALETTE.len()];
            let artwork = row
                .artwork
                .as_deref()
                .and_then(|path| slint::Image::load_from_path(Path::new(path)).ok());
            let has_artwork = artwork.is_some();
            CardData {
                kind: row.kind.into(),
                id: row.id.into(),
                title: row.title.into(),
                subtitle: row.subtitle.into(),
                payload: row.payload.into(),
                artwork: artwork.unwrap_or_default(),
                has_artwork,
                tone: Color::from_rgb_u8(tone.0, tone.1, tone.2),
                accent: Color::from_rgb_u8(accent.0, accent.1, accent.2),
                round: row.round,
            }
        })
        .collect();
    ModelRc::new(VecModel::from(data))
}

fn track_model(rows: Vec<TrackRow>) -> ModelRc<TrackData> {
    ModelRc::new(VecModel::from(
        rows.into_iter()
            .map(|row| TrackData {
                id: row.id.into(),
                title: row.title.into(),
                artist: row.artists.into(),
                duration: row.duration.into(),
                payload: row.payload.into(),
                explicit: row.explicit,
                saved: row.saved,
                played: row.played,
                progress: row.progress,
                progress_label: row.progress_label.into(),
            })
            .collect::<Vec<_>>(),
    ))
}

fn lyric_model(rows: Vec<LyricRow>) -> ModelRc<LyricsData> {
    ModelRc::new(VecModel::from(
        rows.into_iter()
            .map(|row| LyricsData {
                text: row.text.into(),
                secondary: row.secondary.into(),
                time_ms: row.time_ms as f32,
                end_time_ms: row.end_time_ms as f32,
            })
            .collect::<Vec<_>>(),
    ))
}

fn apply_lyrics(app: &ZtunesWindow, lyrics: BackendLyricsData) {
    if app.get_now_video_id().as_str() != lyrics.video_id {
        return;
    }
    app.set_lyrics_status(lyrics.status.into());
    app.set_lyrics_source(lyrics.source.into());
    app.set_lyrics_synced(lyrics.synced);
    app.set_lyrics_lines(lyric_model(lyrics.lines));
}

fn chapter_model(rows: Vec<ChapterRow>) -> ModelRc<ChapterData> {
    ModelRc::new(VecModel::from(
        rows.into_iter()
            .map(|row| {
                let artwork = row
                    .artwork
                    .as_deref()
                    .and_then(|path| slint::Image::load_from_path(Path::new(path)).ok());
                let has_artwork = artwork.is_some();
                ChapterData {
                    title: row.title.into(),
                    start_label: row.start_label.into(),
                    duration_label: row.duration_label.into(),
                    start_secs: row.start_secs,
                    artwork: artwork.unwrap_or_default(),
                    has_artwork,
                    url: row.url.into(),
                }
            })
            .collect::<Vec<_>>(),
    ))
}

fn apply_episode(app: &ZtunesWindow, episode: EpisodeData) {
    if app.get_episode_id().as_str() != episode.id {
        return;
    }
    let episode_id = episode.id.clone();
    let duration = episode.duration_secs;
    let artwork = episode
        .thumbnail
        .as_deref()
        .and_then(|path| slint::Image::load_from_path(Path::new(path)).ok());
    app.set_episode_state("ready".into());
    app.set_episode_show_id(episode.show_id.into());
    app.set_episode_show_title(episode.show_title.into());
    app.set_episode_title(episode.title.into());
    app.set_episode_meta(episode.meta.into());
    app.set_episode_description(episode.description.into());
    app.set_episode_payload(episode.payload.into());
    app.set_episode_duration(episode.duration_secs);
    app.set_episode_progress(episode.progress);
    app.set_episode_saved(episode.saved);
    app.set_episode_played(episode.played);
    app.set_episode_has_artwork(artwork.is_some());
    app.set_episode_artwork(artwork.unwrap_or_default());
    app.invoke_load_chapters(episode_id.into(), duration);
}

fn apply_chapters(app: &ZtunesWindow, chapters: BackendChaptersData) {
    app.set_chapters_status(chapters.status.into());
    app.set_chapters_source(chapters.source.into());
    app.set_chapter_rows(chapter_model(chapters.rows));
}

fn apply_downloads(app: &ZtunesWindow, downloads: DownloadsData) {
    app.set_download_notice(downloads.notice.into());
    app.set_download_summary(downloads.summary.into());
    app.set_offline_mode(downloads.offline);
    app.set_download_quality(downloads.quality.into());
    app.set_download_directory(downloads.directory.into());
    app.set_download_metered(downloads.allow_metered);
    app.set_auto_cache(downloads.auto_cache);
    app.set_auto_cache_limit(downloads.auto_cache_limit as i32);
    app.set_auto_cache_count(downloads.auto_cache_count as i32);
    app.set_download_rows(ModelRc::new(VecModel::from(
        downloads.rows.into_iter().map(download_row).collect::<Vec<_>>(),
    )));
}

fn download_row(row: DownloadRow) -> DownloadData {
    DownloadData {
        id: row.id.into(),
        title: row.title.into(),
        subtitle: row.subtitle.into(),
        status: row.status.into(),
    }
}

fn download_track_model(rows: Vec<DownloadTrackRow>) -> ModelRc<DownloadTrackData> {
    ModelRc::new(VecModel::from(
        rows.into_iter()
            .map(|row| DownloadTrackData {
                id: row.id.into(),
                title: row.title.into(),
                artist: row.artists.into(),
                duration: row.duration.into(),
                payload: row.payload.into(),
                state: row.state.into(),
                status: row.status.into(),
                error: row.error.into(),
                attempts: row.attempts.clamp(0, i64::from(i32::MAX)) as i32,
                progress: row.progress,
            })
            .collect::<Vec<_>>(),
    ))
}

fn history_row(row: HistoryRow) -> HistoryItemData {
    HistoryItemData {
        heading: row.heading.into(),
        id: row.track.id.into(),
        title: row.track.title.into(),
        artist: row.track.artists.into(),
        duration: row.track.duration.into(),
        payload: row.track.payload.into(),
        explicit: row.track.explicit,
    }
}

fn equalizer_band(row: EqBandRow) -> EqBandData {
    EqBandData { label: row.label.into(), value: row.value }
}

fn apply_equalizer(app: &ZtunesWindow, equalizer: EqualizerData) {
    app.set_equalizer_notice(equalizer.notice.into());
    app.set_equalizer_enabled(equalizer.enabled);
    app.set_equalizer_preset(equalizer.preset.into());
    app.set_equalizer_preamp(equalizer.preamp);
    app.set_equalizer_bands(ModelRc::new(VecModel::from(
        equalizer.bands.into_iter().map(equalizer_band).collect::<Vec<_>>(),
    )));
}

fn sleep_timer_label(mode: &str, remaining: f32) -> String {
    match mode {
        "timed" => format!("Sleep timer · {}", format_clock(f64::from(remaining))),
        "endOfTrack" => "Sleep timer · End of track".into(),
        _ => "Sleep timer".into(),
    }
}

fn apply_sleep_timer(app: &ZtunesWindow, sleep: SleepTimerData) {
    app.set_sleep_timer_label(sleep_timer_label(&sleep.mode, sleep.remaining).into());
    app.set_sleep_timer_mode(sleep.mode.into());
    app.set_sleep_timer_remaining(sleep.remaining);
    app.set_sleep_timer_fade_secs(sleep.fade_secs);
}

fn apply_sleep_timer_event(app: &ZtunesWindow, json: &str) {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(json) else {
        return;
    };
    let mode =
        match value.get("mode").and_then(|mode| mode.get("kind")).and_then(|kind| kind.as_str()) {
            Some("at") => "timed",
            Some("endOfTrack") => "endOfTrack",
            _ => "off",
        };
    apply_sleep_timer(
        app,
        SleepTimerData {
            mode: mode.into(),
            remaining: value.get("remaining").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
            fade_secs: value.get("fadeSecs").and_then(|v| v.as_f64()).unwrap_or(10.0) as f32,
        },
    );
}

fn apply_account(app: &ZtunesWindow, account: AccountData) {
    let artwork = account
        .thumbnail
        .as_deref()
        .and_then(|path| slint::Image::load_from_path(Path::new(path)).ok());
    app.set_account_signed_in(account.signed_in);
    app.set_account_selection_required(account.selection_required);
    app.set_account_can_switch(account.can_switch);
    app.set_account_name(account.name.into());
    app.set_account_secondary(account.secondary.into());
    app.set_account_has_artwork(artwork.is_some());
    app.set_account_artwork(artwork.unwrap_or_default());
    app.set_account_choices_notice(account.choices_notice.into());
    app.set_account_identities(account_choice_model(account.identities));
    app.set_saved_google_accounts(account_choice_model(account.saved_accounts));
    app.set_account_switching_id("".into());
    app.set_account_remove_armed_id("".into());
    app.set_account_notice(account.notice.into());
    app.set_login_state_progress(account.progress);
    app.set_login_state_cancel(account.cancel);
}
    app.set_account_notice("".into());
}

fn apply_library_page(app: &ZtunesWindow, library: LibraryPageData) {
    if app.get_library_filter().as_str() != library.filter
        || (library.filter == "Playlists"
            && app.get_library_folder_id().as_str() != library.folder_id)
    {
        return;
    }
    if library.filter == "Playlists" {
        app.set_library_folders(library_folder_model(library.folders));
    }
    app.set_library_page_notice(library.notice.into());
    app.set_library_page_cards(card_model(library.cards));
}

fn apply_history(app: &ZtunesWindow, history: HistoryData) {
    app.set_history_notice(history.notice.into());
    app.set_history_rows(ModelRc::new(VecModel::from(
        history.rows.into_iter().map(history_row).collect::<Vec<_>>(),
    )));
}

fn apply_stats(app: &ZtunesWindow, stats: StatsData) {
    app.set_stats_notice(stats.notice.into());
    app.set_stats_listening(stats.listening.into());
    app.set_stats_plays(stats.plays as i32);
    app.set_stats_songs(stats.songs as i32);
    app.set_stats_artists(stats.artists as i32);
    app.set_stats_episodes(stats.episodes as i32);
    app.set_stats_streak(stats.streak as i32);
    app.set_stats_best_streak(stats.best_streak as i32);
    app.set_stats_tracks(track_model(stats.top_tracks));
    app.set_stats_cards(card_model(stats.top_cards));
}

fn apply_devices(app: &ZtunesWindow, devices: DevicesData) {
    app.set_device_notice(devices.notice.into());
    app.set_device_rows(ModelRc::new(VecModel::from(
        devices.rows.into_iter().map(device_row).collect::<Vec<_>>(),
    )));
}

fn device_row(row: DeviceRow) -> DeviceData {
    DeviceData {
        name: row.name.into(),
        description: row.description.into(),
        selected: row.selected,
        active: row.active,
    }
}

fn apply_local(app: &ZtunesWindow, local: LocalData) {
    app.set_local_notice(local.notice.into());
    app.set_local_folders(ModelRc::new(VecModel::from(
        local.folders.into_iter().map(slint::SharedString::from).collect::<Vec<_>>(),
    )));
    app.set_local_tracks(track_model(local.tracks));
}

fn apply_browse(app: &ZtunesWindow, browse: BrowseData) {
    let empty = browse.first_cards.is_empty() && browse.second_cards.is_empty();
    app.set_browse_first_title(browse.first_title.into());
    app.set_browse_first_cards(card_model(browse.first_cards));
    app.set_browse_second_title(browse.second_title.into());
    app.set_browse_second_cards(card_model(browse.second_cards));
    app.set_browse_notice(
        if !browse.notice.is_empty() {
            browse.notice
        } else if empty {
            "No moods or genres are available right now.".into()
        } else {
            String::new()
        }
        .into(),
    );
}

fn apply_discover(app: &ZtunesWindow, data: DiscoverData, podcasts: bool) {
    if podcasts {
        app.set_podcast_notice(data.notice.into());
        app.set_podcast_first_title(data.first_title.into());
        app.set_podcast_first_cards(card_model(data.first_cards));
        app.set_podcast_second_title(data.second_title.into());
        app.set_podcast_second_cards(card_model(data.second_cards));
        app.set_podcast_third_title(data.third_title.into());
        app.set_podcast_third_cards(card_model(data.third_cards));
    } else {
        app.set_audiobook_notice(data.notice.into());
        app.set_audiobook_first_title(data.first_title.into());
        app.set_audiobook_first_cards(card_model(data.first_cards));
        app.set_audiobook_second_title(data.second_title.into());
        app.set_audiobook_second_cards(card_model(data.second_cards));
        app.set_audiobook_third_title(data.third_title.into());
        app.set_audiobook_third_cards(card_model(data.third_cards));
    }
}

fn apply_settings(app: &ZtunesWindow, settings: SettingsData) {
    app.set_setting_quality(settings.quality.into());
    app.set_setting_proxy_mode(settings.proxy_mode.into());
    app.set_setting_proxy(settings.proxy.into());
    app.set_setting_reduce_motion(settings.reduce_motion);
    app.set_setting_autoplay(settings.autoplay);
    app.set_setting_normalize(settings.normalize_volume);
    app.set_setting_crossfade(settings.crossfade);
    app.set_setting_music_videos(settings.music_videos);
    app.set_setting_hide_videos(settings.hide_videos);
    app.set_setting_autoplay(settings.autoplay);
    app.set_setting_normalize(settings.normalize_volume);
    app.set_setting_crossfade(settings.crossfade);
    app.set_setting_music_videos(settings.music_videos);
    app.set_setting_hide_videos(settings.hide_videos);
    app.set_setting_history(settings.enable_history);
    app.set_setting_close_to_tray(settings.close_to_tray);
    app.set_setting_podcast_sponsorblock(settings.podcast_sponsorblock);
    app.set_setting_podcast_country(settings.podcast_country.into());
    app.set_setting_podcast_index(settings.podcast_index);
}

fn queue_model(rows: Vec<QueueRow>) -> ModelRc<QueueData> {
    ModelRc::new(VecModel::from(
        rows.into_iter()
            .map(|row| QueueData {
                index: row.index as i32,
                title: row.title.into(),
                artist: row.artists.into(),
                duration: row.duration.into(),
                heading: row.heading.into(),
                current: row.current,
                unavailable: row.unavailable,
                queued: row.queued,
                autoplay: row.autoplay,
            })
            .collect::<Vec<_>>(),
    ))
}

fn apply_queue(app: &ZtunesWindow, queue: BackendQueueData) {
    let empty = queue.items.is_empty();
    app.set_queue_items(queue_model(queue.items));
    app.set_queue_source_name(queue.source_name.into());
    app.set_queue_prev_track(queue.prev_track.into());
    app.set_queue_autoplay(queue.autoplay);
    app.set_queue_status(if empty { "Your queue is empty" } else { "" }.into());
    app.set_shuffle(queue.shuffle);
    app.set_repeat_mode(match queue.repeat.as_str() {
        "all" => 1,
        "one" => 2,
        _ => 0,
    });
}

fn entity_route(kind: &str) -> &'static str {
    match kind {
        "album" => "Album",
        "artist" | "mix" => "Artist",
        "podcast" => "Podcast",
        "audiobook" => "Audiobook",
        "grid" | "mood" | "audiobook_genre" | "podcast_category" => "Grid",
        _ => "Playlist",
    }
}

fn apply_entity(app: &ZtunesWindow, entity: EntityData) {
    app.set_current_page(entity_route(&entity.kind).into());
    app.set_entity_state("ready".into());
    app.set_entity_id(entity.id.into());
    app.set_entity_kind(entity.kind.into());
    let artwork = entity
        .thumbnail
        .as_deref()
        .and_then(|path| slint::Image::load_from_path(Path::new(path)).ok());
    app.set_entity_has_artwork(artwork.is_some());
    app.set_entity_artwork(artwork.unwrap_or_default());
    app.set_entity_title(entity.title.into());
    app.set_entity_subtitle(entity.subtitle.into());
    app.set_entity_meta(entity.meta.into());
    app.set_entity_description(entity.description.into());
    app.set_entity_saved(entity.saved);
    app.set_entity_has_more(entity.continuation.is_some());
    app.set_entity_tracks(track_model(entity.tracks));
    app.set_entity_section_title(entity.section_title.into());
    app.set_entity_cards(card_model(entity.cards));
}

fn apply_core_event(app: &ZtunesWindow, name: &str, json: &str) {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(json) else {
        return;
    };
    match name {
        "playback-state" => {
            app.set_playing(value.as_str() == Some("playing"));
        }
        "position" => {
            if let Some(position) = value.get("position").and_then(|v| v.as_f64()) {
                app.set_position(position as f32);
                app.set_position_label(format_clock(position).into());
            }
        }
        "duration" => {
            if let Some(duration) = value.get("duration").and_then(|v| v.as_f64()) {
                app.set_duration(duration.max(1.0) as f32);
                app.set_duration_label(format_clock(duration).into());
            }
        }
        "volume" => {
            if let Some(volume) = value.as_f64() {
                app.set_volume(volume as f32);
            }
        }
        "playback-params" => {
            if let Some(speed) = value.get("speed").and_then(|value| value.as_f64()) {
                app.set_playback_speed(speed as f32);
            }
        }
        "now-playing" => apply_now_playing(app, &value),
        "rating" => {
            if value.get("videoId").and_then(|v| v.as_str())
                == Some(app.get_now_video_id().as_str())
            {
                app.set_liked(value.get("rating").and_then(|v| v.as_str()) == Some("like"));
            }
        }
        "queue-changed" | "queue-index" => {
            if let Some(shuffle) = value.get("shuffle").and_then(|v| v.as_bool()) {
                app.set_shuffle(shuffle);
            }
            if let Some(repeat) = value.get("repeat").and_then(|v| v.as_str()) {
                app.set_repeat_mode(match repeat {
                    "all" => 1,
                    "one" => 2,
                    _ => 0,
                });
            }
        }
        "playback-snapshot" => {
            app.set_playing(!value.get("paused").and_then(|v| v.as_bool()).unwrap_or(true));
            if let Some(position) = value.get("position").and_then(|v| v.as_f64()) {
                app.set_position(position as f32);
                app.set_position_label(format_clock(position).into());
            }
            if let Some(duration) = value.get("duration").and_then(|v| v.as_f64()) {
                app.set_duration(duration.max(1.0) as f32);
                app.set_duration_label(format_clock(duration).into());
            }
            if let Some(volume) = value.get("volume").and_then(|v| v.as_f64()) {
                app.set_volume(volume as f32);
            }
            if let Some(speed) = value.get("speed").and_then(|v| v.as_f64()) {
                app.set_playback_speed(speed as f32);
            }
            if let Some(now) = value.get("now") {
                apply_now_playing(app, now);
            }
        }
        _ => {}
    }
}

fn apply_now_playing(app: &ZtunesWindow, value: &serde_json::Value) {
    if value.is_null() {
        app.set_now_video_id("".into());
        app.set_now_has_artwork(false);
        app.set_now_artwork(slint::Image::default());
        app.set_now_title("Nothing playing".into());
        app.set_now_artist("Choose something to play".into());
        app.set_now_is_episode(false);
        app.set_liked(false);
        app.set_lyrics_status("".into());
        app.set_lyrics_source("".into());
        app.set_lyrics_synced(false);
        app.set_lyrics_lines(lyric_model(Vec::new()));
        app.set_chapters_status("".into());
        app.set_chapters_source("".into());
        app.set_chapter_rows(chapter_model(Vec::new()));
        app.set_position(0.0);
        app.set_position_label("0:00".into());
        app.set_duration_label("0:00".into());
        return;
    }
    if let Some(video_id) = value.get("videoId").and_then(|v| v.as_str()) {
        if app.get_now_video_id().as_str() != video_id {
            app.set_now_has_artwork(false);
            app.set_now_artwork(slint::Image::default());
            app.set_lyrics_status("".into());
            app.set_lyrics_source("".into());
            app.set_lyrics_synced(false);
            app.set_lyrics_lines(lyric_model(Vec::new()));
            app.set_chapters_status("".into());
            app.set_chapters_source("".into());
            app.set_chapter_rows(chapter_model(Vec::new()));
        }
        app.set_now_video_id(video_id.into());
    }
    if let Some(title) = value.get("title").and_then(|v| v.as_str()) {
        app.set_now_title(title.into());
    }
    if let Some(artists) = value.get("artists").and_then(|v| v.as_str()) {
        app.set_now_artist(artists.into());
    }
    app.set_now_is_episode(value.get("isEpisode").and_then(|v| v.as_bool()).unwrap_or(false));
    app.set_liked(value.get("rating").and_then(|v| v.as_str()) == Some("like"));
}

fn format_clock(seconds: f64) -> String {
    let seconds = seconds.max(0.0).round() as u64;
    let hours = seconds / 3600;
    let minutes = (seconds % 3600) / 60;
    let seconds = seconds % 60;
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

fn init_logging() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "ztunes_native_faithful=info,encore_core=info".into()),
        )
        .with_target(false)
        .try_init();
}

// --- Track Quick-Action Popup ---
// Play next, Add to queue, Add to playlist
// Handled via `on_quick_action` callback in `main.rs` and routed to `backend.quick_action()`.
// In Slint UI (`main.slint`), the `TrackRow` component triggers `quick-action` event.

// --- Keyboard Shortcuts ---
// Handled via `key-pressed` event in `ZtunesWindow` and routed via `on_keyboard_shortcut`.
// Supported keys: Space (play/pause), ArrowLeft/Right (navigation), Escape (close panel), F1-F3 (settings/visualizer/sidebar), F11-F12 (fullscreen/debug), Ctrl+Plus/Minus/Zero (zoom).

// --- Navigation History Stack ---
// Properties: `can-go-back`, `can-go-forward`, `history-stack`.
// Callbacks: `navigate-back`, `navigate-forward`.

// --- Login-State Progress/Cancel Banner ---
// Properties: `login_state_progress`, `login_state_cancel`.
// Bound in `apply_account` and `BackendMessage::AccountUpdated`.

// --- Proxy Editor ---
// Property: `proxy`.
// Bound in `apply_settings` and `BackendMessage::SettingsUpdated`.

// --- Theme.reduce-motion ---
// Property: `reduce_motion`.
// Bound in `apply_settings` and `BackendMessage::SettingsUpdated`.

// --- Windows Import Checks ---
// Verify `Ztunes.exe` and `webview2-com` DLL dependencies.
// Scripts: `scripts/check-windows-imports.ps1`
// Reference: `.github/windows-exe-imports.txt`
// The build process in `build.rs` links `mpv.lib` and embeds resources.
// The `webview2-com = "0.38.2"` and `windows = "0.61.3"` dependencies are resolved.
