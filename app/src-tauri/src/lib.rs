//! The app: a window on the interface in `../ui`, and the shell behind it.
//! Everything the interface does goes through the one `call` command.

use foolscap_shell::Shell;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::Manager;

struct App(Arc<Shell>);

/// One of the shell's commands. Run off the main thread, since following
/// and fetching wait on the network.
#[tauri::command]
async fn call(app: tauri::State<'_, App>, command: String, args: Option<Value>) -> Result<Value, String> {
    let shell = app.0.clone();
    tauri::async_runtime::spawn_blocking(move || shell.call(&command, &args.unwrap_or(Value::Null)))
        .await
        .map_err(|e| format!("the app stumbled ({e})"))?
}

/// Open a web address in the person's own browser. Only web addresses.
#[tauri::command]
fn open_link(address: String) -> Result<(), String> {
    if !(address.starts_with("https://") || address.starts_with("http://")) {
        return Err("that is not a web address".into());
    }
    tauri_plugin_opener::open_url(address, None::<&str>).map_err(|e| format!("could not open the browser ({e})"))
}

/// Write everything followed as an OPML file in Downloads. Gives its name.
#[tauri::command]
fn export_to_downloads(handle: tauri::AppHandle, app: tauri::State<'_, App>) -> Result<String, String> {
    let text = app.0.call("export", &Value::Null)?["text"].as_str().unwrap_or_default().to_string();
    let dir = handle.path().download_dir().map_err(|e| format!("could not find the Downloads folder ({e})"))?;
    let path = dir.join("foolscap.opml");
    std::fs::write(&path, text).map_err(|e| format!("could not write {}: {e}", path.display()))?;
    Ok(path.display().to_string())
}

/// Write a list made from a shelf as a file in Downloads. Gives its name.
/// The file's name is made from letters, digits and dashes only.
#[tauri::command]
fn save_list(handle: tauri::AppHandle, name: String, text: String) -> Result<String, String> {
    let plain: String = name.chars().map(|c| if c.is_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect();
    let plain = plain.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-");
    let dir = handle.path().download_dir().map_err(|e| format!("could not find the Downloads folder ({e})"))?;
    let path = dir.join(format!("{}.opml", if plain.is_empty() { "list" } else { &plain }));
    std::fs::write(&path, text).map_err(|e| format!("could not write {}: {e}", path.display()))?;
    Ok(path.display().to_string())
}

/// The phone's player (PlayerPlugin.kt): a service that plays with the
/// app off the screen. The page asks it through this one command.
#[cfg(target_os = "android")]
struct Player(tauri::plugin::PluginHandle<tauri::Wry>);

#[cfg(target_os = "android")]
#[tauri::command]
async fn player(player: tauri::State<'_, Player>, command: String, args: Option<Value>) -> Result<Value, String> {
    player
        .0
        .run_mobile_plugin_async::<Value>(&command, args.unwrap_or_else(|| serde_json::json!({})))
        .await
        .map_err(|e| e.to_string())
}

#[cfg(not(target_os = "android"))]
#[tauri::command]
async fn player(command: String, args: Option<Value>) -> Result<Value, String> {
    let _ = (command, args);
    Err("only the phone has a player of its own".into())
}

/// Development: lets the interface say what the player is doing, on the
/// terminal the app was started from.
#[tauri::command]
fn note(words: String) {
    if cfg!(debug_assertions) {
        eprintln!("[interface] {words}");
    }
}

/// An address among the words the app was started with (SPEC.md §6.3).
fn link_among(words: impl Iterator<Item = String>) -> Option<String> {
    words.skip(1).find(|w| !w.starts_with('-') && w.contains(':'))
}

/// The address the app was started with, if there was one. Given once.
#[tauri::command]
fn first_link() -> Option<String> {
    static TAKEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if TAKEN.swap(true, std::sync::atomic::Ordering::SeqCst) {
        return None;
    }
    link_among(std::env::args())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    // Started again while it is running, the app that is running is shown
    // and handed any address the second was started with.
    #[cfg(desktop)]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, words, _dir| {
        use tauri::{Emitter, Manager};
        if let Some(link) = link_among(words.into_iter()) {
            let _ = app.emit("link", link);
        }
        if let Some(window) = app.get_webview_window("main") {
            let _ = window.unminimize();
            let _ = window.set_focus();
        }
    }));
    builder
        .plugin(tauri_plugin_opener::init())
        .plugin(
            tauri::plugin::Builder::<tauri::Wry>::new("player")
                .setup(|_app, _api| {
                    #[cfg(target_os = "android")]
                    _app.manage(Player(_api.register_android_plugin("dev.foolscap.app", "PlayerPlugin")?));
                    Ok(())
                })
                .build(),
        )
        .setup(|app| {
            // FOOLSCAP_DIR lets a development build keep a store of its own.
            let dir = match std::env::var_os("FOOLSCAP_DIR") {
                Some(dir) => PathBuf::from(dir),
                None => app.path().app_data_dir()?,
            };
            let shell = Shell::open(&dir).map_err(std::io::Error::other)?;
            let shell = Arc::new(shell);
            // Fetching, downloading and tidying carry on behind the window.
            shell.start();
            app.manage(App(shell));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![call, first_link, open_link, export_to_downloads, save_list, note, player])
        .run(tauri::generate_context!())
        .expect("Foolscap could not start");
}
