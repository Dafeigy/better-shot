//! BetterShot - A screenshot capture and editing application
//!
//! This crate provides the Tauri backend for capturing, editing,
//! and saving screenshots with various features like region selection
//! and background customization.

mod clipboard;
mod commands;
mod image;
mod ocr;
mod screenshot;
mod utils;

use commands::{
    capture_all_monitors, capture_once, capture_region, copy_image_file_to_clipboard,
    get_desktop_directory, get_mouse_position, get_temp_directory, move_window_to_active_space,
    native_capture_fullscreen, native_capture_interactive, native_capture_window,
    native_capture_ocr_region, play_screenshot_sound, render_image_with_effects_rust, save_edited_image,
};

use tauri::{WebviewUrl, WebviewWindowBuilder};


#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_screenshots::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--hidden"]),
        ))
        .setup(|app| {
            use tauri::menu::{ MenuBuilder, MenuItemBuilder, PredefinedMenuItem};
            use tauri::Wry;

            // Enable autostart by default (user can disable in settings)
            #[cfg(target_os = "macos")]
            {
                use tauri_plugin_autostart::ManagerExt;
                let autostart_manager = app.autolaunch();
                // Only enable if not already enabled (don't override user preference)
                if !autostart_manager.is_enabled().unwrap_or(false) {
                    let _ = autostart_manager.enable();
                }
            }

            // Create the main window
            let window =
                WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                    .title("Better Shot")
                    .inner_size(1200.0, 800.0)
                    .min_inner_size(800.0, 600.0)
                    .center()
                    .resizable(true)
                    .decorations(true)
                    .build()?;

            // Show the main window
            let _ = window.show();
            let _ = window.set_focus();

            // Handle close request - hide instead of quit
            let window_clone = window.clone();
            window.on_window_event(move |event| {
                if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                    if let Err(e) = window_clone.hide() {
                        eprintln!("Failed to hide window: {}", e);
                    }
                    api.prevent_close();
                }
            });

            let overlay = WebviewWindowBuilder::new(
                app,
                "quick-overlay",
                WebviewUrl::App("index.html?overlay=1".into()),
            )
            .title("Better Shot – Quick Overlay")
            .inner_size(360.0, 240.0)
            .resizable(true)
            .decorations(true)
            .visible(false)
            .build()?;

            let overlay_clone = overlay.clone();
            overlay.on_window_event(move |event| {
                if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                    if let Err(e) = overlay_clone.hide() {
                        eprintln!("Failed to hide overlay window: {}", e);
                    }
                    api.prevent_close();
                }
            });

            let open_item = MenuItemBuilder::with_id("open", "Open Better Shot").build(app)?;

            let capture_region_item =
                MenuItemBuilder::with_id("capture_region", "Capture Region").build(app)?;

            let capture_screen_item =
                MenuItemBuilder::with_id("capture_screen", "Capture Screen").build(app)?;

            let capture_window_item =
                MenuItemBuilder::with_id("capture_window", "Capture Window").build(app)?;

            let capture_ocr_item =
                MenuItemBuilder::with_id("capture_ocr", "OCR Region").build(app)?;

            let preferences_item =
                MenuItemBuilder::with_id("preferences", "Preferences...")
                    .accelerator("CommandOrControl+,")
                    .build(app)?;

            let quit_item = MenuItemBuilder::with_id("quit", "Quit")
                .accelerator("CommandOrControl+Q")
                .build(app)?;

            let separator1 = PredefinedMenuItem::separator(app)?;
            let separator2 = PredefinedMenuItem::separator(app)?;
            let separator3 = PredefinedMenuItem::separator(app)?;

            let menu_items: Vec<&dyn tauri::menu::IsMenuItem<Wry>> = vec![
                &open_item,
                &separator1,
                &capture_region_item,
                &capture_screen_item,
                &capture_window_item,
                &capture_ocr_item,
                &separator2,
                &preferences_item,
                &separator3,
                &quit_item,
            ];
            let _menu = MenuBuilder::new(app)
                .items(&menu_items)
                .build()?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            capture_once,
            capture_all_monitors,
            capture_region,
            save_edited_image,
            render_image_with_effects_rust,
            get_desktop_directory,
            get_temp_directory,
            native_capture_interactive,
            native_capture_fullscreen,
            native_capture_window,
            native_capture_ocr_region,
            play_screenshot_sound,
            get_mouse_position,
            move_window_to_active_space,
            copy_image_file_to_clipboard
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}