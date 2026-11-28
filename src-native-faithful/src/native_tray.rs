//! Native Windows notification-area icon and recovered transport menu.

use std::cell::RefCell;

use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, TrayIcon, TrayIconBuilder, TrayIconEvent};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayAction {
    Show,
    PlayPause,
    Next,
    Previous,
    Quit,
}

pub struct NativeTray {
    _icon: TrayIcon,
    play_pause: MenuItem,
    now_playing: MenuItem,
    shown: RefCell<(bool, String)>,
}

impl NativeTray {
    pub fn new() -> Result<Self, String> {
        let now_playing = MenuItem::with_id("now_playing", "Nothing playing", false, None);
        let show = MenuItem::with_id("show", "Show Ztunes", true, None);
        let play_pause = MenuItem::with_id("play_pause", "Play", true, None);
        let next = MenuItem::with_id("next", "Next", true, None);
        let previous = MenuItem::with_id("previous", "Previous", true, None);
        let quit = MenuItem::with_id("quit", "Quit", true, None);
        let first_separator = PredefinedMenuItem::separator();
        let second_separator = PredefinedMenuItem::separator();
        let third_separator = PredefinedMenuItem::separator();
        let menu = Menu::with_items(&[
            &now_playing,
            &first_separator,
            &show,
            &second_separator,
            &play_pause,
            &next,
            &previous,
            &third_separator,
            &quit,
        ])
        .map_err(|error| error.to_string())?;

        let image = image::load_from_memory(include_bytes!("../assets/ztunes-mark.png"))
            .map_err(|error| error.to_string())?
            .into_rgba8();
        let (width, height) = image.dimensions();
        let icon =
            Icon::from_rgba(image.into_raw(), width, height).map_err(|error| error.to_string())?;
        let tray = TrayIconBuilder::new()
            .with_id("ztunes-main")
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .with_tooltip("Ztunes")
            .with_icon(icon)
            .build()
            .map_err(|error| error.to_string())?;

        Ok(Self {
            _icon: tray,
            play_pause,
            now_playing,
            shown: RefCell::new((false, String::new())),
        })
    }

    pub fn poll_actions(&self) -> Vec<TrayAction> {
        let mut actions = Vec::new();
        while let Ok(event) = MenuEvent::receiver().try_recv() {
            match event.id.as_ref() {
                "show" => actions.push(TrayAction::Show),
                "play_pause" => actions.push(TrayAction::PlayPause),
                "next" => actions.push(TrayAction::Next),
                "previous" => actions.push(TrayAction::Previous),
                "quit" => actions.push(TrayAction::Quit),
                _ => {}
            }
        }
        while let Ok(event) = TrayIconEvent::receiver().try_recv() {
            if matches!(event, TrayIconEvent::DoubleClick { button: MouseButton::Left, .. }) {
                actions.push(TrayAction::Show);
            }
        }
        actions
    }

    pub fn sync(&self, playing: bool, title: &str, artist: &str) {
        let full = if title == "Nothing playing" || title.is_empty() {
            String::new()
        } else if artist.is_empty() {
            title.to_owned()
        } else {
            format!("{title} — {artist}")
        };
        let mut shown = self.shown.borrow_mut();
        if shown.0 != playing {
            self.play_pause.set_text(if playing { "Pause" } else { "Play" });
            shown.0 = playing;
        }
        if shown.1 != full {
            self.now_playing.set_text(if full.is_empty() { "Nothing playing" } else { &full });
            shown.1 = full;
        }
    }
}
