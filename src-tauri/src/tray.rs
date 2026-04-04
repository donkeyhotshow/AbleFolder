//! System tray: Last 5 projects, Open UI, Rescan Library, Quit.

use tauri::menu::MenuBuilder;
use tauri::tray::{TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager};

use crate::db::DbState;

const TRAY_OPEN_UI: &str = "tray_open_ui";
const TRAY_RESCAN: &str = "tray_rescan";
const TRAY_QUIT: &str = "tray_quit";
const TRAY_AMXD: &str = "tray_amxd";
const TRAY_PROJECT_PREFIX: &str = "tray_project_";
const TRAY_AMXD_COPY_PREFIX: &str = "tray_amxd_copy_";
const MAX_PROJECT_NAME_LEN: usize = 48;

fn truncate_name(name: &str) -> String {
    let name = name.trim();
    if name.len() <= MAX_PROJECT_NAME_LEN {
        name.to_string()
    } else {
        format!("{}…", &name[..MAX_PROJECT_NAME_LEN.saturating_sub(1)])
    }
}

/// Create system tray with menu: Open AbleFolder, Last 5 projects, AMXD favorites, Rescan Library, Quit.
pub fn create(
    app: &AppHandle,
    recent_projects: Vec<(i64, String)>,
    amxd_favorites: Vec<(i64, String)>,
) -> Result<(), String> {
    let handle = app.clone();

    let mut builder = MenuBuilder::new(&handle).text(TRAY_OPEN_UI, "Open AbleFolder");

    // Recent projects block.
    if !recent_projects.is_empty() {
        builder = builder.separator();
        for (id, name) in &recent_projects {
            let item_id = format!("{}{}", TRAY_PROJECT_PREFIX, id);
            let label = truncate_name(name);
            builder = builder.text(item_id, label);
        }
    }

    // AMXD favorites block.
    if !amxd_favorites.is_empty() {
        builder = builder.separator();
        for (id, name) in &amxd_favorites {
            let item_id = format!("{}{}", TRAY_AMXD_COPY_PREFIX, id);
            let label = format!("📋 {}", truncate_name(name));
            builder = builder.text(item_id, label);
        }
        // Library entry at the end of AMXD block.
        builder = builder.text(TRAY_AMXD, "Open AMXD Library");
    }

    let menu = builder
        .separator()
        .text(TRAY_RESCAN, "Rescan Library")
        .text(TRAY_QUIT, "Quit")
        .build()
        .map_err(|e| e.to_string())?;

    let icon_bytes = include_bytes!("../icons/icon.png");
    let img = image::load_from_memory(icon_bytes).map_err(|e| e.to_string())?;
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let icon = tauri::image::Image::new_owned(rgba.into_raw(), w, h);

    let _tray = TrayIconBuilder::with_id("main_tray")
        .menu(&menu)
        .icon(icon)
        .tooltip("AbleFolder")
        .show_menu_on_left_click(true)
        .on_menu_event(move |app, event| {
            let id = event.id().0.as_str();
            if id == TRAY_OPEN_UI {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.show();
                    let _ = w.set_focus();
                }
            } else if id == TRAY_AMXD {
                let _ = app.emit("tray-open-amxd", ());
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.show();
                    let _ = w.set_focus();
                }
            } else if id == TRAY_RESCAN {
                let _ = app.emit("tray-rescan-requested", ());
            } else if id == TRAY_QUIT {
                app.exit(0);
            } else if id.starts_with(TRAY_PROJECT_PREFIX) {
                if let Ok(project_id) = id.trim_start_matches(TRAY_PROJECT_PREFIX).parse::<i64>() {
                    let _ = app.emit("tray-open-project", project_id);
                    if let Some(w) = app.get_webview_window("main") {
                        let _ = w.show();
                        let _ = w.set_focus();
                    }
                }
            } else if id.starts_with(TRAY_AMXD_COPY_PREFIX) {
                if let Ok(device_id) = id
                    .trim_start_matches(TRAY_AMXD_COPY_PREFIX)
                    .parse::<i64>()
                {
                    let db_state = app.state::<DbState>();
                    if let Ok(conn) = db_state.0.lock() {
                        if let Ok(path) = conn.query_row(
                            "SELECT path FROM amxd_devices WHERE id = ?1",
                            [device_id],
                            |row| row.get::<_, String>(0),
                        ) {
                            // let _ = app.set_clipboard_text(path);
                            println!("Copy to clipboard (TODO: needs plugin): {}", path);
                        }
                    }
                }
            }
        })
        .build(app)
        .map_err(|e| e.to_string())?;

    Ok(())
}

