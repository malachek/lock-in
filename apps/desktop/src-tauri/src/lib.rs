//! Lock In desktop shell. Thin by design: OS integration, windows, tray and
//! IPC commands. All product logic lives in `crates/lockin-core`.

mod commands;
mod engine;

use engine::{EngineState, Shared};
use std::sync::{Arc, Mutex};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::Manager;

/// Park the critter in the bottom-right corner of the primary monitor, above
/// the dock/taskbar. TODO(critter): remember where the user drags it.
fn place_critter(app: &tauri::AppHandle) {
    let Some(w) = app.get_webview_window("critter") else {
        return;
    };
    let Ok(Some(monitor)) = w.primary_monitor() else {
        return;
    };
    let area = monitor.work_area();
    let Ok(size) = w.outer_size() else { return };
    let margin = (24.0 * monitor.scale_factor()) as i32;
    let x = area.position.x + area.size.width as i32 - size.width as i32 - margin;
    let y = area.position.y + area.size.height as i32 - size.height as i32 - margin;
    let _ = w.set_position(tauri::PhysicalPosition::new(x, y));
}

pub fn run() {
    #[allow(unused_mut)]
    let mut builder = tauri::Builder::default();

    // Lets Claude Code drive and inspect the running app via the Tauri MCP
    // server (screenshots, DOM, IPC). Debug builds only — never shipped.
    #[cfg(debug_assertions)]
    {
        builder = builder.plugin(tauri_plugin_mcp_bridge::init());
    }

    builder
        .setup(|app| {
            let demo = std::env::var("LOCKIN_DEMO").is_ok();
            let store = app.path().app_local_data_dir().ok().and_then(|dir| {
                std::fs::create_dir_all(&dir).ok()?;
                lockin_store::Store::open(dir.join("lockin.sqlite3")).ok()
            });
            if let Some(s) = &store {
                let _ = s.purge(engine::now_unix_minute());
            }
            let state: Shared = Arc::new(Mutex::new(EngineState::new(store, demo)));
            app.manage(state.clone());
            engine::spawn(app.handle().clone(), state);

            let show = MenuItem::with_id(app, "show", "Open Lock In", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show, &quit])?;
            let mut tray =
                TrayIconBuilder::new()
                    .menu(&menu)
                    .on_menu_event(|app, e| match e.id.as_ref() {
                        "show" => {
                            if let Some(w) = app.get_webview_window("main") {
                                let _ = w.show();
                                let _ = w.set_focus();
                            }
                        }
                        "quit" => app.exit(0),
                        _ => {}
                    });
            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            tray.build(app)?;
            place_critter(app.handle());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_status,
            commands::set_goal,
            commands::set_exam,
            commands::log_sleep,
            commands::set_schedule,
            commands::set_telemetry,
            commands::telemetry_preview,
            commands::request_input_access,
            commands::start_break,
            commands::wipe_data,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Lock In");
}
