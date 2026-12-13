// Playback spike: the Rust side only forwards calls to the Kotlin plugin
// (gen/android/app/src/main/java/dev/foolscap/spike/PlayerPlugin.kt), which
// talks to the media service that does the playing.

#[cfg(target_os = "android")]
struct Player(tauri::plugin::PluginHandle<tauri::Wry>);

/// One entry point: `player("play", {...})`. The command names are the
/// Kotlin plugin's.
#[cfg(target_os = "android")]
#[tauri::command]
async fn player(
    player: tauri::State<'_, Player>,
    command: String,
    args: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    player
        .0
        .run_mobile_plugin_async::<serde_json::Value>(
            &command,
            args.unwrap_or_else(|| serde_json::json!({})),
        )
        .await
        .map_err(|e| e.to_string())
}

#[cfg(not(target_os = "android"))]
#[tauri::command]
async fn player(
    command: String,
    args: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let _ = (command, args);
    Err("the spike only plays on Android".into())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri::plugin::Builder::<tauri::Wry>::new("player")
                .setup(|_app, _api| {
                    #[cfg(target_os = "android")]
                    {
                        use tauri::Manager;
                        let handle =
                            _api.register_android_plugin("dev.foolscap.spike", "PlayerPlugin")?;
                        _app.manage(Player(handle));
                    }
                    Ok(())
                })
                .build(),
        )
        .invoke_handler(tauri::generate_handler![player])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
