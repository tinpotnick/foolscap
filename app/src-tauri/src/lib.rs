//! The app: a window on the interface in `../ui`, and the shell behind it.
//! Everything the interface does goes through the one `call` command.

use foolscap_shell::Shell;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::Manager;

struct App(Arc<Shell>);

/// The one shell of this run of the app. On the phone it may be opened
/// before the window is, by the work done while the app is closed.
static SHELL: std::sync::Mutex<Option<Arc<Shell>>> = std::sync::Mutex::new(None);

fn shell_at(dir: &std::path::Path) -> Result<Arc<Shell>, String> {
    let mut held = SHELL.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(shell) = held.as_ref() {
        return Ok(shell.clone());
    }
    let shell = Arc::new(Shell::open(dir)?);
    // A car asks the phone's player what there is; it reads what this writes.
    #[cfg(target_os = "android")]
    shell.keep_for_car();
    *held = Some(shell.clone());
    Ok(shell)
}

/// What the phone's own side calls (Core.kt): a round of looking and
/// downloading with the app closed, and word of the connection
/// (SPEC.md §9.4).
#[cfg(target_os = "android")]
mod phone {
    use jni::objects::{JObject, JString};
    use jni::sys::jboolean;
    use jni::JNIEnv;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    /// The window is open, and the work goes on by itself.
    pub static OPEN: AtomicBool = AtomicBool::new(false);
    /// The phone gives such work ten minutes. Stop short of it.
    const ROUND: Duration = Duration::from_secs(8 * 60);

    #[no_mangle]
    pub extern "system" fn Java_dev_foolscap_app_Core_round<'a>(mut env: JNIEnv<'a>, _this: JObject<'a>, dir: JString<'a>, metered: jboolean) -> jboolean {
        let Ok(dir) = env.get_string(&dir).map(String::from) else { return 0 };
        // Says whether a round was done here: not if the window is open.
        let done = std::panic::catch_unwind(|| {
            let Ok(shell) = super::shell_at(std::path::Path::new(&dir)) else { return false };
            shell.connection(metered != 0);
            if OPEN.load(Ordering::SeqCst) {
                return false;
            }
            shell.round(ROUND);
            true
        });
        u8::from(done.unwrap_or(false))
    }

    #[no_mangle]
    pub extern "system" fn Java_dev_foolscap_app_Core_connection<'a>(_env: JNIEnv<'a>, _this: JObject<'a>, metered: jboolean) {
        let _ = std::panic::catch_unwind(|| {
            let held = super::SHELL.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(shell) = held.as_ref() {
                shell.connection(metered != 0);
            }
        });
    }
}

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
fn open_link(handle: tauri::AppHandle, address: String) -> Result<(), String> {
    use tauri_plugin_opener::OpenerExt;
    if !(address.starts_with("https://") || address.starts_with("http://")) {
        return Err("that is not a web address".into());
    }
    // Through the app's own opener: on a phone that is the only way out
    // (found in use, where links did nothing), and it is what hands a
    // video's address to the app that plays it.
    handle.opener().open_url(address, None::<&str>).map_err(|e| format!("could not open the browser ({e})"))
}

/// Write a file the person asked for into Downloads. Gives where it is.
/// The name is the app's own, made of letters, digits, dots and dashes;
/// anything else in it becomes a dash.
#[tauri::command]
fn save_file(handle: tauri::AppHandle, name: String, text: String) -> Result<String, String> {
    let plain: String = name.chars().map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '-' }).collect();
    let plain = plain.trim_matches(|c| c == '.' || c == '-');
    if plain.is_empty() {
        return Err("the file was given no name".into());
    }
    let dir = handle.path().download_dir().map_err(|e| format!("could not find the Downloads folder ({e})"))?;
    let path = dir.join(plain);
    std::fs::write(&path, text).map_err(|e| format!("could not write {}: {e}", path.display()))?;
    Ok(path.display().to_string())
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
            let shell = shell_at(&dir).map_err(std::io::Error::other)?;
            // Fetching, downloading and tidying carry on behind the window.
            #[cfg(target_os = "android")]
            phone::OPEN.store(true, std::sync::atomic::Ordering::SeqCst);
            shell.start();
            // A computer can be called by the person's other devices; a
            // phone cannot, with its app off the screen (SPEC.md §8.3).
            #[cfg(desktop)]
            shell.listen();
            app.manage(App(shell));
            // The window is opened here and not by itself (tauri.conf.json
            // says so), because a page that loads before the shell is in
            // place has its first questions refused. Found in use: "state
            // not managed for field `app`" across the top, now and then.
            let window = app.config().app.windows.first().cloned().ok_or_else(|| std::io::Error::other("no window is set out in tauri.conf.json"))?;
            tauri::WebviewWindowBuilder::from_config(app.handle(), &window)?.build()?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![call, first_link, open_link, save_file, export_to_downloads, save_list, note, player])
        .run(tauri::generate_context!())
        .expect("Foolscap could not start");
}

#[cfg(test)]
mod tests {
    /// No window opens by itself: the one there is, is opened once the
    /// shell is in place. A page that loads sooner is refused.
    #[test]
    fn the_window_waits_for_the_shell() {
        let conf: serde_json::Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let windows = conf["app"]["windows"].as_array().unwrap();
        assert_eq!(windows.len(), 1);
        assert_eq!(windows[0]["create"], false);
    }
}
