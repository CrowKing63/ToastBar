use tray_icon::{
    menu::Menu, menu::MenuEvent, menu::MenuItem, menu::PredefinedMenuItem, Icon, TrayIcon,
    TrayIconBuilder,
};

use crate::i18n;

pub struct Tray {
    icon: TrayIcon,
    language: String,
    pending_version: Option<String>,
}

fn make_icon() -> Result<Icon, String> {
    const SIZE: u32 = 32;
    let rgba = crate::tray_icon_data::TRAY_ICON_RGBA;
    Icon::from_rgba(rgba.to_vec(), SIZE, SIZE).map_err(|e| format!("icon: {e}"))
}

fn build_menu(language: &str, pending_version: Option<&str>) -> Menu {
    let menu = Menu::new();
    let settings_item =
        MenuItem::with_id("settings", i18n::text(language, "Str_TraySettings"), true, None);
    let exit_item = MenuItem::with_id("quit", i18n::text(language, "Str_TrayExit"), true, None);
    let _ = menu.append(&settings_item);
    let _ = menu.append(&PredefinedMenuItem::separator());
    if let Some(version) = pending_version {
        let update_item = MenuItem::with_id(
            "update",
            format!("{} (v{version})", i18n::text(language, "Str_TrayUpdate")),
            true,
            None,
        );
        let _ = menu.append(&update_item);
        let _ = menu.append(&PredefinedMenuItem::separator());
    }
    let _ = menu.append(&exit_item);
    menu
}

impl Tray {
    pub fn build(language: &str) -> Result<Self, String> {
        let icon = TrayIconBuilder::new()
            .with_icon(make_icon()?)
            .with_tooltip(i18n::text(language, "Str_TrayTooltip"))
            .with_menu(Box::new(build_menu(language, None)))
            .with_menu_on_left_click(false)
            .with_menu_on_right_click(true)
            .build()
            .map_err(|e| format!("tray: {e}"))?;
        Ok(Self {
            icon,
            language: language.to_string(),
            pending_version: None,
        })
    }

    pub fn apply_text(&mut self, language: &str, pending_version: Option<&str>) {
        if self.language == language && self.pending_version.as_deref() == pending_version {
            return;
        }
        self.language = language.to_string();
        self.pending_version = pending_version.map(str::to_string);
        self.icon
            .set_menu(Some(Box::new(build_menu(language, pending_version))));
    }
}

pub fn pump(quit: &mut bool, settings: &mut bool, update: &mut bool) {
    let receiver = tray_icon::TrayIconEvent::receiver();
    while let Ok(ev) = receiver.try_recv() {
        if let tray_icon::TrayIconEvent::DoubleClick {
            button: tray_icon::MouseButton::Left,
            ..
        } = ev
        {
            *settings = true;
        }
    }
    let menu_receiver = MenuEvent::receiver();
    while let Ok(ev) = menu_receiver.try_recv() {
        match ev.id().as_ref() {
            "settings" => *settings = true,
            "update" => *update = true,
            "quit" => *quit = true,
            _ => {}
        }
    }
}