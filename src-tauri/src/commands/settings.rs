use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tauri::Manager;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanFolders {
    pub documents: bool,
    pub downloads: bool,
    pub pictures: bool,
    pub videos: bool,
    pub music: bool,
}

impl Default for ScanFolders {
    fn default() -> Self {
        Self {
            documents: true,
            downloads: true,
            pictures: true,
            videos: true,
            music: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub placeholder: String,
    pub accent_color: String,
    pub theme: String,
    pub opacity: u32,
    pub shortcut: String,
    pub autostart: bool,
    #[serde(default)]
    pub scan_folders: ScanFolders,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            placeholder: "Hi, TidyDesk".to_string(),
            accent_color: "#7aa2ff".to_string(),
            theme: "dark".to_string(),
            opacity: 100,
            shortcut: "Ctrl+Space".to_string(),
            autostart: false,
            scan_folders: ScanFolders::default(),
        }
    }
}

fn settings_path(app: &tauri::AppHandle) -> PathBuf {
    app.path()
        .app_data_dir()
        .expect("Failed to get app data dir")
        .join("settings.json")
}

#[tauri::command]
pub fn load_settings(app: tauri::AppHandle) -> AppSettings {
    let path = settings_path(&app);
    match std::fs::read_to_string(&path) {
        Ok(data) => serde_json::from_str(&data).unwrap_or_default(),
        Err(_) => AppSettings::default(),
    }
}

#[tauri::command]
pub fn save_settings(app: tauri::AppHandle, settings: AppSettings) -> String {
    let path = settings_path(&app);
    match serde_json::to_string_pretty(&settings) {
        Ok(json) => {
            if let Err(e) = std::fs::write(&path, json) {
                format!("Failed to save: {}", e)
            } else {
                "ok".to_string()
            }
        }
        Err(e) => format!("Serialize error: {}", e),
    }
}

#[tauri::command]
pub fn set_autostart(enabled: bool, app: tauri::AppHandle) -> Result<String, String> {
    use winreg::enums::*;
    use winreg::RegKey;

    let hkey = RegKey::predef(HKEY_CURRENT_USER);
    let run_key = hkey
        .open_subkey_with_flags(
            r"Software\Microsoft\Windows\CurrentVersion\Run",
            KEY_SET_VALUE,
        )
        .map_err(|e| format!("Failed to open Run key: {}", e))?;

    let app_name = "TidyDesk";

    if enabled {
        let exe_path = std::env::current_exe()
            .map_err(|e| format!("Failed to get exe path: {}", e))?
            .to_string_lossy()
            .to_string();

        run_key
            .set_value(app_name, &format!("\"{}\"", exe_path))
            .map_err(|e| format!("Failed to set autostart: {}", e))?;

        tracing::info!("Autostart enabled: {}", exe_path);
        Ok("enabled".to_string())
    } else {
        run_key
            .delete_value(app_name)
            .map_err(|e| format!("Failed to remove autostart: {}", e))?;

        tracing::info!("Autostart disabled");
        Ok("disabled".to_string())
    }
}

#[tauri::command]
pub fn get_autostart() -> bool {
    use winreg::enums::*;
    use winreg::RegKey;

    let hkey = RegKey::predef(HKEY_CURRENT_USER);
    let run_key = hkey
        .open_subkey_with_flags(
            r"Software\Microsoft\Windows\CurrentVersion\Run",
            KEY_READ,
        );

    match run_key {
        Ok(key) => {
            let value: Result<String, _> = key.get_value("TidyDesk");
            value.is_ok()
        }
        Err(_) => false,
    }
}

pub fn parse_shortcut(s: &str) -> Option<(tauri_plugin_global_shortcut::Modifiers, tauri_plugin_global_shortcut::Code)> {
    use tauri_plugin_global_shortcut::{Code, Modifiers};

    let parts: Vec<&str> = s.split('+').map(|p| p.trim()).collect();
    if parts.is_empty() {
        return None;
    }

    let mut modifiers = Modifiers::empty();
    let key_str = parts.last()?;

    for part in &parts[..parts.len() - 1] {
        match part.to_lowercase().as_str() {
            "ctrl" | "control" => modifiers |= Modifiers::CONTROL,
            "alt" => modifiers |= Modifiers::ALT,
            "shift" => modifiers |= Modifiers::SHIFT,
            "super" | "win" | "meta" | "cmd" | "command" => modifiers |= Modifiers::SUPER,
            _ => {}
        }
    }

    let code = match key_str.to_lowercase().as_str() {
        "space" => Code::Space,
        "enter" | "return" => Code::Enter,
        "tab" => Code::Tab,
        "escape" | "esc" => Code::Escape,
        "backspace" => Code::Backspace,
        "delete" => Code::Delete,
        "a" => Code::KeyA, "b" => Code::KeyB, "c" => Code::KeyC, "d" => Code::KeyD,
        "e" => Code::KeyE, "f" => Code::KeyF, "g" => Code::KeyG, "h" => Code::KeyH,
        "i" => Code::KeyI, "j" => Code::KeyJ, "k" => Code::KeyK, "l" => Code::KeyL,
        "m" => Code::KeyM, "n" => Code::KeyN, "o" => Code::KeyO, "p" => Code::KeyP,
        "q" => Code::KeyQ, "r" => Code::KeyR, "s" => Code::KeyS, "t" => Code::KeyT,
        "u" => Code::KeyU, "v" => Code::KeyV, "w" => Code::KeyW, "x" => Code::KeyX,
        "y" => Code::KeyY, "z" => Code::KeyZ,
        "0" => Code::Digit0, "1" => Code::Digit1, "2" => Code::Digit2,
        "3" => Code::Digit3, "4" => Code::Digit4, "5" => Code::Digit5,
        "6" => Code::Digit6, "7" => Code::Digit7, "8" => Code::Digit8,
        "9" => Code::Digit9,
        "f1" => Code::F1, "f2" => Code::F2, "f3" => Code::F3, "f4" => Code::F4,
        "f5" => Code::F5, "f6" => Code::F6, "f7" => Code::F7, "f8" => Code::F8,
        "f9" => Code::F9, "f10" => Code::F10, "f11" => Code::F11, "f12" => Code::F12,
        _ => return None,
    };

    Some((modifiers, code))
}