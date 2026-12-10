use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DockEdge {
    Left,
    Right,
}

impl Default for DockEdge {
    fn default() -> Self {
        Self::Right
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WindowRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    #[serde(default)]
    pub maximized: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SnippetItem {
    pub id: String,
    pub title: String,
    pub content: String,
    #[serde(default)]
    pub tag: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QuickSubAction {
    pub id: String,
    pub label: String,
    pub kind: String, // "url" | "folder" | "cmd" | "toggle"
    pub target: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub stop_target: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub start_label: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub stop_label: String,
    #[serde(default)]
    pub tone: String, // "" | "primary" | "danger"
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QuickAction {
    pub id: String,
    pub name: String,
    pub kind: String, // "url" | "folder" | "cmd" | "tool"
    #[serde(default)]
    pub target: String,
    #[serde(default)]
    pub note: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub status_url: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<QuickSubAction>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TodoItem {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub done: bool,
    #[serde(default)]
    pub created_at: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedApp {
    pub id: String,
    pub name: String,
    pub exe_path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub launch_target: Option<String>,
    #[serde(default)]
    pub args: String,
    #[serde(default = "default_true")]
    pub auto_launch: bool,
    #[serde(default)]
    pub icon_data_url: Option<String>,
    #[serde(default)]
    pub saved_rect: Option<WindowRect>,
    #[serde(default)]
    pub group: String,
}

fn default_true() -> bool {
    true
}

fn default_y_ratio() -> f64 {
    0.45
}

fn default_theme() -> String {
    "dark".to_string()
}

fn default_dock_mode() -> String {
    "pill".to_string()
}

fn default_groups() -> Vec<String> {
    vec!["开发".to_string(), "沟通".to_string()]
}

fn default_tab() -> String {
    "windows".to_string()
}

fn default_saved_view_mode() -> String {
    "small".to_string()
}

fn default_saved_section_height() -> i32 {
    226
}

fn default_slim_cols() -> u8 {
    1
}

fn default_slim_quick_actions() -> Vec<String> {
    vec!["pick".to_string(), "qr".to_string()]
}

pub fn normalize_slim_quick_actions(actions: &[String]) -> Vec<String> {
    const ALLOWED: [&str; 6] = ["pick", "qr", "clipboard", "notes", "actions", "launch_all"];
    let mut out = Vec::new();
    for item in actions {
        let key = item.trim();
        if ALLOWED.contains(&key) && !out.iter().any(|x| x == key) {
            out.push(key.to_string());
        }
    }
    out
}

fn default_accent_color() -> String {
    "mono".to_string()
}

fn default_theme_effect() -> String {
    "none".to_string()
}

fn default_glass_mode() -> String {
    "standard".to_string()
}

fn default_glass_opacity() -> u8 {
    38
}

fn default_panel_opacity() -> u8 {
    94
}

fn default_persona_watermark() -> bool {
    true
}

pub fn normalize_persona_theme(raw: &str) -> String {
    match raw.trim() {
        "gemini-hydrogen" => "gemini-hydrogen".to_string(),
        "gemini-neon" => "gemini-neon".to_string(),
        "gemini-argon" => "gemini-argon".to_string(),
        "gemini-carbon" => "gemini-carbon".to_string(),
        "doubao" => "doubao".to_string(),
        "gpt" => "gpt".to_string(),
        "claude" => "claude".to_string(),
        "deepseek" => "deepseek".to_string(),
        _ => String::new(),
    }
}

pub fn normalize_persona_custom_images(
    map: &std::collections::HashMap<String, String>,
) -> std::collections::HashMap<String, String> {
    let mut out = std::collections::HashMap::new();
    for (k, v) in map {
        let key = normalize_persona_theme(k);
        let val = v.trim();
        if !key.is_empty() && val.starts_with("data:image/") && val.len() <= 512 * 1024 {
            out.insert(key, val.to_string());
        }
    }
    out
}

pub(crate) fn normalize_glass_opacity(raw: u8) -> u8 {
    raw.clamp(0, 100)
}

pub(crate) fn normalize_glass_mode(raw: &str) -> String {
    if raw.trim().eq_ignore_ascii_case("liquid") {
        "liquid".to_string()
    } else {
        default_glass_mode()
    }
}

pub(crate) fn normalize_theme_effect(raw: &str) -> String {
    let s = raw.trim().to_ascii_lowercase();
    if matches!(
        s.as_str(),
        "none" | "spring" | "summer" | "autumn" | "winter" | "shadow"
    ) {
        return s;
    }
    if !s.is_empty()
        && s.len() <= 24
        && s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
    {
        return s;
    }
    default_theme_effect()
}

pub(crate) fn normalize_accent_color(raw: &str) -> String {
    let s = raw.trim().to_ascii_lowercase();
    if matches!(
        s.as_str(),
        "mono" | "sky" | "indigo" | "violet" | "emerald" | "amber" | "rose"
    ) {
        return s;
    }
    if s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit()) {
        return s;
    }
    default_accent_color()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub edge: DockEdge,
    #[serde(default = "default_y_ratio")]
    pub dock_y_ratio: f64,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_accent_color")]
    pub accent_color: String,
    #[serde(default = "default_theme_effect")]
    pub theme_effect: String,
    #[serde(default = "default_glass_mode")]
    pub glass_mode: String,
    #[serde(default = "default_glass_opacity")]
    pub glass_opacity: u8,
    #[serde(default = "default_panel_opacity")]
    pub panel_opacity: u8,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default = "default_dock_mode")]
    pub dock_mode: String,
    #[serde(default)]
    pub hover_expand: bool,
    #[serde(default)]
    pub monitor_anchor: Option<(i32, i32)>,
    #[serde(default = "default_groups")]
    pub workspace_groups: Vec<String>,
    #[serde(default)]
    pub snippets: Vec<SnippetItem>,
    #[serde(default)]
    pub quick_actions: Vec<QuickAction>,
    #[serde(default = "default_tab")]
    pub active_tab: String,
    #[serde(default = "default_saved_view_mode")]
    pub saved_view_mode: String,
    #[serde(default = "default_saved_section_height")]
    pub saved_section_height: i32,
    #[serde(default = "default_slim_cols")]
    pub slim_cols: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slim_height: Option<i32>,
    #[serde(default = "default_slim_quick_actions")]
    pub slim_quick_actions: Vec<String>,
    #[serde(default)]
    pub persona_theme: String,
    #[serde(default = "default_persona_watermark")]
    pub persona_watermark: bool,
    #[serde(default)]
    pub persona_custom_images: std::collections::HashMap<String, String>,
    #[serde(default)]
    pub saved_apps: Vec<SavedApp>,
    #[serde(default)]
    pub quick_note: String,
    #[serde(default)]
    pub todos: Vec<TodoItem>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            edge: DockEdge::Right,
            dock_y_ratio: 0.45,
            theme: "dark".to_string(),
            accent_color: default_accent_color(),
            theme_effect: default_theme_effect(),
            glass_mode: default_glass_mode(),
            glass_opacity: default_glass_opacity(),
            panel_opacity: default_panel_opacity(),
            pinned: false,
            dock_mode: "pill".to_string(),
            hover_expand: false,
            monitor_anchor: None,
            workspace_groups: default_groups(),
            snippets: Vec::new(),
            quick_actions: Vec::new(),
            active_tab: "windows".to_string(),
            saved_view_mode: default_saved_view_mode(),
            saved_section_height: default_saved_section_height(),
            slim_cols: default_slim_cols(),
            slim_height: None,
            slim_quick_actions: default_slim_quick_actions(),
            persona_theme: String::new(),
            persona_watermark: default_persona_watermark(),
            persona_custom_images: std::collections::HashMap::new(),
            saved_apps: Vec::new(),
            quick_note: String::new(),
            todos: Vec::new(),
        }
    }
}

static ID_COUNTER: AtomicU64 = AtomicU64::new(1);

pub fn generate_id() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = ID_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("app_{:x}_{}", nanos, seq)
}

pub fn normalize_exe_path(path: &str) -> String {
    path.trim().replace('/', "\\").to_lowercase()
}

/// Returns a stable matching key for executables.
/// For MSIX/Store apps under `\windowsapps\<pkg>_<ver>_<arch>__<pubid>\...`,
/// strips the version/architecture segment so matching survives Store auto-updates.
pub fn exe_match_key(path: &str) -> String {
    let norm = normalize_exe_path(path);
    const MARKER: &str = "\\windowsapps\\";
    if let Some(pos) = norm.find(MARKER) {
        let prefix = &norm[..pos + MARKER.len()];
        let after = &norm[pos + MARKER.len()..];
        let (pkg_dir, rest) = match after.find('\\') {
            Some(idx) => (&after[..idx], &after[idx..]),
            None => (after, ""),
        };
        if let Some((before_pub, pub_id)) = pkg_dir.split_once("__") {
            if let Some((pkg_name, _ver_arch)) = before_pub.split_once('_') {
                if !pkg_name.is_empty() && !pub_id.is_empty() {
                    return format!("{prefix}{pkg_name}___{pub_id}{rest}");
                }
            }
        }
    }
    norm
}

pub fn config_file_path() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        if !appdata.trim().is_empty() {
            let new_dir = PathBuf::from(&appdata).join("Infinex");
            let new_cfg = new_dir.join("config.json");
            if !new_cfg.exists() {
                let legacy_dir = PathBuf::from(&appdata).join("DockPick");
                let legacy_cfg = legacy_dir.join("config.json");
                if legacy_cfg.exists() {
                    if fs::create_dir_all(&new_dir).is_ok() {
                        if let Ok(entries) = fs::read_dir(&legacy_dir) {
                            for entry in entries.flatten() {
                                let src = entry.path();
                                if src.is_file() {
                                    if let Some(name) = src.file_name() {
                                        let dst = new_dir.join(name);
                                        if !dst.exists() {
                                            let _ = fs::copy(&src, &dst);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            return new_cfg;
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            return dir.join("config.json");
        }
    }
    PathBuf::from("config.json")
}

pub type ConfigFingerprint = (u64, u128);

static LAST_SAVED_FP: OnceLock<Mutex<Option<ConfigFingerprint>>> = OnceLock::new();

pub fn config_file_fingerprint(path: &PathBuf) -> Option<ConfigFingerprint> {
    let meta = fs::metadata(path).ok()?;
    let modified = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    Some((meta.len(), modified))
}

pub fn last_saved_fingerprint() -> Option<ConfigFingerprint> {
    let lock = LAST_SAVED_FP.get_or_init(|| Mutex::new(None));
    *lock.lock().unwrap()
}

fn normalize_config(cfg: &mut AppConfig) {
    cfg.dock_y_ratio = cfg.dock_y_ratio.clamp(0.0, 1.0);
    if cfg.theme != "light" && cfg.theme != "dark" {
        cfg.theme = "dark".to_string();
    }
    cfg.accent_color = normalize_accent_color(&cfg.accent_color);
    cfg.theme_effect = normalize_theme_effect(&cfg.theme_effect);
    cfg.glass_mode = normalize_glass_mode(&cfg.glass_mode);
    cfg.glass_opacity = normalize_glass_opacity(cfg.glass_opacity);
    cfg.panel_opacity = normalize_glass_opacity(cfg.panel_opacity);
    if cfg.dock_mode != "pill" && cfg.dock_mode != "slim" {
        cfg.dock_mode = "pill".to_string();
    }
    if !matches!(
        cfg.active_tab.as_str(),
        "windows" | "clipboard" | "actions" | "tools" | "notes" | "pet" | "live2d"
    ) {
        cfg.active_tab = "windows".to_string();
    }
    if !matches!(cfg.saved_view_mode.as_str(), "small" | "large" | "list") {
        cfg.saved_view_mode = default_saved_view_mode();
    }
    cfg.saved_section_height = cfg.saved_section_height.clamp(100, 440);
    cfg.slim_cols = cfg.slim_cols.clamp(1, 3);
    cfg.slim_height = cfg.slim_height.map(|h| h.clamp(116, 2000));
    cfg.slim_quick_actions = normalize_slim_quick_actions(&cfg.slim_quick_actions);
    cfg.persona_theme = normalize_persona_theme(&cfg.persona_theme);
    cfg.persona_custom_images = normalize_persona_custom_images(&cfg.persona_custom_images);
}

pub fn load_config() -> AppConfig {
    let path = config_file_path();
    load_config_from(&path)
}

pub fn load_config_strict(path: &PathBuf) -> Result<AppConfig, String> {
    let raw = fs::read_to_string(path).map_err(|e| format!("读取配置失败: {e}"))?;
    let mut cfg: AppConfig =
        serde_json::from_str(&raw).map_err(|e| format!("解析配置失败: {e}"))?;
    normalize_config(&mut cfg);
    Ok(cfg)
}

pub fn load_config_from(path: &PathBuf) -> AppConfig {
    load_config_strict(path).unwrap_or_default()
}

pub fn save_config(cfg: &AppConfig) -> Result<(), String> {
    let path = config_file_path();
    save_config_to(cfg, &path)?;
    let lock = LAST_SAVED_FP.get_or_init(|| Mutex::new(None));
    *lock.lock().unwrap() = config_file_fingerprint(&path);
    Ok(())
}

pub fn save_config_to(cfg: &AppConfig, path: &PathBuf) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("创建配置目录失败: {e}"))?;
    }
    let json = serde_json::to_string_pretty(cfg).map_err(|e| format!("序列化配置失败: {e}"))?;
    let tmp_path = path.with_extension("json.tmp");
    fs::write(&tmp_path, json.as_bytes()).map_err(|e| format!("写入临时配置失败: {e}"))?;
    if path.exists() {
        let _ = fs::remove_file(path);
    }
    fs::rename(&tmp_path, path).map_err(|e| format!("保存配置失败: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_config_json() {
        let dir = std::env::temp_dir().join("dockpick_test_cfg");
        let _ = fs::remove_dir_all(&dir);
        let path = dir.join("config.json");

        let cfg = AppConfig {
            edge: DockEdge::Left,
            dock_y_ratio: 0.72,
            theme: "light".to_string(),
            accent_color: "#38bdf8".to_string(),
            theme_effect: "winter".to_string(),
            glass_mode: "liquid".to_string(),
            glass_opacity: 42,
            panel_opacity: 88,
            persona_theme: "gemini-neon".to_string(),
            persona_watermark: true,
            persona_custom_images: std::collections::HashMap::new(),
            pinned: true,
            dock_mode: "slim".to_string(),
            hover_expand: true,
            monitor_anchor: Some((960, 540)),
            workspace_groups: vec!["开发".to_string()],
            snippets: vec![SnippetItem {
                id: "sn_1".to_string(),
                title: "Git Status".to_string(),
                content: "git status -sb".to_string(),
                tag: "git".to_string(),
            }],
            quick_actions: vec![
                QuickAction {
                    id: "qa_1".to_string(),
                    name: "Docs".to_string(),
                    kind: "url".to_string(),
                    target: "https://example.com".to_string(),
                    note: String::new(),
                    status_url: String::new(),
                    actions: Vec::new(),
                },
                QuickAction {
                    id: "qa_tool".to_string(),
                    name: "ONES 看板".to_string(),
                    kind: "tool".to_string(),
                    target: "http://127.0.0.1:8765/".to_string(),
                    note: "127.0.0.1:8765".to_string(),
                    status_url: "http://127.0.0.1:8765/api/status".to_string(),
                    actions: vec![QuickSubAction {
                        id: "toggle".to_string(),
                        label: "启停".to_string(),
                        kind: "toggle".to_string(),
                        target: "Write-Output start".to_string(),
                        stop_target: "Write-Output stop".to_string(),
                        start_label: "▶ 启动".to_string(),
                        stop_label: "■ 停止".to_string(),
                        tone: String::new(),
                    }],
                },
            ],
            active_tab: "clipboard".to_string(),
            saved_view_mode: "list".to_string(),
            saved_section_height: 260,
            slim_cols: 2,
            slim_height: Some(320),
            slim_quick_actions: vec!["pick".to_string(), "qr".to_string(), "invalid".to_string()],
            saved_apps: vec![SavedApp {
                id: "app_1".to_string(),
                name: "Notepad".to_string(),
                exe_path: r"C:\Windows\System32\notepad.exe".to_string(),
                launch_target: None,
                args: "--test".to_string(),
                auto_launch: true,
                icon_data_url: None,
                saved_rect: Some(WindowRect {
                    x: 100,
                    y: 120,
                    width: 800,
                    height: 600,
                    maximized: false,
                }),
                group: "开发".to_string(),
            }],
            quick_note: "remember to check release notes".to_string(),
            todos: vec![TodoItem {
                id: "todo_1".to_string(),
                text: "Verify ui-moments animations".to_string(),
                done: true,
                created_at: 1732700000,
            }],
        };

        save_config_to(&cfg, &path).expect("save should succeed");
        let loaded = load_config_from(&path);
        assert_eq!(loaded.edge, DockEdge::Left);
        assert!((loaded.dock_y_ratio - 0.72).abs() < 1e-6);
        assert_eq!(loaded.theme, "light");
        assert_eq!(loaded.accent_color, "#38bdf8");
        assert!(loaded.pinned);
        assert_eq!(loaded.dock_mode, "slim");
        assert!(loaded.hover_expand);
        assert_eq!(loaded.monitor_anchor, Some((960, 540)));
        assert_eq!(loaded.active_tab, "clipboard");
        assert_eq!(loaded.saved_view_mode, "list");
        assert_eq!(loaded.saved_section_height, 260);
        assert_eq!(loaded.slim_cols, 2);
        assert_eq!(loaded.slim_height, Some(320));
        assert_eq!(loaded.snippets.len(), 1);
        assert_eq!(loaded.quick_actions.len(), 2);
        assert_eq!(loaded.quick_actions[1].actions.len(), 1);
        assert_eq!(loaded.saved_apps.len(), 1);
        assert_eq!(loaded.saved_apps[0].name, "Notepad");
        assert_eq!(loaded.saved_apps[0].group, "开发");
        assert!(loaded.saved_apps[0].saved_rect.is_some());
        assert_eq!(loaded.quick_note, "remember to check release notes");
        assert_eq!(loaded.todos.len(), 1);
        assert_eq!(loaded.todos[0].text, "Verify ui-moments animations");
        assert!(loaded.todos[0].done);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn strict_load_and_fingerprint_detect_external_edit() {
        let dir = std::env::temp_dir().join("dockpick_test_strict_cfg");
        let _ = fs::remove_dir_all(&dir);
        let path = dir.join("config.json");

        let cfg1 = AppConfig::default();
        save_config_to(&cfg1, &path).expect("initial save should succeed");
        let loaded1 = load_config_strict(&path).expect("strict load should succeed");
        assert_eq!(loaded1, cfg1);
        assert!(config_file_fingerprint(&path).is_some());

        fs::write(&path, "{bad").expect("write malformed json should succeed");
        assert!(load_config_strict(&path).is_err());

        let mut cfg2 = cfg1.clone();
        cfg2.quick_actions.push(QuickAction {
            id: "qa_ext".to_string(),
            name: "External".to_string(),
            kind: "url".to_string(),
            target: "http://127.0.0.1:8765/".to_string(),
            note: String::new(),
            status_url: String::new(),
            actions: Vec::new(),
        });
        save_config_to(&cfg2, &path).expect("updated save should succeed");
        let loaded2 = load_config_strict(&path).expect("strict load after edit should succeed");
        assert_eq!(loaded2.quick_actions.len(), 1);
        assert_ne!(loaded2, cfg1);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn msix_exe_match_key_ignores_version_changes() {
        let v1 = r"C:\Program Files\WindowsApps\OpenAI.Codex_26.1120.6357.0_x64__2p2nqsd0c76g0\app\ChatGPT.exe";
        let v2 = r"C:\Program Files\WindowsApps\OpenAI.Codex_26.1205.9999.0_x64__2p2nqsd0c76g0\app\ChatGPT.exe";
        assert_eq!(exe_match_key(v1), exe_match_key(v2));
        assert_eq!(
            exe_match_key(r"D:\Tencent\QQNT\QQ.exe"),
            r"d:\tencent\qqnt\qq.exe"
        );
    }
}
