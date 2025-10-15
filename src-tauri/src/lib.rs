use tokio::process::Command;

const SYMBOLICHOTKEYS_PLIST_PATH: &str = "~/Library/Preferences/com.apple.symbolichotkeys.plist";

async fn close_system_settings() -> anyhow::Result<()> {
    let process = "System Settings";
    let pid = Command::new("pgrep").arg(process).output().await;
    if pid.is_ok() {
        Command::new("killall").arg(process).output().await?;
    }
    Ok(())
}

async fn apply_changes() -> anyhow::Result<()> {
    Command::new("killall").arg("cfprefsd").output().await?;
    Command::new("/System/Library/PrivateFrameworks/SystemAdministration.framework/Resources/activateSettings")
        .arg("-u")
        .output()
        .await?;
    Ok(())
}

async fn set_enabled(enabled: bool) -> Result<(), String> {
    close_system_settings().await.unwrap();
    let path =
        camino::Utf8PathBuf::from(shellexpand::tilde(SYMBOLICHOTKEYS_PLIST_PATH).to_string());
    let mut root_value = plist::Value::from_file(path.as_path()).unwrap();
    let hotkeys_dict = root_value
        .as_dictionary_mut()
        .and_then(|root| root.get_mut("AppleSymbolicHotKeys"))
        .and_then(|hotkeys| hotkeys.as_dictionary_mut());
    if let Some(hotkeys_dict) = hotkeys_dict {
        hotkeys_dict.iter_mut().for_each(|(_id, shortcut_value)| {
            let enabled_value = shortcut_value
                .as_dictionary_mut()
                .and_then(|d| d.get_mut("enabled"));
            if let Some(enabled_value) = enabled_value {
                *enabled_value = plist::Value::Boolean(enabled);
            }
        })
    }
    root_value.to_file_binary(path.as_path()).unwrap();
    apply_changes().await.unwrap();
    Ok(())
}

fn get_enabled() -> Result<Vec<String>, String> {
    let path =
        camino::Utf8PathBuf::from(shellexpand::tilde(SYMBOLICHOTKEYS_PLIST_PATH).to_string());
    let root_value = plist::Value::from_file(path.as_path()).unwrap();
    let hotkeys_dict = root_value
        .as_dictionary()
        .and_then(|root| root.get("AppleSymbolicHotKeys"))
        .and_then(|hotkeys| hotkeys.as_dictionary());
    if let Some(dict) = hotkeys_dict {
        let enabled_ids = dict
            .iter()
            .filter_map(|(id, shortcut_value)| {
                let is_enabled = shortcut_value
                    .as_dictionary()
                    .and_then(|d| d.get("enabled"))
                    .and_then(|v| v.as_boolean())
                    .unwrap_or(false);
                if is_enabled {
                    Some(id.clone())
                } else {
                    None
                }
            })
            .collect();
        Ok(enabled_ids)
    } else {
        Ok(Vec::new())
    }
}

#[tauri::command]
async fn set_enabled_cmd(enabled: bool) -> Result<Vec<String>, String> {
    set_enabled(enabled).await.map_err(|e| e.to_string())?;
    get_enabled()
}

#[tauri::command]
async fn get_enabled_cmd() -> Result<Vec<String>, String> {
    get_enabled()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![set_enabled_cmd, get_enabled_cmd])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
