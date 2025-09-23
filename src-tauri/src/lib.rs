use inputbot_core::{
    listen::{self, INSTRUCTIONS},
    trigger,
};
use std::{path::Path, sync::Mutex};
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, Runtime,
};

static RECORDING_STATE: Mutex<bool> = Mutex::new(false);

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
fn start_recording() -> Result<String, String> {
    start_recording_internal()
}

#[tauri::command]
fn stop_recording() -> Result<String, String> {
    stop_recording_internal()
}

#[tauri::command]
fn trigger_automation() -> Result<String, String> {
    trigger_automation_internal()
}

#[tauri::command]
fn get_recording_status() -> Result<bool, String> {
    let recording = RECORDING_STATE.lock().map_err(|e| e.to_string())?;
    Ok(*recording)
}

#[tauri::command]
fn show_window(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        window.show().map_err(|e| e.to_string())?;
        window.set_focus().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let record =
                MenuItem::with_id(app, "record", "🔴 Start Recording", true, None::<&str>)?;
            let stop = MenuItem::with_id(app, "stop", "⏸️ Stop Recording", false, None::<&str>)?;
            let trigger =
                MenuItem::with_id(app, "trigger", "▶️ Trigger Automation", true, None::<&str>)?;
            let import =
                MenuItem::with_id(app, "import", "📥 Import Instruction", true, None::<&str>)?;
            let separator = PredefinedMenuItem::separator(app)?;
            let show = MenuItem::with_id(app, "show", "Show Window", true, None::<&str>)?;
            let hide = MenuItem::with_id(app, "hide", "Hide Window", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;

            let menu = Menu::with_items(
                app,
                &[
                    &record, &stop, &trigger, &import, &separator, &show, &hide, &separator,
                    &quit,
                ],
            )?;

            let _tray = TrayIconBuilder::with_id("inputbot-tray")
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("InputBot - Automation Control")
                .menu(&menu)
                .on_menu_event(move |app, event| match event.id().as_ref() {
                    "record" => {
                        if let Ok(result) = start_recording_internal() {
                            update_tray_menu_state(app, true);
                            println!("Recording started: {}", result);
                        }
                    }
                    "stop" => {
                        if let Ok(result) = stop_recording_internal() {
                            update_tray_menu_state(app, false);
                            println!("Recording stopd: {}", result);
                        }
                    }
                    "trigger" => {
                        if let Ok(result) = trigger_automation_internal() {
                            println!("Automation triggered: {}", result);
                        }
                    }
                    "import" => {
                        std::thread::spawn(|| {
                            if let Some(path) = rfd::FileDialog::new()
                                .add_filter("JSON", &["json"])
                                .set_title("Select Instructions JSON to Store")
                                .pick_file()
                            {
                                match std::fs::read(&path) {
                                    Ok(bytes) => {
                                        let dest_dir =
                                            Path::new("d:/project/inputBot/inputBot/public/assets");
                                        if let Err(e) = std::fs::create_dir_all(dest_dir) {
                                            eprintln!("Failed to ensure assets directory: {:?}", e);
                                            return;
                                        }
                                        let dest_file = dest_dir.join("auto.json");
                                        match std::fs::write(&dest_file, &bytes) {
                                            Ok(_) => println!(
                                                "Stored file {:?} -> {:?}",
                                                path, dest_file
                                            ),
                                            Err(e) => eprintln!(
                                                "Failed writing destination file: {:?}",
                                                e
                                            ),
                                        }
                                    }
                                    Err(e) => eprintln!("Failed to read selected file: {:?}", e),
                                }
                            }
                        });
                    }
                    "show" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                    "hide" => {
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.hide();
                        }
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: tauri::tray::MouseButton::Left,
                        button_state: tauri::tray::MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                })
                .build(app)?;

            if let Some(window) = app.get_webview_window("main") {
                let app_handle = app.handle().clone();
                window.on_window_event(move |event| {
                    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        if let Some(window) = app_handle.get_webview_window("main") {
                            let _ = window.hide();
                        }
                    }
                });
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            start_recording,
            stop_recording,
            trigger_automation,
            get_recording_status,
            show_window
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

fn update_tray_menu_state<R: Runtime>(app: &AppHandle<R>, recording: bool) {
    if let Ok(record) = MenuItem::with_id(
        app,
        "record",
        "🔴 Start Recording",
        !recording,
        None::<&str>,
    ) {
        if let Ok(stop) =
            MenuItem::with_id(app, "stop", "⏸️ Stop Recording", recording, None::<&str>)
        {
            if let Ok(trigger) = MenuItem::with_id(
                app,
                "trigger",
                "▶️ Trigger Automation",
                !recording,
                None::<&str>,
            ) {
                if let Ok(list) =
                    MenuItem::with_id(app, "list", "📋 List Instructions", true, None::<&str>)
                {
                    if let Ok(import) = MenuItem::with_id(
                        app,
                        "import",
                        "📥 Import Instructions",
                        true,
                        None::<&str>,
                    ) {
                        if let Ok(separator) = PredefinedMenuItem::separator(app) {
                            if let Ok(show) =
                                MenuItem::with_id(app, "show", "Show Window", true, None::<&str>)
                            {
                                if let Ok(hide) = MenuItem::with_id(
                                    app,
                                    "hide",
                                    "Hide Window",
                                    true,
                                    None::<&str>,
                                ) {
                                    if let Ok(quit) =
                                        MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)
                                    {
                                        if let Ok(menu) = Menu::with_items(
                                            app,
                                            &[
                                                &record, &stop, &trigger, &list, &import,
                                                &separator, &show, &hide, &separator, &quit,
                                            ],
                                        ) {
                                            if let Some(tray) = app.tray_by_id("inputbot-tray") {
                                                let _ = tray.set_menu(Some(menu));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn start_recording_internal() -> Result<String, String> {
    let mut recording = RECORDING_STATE.lock().map_err(|e| e.to_string())?;
    if *recording {
        return Err("Already recording".to_string());
    }
    *recording = true;
    listen::start(INSTRUCTIONS.clone());
    Ok("Recording started".to_string())
}

fn stop_recording_internal() -> Result<String, String> {
    let mut recording = RECORDING_STATE.lock().map_err(|e| e.to_string())?;
    *recording = false;
    println!("stopping recording");
    listen::stop(INSTRUCTIONS.clone());
    Ok("Recording stopped".to_string())
}

fn trigger_automation_internal() -> Result<String, String> {
    trigger::trigger();
    Ok("Automation triggered".to_string())
}
