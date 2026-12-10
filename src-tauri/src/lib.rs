mod audio;
mod config;
mod lan_bridge;
mod win32;

use config::{
    config_file_fingerprint, config_file_path, exe_match_key, generate_id, last_saved_fingerprint,
    load_config, load_config_strict, normalize_accent_color, normalize_glass_mode,
    normalize_glass_opacity, normalize_theme_effect, save_config,
    AppConfig, DockEdge,
    QuickAction, QuickSubAction, SavedApp, SnippetItem, TodoItem,
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, RunEvent, State, WebviewWindow,
    WindowEvent,
};
use win32::{
    acquire_single_instance, capture_screen_region_rgba_at_point, capture_window_rect,
    capture_window_thumbnail, close_window,
    find_all_windows_by_exe, find_all_windows_by_exes, find_hidden_window_by_exe,
    find_running_process_match_keys, find_window_by_exe, focus_window,
    get_clipboard_image_rgba, get_clipboard_sequence_number, get_clipboard_text, get_cursor_pos,
    get_monitor_work_area_for_point, get_primary_monitor_work_area, install_frameless_subclass,
    is_autostart_enabled, set_window_liquid_glass,
    is_process_running_for_exe, is_window_alive, is_window_topmost, launch_target_or_exe,
    list_taskbar_windows as enum_taskbar_windows, log_exe_windows, minimize_window, open_shell_target,
    pick_window_on_next_click, restore_hidden_window, restore_window_rect, run_powershell_command,
    set_autostart_enabled, set_clipboard_image_rgba, set_clipboard_text, set_window_bounds_atomic,
    set_window_click_through, set_windows_taskbar_visible, signal_wake_event,
    toggle_window_focus_or_minimize, toggle_window_topmost as win32_toggle_topmost,
    wait_for_process_exit, wait_for_wake_event, wake_tray_icon_for_exe, winop_log,
    is_any_mouse_button_down, MonitorWorkArea, TaskbarWindow,
};

#[derive(Debug, Clone, Serialize)]
pub struct ClipboardEntry {
    pub id: String,
    pub content: String,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ClipboardImageEntry {
    pub id: String,
    pub timestamp: u64,
    pub width: u32,
    pub height: u32,
    pub thumb_data_url: String,
    #[serde(skip_serializing)]
    pub rgba: Vec<u8>,
}

#[derive(Debug, Clone)]
struct SlimResizeSession {
    direction: String,
    start_cursor: (i32, i32),
    start_cols: u8,
    start_top_phys: i32,
    start_bottom_phys: i32,
    scale: f64,
    work_top: i32,
    work_bottom: i32,
}

struct PetDragSession {
    offset_x: i32,
    offset_y: i32,
    last_cx: i32,
    last_cy: i32,
    last_time: std::time::Instant,
    vx: f64,
    vy: f64,
}

struct PetPhysicsState {
    pos_x: f64,
    pos_y: f64,
    vx: f64,
    vy: f64,
    flinging: bool,
    roam_target: Option<(f64, f64)>,
    roam_wait_until: Option<std::time::Instant>,
    rng_seed: u64,
    bob_phase: f64,
}

impl Default for PetPhysicsState {
    fn default() -> Self {
        Self {
            pos_x: 0.0,
            pos_y: 0.0,
            vx: 0.0,
            vy: 0.0,
            flinging: false,
            roam_target: None,
            roam_wait_until: None,
            rng_seed: 0x9E37_79B9_7F4A_7C15,
            bob_phase: 0.0,
        }
    }
}

pub struct AppState {
    config: Mutex<AppConfig>,
    expanded: Mutex<bool>,
    slim_count: Mutex<usize>,
    picked_exes: Mutex<HashSet<String>>,
    pub clipboard_history: Mutex<Vec<ClipboardEntry>>,
    pub clipboard_images: Mutex<Vec<ClipboardImageEntry>>,
    lan_bridge: lan_bridge::LanBridgeManager,
    icon_cache: Mutex<HashMap<String, Option<String>>>,
    hidden_hwnds: Mutex<HashMap<isize, String>>,
    shutting_down: Arc<AtomicBool>,
    picking_mode: Arc<AtomicBool>,
    drag_offset: Mutex<Option<(f64, f64)>>,
    slim_resize: Mutex<Option<SlimResizeSession>>,
    stage_metrics: Mutex<Option<DockStageMetrics>>,
    transition_active: Arc<AtomicBool>,
    wake_event_raw: isize,
    pet_detached: Mutex<bool>,
    pet_id: Mutex<String>,
    pet_positioned: Mutex<bool>,
    pet_roam: Arc<AtomicBool>,
    pet_drag: Mutex<Option<PetDragSession>>,
    pet_physics: Mutex<PetPhysicsState>,
    live2d_detached: Mutex<bool>,
    live2d_id: Mutex<String>,
    live2d_positioned: Mutex<bool>,
    pet_html_cache: Mutex<HashMap<String, String>>,
}

fn hidden_hwnds_file_path() -> std::path::PathBuf {
    let cfg_path = config_file_path();
    cfg_path
        .parent()
        .map(|p| p.join("hidden_hwnds.txt"))
        .unwrap_or_else(|| std::env::temp_dir().join("infinex_hidden_hwnds.txt"))
}

fn persist_hidden_hwnds(map: &HashMap<isize, String>) {
    let path = hidden_hwnds_file_path();
    if map.is_empty() {
        let _ = std::fs::remove_file(path);
        return;
    }
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let content: String = map
        .keys()
        .map(|h| h.to_string())
        .collect::<Vec<_>>()
        .join("\n");
    let _ = std::fs::write(path, content);
}

fn restore_persisted_hidden_hwnds() {
    let path = hidden_hwnds_file_path();
    let Ok(content) = std::fs::read_to_string(&path) else {
        return;
    };
    let hwnds: Vec<isize> = content
        .lines()
        .filter_map(|line| line.trim().parse::<isize>().ok())
        .filter(|&h| h != 0 && is_window_alive(h))
        .collect();
    if !hwnds.is_empty() {
        set_windows_taskbar_visible(&hwnds, true);
    }
    let _ = std::fs::remove_file(path);
}

fn spawn_taskbar_watchdog() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x08000000;
    let _ = std::process::Command::new(exe)
        .arg("--watchdog")
        .arg(std::process::id().to_string())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn();
}

fn hide_exe_from_taskbar(state: &AppState, exe_path: &str) {
    let norm = exe_match_key(exe_path);
    let hwnds = find_all_windows_by_exe(exe_path);
    if hwnds.is_empty() {
        return;
    }
    set_windows_taskbar_visible(&hwnds, false);
    if let Ok(mut guard) = state.hidden_hwnds.lock() {
        for hwnd in hwnds {
            guard.insert(hwnd, norm.clone());
        }
        persist_hidden_hwnds(&guard);
    }
}

fn restore_exe_to_taskbar(state: &AppState, exe_path: &str) {
    let norm = exe_match_key(exe_path);
    let mut to_restore: HashSet<isize> = HashSet::new();
    if let Ok(mut guard) = state.hidden_hwnds.lock() {
        let tracked: Vec<isize> = guard
            .iter()
            .filter_map(|(&hwnd, p)| if p == &norm { Some(hwnd) } else { None })
            .collect();
        for hwnd in tracked {
            guard.remove(&hwnd);
            to_restore.insert(hwnd);
        }
        persist_hidden_hwnds(&guard);
    }
    for hwnd in find_all_windows_by_exe(exe_path) {
        to_restore.insert(hwnd);
    }
    let hwnds: Vec<isize> = to_restore.into_iter().collect();
    set_windows_taskbar_visible(&hwnds, true);
}

fn restore_all_hidden_windows(state: &AppState) {
    let hwnds: Vec<isize> = if let Ok(mut guard) = state.hidden_hwnds.lock() {
        let list: Vec<isize> = guard.drain().map(|(hwnd, _)| hwnd).collect();
        persist_hidden_hwnds(&guard);
        list
    } else {
        Vec::new()
    };
    set_windows_taskbar_visible(&hwnds, true);
}

fn sync_saved_apps_taskbar_visibility(state: &AppState) {
    let targets: HashSet<String> = if let Ok(picked) = state.picked_exes.lock() {
        picked.clone()
    } else {
        return;
    };

    let mut changed = false;
    if let Ok(mut guard) = state.hidden_hwnds.lock() {
        let before = guard.len();
        guard.retain(|&hwnd, _| is_window_alive(hwnd));
        if guard.len() != before {
            changed = true;
        }
    }

    if !targets.is_empty() {
        let matched = find_all_windows_by_exes(&targets);
        if !matched.is_empty() {
            let hwnds: Vec<isize> = matched.iter().map(|&(hwnd, _)| hwnd).collect();
            set_windows_taskbar_visible(&hwnds, false);

            if let Ok(mut guard) = state.hidden_hwnds.lock() {
                for (hwnd, norm) in matched {
                    if guard.insert(hwnd, norm).is_none() {
                        changed = true;
                    }
                }
            }
        }
    }

    if changed {
        if let Ok(guard) = state.hidden_hwnds.lock() {
            persist_hidden_hwnds(&guard);
        }
    }
}

#[derive(Debug, Clone, Copy, Default, Serialize)]
struct SlimPadding {
    left: f64,
    right: f64,
    top: f64,
    bottom: f64,
}

#[derive(Debug, Clone, Copy, Default, Serialize)]
struct LogicalRect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

#[derive(Debug, Clone, Copy, Default, Serialize)]
struct StageLayoutPayload {
    stage_w: f64,
    stage_h: f64,
    panel: LogicalRect,
    slim: LogicalRect,
    slim_shell: LogicalRect,
    pill: LogicalRect,
    pill_visual: LogicalRect,
    slim_padding: SlimPadding,
    panel_is_settled_liquid: bool,
}

#[derive(Debug, Clone, Copy)]
struct SlimLayoutMetrics {
    win_x: i32,
    win_y: i32,
    win_w: i32,
    win_h: i32,
    shell_x: i32,
    shell_y: i32,
    shell_w: i32,
    shell_h: i32,
    #[allow(dead_code)]
    padding: SlimPadding,
}

#[derive(Debug, Clone, Copy)]
struct DockStageMetrics {
    win_x: i32,
    win_y: i32,
    win_w: i32,
    win_h: i32,
    panel_shell_x: i32,
    panel_shell_y: i32,
    panel_shell_w: i32,
    panel_shell_h: i32,
    slim_shell_x: i32,
    slim_shell_y: i32,
    slim_shell_w: i32,
    slim_shell_h: i32,
    pill_hit_x: i32,
    pill_hit_y: i32,
    pill_hit_w: i32,
    pill_hit_h: i32,
    scale: f64,
    payload: StageLayoutPayload,
}

#[derive(Debug, Clone, Copy, Serialize)]
struct SlimCursorPoint {
    x: f64,
    y: f64,
}

#[derive(Debug, Clone, Serialize)]
struct DockStatePayload {
    expanded: bool,
    config: AppConfig,
    autostart: bool,
    picked_exes: Vec<String>,
    slim_padding: SlimPadding,
    stage: StageLayoutPayload,
}

#[derive(Debug, Clone, Serialize)]
struct InitialStatePayload {
    expanded: bool,
    config: AppConfig,
    autostart: bool,
    picked_exes: Vec<String>,
    slim_padding: SlimPadding,
    stage: StageLayoutPayload,
    taskbar_windows: Vec<TaskbarWindow>,
    running_process_keys: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
struct DockTransitionPayload {
    gen: u64,
    from_mode: String,
    to_mode: String,
    expanded: bool,
    config: AppConfig,
    autostart: bool,
    picked_exes: Vec<String>,
    stage: StageLayoutPayload,
    commit_liquid: bool,
}

#[derive(Debug, Clone, Serialize)]
struct RuntimeSnapshotPayload {
    taskbar_windows: Vec<TaskbarWindow>,
    running_process_keys: Vec<String>,
}

const COLLAPSED_W: f64 = 22.0;
const COLLAPSED_H: f64 = 88.0;
const SLIM_W_1COL: f64 = 62.0;
const SLIM_W_2COL: f64 = 104.0;
const SLIM_W_3COL: f64 = 146.0;
const SLIM_WAVE_PAD_X: f64 = 156.0;
const SLIM_WAVE_PAD_Y: f64 = 24.0;
const SLIM_FLYOUT_WAVE_CLEARANCE: f64 = 28.0;
const EXPANDED_W: f64 = 416.0;
const EXPANDED_H: f64 = 640.0;
const FLYOUT_W: f64 = 276.0;

fn slim_logical_width(cols: u8) -> f64 {
    match cols.clamp(1, 3) {
        2 => SLIM_W_2COL,
        3 => SLIM_W_3COL,
        _ => SLIM_W_1COL,
    }
}

fn slim_logical_height(cfg: &AppConfig, slim_count: usize, work_h_logical: f64) -> f64 {
    let max_h = (work_h_logical - 32.0).max(160.0);
    if let Some(custom) = cfg.slim_height {
        return (custom as f64).clamp(116.0, max_h);
    }
    let cols = cfg.slim_cols.clamp(1, 3) as usize;
    let rows = if slim_count == 0 {
        0
    } else {
        (slim_count + cols - 1) / cols
    }
    .min(10);
    let bottom_btns = cfg.slim_quick_actions.len() + 1;
    let bottom_rows = (bottom_btns + cols - 1) / cols;
    (52.0 + (bottom_rows as f64) * 26.0 + (rows as f64) * 42.0).clamp(116.0, max_h)
}

fn compute_slim_layout_for_monitor(
    cfg: &AppConfig,
    slim_count: usize,
    mon: MonitorWorkArea,
) -> SlimLayoutMetrics {
    let scale = mon.scale.max(0.5);
    let (work_left, work_top, work_right, work_bottom) =
        (mon.left, mon.top, mon.right, mon.bottom);
    let work_h = (work_bottom - work_top).max(360);
    let work_h_logical = (work_h as f64) / scale;

    let shell_w = (slim_logical_width(cfg.slim_cols) * scale).round() as i32;
    let shell_h = (slim_logical_height(cfg, slim_count, work_h_logical) * scale).round() as i32;

    let margin = (6.0 * scale).round() as i32;
    let expanded_gap = (4.0 * scale).round() as i32;

    let shell_x = match cfg.edge {
        DockEdge::Right => work_right - shell_w - expanded_gap,
        DockEdge::Left => work_left + expanded_gap,
    };

    let min_y = work_top + margin;
    let max_y = (work_bottom - shell_h - margin).max(min_y);
    let center_y = work_top + (work_h as f64 * cfg.dock_y_ratio.clamp(0.0, 1.0)).round() as i32;
    let shell_y = (center_y - shell_h / 2).clamp(min_y, max_y);

    let pad_x_phys = (SLIM_WAVE_PAD_X * scale).round() as i32;
    let (pad_left_phys, pad_right_phys) = match cfg.edge {
        DockEdge::Right => (pad_x_phys.min((shell_x - work_left).max(0)), 0),
        DockEdge::Left => (0, pad_x_phys.min((work_right - (shell_x + shell_w)).max(0))),
    };
    let pad_y_phys = (SLIM_WAVE_PAD_Y * scale).round() as i32;
    let pad_top_phys = pad_y_phys.min((shell_y - work_top).max(0));
    let pad_bottom_phys = pad_y_phys.min((work_bottom - (shell_y + shell_h)).max(0));

    let win_x = shell_x - pad_left_phys;
    let win_y = shell_y - pad_top_phys;
    let win_w = shell_w + pad_left_phys + pad_right_phys;
    let win_h = shell_h + pad_top_phys + pad_bottom_phys;

    SlimLayoutMetrics {
        win_x,
        win_y,
        win_w,
        win_h,
        shell_x,
        shell_y,
        shell_w,
        shell_h,
        padding: SlimPadding {
            left: pad_left_phys as f64 / scale,
            right: pad_right_phys as f64 / scale,
            top: pad_top_phys as f64 / scale,
            bottom: pad_bottom_phys as f64 / scale,
        },
    }
}

fn expanded_panel_physical_size(mon: &MonitorWorkArea) -> (i32, i32) {
    let scale = mon.scale.max(0.5);
    let work_h = (mon.bottom - mon.top).max(360);
    let work_h_logical = (work_h as f64) / scale;
    let panel_w = (EXPANDED_W * scale).round() as i32;
    let panel_h = (EXPANDED_H.min((work_h_logical - 24.0).max(320.0)) * scale).round() as i32;
    (panel_w, panel_h)
}

fn phys_rect_to_logical(x: i32, y: i32, w: i32, h: i32, origin_x: i32, origin_y: i32, scale: f64) -> LogicalRect {
    LogicalRect {
        x: (x - origin_x) as f64 / scale,
        y: (y - origin_y) as f64 / scale,
        w: w.max(0) as f64 / scale,
        h: h.max(0) as f64 / scale,
    }
}

fn compute_dock_stage_for_monitor(
    cfg: &AppConfig,
    slim_count: usize,
    mon: MonitorWorkArea,
) -> DockStageMetrics {
    let scale = mon.scale.max(0.5);
    let work_h = (mon.bottom - mon.top).max(360);
    let center_y = mon.top + (work_h as f64 * cfg.dock_y_ratio.clamp(0.0, 1.0)).round() as i32;
    let margin = (6.0 * scale).round() as i32;

    let (raw_w, raw_h) = expanded_panel_physical_size(&mon);
    let pad12 = (12.0 * scale).round() as i32;
    let panel_shell_w = (raw_w - pad12).max(240);
    let panel_shell_h = (raw_h - pad12).max(240);
    let panel_gap = (10.0 * scale).round() as i32;
    let panel_shell_x = match cfg.edge {
        DockEdge::Right => mon.right - panel_shell_w - panel_gap,
        DockEdge::Left => mon.left + panel_gap,
    };
    let panel_margin_y = margin + (8.0 * scale).round() as i32;
    let panel_min_y = mon.top + panel_margin_y;
    let panel_max_y = (mon.bottom - panel_shell_h - panel_margin_y).max(panel_min_y);
    let panel_shell_y = (center_y - panel_shell_h / 2).clamp(panel_min_y, panel_max_y);

    let slim_m = compute_slim_layout_for_monitor(cfg, slim_count, mon);
    let inset4 = (4.0 * scale).round() as i32;
    let slim_vis_x = slim_m.shell_x + inset4;
    let slim_vis_y = slim_m.shell_y + inset4;
    let slim_vis_w = (slim_m.shell_w - inset4 * 2).max(16);
    let slim_vis_h = (slim_m.shell_h - inset4 * 2).max(16);

    let pill_hit_w = (COLLAPSED_W * scale).round() as i32;
    let pill_hit_h = (COLLAPSED_H * scale).round() as i32;
    let pill_hit_x = match cfg.edge {
        DockEdge::Right => mon.right - pill_hit_w,
        DockEdge::Left => mon.left,
    };
    let pill_min_y = mon.top + margin;
    let pill_max_y = (mon.bottom - pill_hit_h - margin).max(pill_min_y);
    let pill_hit_y = (center_y - pill_hit_h / 2).clamp(pill_min_y, pill_max_y);

    let pill_vis_w = (10.0 * scale).round() as i32;
    let pill_vis_h = (76.0 * scale).round() as i32;
    let pill_vis_x = match cfg.edge {
        DockEdge::Right => mon.right - pill_vis_w,
        DockEdge::Left => mon.left,
    };
    let pill_vis_y = pill_hit_y + (pill_hit_h - pill_vis_h) / 2;

    let panel_outer_pad = (8.0 * scale).round() as i32;
    let win_left = (panel_shell_x - panel_outer_pad)
        .min(slim_m.win_x)
        .min(pill_hit_x)
        .max(mon.left);
    let win_right = (panel_shell_x + panel_shell_w + panel_outer_pad)
        .max(slim_m.win_x + slim_m.win_w)
        .max(pill_hit_x + pill_hit_w)
        .min(mon.right);
    let win_top = (panel_shell_y - panel_outer_pad)
        .min(slim_m.win_y)
        .min(pill_hit_y)
        .max(mon.top);
    let win_bottom = (panel_shell_y + panel_shell_h + panel_outer_pad)
        .max(slim_m.win_y + slim_m.win_h)
        .max(pill_hit_y + pill_hit_h)
        .min(mon.bottom);
    let win_w = (win_right - win_left).max(1);
    let win_h = (win_bottom - win_top).max(1);

    let (slim_pad_left, slim_pad_right) = match cfg.edge {
        DockEdge::Right => (
            (((slim_m.shell_x - win_left).max(0) as f64) / scale).min(SLIM_WAVE_PAD_X),
            0.0,
        ),
        DockEdge::Left => (
            0.0,
            (((win_right - (slim_m.shell_x + slim_m.shell_w)).max(0) as f64) / scale)
                .min(SLIM_WAVE_PAD_X),
        ),
    };
    let slim_padding = SlimPadding {
        left: slim_pad_left,
        right: slim_pad_right,
        top: (((slim_m.shell_y - win_top).max(0) as f64) / scale).min(SLIM_WAVE_PAD_Y),
        bottom: (((win_bottom - (slim_m.shell_y + slim_m.shell_h)).max(0) as f64) / scale)
            .min(SLIM_WAVE_PAD_Y),
    };

    let payload = StageLayoutPayload {
        stage_w: win_w as f64 / scale,
        stage_h: win_h as f64 / scale,
        panel: phys_rect_to_logical(
            panel_shell_x,
            panel_shell_y,
            panel_shell_w,
            panel_shell_h,
            win_left,
            win_top,
            scale,
        ),
        slim: phys_rect_to_logical(
            slim_m.shell_x,
            slim_m.shell_y,
            slim_m.shell_w,
            slim_m.shell_h,
            win_left,
            win_top,
            scale,
        ),
        slim_shell: phys_rect_to_logical(
            slim_vis_x,
            slim_vis_y,
            slim_vis_w,
            slim_vis_h,
            win_left,
            win_top,
            scale,
        ),
        pill: phys_rect_to_logical(
            pill_hit_x,
            pill_hit_y,
            pill_hit_w,
            pill_hit_h,
            win_left,
            win_top,
            scale,
        ),
        pill_visual: phys_rect_to_logical(
            pill_vis_x,
            pill_vis_y,
            pill_vis_w,
            pill_vis_h,
            win_left,
            win_top,
            scale,
        ),
        slim_padding,
        panel_is_settled_liquid: false,
    };

    DockStageMetrics {
        win_x: win_left,
        win_y: win_top,
        win_w,
        win_h,
        panel_shell_x,
        panel_shell_y,
        panel_shell_w,
        panel_shell_h,
        slim_shell_x: slim_m.shell_x,
        slim_shell_y: slim_m.shell_y,
        slim_shell_w: slim_m.shell_w,
        slim_shell_h: slim_m.shell_h,
        pill_hit_x,
        pill_hit_y,
        pill_hit_w,
        pill_hit_h,
        scale,
        payload,
    }
}

fn compute_dock_stage(cfg: &AppConfig, slim_count: usize) -> DockStageMetrics {
    let mon = cfg
        .monitor_anchor
        .map(|(ax, ay)| get_monitor_work_area_for_point(ax, ay))
        .unwrap_or_else(get_primary_monitor_work_area);
    compute_dock_stage_for_monitor(cfg, slim_count, mon)
}

static MAIN_ANIM_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn mode_name_for(expanded: bool, dock_mode: &str) -> &'static str {
    if expanded {
        "panel"
    } else if dock_mode == "slim" {
        "slim"
    } else {
        "pill"
    }
}

fn apply_bounds_if_needed(window: &WebviewWindow, hwnd_raw: isize, x: i32, y: i32, w: i32, h: i32) {
    let needs_update = match (window.outer_position(), window.outer_size()) {
        (Ok(pos), Ok(size)) => {
            (pos.x - x).abs() > 1
                || (pos.y - y).abs() > 1
                || ((size.width as i32) - w).abs() > 1
                || ((size.height as i32) - h).abs() > 1
        }
        _ => true,
    };
    if !needs_update {
        return;
    }
    if !set_window_bounds_atomic(hwnd_raw, x, y, w, h) {
        let _ = window.set_size(PhysicalSize::new(w.max(1) as u32, h.max(1) as u32));
        let _ = window.set_position(PhysicalPosition::new(x, y));
    }
}

fn apply_window_geometry(
    window: &WebviewWindow,
    state: &AppState,
    cfg: &AppConfig,
    expanded: bool,
    slim_count: usize,
) {
    MAIN_ANIM_GEN.fetch_add(1, Ordering::Relaxed);
    state.transition_active.store(false, Ordering::Relaxed);

    let mut stage = compute_dock_stage(cfg, slim_count);
    stage.payload.panel_is_settled_liquid = false;
    *state.stage_metrics.lock().unwrap() = Some(stage);

    if let Ok(hwnd) = window.hwnd() {
        let hwnd_raw = hwnd.0 as isize;
        if expanded {
            set_window_click_through(hwnd_raw, false);
        }
        set_window_liquid_glass(hwnd_raw, false, cfg.theme != "light");
        apply_bounds_if_needed(window, hwnd_raw, stage.win_x, stage.win_y, stage.win_w, stage.win_h);
    } else {
        let _ = window.set_size(PhysicalSize::new(
            stage.win_w.max(1) as u32,
            stage.win_h.max(1) as u32,
        ));
        let _ = window.set_position(PhysicalPosition::new(stage.win_x, stage.win_y));
    }

    let _ = window.app_handle().emit_to("main", "dock-stage-layout", stage.payload);
    let _ = window
        .app_handle()
        .emit_to("main", "slim-layout-metrics", stage.payload.slim_padding);
}

fn current_stage_payload(_state: &AppState, cfg: &AppConfig, _expanded: bool, slim_count: usize) -> StageLayoutPayload {
    let mut stage = compute_dock_stage(cfg, slim_count);
    stage.payload.panel_is_settled_liquid = false;
    stage.payload
}

fn emit_state(app: &AppHandle, state: &AppState) {
    let expanded = *state.expanded.lock().unwrap();
    let config = state.config.lock().unwrap().clone();
    let slim_count = *state.slim_count.lock().unwrap();
    let picked_exes: Vec<String> = state.picked_exes.lock().unwrap().iter().cloned().collect();
    let stage = current_stage_payload(state, &config, expanded, slim_count);
    let payload = DockStatePayload {
        expanded,
        config,
        autostart: is_autostart_enabled(),
        picked_exes,
        slim_padding: stage.slim_padding,
        stage,
    };
    let _ = app.emit("dock-state-changed", payload);
}

fn reload_config_from_disk(app: &AppHandle, state: &AppState) -> Result<bool, String> {
    let new_cfg = load_config_strict(&config_file_path())?;
    let geometry_changed = {
        let mut cfg_guard = state.config.lock().unwrap();
        if *cfg_guard == new_cfg {
            return Ok(false);
        }
        let changed = cfg_guard.edge != new_cfg.edge
            || cfg_guard.dock_mode != new_cfg.dock_mode
            || cfg_guard.slim_cols != new_cfg.slim_cols
            || cfg_guard.slim_height != new_cfg.slim_height
            || cfg_guard.monitor_anchor != new_cfg.monitor_anchor
            || (cfg_guard.dock_y_ratio - new_cfg.dock_y_ratio).abs() > 1e-6;
        *cfg_guard = new_cfg.clone();
        changed
    };

    if let Ok(mut picked) = state.picked_exes.lock() {
        for saved in &new_cfg.saved_apps {
            picked.insert(exe_match_key(&saved.exe_path));
        }
    }

    if geometry_changed {
        let expanded = *state.expanded.lock().unwrap();
        let slim_count = *state.slim_count.lock().unwrap();
        if let Some(window) = app.get_webview_window("main") {
            apply_window_geometry(&window, state, &new_cfg, expanded, slim_count);
        }
    }

    sync_saved_apps_taskbar_visibility(state);
    emit_state(app, state);
    Ok(true)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct FlyoutWindowItem {
    hwnd: isize,
    title: String,
    #[serde(default)]
    is_topmost: bool,
    #[serde(default)]
    preview_data_url: Option<String>,
    #[serde(default)]
    minimized: bool,
}

#[derive(Debug, Clone, Serialize)]
struct FlyoutPayload {
    name: String,
    icon_data_url: Option<String>,
    theme: String,
    accent_color: String,
    glass_mode: String,
    glass_opacity: u8,
    panel_opacity: u8,
    side: String,
    mode: String,
    windows: Vec<FlyoutWindowItem>,
}

static FLYOUT_ANIM_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn hide_flyout_window(app: &AppHandle) {
    FLYOUT_ANIM_GEN.fetch_add(1, Ordering::Relaxed);
    if let Some(flyout) = app.get_webview_window("flyout") {
        let _ = flyout.hide();
    }
    let _ = app.emit_to("main", "flyout-closed", ());
}

fn hide_flyout_window_smooth(app: &AppHandle) {
    let gen = FLYOUT_ANIM_GEN.fetch_add(1, Ordering::Relaxed) + 1;
    let Some(flyout) = app.get_webview_window("flyout") else {
        let _ = app.emit_to("main", "flyout-closed", ());
        return;
    };
    if !flyout.is_visible().unwrap_or(false) {
        let _ = app.emit_to("main", "flyout-closed", ());
        return;
    }
    let _ = app.emit_to("flyout", "flyout-closing", ());
    let app_c = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(175));
        if FLYOUT_ANIM_GEN.load(Ordering::Relaxed) == gen {
            if let Some(f) = app_c.get_webview_window("flyout") {
                let _ = f.hide();
            }
            let _ = app_c.emit_to("main", "flyout-closed", ());
        }
    });
}

fn finish_dock_transition(app: &AppHandle, gen: u64) {
    if MAIN_ANIM_GEN.load(Ordering::Relaxed) != gen {
        return;
    }
    let state = app.state::<AppState>();
    state.transition_active.store(false, Ordering::Relaxed);
}

#[tauri::command]
fn commit_dock_transition(app: AppHandle, gen: u64) {
    finish_dock_transition(&app, gen);
}

fn dispatch_dock_transition(
    app: &AppHandle,
    state: &AppState,
    window: &WebviewWindow,
    from_mode: &str,
    to_mode: &str,
    expanded: bool,
    cfg: AppConfig,
    slim_count: usize,
    picked_exes: Vec<String>,
) {
    let gen = MAIN_ANIM_GEN.fetch_add(1, Ordering::Relaxed) + 1;
    state.transition_active.store(true, Ordering::Relaxed);

    let mut stage = compute_dock_stage(&cfg, slim_count);
    stage.payload.panel_is_settled_liquid = false;
    *state.stage_metrics.lock().unwrap() = Some(stage);

    let dark_mode = cfg.theme != "light";

    if let Ok(hwnd) = window.hwnd() {
        let hwnd_raw = hwnd.0 as isize;
        set_window_click_through(hwnd_raw, false);
        apply_bounds_if_needed(
            window,
            hwnd_raw,
            stage.win_x,
            stage.win_y,
            stage.win_w,
            stage.win_h,
        );
    }

    if expanded {
        if !window.is_visible().unwrap_or(false) {
            let _ = window.show();
            if let Ok(hwnd) = window.hwnd() {
                set_window_liquid_glass(hwnd.0 as isize, false, dark_mode);
            }
        }
        let _ = window.set_focus();
    }

    let payload = DockTransitionPayload {
        gen,
        from_mode: from_mode.to_string(),
        to_mode: to_mode.to_string(),
        expanded,
        config: cfg,
        autostart: is_autostart_enabled(),
        picked_exes,
        stage: stage.payload,
        commit_liquid: false,
    };
    let _ = app.emit_to("main", "dock-transition", payload);

    let app_c = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(520));
        finish_dock_transition(&app_c, gen);
    });
}

fn set_expanded_internal(app: &AppHandle, state: &AppState, expanded: bool) {
    let (prev_expanded, cfg, slim_count, picked_exes) = {
        let mut exp_guard = state.expanded.lock().unwrap();
        let prev = *exp_guard;
        *exp_guard = expanded;
        let cnt = *state.slim_count.lock().unwrap();
        let picked: Vec<String> = state.picked_exes.lock().unwrap().iter().cloned().collect();
        (prev, state.config.lock().unwrap().clone(), cnt, picked)
    };

    if !expanded {
        hide_flyout_window(app);
    }

    let Some(window) = app.get_webview_window("main") else {
        emit_state(app, state);
        return;
    };

    let visible = window.is_visible().unwrap_or(false);
    let from_mode = mode_name_for(prev_expanded, &cfg.dock_mode);
    let to_mode = mode_name_for(expanded, &cfg.dock_mode);

    if visible && from_mode != to_mode {
        dispatch_dock_transition(
            app,
            state,
            &window,
            from_mode,
            to_mode,
            expanded,
            cfg,
            slim_count,
            picked_exes,
        );
        return;
    }

    apply_window_geometry(&window, state, &cfg, expanded, slim_count);
    if expanded {
        if !window.is_visible().unwrap_or(false) {
            let _ = window.show();
        }
        if let Ok(hwnd) = window.hwnd() {
            set_window_liquid_glass(hwnd.0 as isize, false, cfg.theme != "light");
        }
        let _ = window.set_focus();
    }
    emit_state(app, state);
}

fn collect_running_process_keys(state: &AppState) -> Vec<String> {
    let mut targets = HashSet::new();
    if let Ok(cfg_guard) = state.config.lock() {
        for saved in &cfg_guard.saved_apps {
            targets.insert(exe_match_key(&saved.exe_path));
        }
    }
    if let Ok(picked) = state.picked_exes.lock() {
        for key in picked.iter() {
            targets.insert(key.clone());
        }
    }
    find_running_process_match_keys(&targets).into_iter().collect()
}

#[tauri::command]
fn get_initial_state(state: State<AppState>) -> InitialStatePayload {
    let cfg = state.config.lock().unwrap().clone();
    let expanded = *state.expanded.lock().unwrap();
    let slim_count = *state.slim_count.lock().unwrap();
    let picked_exes: Vec<String> = state.picked_exes.lock().unwrap().iter().cloned().collect();
    let stage = current_stage_payload(&state, &cfg, expanded, slim_count);
    let taskbar_windows = enum_taskbar_windows(&state.icon_cache);
    let running_process_keys = collect_running_process_keys(&state);
    InitialStatePayload {
        expanded,
        config: cfg,
        autostart: is_autostart_enabled(),
        picked_exes,
        slim_padding: stage.slim_padding,
        stage,
        taskbar_windows,
        running_process_keys,
    }
}

#[tauri::command]
fn get_runtime_snapshot(state: State<AppState>) -> RuntimeSnapshotPayload {
    RuntimeSnapshotPayload {
        taskbar_windows: enum_taskbar_windows(&state.icon_cache),
        running_process_keys: collect_running_process_keys(&state),
    }
}

#[tauri::command]
fn list_taskbar_windows(state: State<AppState>) -> Vec<TaskbarWindow> {
    enum_taskbar_windows(&state.icon_cache)
}

#[tauri::command]
fn set_expanded(app: AppHandle, state: State<AppState>, expanded: bool) {
    set_expanded_internal(&app, &state, expanded);
}

#[tauri::command]
fn reload_config(app: AppHandle, state: State<AppState>) -> Result<AppConfig, String> {
    reload_config_from_disk(&app, &state)?;
    Ok(state.config.lock().unwrap().clone())
}

#[tauri::command]
fn open_config_dir() -> Result<String, String> {
    let cfg_path = config_file_path();
    let dir = cfg_path
        .parent()
        .map(|p| p.to_path_buf())
        .ok_or_else(|| "无法定位配置目录".to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("创建配置目录失败: {e}"))?;
    std::process::Command::new("explorer.exe")
        .arg(dir.as_os_str())
        .spawn()
        .map_err(|e| format!("打开配置目录失败: {e}"))?;
    Ok(dir.to_string_lossy().to_string())
}

#[tauri::command]
fn quit_app(app: AppHandle) {
    app.exit(0);
}

#[derive(Debug, Clone, Serialize)]
pub struct AppMenuItem {
    pub id: String,
    pub label: String,
    pub tail: String,
    pub checked: bool,
    pub danger: bool,
    pub separator: bool,
    pub value: bool,
}

fn menu_item(
    id: &str,
    label: &str,
    tail: &str,
    checked: bool,
    value: bool,
    danger: bool,
) -> AppMenuItem {
    AppMenuItem {
        id: id.to_string(),
        label: label.to_string(),
        tail: tail.to_string(),
        checked,
        danger,
        separator: false,
        value,
    }
}

fn menu_separator() -> AppMenuItem {
    AppMenuItem {
        id: String::new(),
        label: String::new(),
        tail: String::new(),
        checked: false,
        danger: false,
        separator: true,
        value: false,
    }
}

fn build_app_menu_items(cfg: &AppConfig) -> Vec<AppMenuItem> {
    vec![
        menu_item("refresh", "刷新界面", "", false, false, false),
        menu_item("reload_config", "重新加载配置", "", false, false, false),
        menu_item("open_config_dir", "打开配置文件夹", "", false, false, false),
        menu_separator(),
        menu_item("toggle_pinned", "窗口置顶", "", cfg.pinned, !cfg.pinned, false),
        menu_item(
            "toggle_hover_expand",
            "悬停自动展开",
            "",
            cfg.hover_expand,
            !cfg.hover_expand,
            false,
        ),
        menu_item(
            "toggle_edge",
            "切换停靠边",
            if matches!(cfg.edge, DockEdge::Left) { "左" } else { "右" },
            false,
            false,
            false,
        ),
        menu_item("collapse", "收起面板", "", false, false, false),
        menu_separator(),
        menu_item("quit", "退出 Infinex", "", false, false, true),
    ]
}

#[tauri::command]
fn get_app_menu_items(state: State<AppState>) -> Vec<AppMenuItem> {
    let cfg = state.config.lock().unwrap().clone();
    build_app_menu_items(&cfg)
}

#[tauri::command]
fn hide_app_menu(app: AppHandle) {
    if let Some(win) = app.get_webview_window("ctxmenu") {
        let _ = win.hide();
    }
}

#[tauri::command]
fn reload_main_ui(app: AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.eval("window.location.reload()");
    }
}

#[tauri::command]
fn show_app_menu(app: AppHandle, state: State<AppState>) -> Result<(), String> {
    let cfg = state.config.lock().unwrap().clone();
    let items = build_app_menu_items(&cfg);
    let sep_count = items.iter().filter(|i| i.separator).count();
    let row_count = items.len() - sep_count;

    let (cursor_x, cursor_y) = get_cursor_pos();
    let mon = get_monitor_work_area_for_point(cursor_x, cursor_y);
    let scale = mon.scale.max(0.5);

    const CTX_MENU_W: f64 = 194.0;
    const CTX_ITEM_H: f64 = 28.0;
    const CTX_SEP_H: f64 = 9.0;
    const CTX_PAD: f64 = 10.0;

    let log_h = CTX_PAD + row_count as f64 * CTX_ITEM_H + sep_count as f64 * CTX_SEP_H;
    let w = (CTX_MENU_W * scale).round() as i32;
    let h = (log_h * scale).round() as i32;
    let margin = (6.0 * scale).round() as i32;
    let gap = (2.0 * scale).round() as i32;

    let min_x = mon.left + margin;
    let max_x = (mon.right - w - margin).max(min_x);
    let mut x = cursor_x + gap;
    if x > max_x {
        x = cursor_x - w - gap;
    }
    let x = x.clamp(min_x, max_x);

    let min_y = mon.top + margin;
    let max_y = (mon.bottom - h - margin).max(min_y);
    let mut y = cursor_y + gap;
    if y > max_y {
        y = cursor_y - h - gap;
    }
    let y = y.clamp(min_y, max_y);

    let win = app
        .get_webview_window("ctxmenu")
        .ok_or_else(|| "菜单窗口不可用".to_string())?;
    let theme_dark = {
        let g = state.config.lock().unwrap();
        g.theme != "light"
    };
    let _ = win.set_size(PhysicalSize::new(w.max(1) as u32, h.max(1) as u32));
    let _ = win.set_position(PhysicalPosition::new(x, y));
    let _ = app.emit_to("ctxmenu", "ctx-menu-data", items);
    let _ = win.show();
    if let Ok(hwnd) = win.hwnd() {
        set_window_liquid_glass(hwnd.0 as isize, false, theme_dark);
    }
    let _ = win.set_focus();
    Ok(())
}

#[tauri::command]
fn open_flyout_window(
    app: AppHandle,
    state: State<AppState>,
    name: String,
    icon_data_url: Option<String>,
    mut windows: Vec<FlyoutWindowItem>,
    anchor_top_logical: f64,
    preview: Option<bool>,
) -> Option<String> {
    let expanded = *state.expanded.lock().unwrap();
    let cfg = state.config.lock().unwrap().clone();
    if (!expanded && cfg.dock_mode != "slim") || windows.is_empty() {
        hide_flyout_window(&app);
        return None;
    }

    let is_preview = preview.unwrap_or(false);
    if is_preview && windows.len() > 4 {
        windows.truncate(4);
    }

    for item in &mut windows {
        item.is_topmost = is_window_topmost(item.hwnd);
    }

    let Some(main_win) = app.get_webview_window("main") else {
        return None;
    };
    let Some(flyout_win) = app.get_webview_window("flyout") else {
        return None;
    };
    let Ok(main_pos) = main_win.outer_position() else {
        return None;
    };
    let Ok(main_size) = main_win.outer_size() else {
        return None;
    };

    let main_x = main_pos.x;
    let main_w = main_size.width as i32;
    let mon = get_monitor_work_area_for_point(
        main_x + main_w / 2,
        main_pos.y + (main_size.height as i32) / 2,
    );
    let scale = mon.scale.max(0.5);
    let (work_left, work_top, work_right, work_bottom) =
        (mon.left, mon.top, mon.right, mon.bottom);

    let (fly_log_w, fly_log_h): (f64, f64) = if is_preview {
        let cols: f64 = windows.len().clamp(1, 3) as f64;
        let rows: f64 = if windows.len() > 3 { 2.0 } else { 1.0 };
        let w = (cols * 204.0_f64 + (cols - 1.0_f64) * 8.0_f64 + 20.0_f64).min(648.0_f64);
        let h = (rows * 158.0_f64 + (rows - 1.0_f64) * 8.0_f64 + 44.0_f64).clamp(180.0_f64, 380.0_f64);
        (w, h)
    } else {
        (
            FLYOUT_W,
            (52.0 + (windows.len() as f64) * 44.0 + 16.0).clamp(108.0_f64, 368.0_f64),
        )
    };
    let fly_w = (fly_log_w.max(120.0) * scale).round() as i32;
    let fly_h = (fly_log_h.max(80.0) * scale).round() as i32;
    let gap = (4.0 * scale).round() as i32;
    let margin = (6.0 * scale).round() as i32;

    let stage = compute_dock_stage(&cfg, *state.slim_count.lock().unwrap());
    let (anchor_left, anchor_right) = if !expanded && cfg.dock_mode == "slim" {
        let clearance = (SLIM_FLYOUT_WAVE_CLEARANCE * scale).round() as i32;
        (
            stage.slim_shell_x - clearance,
            stage.slim_shell_x + stage.slim_shell_w + clearance,
        )
    } else if (main_w - stage.panel_shell_w).abs() <= 4 {
        (main_x, main_x + main_w)
    } else {
        let px = main_x + (stage.panel_shell_x - stage.win_x);
        (px, px + stage.panel_shell_w)
    };

    let fits_left = anchor_left - gap - fly_w >= work_left;
    let fits_right = anchor_right + gap + fly_w <= work_right;

    let side = match cfg.edge {
        DockEdge::Right => {
            if fits_left {
                "left"
            } else if fits_right {
                "right"
            } else if (anchor_left - work_left) >= (work_right - anchor_right) {
                "left"
            } else {
                "right"
            }
        }
        DockEdge::Left => {
            if fits_right {
                "right"
            } else if fits_left {
                "left"
            } else if (work_right - anchor_right) >= (anchor_left - work_left) {
                "right"
            } else {
                "left"
            }
        }
    };

    let fly_x = if side == "left" {
        anchor_left - gap - fly_w
    } else {
        anchor_right + gap
    };
    let min_y = work_top + margin;
    let max_y = (work_bottom - fly_h - margin).max(min_y);
    let fly_y = (main_pos.y + (anchor_top_logical * scale).round() as i32).clamp(min_y, max_y);

    let anim_gen = FLYOUT_ANIM_GEN.fetch_add(1, Ordering::Relaxed) + 1;
    let was_visible = flyout_win.is_visible().unwrap_or(false);
    let side_str = side.to_string();

    if is_preview {
        let app_c = app.clone();
        let theme = cfg.theme;
        let accent_color = cfg.accent_color;
        let glass_mode = cfg.glass_mode.clone();
        let glass_opacity = cfg.glass_opacity;
        let panel_opacity = cfg.panel_opacity;
        let side_c = side_str.clone();
        std::thread::spawn(move || {
            for item in &mut windows {
                let (thumb, min) = capture_window_thumbnail(item.hwnd, 212, 126);
                item.preview_data_url = thumb;
                item.minimized = min;
            }
            if FLYOUT_ANIM_GEN.load(Ordering::Relaxed) != anim_gen {
                return;
            }
            let Some(fwin) = app_c.get_webview_window("flyout") else {
                return;
            };
            let dark_mode = theme != "light";
            let payload = FlyoutPayload {
                name,
                icon_data_url,
                theme,
                accent_color,
                glass_mode,
                glass_opacity,
                panel_opacity,
                side: side_c,
                mode: "preview".to_string(),
                windows,
            };
            let _ = app_c.emit_to("flyout", "flyout-data", payload);

            if was_visible {
                if let (Ok(cur_pos), Ok(cur_size), Ok(hwnd)) =
                    (fwin.outer_position(), fwin.outer_size(), fwin.hwnd())
                {
                    let sx = cur_pos.x;
                    let sy = cur_pos.y;
                    let sw = cur_size.width as i32;
                    let sh = cur_size.height as i32;
                    let hwnd_val = hwnd.0 as isize;
                    set_window_liquid_glass(hwnd_val, false, dark_mode);
                    if (sx - fly_x).abs() > 2
                        || (sy - fly_y).abs() > 2
                        || (sw - fly_w).abs() > 2
                        || (sh - fly_h).abs() > 2
                    {
                        let steps = 10i32;
                        for step in 1..=steps {
                            if FLYOUT_ANIM_GEN.load(Ordering::Relaxed) != anim_gen {
                                return;
                            }
                            let t = step as f64 / steps as f64;
                            let ease = 1.0 - (1.0 - t).powi(3);
                            let nx = sx + ((fly_x - sx) as f64 * ease).round() as i32;
                            let ny = sy + ((fly_y - sy) as f64 * ease).round() as i32;
                            let nw = sw + ((fly_w - sw) as f64 * ease).round() as i32;
                            let nh = sh + ((fly_h - sh) as f64 * ease).round() as i32;
                            let _ = set_window_bounds_atomic(hwnd_val, nx, ny, nw, nh);
                            if step < steps {
                                std::thread::sleep(Duration::from_millis(12));
                            }
                        }
                    }
                }
            } else {
                if let Ok(hwnd) = fwin.hwnd() {
                    let _ = set_window_bounds_atomic(hwnd.0 as isize, fly_x, fly_y, fly_w, fly_h);
                }
                let _ = fwin.show();
                if let Ok(hwnd) = fwin.hwnd() {
                    set_window_liquid_glass(hwnd.0 as isize, false, dark_mode);
                }
            }
        });
        return Some(side_str);
    }

    if was_visible {
        if let (Ok(cur_pos), Ok(cur_size), Ok(hwnd)) = (
            flyout_win.outer_position(),
            flyout_win.outer_size(),
            flyout_win.hwnd(),
        ) {
            let sx = cur_pos.x;
            let sy = cur_pos.y;
            let sw = cur_size.width as i32;
            let sh = cur_size.height as i32;
            let hwnd_val = hwnd.0 as isize;
            if (sx - fly_x).abs() > 2
                || (sy - fly_y).abs() > 2
                || (sw - fly_w).abs() > 2
                || (sh - fly_h).abs() > 2
            {
                std::thread::spawn(move || {
                    let steps = 9i32;
                    for step in 1..=steps {
                        if FLYOUT_ANIM_GEN.load(Ordering::Relaxed) != anim_gen {
                            return;
                        }
                        let t = step as f64 / steps as f64;
                        let ease = 1.0 - (1.0 - t).powi(3);
                        let nx = sx + ((fly_x - sx) as f64 * ease).round() as i32;
                        let ny = sy + ((fly_y - sy) as f64 * ease).round() as i32;
                        let nw = sw + ((fly_w - sw) as f64 * ease).round() as i32;
                        let nh = sh + ((fly_h - sh) as f64 * ease).round() as i32;
                        let _ = set_window_bounds_atomic(hwnd_val, nx, ny, nw, nh);
                        if step < steps {
                            std::thread::sleep(Duration::from_millis(12));
                        }
                    }
                });
            }
        }
    } else if let Ok(hwnd) = flyout_win.hwnd() {
        let _ = set_window_bounds_atomic(hwnd.0 as isize, fly_x, fly_y, fly_w, fly_h);
    }

    let dark_mode = cfg.theme != "light";
    let payload = FlyoutPayload {
        name,
        icon_data_url,
        theme: cfg.theme,
        accent_color: cfg.accent_color,
        glass_mode: cfg.glass_mode,
        glass_opacity: cfg.glass_opacity,
        panel_opacity: cfg.panel_opacity,
        side: side_str.clone(),
        mode: "list".to_string(),
        windows,
    };
    let _ = app.emit_to("flyout", "flyout-data", payload);
    if !was_visible {
        let _ = flyout_win.show();
    }
    if let Ok(hwnd) = flyout_win.hwnd() {
        set_window_liquid_glass(hwnd.0 as isize, false, dark_mode);
    }
    Some(side_str)
}

#[tauri::command]
fn close_flyout_window(app: AppHandle) {
    hide_flyout_window_smooth(&app);
}

#[tauri::command]
fn toggle_edge(app: AppHandle, state: State<AppState>) -> Result<AppConfig, String> {
    let expanded = *state.expanded.lock().unwrap();
    let slim_count = *state.slim_count.lock().unwrap();
    hide_flyout_window(&app);
    let cfg = {
        let mut cfg_guard = state.config.lock().unwrap();
        cfg_guard.edge = match cfg_guard.edge {
            DockEdge::Right => DockEdge::Left,
            DockEdge::Left => DockEdge::Right,
        };
        save_config(&cfg_guard)?;
        cfg_guard.clone()
    };

    if let Some(window) = app.get_webview_window("main") {
        apply_window_geometry(&window, &state, &cfg, expanded, slim_count);
    }
    emit_state(&app, &state);
    Ok(cfg)
}

#[tauri::command]
fn set_dock_mode(app: AppHandle, state: State<AppState>, mode: String) -> Result<AppConfig, String> {
    let next_mode = if mode == "slim" { "slim" } else { "pill" };
    let expanded = *state.expanded.lock().unwrap();
    let slim_count = *state.slim_count.lock().unwrap();
    let picked_exes: Vec<String> = state.picked_exes.lock().unwrap().iter().cloned().collect();
    hide_flyout_window(&app);
    let (prev_mode, cfg) = {
        let mut cfg_guard = state.config.lock().unwrap();
        let prev = cfg_guard.dock_mode.clone();
        cfg_guard.dock_mode = next_mode.to_string();
        save_config(&cfg_guard)?;
        (prev, cfg_guard.clone())
    };
    if !expanded && prev_mode != next_mode {
        if let Some(window) = app.get_webview_window("main") {
            if window.is_visible().unwrap_or(false) {
                dispatch_dock_transition(
                    &app,
                    &state,
                    &window,
                    &prev_mode,
                    next_mode,
                    false,
                    cfg.clone(),
                    slim_count,
                    picked_exes,
                );
                return Ok(cfg);
            }
            apply_window_geometry(&window, &state, &cfg, false, slim_count);
        }
    }
    emit_state(&app, &state);
    Ok(cfg)
}

#[tauri::command]
fn set_hover_expand(app: AppHandle, state: State<AppState>, enabled: bool) -> Result<AppConfig, String> {
    let cfg = {
        let mut cfg_guard = state.config.lock().unwrap();
        cfg_guard.hover_expand = enabled;
        save_config(&cfg_guard)?;
        cfg_guard.clone()
    };
    emit_state(&app, &state);
    Ok(cfg)
}

#[tauri::command]
fn update_slim_count(app: AppHandle, state: State<AppState>, count: usize) {
    let (expanded, cfg, changed) = {
        let mut slim_guard = state.slim_count.lock().unwrap();
        let changed = *slim_guard != count;
        *slim_guard = count;
        let expanded = *state.expanded.lock().unwrap();
        let cfg = state.config.lock().unwrap().clone();
        (expanded, cfg, changed)
    };
    if changed
        && !expanded
        && cfg.dock_mode == "slim"
        && !state.transition_active.load(Ordering::Relaxed)
    {
        if let Some(window) = app.get_webview_window("main") {
            apply_window_geometry(&window, &state, &cfg, false, count);
        }
    }
}

#[tauri::command]
fn set_saved_view_mode(
    app: AppHandle,
    state: State<AppState>,
    mode: String,
) -> Result<AppConfig, String> {
    let valid = match mode.as_str() {
        "small" | "large" | "list" => mode,
        _ => "small".to_string(),
    };
    let cfg = {
        let mut cfg_guard = state.config.lock().unwrap();
        cfg_guard.saved_view_mode = valid;
        save_config(&cfg_guard)?;
        cfg_guard.clone()
    };
    emit_state(&app, &state);
    Ok(cfg)
}

#[tauri::command]
fn set_saved_section_height(
    app: AppHandle,
    state: State<AppState>,
    height: i32,
) -> Result<AppConfig, String> {
    let clamped = height.clamp(100, 440);
    let cfg = {
        let mut cfg_guard = state.config.lock().unwrap();
        cfg_guard.saved_section_height = clamped;
        save_config(&cfg_guard)?;
        cfg_guard.clone()
    };
    emit_state(&app, &state);
    Ok(cfg)
}

#[tauri::command]
fn begin_slim_resize(app: AppHandle, state: State<AppState>, direction: String) {
    let expanded = *state.expanded.lock().unwrap();
    let slim_count = *state.slim_count.lock().unwrap();
    let (cfg, start_cols) = {
        let cfg = state.config.lock().unwrap();
        if expanded || cfg.dock_mode != "slim" {
            return;
        }
        (cfg.clone(), cfg.slim_cols)
    };
    hide_flyout_window(&app);
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let Ok(pos) = window.outer_position() else {
        return;
    };
    let Ok(size) = window.outer_size() else {
        return;
    };
    let (cx, cy) = get_cursor_pos();
    let mon = get_monitor_work_area_for_point(
        pos.x + (size.width as i32) / 2,
        pos.y + (size.height as i32) / 2,
    );
    let m = compute_dock_stage(&cfg, slim_count);
    *state.slim_resize.lock().unwrap() = Some(SlimResizeSession {
        direction,
        start_cursor: (cx, cy),
        start_cols: start_cols.clamp(1, 3),
        start_top_phys: m.slim_shell_y,
        start_bottom_phys: m.slim_shell_y + m.slim_shell_h,
        scale: m.scale,
        work_top: mon.top,
        work_bottom: mon.bottom,
    });
}

#[tauri::command]
fn update_slim_resize(app: AppHandle, state: State<AppState>) -> Option<AppConfig> {
    let expanded = *state.expanded.lock().unwrap();
    if expanded {
        return None;
    }
    let session = state.slim_resize.lock().unwrap().clone()?;
    let window = app.get_webview_window("main")?;
    let (cx, cy) = get_cursor_pos();
    let slim_count = *state.slim_count.lock().unwrap();

    if session.direction == "horizontal" {
        let mut cfg_guard = state.config.lock().unwrap();
        let delta_log = match cfg_guard.edge {
            DockEdge::Right => (session.start_cursor.0 - cx) as f64 / session.scale,
            DockEdge::Left => (cx - session.start_cursor.0) as f64 / session.scale,
        };
        let target_w = slim_logical_width(session.start_cols) + delta_log;
        let next_cols = if target_w < 77.0 {
            1
        } else if target_w < 119.0 {
            2
        } else {
            3
        };
        if cfg_guard.slim_cols == next_cols {
            return None;
        }
        cfg_guard.slim_cols = next_cols;
        let cfg = cfg_guard.clone();
        drop(cfg_guard);
        apply_window_geometry(&window, &state, &cfg, false, slim_count);
        emit_state(&app, &state);
        return Some(cfg);
    }

    let margin = (6.0 * session.scale).round() as i32;
    let min_h_phys = (116.0 * session.scale).round() as i32;
    let work_h = (session.work_bottom - session.work_top).max(1) as f64;
    let dy = cy - session.start_cursor.1;

    let (new_top, new_bottom) = if session.direction == "top" {
        let top = (session.start_top_phys + dy)
            .clamp(session.work_top + margin, session.start_bottom_phys - min_h_phys);
        (top, session.start_bottom_phys)
    } else {
        let bottom = (session.start_bottom_phys + dy)
            .clamp(session.start_top_phys + min_h_phys, session.work_bottom - margin);
        (session.start_top_phys, bottom)
    };

    let new_h_log = (((new_bottom - new_top) as f64) / session.scale).round() as i32;
    let center_y = (new_top + new_bottom) / 2;
    let new_ratio = ((center_y - session.work_top) as f64 / work_h).clamp(0.0, 1.0);

    let cfg = {
        let mut cfg_guard = state.config.lock().unwrap();
        cfg_guard.slim_height = Some(new_h_log.clamp(116, 2000));
        cfg_guard.dock_y_ratio = new_ratio;
        cfg_guard.clone()
    };
    apply_window_geometry(&window, &state, &cfg, false, slim_count);
    Some(cfg)
}

#[tauri::command]
fn end_slim_resize(app: AppHandle, state: State<AppState>) -> Result<AppConfig, String> {
    *state.slim_resize.lock().unwrap() = None;
    let cfg = {
        let cfg_guard = state.config.lock().unwrap();
        save_config(&cfg_guard)?;
        cfg_guard.clone()
    };
    emit_state(&app, &state);
    Ok(cfg)
}

#[tauri::command]
fn reset_slim_height(app: AppHandle, state: State<AppState>) -> Result<AppConfig, String> {
    let expanded = *state.expanded.lock().unwrap();
    let slim_count = *state.slim_count.lock().unwrap();
    let cfg = {
        let mut cfg_guard = state.config.lock().unwrap();
        cfg_guard.slim_height = None;
        save_config(&cfg_guard)?;
        cfg_guard.clone()
    };
    if !expanded && cfg.dock_mode == "slim" {
        if let Some(window) = app.get_webview_window("main") {
            apply_window_geometry(&window, &state, &cfg, false, slim_count);
        }
    }
    emit_state(&app, &state);
    Ok(cfg)
}

#[tauri::command]
fn set_persona_theme(
    app: AppHandle,
    state: State<AppState>,
    theme: String,
) -> Result<AppConfig, String> {
    let normalized = config::normalize_persona_theme(&theme);
    let cfg = {
        let mut cfg_guard = state.config.lock().unwrap();
        cfg_guard.persona_theme = normalized;
        save_config(&cfg_guard)?;
        cfg_guard.clone()
    };
    emit_state(&app, &state);
    Ok(cfg)
}

#[tauri::command]
fn set_persona_watermark(
    app: AppHandle,
    state: State<AppState>,
    enabled: bool,
) -> Result<AppConfig, String> {
    let cfg = {
        let mut cfg_guard = state.config.lock().unwrap();
        cfg_guard.persona_watermark = enabled;
        save_config(&cfg_guard)?;
        cfg_guard.clone()
    };
    emit_state(&app, &state);
    Ok(cfg)
}

#[tauri::command]
fn set_persona_custom_image(
    app: AppHandle,
    state: State<AppState>,
    theme: String,
    data_url: String,
) -> Result<AppConfig, String> {
    let key = config::normalize_persona_theme(&theme);
    if key.is_empty() {
        return Err("无效的专属主题标识".to_string());
    }
    let trimmed = data_url.trim();
    if !trimmed.is_empty() {
        if !trimmed.starts_with("data:image/") {
            return Err("仅支持图片格式".to_string());
        }
        if trimmed.len() > 512 * 1024 {
            return Err("裁切后的图片体积过大".to_string());
        }
    }
    let cfg = {
        let mut cfg_guard = state.config.lock().unwrap();
        if trimmed.is_empty() {
            cfg_guard.persona_custom_images.remove(&key);
        } else {
            cfg_guard.persona_custom_images.insert(key, trimmed.to_string());
        }
        save_config(&cfg_guard)?;
        cfg_guard.clone()
    };
    emit_state(&app, &state);
    Ok(cfg)
}

#[tauri::command]
fn set_slim_quick_actions(
    app: AppHandle,
    state: State<AppState>,
    actions: Vec<String>,
) -> Result<AppConfig, String> {
    let normalized = config::normalize_slim_quick_actions(&actions);
    let expanded = *state.expanded.lock().unwrap();
    let slim_count = *state.slim_count.lock().unwrap();
    let cfg = {
        let mut cfg_guard = state.config.lock().unwrap();
        cfg_guard.slim_quick_actions = normalized;
        save_config(&cfg_guard)?;
        cfg_guard.clone()
    };
    if !expanded && cfg.dock_mode == "slim" {
        if let Some(window) = app.get_webview_window("main") {
            apply_window_geometry(&window, &state, &cfg, false, slim_count);
        }
    }
    emit_state(&app, &state);
    Ok(cfg)
}

#[tauri::command]
fn set_pinned(app: AppHandle, state: State<AppState>, pinned: bool) -> Result<AppConfig, String> {
    let cfg = {
        let mut cfg_guard = state.config.lock().unwrap();
        cfg_guard.pinned = pinned;
        save_config(&cfg_guard)?;
        cfg_guard.clone()
    };
    emit_state(&app, &state);
    Ok(cfg)
}

#[tauri::command]
fn set_theme(app: AppHandle, state: State<AppState>, theme: String) -> Result<AppConfig, String> {
    let next = if theme == "light" { "light" } else { "dark" };
    let cfg = {
        let mut cfg_guard = state.config.lock().unwrap();
        cfg_guard.theme = next.to_string();
        save_config(&cfg_guard)?;
        cfg_guard.clone()
    };
    let dark_mode = cfg.theme != "light";
    if let Some(main_win) = app.get_webview_window("main") {
        if let Ok(hwnd) = main_win.hwnd() {
            set_window_liquid_glass(hwnd.0 as isize, false, dark_mode);
        }
    }
    for label in ["flyout", "ctxmenu"] {
        if let Some(w) = app.get_webview_window(label) {
            if let Ok(hwnd) = w.hwnd() {
                set_window_liquid_glass(hwnd.0 as isize, false, dark_mode);
            }
        }
    }
    emit_state(&app, &state);
    Ok(cfg)
}

#[tauri::command]
fn set_accent_color(
    app: AppHandle,
    state: State<AppState>,
    color: String,
) -> Result<AppConfig, String> {
    let next = normalize_accent_color(&color);
    let cfg = {
        let mut cfg_guard = state.config.lock().unwrap();
        cfg_guard.accent_color = next;
        cfg_guard.persona_theme.clear();
        save_config(&cfg_guard)?;
        cfg_guard.clone()
    };
    emit_state(&app, &state);
    Ok(cfg)
}

#[tauri::command]
fn set_theme_effect(
    app: AppHandle,
    state: State<AppState>,
    effect: String,
) -> Result<AppConfig, String> {
    let next = normalize_theme_effect(&effect);
    let cfg = {
        let mut cfg_guard = state.config.lock().unwrap();
        cfg_guard.theme_effect = next;
        save_config(&cfg_guard)?;
        cfg_guard.clone()
    };
    emit_state(&app, &state);
    Ok(cfg)
}

#[tauri::command]
fn set_glass_mode(
    app: AppHandle,
    state: State<AppState>,
    mode: String,
) -> Result<AppConfig, String> {
    let next = normalize_glass_mode(&mode);
    let cfg = {
        let mut cfg_guard = state.config.lock().unwrap();
        cfg_guard.glass_mode = next;
        save_config(&cfg_guard)?;
        cfg_guard.clone()
    };
    let expanded = *state.expanded.lock().unwrap();
    let slim_count = *state.slim_count.lock().unwrap();
    let dark_mode = cfg.theme != "light";
    if let Some(main_win) = app.get_webview_window("main") {
        apply_window_geometry(&main_win, &state, &cfg, expanded, slim_count);
    }
    for label in ["flyout", "ctxmenu"] {
        if let Some(w) = app.get_webview_window(label) {
            if let Ok(hwnd) = w.hwnd() {
                set_window_liquid_glass(hwnd.0 as isize, false, dark_mode);
            }
        }
    }
    emit_state(&app, &state);
    Ok(cfg)
}

#[tauri::command]
fn set_glass_opacity(
    app: AppHandle,
    state: State<AppState>,
    opacity: u8,
) -> Result<AppConfig, String> {
    let next = normalize_glass_opacity(opacity);
    let cfg = {
        let mut cfg_guard = state.config.lock().unwrap();
        if cfg_guard.glass_mode == "liquid" {
            cfg_guard.glass_opacity = next;
        } else {
            cfg_guard.panel_opacity = next;
        }
        save_config(&cfg_guard)?;
        cfg_guard.clone()
    };
    emit_state(&app, &state);
    Ok(cfg)
}

#[tauri::command]
fn drag_pill_to_cursor(app: AppHandle, state: State<AppState>) {
    let expanded = *state.expanded.lock().unwrap();
    if expanded {
        return;
    }
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let (cx, cy) = get_cursor_pos();
    let mon = get_monitor_work_area_for_point(cx, cy);
    let (work_left, work_top, work_right, work_bottom) =
        (mon.left, mon.top, mon.right, mon.bottom);
    let work_w = (work_right - work_left).max(1) as f64;
    let work_h = (work_bottom - work_top).max(1) as f64;

    let ratio = ((cy - work_top) as f64 / work_h).clamp(0.0, 1.0);
    let rel_x = (cx - work_left) as f64 / work_w;
    let slim_count = *state.slim_count.lock().unwrap();

    let cfg = {
        let mut cfg_guard = state.config.lock().unwrap();
        cfg_guard.dock_y_ratio = ratio;
        cfg_guard.monitor_anchor = Some(((work_left + work_right) / 2, (work_top + work_bottom) / 2));
        if rel_x < 0.2 {
            cfg_guard.edge = DockEdge::Left;
        } else if rel_x > 0.8 {
            cfg_guard.edge = DockEdge::Right;
        }
        cfg_guard.clone()
    };

    apply_window_geometry(&window, &state, &cfg, false, slim_count);
}

#[tauri::command]
fn save_dock_position(app: AppHandle, state: State<AppState>) -> Result<AppConfig, String> {
    let cfg = {
        let cfg_guard = state.config.lock().unwrap();
        save_config(&cfg_guard)?;
        cfg_guard.clone()
    };
    emit_state(&app, &state);
    Ok(cfg)
}

fn apply_panel_bounds(window: &WebviewWindow, x: i32, y: i32, w: i32, h: i32) {
    if let Ok(hwnd) = window.hwnd() {
        if set_window_bounds_atomic(hwnd.0 as isize, x, y, w, h) {
            return;
        }
    }
    let _ = window.set_position(PhysicalPosition::new(x, y));
}

#[tauri::command]
fn begin_panel_drag(app: AppHandle, state: State<AppState>) {
    let expanded = *state.expanded.lock().unwrap();
    if !expanded {
        return;
    }
    hide_flyout_window(&app);
    let Some(window) = app.get_webview_window("main") else {
        return;
    };
    let (cx, cy) = get_cursor_pos();
    let mon = get_monitor_work_area_for_point(cx, cy);
    let scale = mon.scale.max(0.5);
    if let Ok(pos) = window.outer_position() {
        *state.drag_offset.lock().unwrap() = Some((
            (cx - pos.x) as f64 / scale,
            (cy - pos.y) as f64 / scale,
        ));
    }
}

#[tauri::command]
fn drag_panel_to_cursor(app: AppHandle, state: State<AppState>) -> Option<String> {
    let expanded = *state.expanded.lock().unwrap();
    if !expanded {
        return None;
    }
    let Some((ox_log, oy_log)) = *state.drag_offset.lock().unwrap() else {
        return None;
    };
    let Some(window) = app.get_webview_window("main") else {
        return None;
    };

    let (cx, cy) = get_cursor_pos();
    let mon = get_monitor_work_area_for_point(cx, cy);
    let scale = mon.scale.max(0.5);
    let cfg = state.config.lock().unwrap().clone();
    let slim_count = *state.slim_count.lock().unwrap();
    let stage = compute_dock_stage_for_monitor(&cfg, slim_count, mon);
    let drag_w = stage.win_w;
    let drag_h = stage.win_h;
    let off_x = stage.panel_shell_x - stage.win_x;
    let off_y = stage.panel_shell_y - stage.win_y;
    let panel_w = stage.panel_shell_w;
    let min_visible_h = (48.0 * scale).round() as i32;

    let new_x = cx - (ox_log * scale).round() as i32;
    let new_y = (cy - (oy_log * scale).round() as i32)
        .clamp(mon.top - off_y, (mon.bottom - off_y - min_visible_h).max(mon.top - off_y));

    apply_panel_bounds(&window, new_x, new_y, drag_w, drag_h);

    let panel_x = new_x + off_x;
    if panel_x <= mon.left - panel_w / 3 {
        Some("left".to_string())
    } else if (panel_x + panel_w) >= mon.right + panel_w / 3 {
        Some("right".to_string())
    } else {
        None
    }
}

#[tauri::command]
fn end_panel_drag(app: AppHandle, state: State<AppState>) -> bool {
    *state.drag_offset.lock().unwrap() = None;
    let expanded = *state.expanded.lock().unwrap();
    if !expanded {
        return false;
    }
    let Some(window) = app.get_webview_window("main") else {
        return false;
    };
    let Ok(pos) = window.outer_position() else {
        return false;
    };
    let Ok(size) = window.outer_size() else {
        return false;
    };

    let center_x = pos.x + (size.width as i32) / 2;
    let center_y = pos.y + (size.height as i32) / 2;
    let mon = get_monitor_work_area_for_point(center_x, center_y);
    let scale = mon.scale.max(0.5);
    let (cfg_snapshot, slim_count) = (
        state.config.lock().unwrap().clone(),
        *state.slim_count.lock().unwrap(),
    );
    let stage = compute_dock_stage_for_monitor(&cfg_snapshot, slim_count, mon);
    let off_x = stage.panel_shell_x - stage.win_x;
    let off_y = stage.panel_shell_y - stage.win_y;
    let target_w = stage.win_w;
    let target_h = stage.win_h;
    let panel_w = stage.panel_shell_w;
    let panel_h = stage.panel_shell_h;
    let panel_x = pos.x + off_x;
    let panel_y = pos.y + off_y;
    let panel_center_y = panel_y + panel_h / 2;
    let work_h = (mon.bottom - mon.top).max(1) as f64;
    let new_ratio = ((panel_center_y - mon.top) as f64 / work_h).clamp(0.0, 1.0);
    let anchor = ((mon.left + mon.right) / 2, (mon.top + mon.bottom) / 2);

    let snap_left = panel_x <= mon.left - panel_w / 3;
    let snap_right = (panel_x + panel_w) >= mon.right + panel_w / 3;

    if snap_left || snap_right {
        {
            let mut cfg_guard = state.config.lock().unwrap();
            cfg_guard.edge = if snap_left {
                DockEdge::Left
            } else {
                DockEdge::Right
            };
            cfg_guard.dock_y_ratio = new_ratio;
            cfg_guard.monitor_anchor = Some(anchor);
            let _ = save_config(&cfg_guard);
        }
        set_expanded_internal(&app, &state, false);
        return true;
    }

    {
        let mut cfg_guard = state.config.lock().unwrap();
        cfg_guard.dock_y_ratio = new_ratio;
        cfg_guard.monitor_anchor = Some(anchor);
        let _ = save_config(&cfg_guard);
    }

    let pad = (4.0 * scale).round() as i32;
    let clamped_panel_x = panel_x.clamp(mon.left + pad, (mon.right - panel_w - pad).max(mon.left + pad));
    let clamped_panel_y = panel_y.clamp(mon.top + pad, (mon.bottom - panel_h - pad).max(mon.top + pad));
    let clamped_x = clamped_panel_x - off_x;
    let clamped_y = clamped_panel_y - off_y;
    if clamped_x != pos.x
        || clamped_y != pos.y
        || size.width as i32 != target_w
        || size.height as i32 != target_h
    {
        apply_panel_bounds(&window, clamped_x, clamped_y, target_w, target_h);
    }
    emit_state(&app, &state);
    false
}

#[derive(Debug, Clone, Deserialize)]
struct NewSavedAppInput {
    name: String,
    exe_path: String,
    icon_data_url: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
struct PickModePayload {
    active: bool,
    picked_name: Option<String>,
    message: Option<String>,
}

#[tauri::command]
fn pick_apps_batch(
    app: AppHandle,
    state: State<AppState>,
    items: Vec<NewSavedAppInput>,
    also_save: bool,
) -> Result<Vec<SavedApp>, String> {
    let mut picked_paths = Vec::new();
    for item in &items {
        let trimmed = item.exe_path.trim().to_string();
        if trimmed.is_empty() {
            continue;
        }
        let norm = exe_match_key(&trimmed);
        state.picked_exes.lock().unwrap().insert(norm);
        picked_paths.push(trimmed);
    }

    let apps = if also_save {
        let mut cfg_guard = state.config.lock().unwrap();
        let mut existing: HashSet<String> = cfg_guard
            .saved_apps
            .iter()
            .map(|a| exe_match_key(&a.exe_path))
            .collect();
        let mut changed = false;
        for item in items {
            let trimmed_path = item.exe_path.trim().to_string();
            if trimmed_path.is_empty() {
                continue;
            }
            let norm = exe_match_key(&trimmed_path);
            if !existing.insert(norm) {
                continue;
            }
            let display_name = if item.name.trim().is_empty() {
                std::path::Path::new(&trimmed_path)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("App")
                    .to_string()
            } else {
                item.name.trim().to_string()
            };
            cfg_guard.saved_apps.push(SavedApp {
                id: generate_id(),
                name: display_name,
                exe_path: trimmed_path,
                launch_target: None,
                args: String::new(),
                auto_launch: true,
                icon_data_url: item.icon_data_url,
                saved_rect: None,
                group: String::new(),
            });
            changed = true;
        }
        if changed {
            save_config(&cfg_guard)?;
        }
        cfg_guard.saved_apps.clone()
    } else {
        state.config.lock().unwrap().saved_apps.clone()
    };

    for exe in &picked_paths {
        hide_exe_from_taskbar(&state, exe);
    }
    emit_state(&app, &state);
    Ok(apps)
}

#[tauri::command]
fn revoke_picked_app(app: AppHandle, state: State<AppState>, exe_path: String) -> Result<(), String> {
    let norm = exe_match_key(&exe_path);
    state.picked_exes.lock().unwrap().remove(&norm);
    restore_exe_to_taskbar(&state, &exe_path);
    emit_state(&app, &state);
    Ok(())
}

#[tauri::command]
fn start_window_pick(app: AppHandle, state: State<AppState>) -> Result<bool, String> {
    if state.picking_mode.load(Ordering::Relaxed) {
        state.picking_mode.store(false, Ordering::Relaxed);
        return Ok(false);
    }

    state.picking_mode.store(true, Ordering::Relaxed);
    let _ = app.emit(
        "pick-mode-changed",
        PickModePayload {
            active: true,
            picked_name: None,
            message: Some("请直接点击桌面上的目标窗口（右键或 Esc 取消）".to_string()),
        },
    );

    let app_handle = app.clone();
    let flag = state.picking_mode.clone();
    std::thread::spawn(move || {
        let pick_res = {
            let st = app_handle.state::<AppState>();
            pick_window_on_next_click(&flag, &st.icon_cache)
        };
        flag.store(false, Ordering::Relaxed);

        match pick_res {
            Ok(Some(win)) => {
                let st = app_handle.state::<AppState>();
                let norm = exe_match_key(&win.exe_path);
                let inserted = st.picked_exes.lock().unwrap().insert(norm);
                hide_exe_from_taskbar(&st, &win.exe_path);
                emit_state(&app_handle, &st);
                let msg = if inserted {
                    format!("已拾取 {}（已从原生任务栏隐藏）", win.process_name)
                } else {
                    format!("{} 已在拾取列表中", win.process_name)
                };
                let _ = app_handle.emit(
                    "pick-mode-changed",
                    PickModePayload {
                        active: false,
                        picked_name: Some(win.process_name),
                        message: Some(msg),
                    },
                );
                if let Some(window) = app_handle.get_webview_window("main") {
                    if !window.is_visible().unwrap_or(false) {
                        let _ = window.show();
                    }
                    if let Ok(hwnd) = window.hwnd() {
                        let dark_mode = st.config.lock().unwrap().theme != "light";
                        set_window_liquid_glass(hwnd.0 as isize, false, dark_mode);
                    }
                    let _ = window.set_focus();
                }
            }
            Ok(None) => {
                let _ = app_handle.emit(
                    "pick-mode-changed",
                    PickModePayload {
                        active: false,
                        picked_name: None,
                        message: Some("已取消拾取".to_string()),
                    },
                );
            }
            Err(err) => {
                let _ = app_handle.emit(
                    "pick-mode-changed",
                    PickModePayload {
                        active: false,
                        picked_name: None,
                        message: Some(err),
                    },
                );
            }
        }
    });

    Ok(true)
}

#[tauri::command]
fn add_saved_app(
    app: AppHandle,
    state: State<AppState>,
    name: String,
    exe_path: String,
    icon_data_url: Option<String>,
) -> Result<Vec<SavedApp>, String> {
    let trimmed_path = exe_path.trim().to_string();
    if trimmed_path.is_empty() {
        return Err("无效的应用程序路径".to_string());
    }
    let norm = exe_match_key(&trimmed_path);

    let apps = {
        let mut cfg_guard = state.config.lock().unwrap();
        if cfg_guard
            .saved_apps
            .iter()
            .any(|item| exe_match_key(&item.exe_path) == norm)
        {
            return Err("该应用已在记忆列表中".to_string());
        }

        let display_name = if name.trim().is_empty() {
            std::path::Path::new(&trimmed_path)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("App")
                .to_string()
        } else {
            name.trim().to_string()
        };

        cfg_guard.saved_apps.push(SavedApp {
            id: generate_id(),
            name: display_name,
            exe_path: trimmed_path.clone(),
            launch_target: None,
            args: String::new(),
            auto_launch: true,
            icon_data_url,
            saved_rect: None,
            group: String::new(),
        });
        save_config(&cfg_guard)?;
        cfg_guard.saved_apps.clone()
    };

    state.picked_exes.lock().unwrap().insert(norm);
    hide_exe_from_taskbar(&state, &trimmed_path);
    emit_state(&app, &state);
    Ok(apps)
}

#[tauri::command]
fn update_saved_app(
    app: AppHandle,
    state: State<AppState>,
    id: String,
    name: String,
    args: String,
    auto_launch: bool,
    group: Option<String>,
) -> Result<Vec<SavedApp>, String> {
    let apps = {
        let mut cfg_guard = state.config.lock().unwrap();
        let Some(item) = cfg_guard.saved_apps.iter_mut().find(|a| a.id == id) else {
            return Err("未找到对应启动项".to_string());
        };
        if !name.trim().is_empty() {
            item.name = name.trim().to_string();
        }
        item.args = args.trim().to_string();
        item.auto_launch = auto_launch;
        if let Some(g) = group {
            item.group = g.trim().to_string();
        }
        save_config(&cfg_guard)?;
        cfg_guard.saved_apps.clone()
    };
    emit_state(&app, &state);
    Ok(apps)
}

#[tauri::command]
fn remove_saved_app(
    app: AppHandle,
    state: State<AppState>,
    id: String,
) -> Result<Vec<SavedApp>, String> {
    let apps = {
        let mut cfg_guard = state.config.lock().unwrap();
        let before = cfg_guard.saved_apps.len();
        cfg_guard.saved_apps.retain(|a| a.id != id);
        if cfg_guard.saved_apps.len() != before {
            save_config(&cfg_guard)?;
        }
        cfg_guard.saved_apps.clone()
    };
    emit_state(&app, &state);
    Ok(apps)
}

#[tauri::command]
fn reorder_saved_apps(
    app: AppHandle,
    state: State<AppState>,
    ordered_ids: Vec<String>,
) -> Result<Vec<SavedApp>, String> {
    let apps = {
        let mut cfg_guard = state.config.lock().unwrap();
        let mut by_id: HashMap<String, SavedApp> = cfg_guard
            .saved_apps
            .drain(..)
            .map(|a| (a.id.clone(), a))
            .collect();
        let mut reordered = Vec::with_capacity(by_id.len());
        for id in ordered_ids {
            if let Some(item) = by_id.remove(&id) {
                reordered.push(item);
            }
        }
        for (_id, item) in by_id {
            reordered.push(item);
        }
        cfg_guard.saved_apps = reordered;
        save_config(&cfg_guard)?;
        cfg_guard.saved_apps.clone()
    };
    emit_state(&app, &state);
    Ok(apps)
}

fn activate_or_wake_target(
    app: &AppHandle,
    state: &AppState,
    exe_path: &str,
    display_name: Option<&str>,
    launch_target: Option<&str>,
    args: &str,
) -> Result<String, String> {
    let key = exe_match_key(exe_path);
    let was_new = state.picked_exes.lock().unwrap().insert(key);

    winop_log(
        &format!(
            "activate:start exe={} running={} launch_target={}",
            exe_path,
            is_process_running_for_exe(exe_path),
            launch_target.unwrap_or("")
        ),
        0,
    );

    if let Some(hwnd) = find_window_by_exe(exe_path) {
        winop_log("activate:visible-found", hwnd);
        focus_window(hwnd);
        set_windows_taskbar_visible(&[hwnd], false);
        if was_new {
            emit_state(app, state);
        }
        return Ok("focused".to_string());
    }

    if is_process_running_for_exe(exe_path) {
        if launch_target.map(|s| !s.trim().is_empty()).unwrap_or(false) {
            launch_target_or_exe(exe_path, launch_target, args)?;
            std::thread::sleep(Duration::from_millis(180));
            if let Some(hwnd) = find_window_by_exe(exe_path) {
                focus_window(hwnd);
                set_windows_taskbar_visible(&[hwnd], false);
            } else if let Some(hwnd) = find_hidden_window_by_exe(exe_path) {
                winop_log("activate:hidden-found-with-target", hwnd);
                restore_hidden_window(hwnd);
                set_windows_taskbar_visible(&[hwnd], false);
            }
        } else {
            let hidden_hwnd = find_hidden_window_by_exe(exe_path);
            if wake_tray_icon_for_exe(exe_path, display_name, hidden_hwnd) {
                let mut shown_hwnd = None;
                for _ in 0..12 {
                    std::thread::sleep(Duration::from_millis(40));
                    if let Some(hwnd) = find_window_by_exe(exe_path) {
                        shown_hwnd = Some(hwnd);
                        break;
                    }
                }
                if let Some(hwnd) = shown_hwnd {
                    winop_log("activate:tray-woke", hwnd);
                    focus_window(hwnd);
                    set_windows_taskbar_visible(&[hwnd], false);
                } else if let Some(hwnd) = hidden_hwnd {
                    winop_log("activate:tray-woke-fallback-hidden", hwnd);
                    restore_hidden_window(hwnd);
                    set_windows_taskbar_visible(&[hwnd], false);
                }
            } else if let Some(hwnd) = hidden_hwnd {
                winop_log("activate:hidden-found", hwnd);
                restore_hidden_window(hwnd);
                set_windows_taskbar_visible(&[hwnd], false);
            } else {
                winop_log("activate:no-hidden-window->relaunch", 0);
                log_exe_windows(exe_path);
                launch_target_or_exe(exe_path, None, args)?;
            }
        }
        if was_new {
            emit_state(app, state);
        }
        return Ok("woken".to_string());
    }

    launch_target_or_exe(exe_path, launch_target, args)?;
    if was_new {
        emit_state(app, state);
    }
    Ok("launched".to_string())
}

#[tauri::command]
fn activate_or_launch(app: AppHandle, state: State<AppState>, id: String) -> Result<String, String> {
    let item = {
        let cfg_guard = state.config.lock().unwrap();
        cfg_guard
            .saved_apps
            .iter()
            .find(|a| a.id == id)
            .cloned()
            .ok_or_else(|| "未找到该启动项".to_string())?
    };
    activate_or_wake_target(
        &app,
        &state,
        &item.exe_path,
        Some(&item.name),
        item.launch_target.as_deref(),
        &item.args,
    )
}

#[tauri::command]
fn wake_or_focus_app(
    app: AppHandle,
    state: State<AppState>,
    exe_path: String,
) -> Result<String, String> {
    let key = exe_match_key(&exe_path);
    let saved = {
        let cfg_guard = state.config.lock().unwrap();
        cfg_guard
            .saved_apps
            .iter()
            .find(|a| exe_match_key(&a.exe_path) == key)
            .cloned()
    };
    let (target_exe, display_name, launch_target, args) = match saved {
        Some(item) => (item.exe_path, Some(item.name), item.launch_target, item.args),
        None => (exe_path, None, None, String::new()),
    };
    activate_or_wake_target(
        &app,
        &state,
        &target_exe,
        display_name.as_deref(),
        launch_target.as_deref(),
        &args,
    )
}

#[tauri::command]
fn focus_taskbar_window(state: State<AppState>, hwnd: isize) -> bool {
    winop_log("cmd:focus_taskbar_window", hwnd);
    let ok = focus_window(hwnd);
    let is_hidden = state
        .hidden_hwnds
        .lock()
        .map(|m| m.contains_key(&hwnd))
        .unwrap_or(false);
    if is_hidden {
        set_windows_taskbar_visible(&[hwnd], false);
    }
    ok
}

fn matches_group(item: &SavedApp, group: &Option<String>) -> bool {
    match group.as_deref().map(str::trim) {
        Some("__auto_launch__") => item.auto_launch,
        Some(g) if !g.is_empty() => item.group == g,
        _ => true,
    }
}

#[tauri::command]
fn launch_all_saved(state: State<AppState>, group: Option<String>) -> Result<usize, String> {
    let items = {
        let cfg_guard = state.config.lock().unwrap();
        cfg_guard.saved_apps.clone()
    };
    let visible_running: HashSet<String> = enum_taskbar_windows(&state.icon_cache)
        .into_iter()
        .map(|w| exe_match_key(&w.exe_path))
        .collect();
    let target_keys: HashSet<String> = items
        .iter()
        .filter(|item| item.auto_launch && matches_group(item, &group))
        .map(|item| exe_match_key(&item.exe_path))
        .collect();
    let proc_running = find_running_process_match_keys(&target_keys);

    let mut count = 0usize;
    let mut errors = Vec::new();
    for item in items {
        if !item.auto_launch || !matches_group(&item, &group) {
            continue;
        }
        let key = exe_match_key(&item.exe_path);
        if visible_running.contains(&key) || proc_running.contains(&key) {
            continue;
        }
        match launch_target_or_exe(&item.exe_path, item.launch_target.as_deref(), &item.args) {
            Ok(()) => count += 1,
            Err(e) => errors.push(format!("{}: {e}", item.name)),
        }
    }

    if count == 0 && !errors.is_empty() {
        return Err(errors.join("; "));
    }
    Ok(count)
}

#[tauri::command]
fn set_autostart(enabled: bool) -> Result<bool, String> {
    set_autostart_enabled(enabled)?;
    Ok(is_autostart_enabled())
}

#[tauri::command]
fn toggle_window_topmost(hwnd: isize) -> bool {
    win32_toggle_topmost(hwnd)
}

#[tauri::command]
fn minimize_target_window(hwnd: isize) -> bool {
    minimize_window(hwnd)
}

#[tauri::command]
fn toggle_taskbar_window(app: AppHandle, hwnd: isize) -> String {
    winop_log("cmd:toggle_taskbar_window", hwnd);
    let main_hwnd = app
        .get_webview_window("main")
        .and_then(|w| w.hwnd().ok())
        .map(|h| h.0 as isize)
        .unwrap_or(0);
    let flyout_hwnd = app
        .get_webview_window("flyout")
        .and_then(|w| w.hwnd().ok())
        .map(|h| h.0 as isize)
        .unwrap_or(0);
    toggle_window_focus_or_minimize(hwnd, main_hwnd, flyout_hwnd).to_string()
}

#[tauri::command]
fn close_target_window(hwnd: isize) -> bool {
    close_window(hwnd)
}

#[tauri::command]
fn capture_window_layout(
    app: AppHandle,
    state: State<AppState>,
    group: Option<String>,
) -> Result<usize, String> {
    let captured = {
        let mut cfg_guard = state.config.lock().unwrap();
        let mut count = 0usize;
        for item in &mut cfg_guard.saved_apps {
            if !matches_group(item, &group) {
                continue;
            }
            if let Some(hwnd) = find_window_by_exe(&item.exe_path) {
                if let Some(rect) = capture_window_rect(hwnd) {
                    item.saved_rect = Some(rect);
                    count += 1;
                }
            }
        }
        if count > 0 {
            save_config(&cfg_guard)?;
        }
        count
    };
    if captured > 0 {
        emit_state(&app, &state);
    }
    Ok(captured)
}

#[tauri::command]
fn restore_window_layout(state: State<AppState>, group: Option<String>) -> Result<usize, String> {
    let items = {
        let cfg_guard = state.config.lock().unwrap();
        cfg_guard.saved_apps.clone()
    };
    let mut restored = 0usize;
    for item in items {
        if !matches_group(&item, &group) {
            continue;
        }
        let Some(rect) = item.saved_rect else {
            continue;
        };
        if let Some(hwnd) = find_window_by_exe(&item.exe_path) {
            if restore_window_rect(hwnd, &rect) {
                restored += 1;
            }
        }
    }
    Ok(restored)
}

#[tauri::command]
fn set_active_tab(app: AppHandle, state: State<AppState>, tab: String) -> Result<AppConfig, String> {
    let valid = match tab.as_str() {
        "windows" | "clipboard" | "actions" | "tools" | "notes" | "pet" | "live2d" => tab,
        _ => "windows".to_string(),
    };
    let cfg = {
        let mut cfg_guard = state.config.lock().unwrap();
        cfg_guard.active_tab = valid;
        save_config(&cfg_guard)?;
        cfg_guard.clone()
    };
    emit_state(&app, &state);
    Ok(cfg)
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct PetStatePayload {
    detached: bool,
    pet_id: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct PetLoadPayload {
    pet_id: String,
    pet_name: String,
    pet_url: String,
}

fn close_pet_window_internal(app: &AppHandle, state: &AppState) {
    *state.pet_detached.lock().unwrap() = false;
    let pet_id = state.pet_id.lock().unwrap().clone();
    if let Some(pet_win) = app.get_webview_window("pet") {
        let _ = pet_win.hide();
    }
    let _ = app.emit_to("pet", "pet-unload", ());
    let _ = app.emit_to(
        "main",
        "pet-state-changed",
        PetStatePayload {
            detached: false,
            pet_id,
        },
    );
}

#[tauri::command]
fn get_pet_state(state: State<AppState>) -> PetStatePayload {
    PetStatePayload {
        detached: *state.pet_detached.lock().unwrap(),
        pet_id: state.pet_id.lock().unwrap().clone(),
    }
}

#[tauri::command]
fn open_pet_window(
    app: AppHandle,
    state: State<AppState>,
    pet_id: String,
    pet_name: String,
    pet_url: String,
) -> Result<(), String> {
    let Some(pet_win) = app.get_webview_window("pet") else {
        return Err("未找到桌面宠物窗口".to_string());
    };

    {
        *state.pet_detached.lock().unwrap() = true;
        *state.pet_id.lock().unwrap() = pet_id.clone();
    }

    let need_position = !*state.pet_positioned.lock().unwrap();
    if need_position {
        let (target_x, target_y) = if let Some(main_win) = app.get_webview_window("main") {
            let main_pos = main_win.outer_position().ok();
            let main_size = main_win.outer_size().ok();
            let pet_size = pet_win.outer_size().ok();
            let pw = pet_size.map(|s| s.width as i32).unwrap_or(320);
            let ph = pet_size.map(|s| s.height as i32).unwrap_or(340);
            if let (Some(mp), Some(ms)) = (main_pos, main_size) {
                let mon = get_monitor_work_area_for_point(
                    mp.x + (ms.width as i32) / 2,
                    mp.y + (ms.height as i32) / 2,
                );
                let margin = (18.0 * mon.scale.max(0.5)).round() as i32;
                let left_candidate = mp.x - pw - margin;
                let x = if left_candidate >= mon.left + margin {
                    left_candidate
                } else {
                    (mon.right - pw - margin).max(mon.left + margin)
                };
                let y = (mon.bottom - ph - margin).max(mon.top + margin);
                (x, y)
            } else {
                (160, 160)
            }
        } else {
            (160, 160)
        };
        let _ = pet_win.set_position(tauri::Position::Physical(tauri::PhysicalPosition::new(
            target_x, target_y,
        )));
        *state.pet_positioned.lock().unwrap() = true;
    }

    let _ = pet_win.show();
    let _ = pet_win.set_focus();
    if let Ok(hwnd) = pet_win.hwnd() {
        let dark = state.config.lock().unwrap().theme != "light";
        set_window_liquid_glass(hwnd.0 as isize, false, dark);
    }

    let _ = app.emit_to(
        "pet",
        "pet-load",
        PetLoadPayload {
            pet_id: pet_id.clone(),
            pet_name,
            pet_url,
        },
    );
    let _ = app.emit_to(
        "main",
        "pet-state-changed",
        PetStatePayload {
            detached: true,
            pet_id,
        },
    );
    Ok(())
}

#[tauri::command]
fn close_pet_window(app: AppHandle, state: State<AppState>) {
    close_pet_window_internal(&app, &state);
}

#[tauri::command]
fn resize_pet_window(app: AppHandle, width: f64, height: f64) -> Result<(), String> {
    let Some(pet_win) = app.get_webview_window("pet") else {
        return Err("未找到桌面宠物窗口".to_string());
    };
    pet_win
        .set_size(tauri::Size::Logical(tauri::LogicalSize::new(
            width.clamp(220.0, 680.0),
            height.clamp(220.0, 720.0),
        )))
        .map_err(|e| format!("调整桌宠尺寸失败: {e}"))?;
    Ok(())
}

#[tauri::command]
fn set_pet_roam(app: AppHandle, state: State<AppState>, enabled: bool) -> bool {
    state.pet_roam.store(enabled, Ordering::Relaxed);
    {
        let mut phys = state.pet_physics.lock().unwrap();
        phys.roam_target = None;
        phys.roam_wait_until = None;
    }
    let _ = app.emit_to("pet", "pet-roam-changed", enabled);
    enabled
}

#[tauri::command]
fn get_pet_roam(state: State<AppState>) -> bool {
    state.pet_roam.load(Ordering::Relaxed)
}

#[tauri::command]
fn begin_pet_drag(app: AppHandle, state: State<AppState>) {
    if let Some(pet_win) = app.get_webview_window("pet") {
        if let Ok(pos) = pet_win.outer_position() {
            let (cx, cy) = get_cursor_pos();
            *state.pet_drag.lock().unwrap() = Some(PetDragSession {
                offset_x: cx - pos.x,
                offset_y: cy - pos.y,
                last_cx: cx,
                last_cy: cy,
                last_time: std::time::Instant::now(),
                vx: 0.0,
                vy: 0.0,
            });
            let mut phys = state.pet_physics.lock().unwrap();
            phys.flinging = false;
            phys.vx = 0.0;
            phys.vy = 0.0;
            phys.pos_x = pos.x as f64;
            phys.pos_y = pos.y as f64;
            phys.roam_target = None;
        }
    }
}

#[tauri::command]
fn drag_pet_to_cursor(app: AppHandle, state: State<AppState>) {
    let (nx, ny) = {
        let mut guard = state.pet_drag.lock().unwrap();
        let Some(sess) = guard.as_mut() else {
            return;
        };
        let (cx, cy) = get_cursor_pos();
        let now = std::time::Instant::now();
        let dt = now.duration_since(sess.last_time).as_secs_f64().clamp(0.004, 0.2);
        let inst_vx = (cx - sess.last_cx) as f64 / dt;
        let inst_vy = (cy - sess.last_cy) as f64 / dt;
        sess.vx = sess.vx * 0.45 + inst_vx * 0.55;
        sess.vy = sess.vy * 0.45 + inst_vy * 0.55;
        sess.last_cx = cx;
        sess.last_cy = cy;
        sess.last_time = now;
        (cx - sess.offset_x, cy - sess.offset_y)
    };
    if let Some(pet_win) = app.get_webview_window("pet") {
        let _ = pet_win.set_position(tauri::Position::Physical(tauri::PhysicalPosition::new(
            nx, ny,
        )));
    }
    let mut phys = state.pet_physics.lock().unwrap();
    phys.pos_x = nx as f64;
    phys.pos_y = ny as f64;
}

#[tauri::command]
fn end_pet_drag(app: AppHandle, state: State<AppState>) {
    let released = state.pet_drag.lock().unwrap().take();
    if let Some(sess) = released {
        let stale = sess.last_time.elapsed().as_millis() > 140;
        let speed = (sess.vx * sess.vx + sess.vy * sess.vy).sqrt();
        if !stale && speed > 160.0 {
            let mut phys = state.pet_physics.lock().unwrap();
            if let Some(pet_win) = app.get_webview_window("pet") {
                if let Ok(pos) = pet_win.outer_position() {
                    phys.pos_x = pos.x as f64;
                    phys.pos_y = pos.y as f64;
                }
            }
            phys.vx = sess.vx.clamp(-2400.0, 2400.0);
            phys.vy = sess.vy.clamp(-2400.0, 2400.0);
            phys.flinging = true;
            phys.roam_target = None;
        }
    }
}

fn inject_pure_pet_stage_shim(raw_html: &str, url: &str) -> String {
    let patched_html = raw_html
        .replace(
            "antialias:!0,alpha:!1,powerPreference:",
            "antialias:!0,alpha:!0,premultipliedAlpha:!0,powerPreference:",
        )
        .replace(
            "this.renderer.setClearColor(16052714)",
            "this.renderer.setClearColor(0,0)",
        )
        .replace(
            "o.rotation.x=-Math.PI/2,this.scene.add(o);",
            "o.visible=!1,o.rotation.x=-Math.PI/2,this.scene.add(o);",
        )
        .replace(
            "o.renderOrder=-5,r.add(o);",
            "o.visible=!1,o.renderOrder=-5,r.add(o);",
        );
    let raw_html = patched_html.as_str();
    let safe_base = url
        .replace('&', "&amp;")
        .replace('"', "&quot;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let shim = format!(
        r#"<base href="{safe_base}" />
<style id="infinex-pure-pet-style">
  html, body {{
    margin: 0 !important;
    padding: 0 !important;
    width: 100vw !important;
    height: 100vh !important;
    overflow: hidden !important;
    background: transparent !important;
  }}
  body > * {{
    opacity: 0;
  }}
  html.infinex-pet-ready body > * {{
    opacity: 1;
  }}
  .infinex-pet-hidden {{
    display: none !important;
    visibility: hidden !important;
    pointer-events: none !important;
  }}
  .infinex-pet-ancestor {{
    position: fixed !important;
    inset: 0 !important;
    width: 100vw !important;
    height: 100vh !important;
    max-width: none !important;
    max-height: none !important;
    min-height: 0 !important;
    margin: 0 !important;
    padding: 0 !important;
    border: none !important;
    border-radius: 0 !important;
    box-shadow: none !important;
    background: transparent !important;
    overflow: hidden !important;
  }}
  canvas[data-infinex-gl="1"] {{
    position: fixed !important;
    inset: 0 !important;
    width: 100vw !important;
    height: 100vh !important;
    display: block !important;
    background: transparent !important;
    border: none !important;
    box-shadow: none !important;
    touch-action: none !important;
    pointer-events: auto !important;
    z-index: 10 !important;
  }}
</style>
<script id="infinex-pure-pet-hook">
(() => {{
  let primaryCanvas = null;
  let isolated = false;
  const origGetContext = HTMLCanvasElement.prototype.getContext;
  HTMLCanvasElement.prototype.getContext = function(type, attrs) {{
    const isGl = type === "webgl" || type === "webgl2" || type === "experimental-webgl";
    const nextAttrs = isGl ? Object.assign({{}}, attrs || {{}}, {{ alpha: true, premultipliedAlpha: true }}) : attrs;
    const ctx = origGetContext.call(this, type, nextAttrs);
    if (isGl && ctx) {{
      this.dataset.infinexGl = "1";
      if (!primaryCanvas) {{
        primaryCanvas = this;
        scheduleIsolate();
      }}
      const origClearColor = ctx.clearColor.bind(ctx);
      ctx.clearColor = function(r, g, b, a) {{
        try {{
          if (ctx.getParameter(ctx.FRAMEBUFFER_BINDING) === null) {{
            return origClearColor(0, 0, 0, 0);
          }}
        }} catch (_) {{}}
        return origClearColor(r, g, b, a);
      }};
    }}
    return ctx;
  }};

  function isolateStage(canvas) {{
    if (!canvas || !document.body || !document.body.contains(canvas)) return false;
    const keep = new Set();
    let cur = canvas;
    while (cur && cur !== document.documentElement) {{
      keep.add(cur);
      if (cur !== canvas && cur !== document.body) {{
        cur.classList.add("infinex-pet-ancestor");
      }}
      cur = cur.parentElement;
    }}
    const walk = (parent) => {{
      if (!parent || !parent.children) return;
      for (const child of Array.from(parent.children)) {{
        if (!keep.has(child)) {{
          child.classList.add("infinex-pet-hidden");
        }} else if (child !== canvas) {{
          walk(child);
        }}
      }}
    }};
    walk(document.body);
    document.querySelectorAll("canvas").forEach((c) => {{
      if (c !== canvas && c.dataset.infinexGl !== "1") {{
        c.classList.add("infinex-pet-hidden");
      }}
    }});
    document.documentElement.classList.add("infinex-pet-ready");
    if (!isolated) {{
      isolated = true;
      const fireResize = () => window.dispatchEvent(new Event("resize"));
      requestAnimationFrame(fireResize);
      setTimeout(fireResize, 120);
      setTimeout(fireResize, 420);
    }}
    return true;
  }}

  function tryIsolate() {{
    const target = primaryCanvas || document.querySelector('canvas[data-infinex-gl="1"]');
    if (target) isolateStage(target);
  }}

  function scheduleIsolate() {{
    requestAnimationFrame(tryIsolate);
    setTimeout(tryIsolate, 80);
    setTimeout(tryIsolate, 280);
  }}

  window.addEventListener("DOMContentLoaded", () => {{
    scheduleIsolate();
    const obs = new MutationObserver(() => {{
      tryIsolate();
    }});
    if (document.body) {{
      obs.observe(document.body, {{ childList: true, subtree: true }});
      setTimeout(() => obs.disconnect(), 8000);
    }}
  }});

  // 桌面悬浮窗交互桥接：可靠悬停显隐顶部胶囊 + 左键拖拽抛掷桌宠 / 右键旋转揉捏 3D 模型
  if (window.parent && window.parent !== window) {{
    let isDetached = false;
    try {{
      isDetached = Boolean(window.parent.document && window.parent.document.getElementById("pet-shell"));
    }} catch (_) {{}}

    let hoverSent = false;
    const notifyHover = (active) => {{
      if (hoverSent === active) return;
      hoverSent = active;
      try {{
        window.parent.postMessage({{ type: "infinex-pet-hover", active }}, "*");
      }} catch (_) {{}}
    }};
    window.addEventListener("pointermove", () => notifyHover(true), {{ passive: true }});
    window.addEventListener("pointerenter", () => notifyHover(true), {{ passive: true }});
    document.addEventListener("mouseleave", () => notifyHover(false), {{ passive: true }});
    window.addEventListener("blur", () => notifyHover(false), {{ passive: true }});
    window.addEventListener("contextmenu", (e) => e.preventDefault());

    if (isDetached) {{
      let lPending = false;
      let lDragging = false;
      let lStartX = 0;
      let lStartY = 0;
      let lTarget = null;
      let lPointerId = 0;

      let rInteracting = false;
      let rTarget = null;

      const relayAsLeft = (type, srcEvent, targetEl) => {{
        const el = targetEl || primaryCanvas || document.querySelector('canvas[data-infinex-gl="1"]');
        if (!el) return;
        const buttons = type === "pointerup" || type === "pointercancel" ? 0 : 1;
        const ev = new PointerEvent(type, {{
          bubbles: true,
          cancelable: true,
          composed: true,
          pointerId: srcEvent.pointerId || 1,
          pointerType: srcEvent.pointerType || "mouse",
          isPrimary: true,
          clientX: srcEvent.clientX,
          clientY: srcEvent.clientY,
          screenX: srcEvent.screenX,
          screenY: srcEvent.screenY,
          button: 0,
          buttons,
          ctrlKey: srcEvent.ctrlKey,
          shiftKey: srcEvent.shiftKey,
          altKey: srcEvent.altKey,
          metaKey: srcEvent.metaKey,
        }});
        el.dispatchEvent(ev);
      }};

      window.addEventListener("pointerdown", (e) => {{
        if (!e.isTrusted) return;
        if (e.button === 0 && !e.altKey) {{
          // 左键：轻点可戳宠物，拖动超过 4px 立即转为拖拽/抛掷整个桌宠窗口
          lPending = true;
          lDragging = false;
          lStartX = e.screenX;
          lStartY = e.screenY;
          lTarget = e.target;
          lPointerId = e.pointerId;
          try {{
            window.parent.postMessage({{ type: "infinex-pet-rdrag-start" }}, "*");
          }} catch (_) {{}}
        }} else if (e.button === 2) {{
          // 右键：映射为 3D 模型内部交互（旋转视角 / 揉捏软体）
          e.preventDefault();
          e.stopPropagation();
          rInteracting = true;
          rTarget = e.target || primaryCanvas;
          try {{ rTarget?.setPointerCapture?.(e.pointerId); }} catch (_) {{}}
          relayAsLeft("pointerdown", e, rTarget);
        }} else if (e.button === 1) {{
          e.preventDefault();
          e.stopPropagation();
          lPending = false;
          lDragging = true;
          try {{ e.target?.setPointerCapture?.(e.pointerId); }} catch (_) {{}}
          try {{
            window.parent.postMessage({{ type: "infinex-pet-rdrag-start" }}, "*");
          }} catch (_) {{}}
        }}
      }}, true);

      window.addEventListener("pointermove", (e) => {{
        if (!e.isTrusted) return;
        if (rInteracting) {{
          e.preventDefault();
          e.stopPropagation();
          relayAsLeft("pointermove", e, rTarget);
          return;
        }}
        if (lPending && !lDragging) {{
          const dist = Math.hypot(e.screenX - lStartX, e.screenY - lStartY);
          if (dist > 4) {{
            lDragging = true;
            lPending = false;
            try {{ lTarget?.setPointerCapture?.(lPointerId); }} catch (_) {{}}
            // 取消 3D 画布内的按下状态，避免拖动窗口时同时转视角
            relayAsLeft("pointercancel", e, lTarget);
          }}
        }}
        if (lDragging) {{
          e.preventDefault();
          e.stopPropagation();
          try {{
            window.parent.postMessage({{ type: "infinex-pet-rdrag-move" }}, "*");
          }} catch (_) {{}}
        }}
      }}, true);

      const stopAll = (e) => {{
        if (e && !e.isTrusted) return;
        if (rInteracting) {{
          rInteracting = false;
          if (e) {{
            e.preventDefault();
            e.stopPropagation();
            relayAsLeft(e.type === "pointercancel" ? "pointercancel" : "pointerup", e, rTarget);
          }}
          rTarget = null;
        }}
        if (lPending || lDragging) {{
          const wasDragging = lDragging;
          lPending = false;
          lDragging = false;
          lTarget = null;
          if (wasDragging && e) {{
            e.preventDefault();
            e.stopPropagation();
          }}
          try {{
            window.parent.postMessage({{ type: "infinex-pet-rdrag-end" }}, "*");
          }} catch (_) {{}}
        }}
      }};
      window.addEventListener("pointerup", stopAll, true);
      window.addEventListener("pointercancel", stopAll, true);
      window.addEventListener("blur", () => stopAll(null));
    }}
  }}
}})();
</script>"#
    );

    let lower = raw_html.to_ascii_lowercase();
    if let Some(pos) = lower.find("<head") {
        if let Some(close_rel) = raw_html[pos..].find('>') {
            let insert_at = pos + close_rel + 1;
            let mut out = String::with_capacity(raw_html.len() + shim.len() + 2);
            out.push_str(&raw_html[..insert_at]);
            out.push('\n');
            out.push_str(&shim);
            out.push_str(&raw_html[insert_at..]);
            return out;
        }
    }
    format!("{shim}\n{raw_html}")
}

#[tauri::command]
async fn fetch_clean_pet_html(
    state: State<'_, AppState>,
    url: String,
) -> Result<String, String> {
    let trimmed = url.trim().to_string();
    if !trimmed.starts_with("https://cute.finiyang.com/") {
        return Err("仅允许加载受信任的萌物源地址".to_string());
    }
    if let Some(cached) = state.pet_html_cache.lock().unwrap().get(&trimmed).cloned() {
        return Ok(cached);
    }

    let fetch_url = trimmed.clone();
    let raw_html = tauri::async_runtime::spawn_blocking(move || -> Result<String, String> {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let output = std::process::Command::new("curl.exe")
            .args(["-sSL", "--fail", "--max-time", "20", &fetch_url])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| format!("启动 curl 获取萌物页面失败: {e}"))?;
        if !output.status.success() {
            let err_msg = String::from_utf8_lossy(&output.stderr);
            return Err(format!("获取萌物页面失败: {}", err_msg.trim()));
        }
        String::from_utf8(output.stdout).map_err(|e| format!("萌物页面编码无效: {e}"))
    })
    .await
    .map_err(|e| format!("萌物加载任务失败: {e}"))??;

    let cleaned = inject_pure_pet_stage_shim(&raw_html, &trimmed);
    state
        .pet_html_cache
        .lock()
        .unwrap()
        .insert(trimmed, cleaned.clone());
    Ok(cleaned)
}

#[tauri::command]
fn save_quick_note(app: AppHandle, state: State<AppState>, note: String) -> Result<AppConfig, String> {
    let cfg = {
        let mut cfg_guard = state.config.lock().unwrap();
        cfg_guard.quick_note = note;
        save_config(&cfg_guard)?;
        cfg_guard.clone()
    };
    emit_state(&app, &state);
    Ok(cfg)
}

#[tauri::command]
fn add_todo(app: AppHandle, state: State<AppState>, text: String) -> Result<AppConfig, String> {
    let trimmed = text.trim().to_string();
    if trimmed.is_empty() {
        return Err("待办内容不能为空".to_string());
    }
    let created_at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let cfg = {
        let mut cfg_guard = state.config.lock().unwrap();
        cfg_guard.todos.insert(
            0,
            TodoItem {
                id: generate_id(),
                text: trimmed,
                done: false,
                created_at,
            },
        );
        save_config(&cfg_guard)?;
        cfg_guard.clone()
    };
    emit_state(&app, &state);
    Ok(cfg)
}

#[tauri::command]
fn toggle_todo(app: AppHandle, state: State<AppState>, id: String) -> Result<AppConfig, String> {
    let cfg = {
        let mut cfg_guard = state.config.lock().unwrap();
        if let Some(item) = cfg_guard.todos.iter_mut().find(|t| t.id == id) {
            item.done = !item.done;
        }
        save_config(&cfg_guard)?;
        cfg_guard.clone()
    };
    emit_state(&app, &state);
    Ok(cfg)
}

#[tauri::command]
fn remove_todo(app: AppHandle, state: State<AppState>, id: String) -> Result<AppConfig, String> {
    let cfg = {
        let mut cfg_guard = state.config.lock().unwrap();
        cfg_guard.todos.retain(|t| t.id != id);
        save_config(&cfg_guard)?;
        cfg_guard.clone()
    };
    emit_state(&app, &state);
    Ok(cfg)
}

#[tauri::command]
fn clear_completed_todos(app: AppHandle, state: State<AppState>) -> Result<AppConfig, String> {
    let cfg = {
        let mut cfg_guard = state.config.lock().unwrap();
        cfg_guard.todos.retain(|t| !t.done);
        save_config(&cfg_guard)?;
        cfg_guard.clone()
    };
    emit_state(&app, &state);
    Ok(cfg)
}

// =========================================================================
// Live2D 角色管理与自定义拓展（支持 nb3-live2d-studio 拆件目录）
// =========================================================================

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Live2DModelSummary {
    id: String,
    name: String,
    parts_count: usize,
    source: String,
    dir: String,
    default_zoom: Option<f64>,
    default_pan_y: Option<f64>,
    dialogues: Option<serde_json::Value>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Live2DUploadedPart {
    file_name: String,
    base64: String,
}

fn live2d_models_root() -> PathBuf {
    let base = config_file_path()
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("live2d_models")
}

fn sanitize_live2d_id(raw: &str) -> String {
    let mut out = String::new();
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
            out.push(ch.to_ascii_lowercase());
        } else if ch.is_whitespace() {
            out.push('-');
        }
    }
    let trimmed = out.trim_matches(|c| c == '-' || c == '_');
    if trimmed.is_empty() {
        format!("char-{}", generate_id())
    } else {
        trimmed.chars().take(40).collect()
    }
}

fn validate_live2d_id(id: &str) -> Result<(), String> {
    if id.is_empty()
        || id.contains("..")
        || id.contains('/')
        || id.contains('\\')
        || id.contains(':')
    {
        return Err("无效的角色 ID".to_string());
    }
    Ok(())
}

fn resolve_part_file_path(model_dir: &Path, src: &str) -> Option<PathBuf> {
    let cleaned = src
        .trim()
        .trim_start_matches("./")
        .trim_start_matches("model/")
        .replace('\\', "/");
    if cleaned.contains("..") {
        return None;
    }
    let direct = model_dir.join(&cleaned);
    if direct.is_file() {
        return Some(direct);
    }
    if let Some(fname) = Path::new(&cleaned).file_name() {
        let under_parts = model_dir.join("parts").join(fname);
        if under_parts.is_file() {
            return Some(under_parts);
        }
        let under_root = model_dir.join(fname);
        if under_root.is_file() {
            return Some(under_root);
        }
    }
    None
}

fn summarize_live2d_dir(id: &str, dir: &Path) -> Option<Live2DModelSummary> {
    let rig_path = dir.join("rig.json");
    let raw = std::fs::read_to_string(&rig_path).ok()?;
    let val: serde_json::Value = serde_json::from_str(&raw).ok()?;
    let parts = val.get("parts")?.as_array()?;
    if parts.is_empty() {
        return None;
    }

    // 可选读取 character.json（定义显示名、默认缩放/偏移、专属点击台词等）
    let char_meta: Option<serde_json::Value> = std::fs::read_to_string(dir.join("character.json"))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok());

    let name = char_meta
        .as_ref()
        .and_then(|m| m.get("name"))
        .and_then(|v| v.as_str())
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .or_else(|| {
            val.get("modelName")
                .and_then(|v| v.as_str())
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
        })
        .unwrap_or(id)
        .to_string();

    let default_zoom = char_meta
        .as_ref()
        .and_then(|m| m.get("defaultZoom"))
        .and_then(|v| v.as_f64());
    let default_pan_y = char_meta
        .as_ref()
        .and_then(|m| m.get("defaultPanY"))
        .and_then(|v| v.as_f64());
    let dialogues = char_meta
        .as_ref()
        .and_then(|m| m.get("dialogues"))
        .cloned();

    Some(Live2DModelSummary {
        id: id.to_string(),
        name,
        parts_count: parts.len(),
        source: "custom".to_string(),
        dir: dir.to_string_lossy().to_string(),
        default_zoom,
        default_pan_y,
        dialogues,
    })
}

#[tauri::command]
fn list_live2d_models() -> Result<Vec<Live2DModelSummary>, String> {
    let root = live2d_models_root();
    if !root.exists() {
        let _ = std::fs::create_dir_all(&root);
        return Ok(Vec::new());
    }
    let mut list = Vec::new();
    let entries = std::fs::read_dir(&root).map_err(|e| format!("读取角色目录失败: {e}"))?;
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(id) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        if let Some(summary) = summarize_live2d_dir(id, &path) {
            list.push(summary);
        }
    }
    list.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    Ok(list)
}

#[tauri::command]
fn load_live2d_model(id: String) -> Result<serde_json::Value, String> {
    use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};

    validate_live2d_id(&id)?;
    let dir = live2d_models_root().join(&id);
    let rig_path = dir.join("rig.json");
    if !rig_path.is_file() {
        return Err(format!("找不到角色配置: {}", rig_path.display()));
    }
    let raw = std::fs::read_to_string(&rig_path).map_err(|e| format!("读取 rig.json 失败: {e}"))?;
    let mut manifest: serde_json::Value =
        serde_json::from_str(&raw).map_err(|e| format!("解析 rig.json 失败: {e}"))?;

    let Some(parts) = manifest.get_mut("parts").and_then(|v| v.as_array_mut()) else {
        return Err("rig.json 缺少 parts 数组".to_string());
    };

    for part in parts.iter_mut() {
        let src = part
            .get("src")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        if src.starts_with("data:") || src.starts_with("http://") || src.starts_with("https://") {
            continue;
        }
        if let Some(file_path) = resolve_part_file_path(&dir, &src) {
            let bytes = std::fs::read(&file_path)
                .map_err(|e| format!("读取部件图失败 ({}): {e}", file_path.display()))?;
            let mime = match file_path
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("png")
                .to_ascii_lowercase()
                .as_str()
            {
                "webp" => "image/webp",
                "jpg" | "jpeg" => "image/jpeg",
                _ => "image/png",
            };
            let data_url = format!("data:{mime};base64,{}", BASE64.encode(&bytes));
            if let Some(obj) = part.as_object_mut() {
                obj.insert("src".to_string(), serde_json::Value::String(data_url));
            }
        }
    }

    Ok(manifest)
}

#[tauri::command]
fn import_live2d_model_from_dir(
    dir_path: String,
    display_name: Option<String>,
) -> Result<Live2DModelSummary, String> {
    let raw_input = PathBuf::from(dir_path.trim().trim_matches('"'));
    if !raw_input.exists() {
        return Err("指定的目录不存在".to_string());
    }

    // 自动探测 rig.json 位置（支持直接给 model 目录，也支持给整个 live2d-studio 项目目录）
    let candidates = [
        raw_input.clone(),
        raw_input.join("model"),
        raw_input.join("public").join("model"),
        raw_input.join("dist").join("model"),
    ];
    let Some(src_dir) = candidates
        .into_iter()
        .find(|p| p.join("rig.json").is_file())
    else {
        return Err("未在目录或其 public/model 中找到 rig.json".to_string());
    };

    let rig_raw = std::fs::read_to_string(src_dir.join("rig.json"))
        .map_err(|e| format!("读取 rig.json 失败: {e}"))?;
    let mut manifest: serde_json::Value =
        serde_json::from_str(&rig_raw).map_err(|e| format!("rig.json 格式无效: {e}"))?;

    let default_name = display_name
        .as_deref()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .or_else(|| {
            manifest
                .get("modelName")
                .and_then(|v| v.as_str())
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        })
        .or_else(|| {
            raw_input
                .file_name()
                .and_then(|s| s.to_str())
                .map(|s| s.to_string())
        })
        .unwrap_or_else(|| "自定义角色".to_string());

    if let Some(obj) = manifest.as_object_mut() {
        obj.insert(
            "modelName".to_string(),
            serde_json::Value::String(default_name.clone()),
        );
    }

    let root = live2d_models_root();
    std::fs::create_dir_all(&root).map_err(|e| format!("创建角色库目录失败: {e}"))?;

    let base_id = sanitize_live2d_id(&default_name);
    let mut final_id = base_id.clone();
    let mut idx = 2usize;
    while root.join(&final_id).exists() {
        final_id = format!("{base_id}-{idx}");
        idx += 1;
    }
    let dst_dir = root.join(&final_id);
    let dst_parts = dst_dir.join("parts");
    std::fs::create_dir_all(&dst_parts).map_err(|e| format!("创建目标部件目录失败: {e}"))?;

    let mut copied = 0usize;
    if let Some(parts) = manifest.get_mut("parts").and_then(|v| v.as_array_mut()) {
        for part in parts.iter_mut() {
            let src = part
                .get("src")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if let Some(found) = resolve_part_file_path(&src_dir, &src) {
                if let Some(fname) = found.file_name().and_then(|s| s.to_str()) {
                    let target = dst_parts.join(fname);
                    std::fs::copy(&found, &target)
                        .map_err(|e| format!("复制部件图 {fname} 失败: {e}"))?;
                    if let Some(obj) = part.as_object_mut() {
                        obj.insert(
                            "src".to_string(),
                            serde_json::Value::String(format!("./parts/{fname}")),
                        );
                    }
                    copied += 1;
                }
            }
        }
    }
    if copied == 0 {
        let _ = std::fs::remove_dir_all(&dst_dir);
        return Err("未能找到任何有效的拆件图片（parts/*.png）".to_string());
    }

    let formatted = serde_json::to_string_pretty(&manifest)
        .map_err(|e| format!("序列化 rig.json 失败: {e}"))?;
    std::fs::write(dst_dir.join("rig.json"), formatted)
        .map_err(|e| format!("写入 rig.json 失败: {e}"))?;

    summarize_live2d_dir(&final_id, &dst_dir)
        .ok_or_else(|| "导入完成但校验 rig.json 失败".to_string())
}

#[tauri::command]
fn import_live2d_model_files(
    name: String,
    rig_json: String,
    part_files: Vec<Live2DUploadedPart>,
) -> Result<Live2DModelSummary, String> {
    use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};

    let mut manifest: serde_json::Value =
        serde_json::from_str(&rig_json).map_err(|e| format!("rig.json 格式无效: {e}"))?;
    let clean_name = name.trim();
    let final_name = if !clean_name.is_empty() {
        clean_name.to_string()
    } else {
        manifest
            .get("modelName")
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "自定义角色".to_string())
    };
    if let Some(obj) = manifest.as_object_mut() {
        obj.insert(
            "modelName".to_string(),
            serde_json::Value::String(final_name.clone()),
        );
    }

    let root = live2d_models_root();
    std::fs::create_dir_all(&root).map_err(|e| format!("创建角色库目录失败: {e}"))?;

    let base_id = sanitize_live2d_id(&final_name);
    let mut final_id = base_id.clone();
    let mut idx = 2usize;
    while root.join(&final_id).exists() {
        final_id = format!("{base_id}-{idx}");
        idx += 1;
    }
    let dst_dir = root.join(&final_id);
    let dst_parts = dst_dir.join("parts");
    std::fs::create_dir_all(&dst_parts).map_err(|e| format!("创建部件目录失败: {e}"))?;

    let mut saved = 0usize;
    for item in part_files {
        let Some(fname) = Path::new(&item.file_name).file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        if fname.contains("..") {
            continue;
        }
        let raw_b64 = item
            .base64
            .split_once("base64,")
            .map(|(_, r)| r)
            .unwrap_or(item.base64.as_str())
            .trim();
        if let Ok(bytes) = BASE64.decode(raw_b64) {
            std::fs::write(dst_parts.join(fname), bytes)
                .map_err(|e| format!("写入 {fname} 失败: {e}"))?;
            saved += 1;
        }
    }
    if saved == 0 {
        let _ = std::fs::remove_dir_all(&dst_dir);
        return Err("没有有效的 PNG 部件文件".to_string());
    }

    if let Some(parts) = manifest.get_mut("parts").and_then(|v| v.as_array_mut()) {
        for part in parts.iter_mut() {
            if let Some(src) = part.get("src").and_then(|v| v.as_str()).map(|s| s.to_string()) {
                if let Some(fname) = Path::new(&src).file_name().and_then(|s| s.to_str()) {
                    if let Some(obj) = part.as_object_mut() {
                        obj.insert(
                            "src".to_string(),
                            serde_json::Value::String(format!("./parts/{fname}")),
                        );
                    }
                }
            }
        }
    }

    let formatted = serde_json::to_string_pretty(&manifest)
        .map_err(|e| format!("序列化 rig.json 失败: {e}"))?;
    std::fs::write(dst_dir.join("rig.json"), formatted)
        .map_err(|e| format!("写入 rig.json 失败: {e}"))?;

    summarize_live2d_dir(&final_id, &dst_dir)
        .ok_or_else(|| "导入完成但校验 rig.json 失败".to_string())
}

#[tauri::command]
fn delete_live2d_model(id: String) -> Result<(), String> {
    validate_live2d_id(&id)?;
    let dir = live2d_models_root().join(&id);
    if dir.is_dir() {
        std::fs::remove_dir_all(&dir).map_err(|e| format!("删除角色目录失败: {e}"))?;
    }
    Ok(())
}

#[tauri::command]
fn open_live2d_models_dir() -> Result<String, String> {
    let root = live2d_models_root();
    std::fs::create_dir_all(&root).map_err(|e| format!("创建角色目录失败: {e}"))?;
    let readme = root.join("README.txt");
    if !readme.exists() {
        let doc = "Infinex Live2D 外部角色资源库（无需重编译，点界面 ↻ 即时热加载）\r\n\r\n目录结构：\r\n  <角色ID>/\r\n    rig.json         (必需) 骨骼与拆件坐标定义\r\n    parts/*.png      (必需) 透明 RGBA 拆件图\r\n    character.json   (可选) {\"name\":\"角色名\",\"defaultZoom\":1.42,\"defaultPanY\":-0.26,\"dialogues\":{...}}\r\n\r\n提示：\r\n- 若文件夹名与内置角色同名（如 enma-ai / tomie），将自动优先使用外部热覆盖版本。\r\n- 可在上一级目录创建 live2d_motions.json 热覆盖动作时长/幅度/速度参数。\r\n";
        let _ = std::fs::write(&readme, doc);
    }
    let path_str = root.to_string_lossy().to_string();
    let _ = std::process::Command::new("explorer.exe")
        .arg(&path_str)
        .spawn();
    Ok(path_str)
}

#[tauri::command]
fn get_live2d_motion_overrides() -> Result<serde_json::Value, String> {
    let base = config_file_path()
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));
    let path = base.join("live2d_motions.json");
    if !path.is_file() {
        return Ok(serde_json::json!({}));
    }
    let raw = std::fs::read_to_string(&path).map_err(|e| format!("读取动作配置失败: {e}"))?;
    let val: serde_json::Value =
        serde_json::from_str(&raw).map_err(|e| format!("解析 live2d_motions.json 失败: {e}"))?;
    Ok(val)
}

#[tauri::command]
fn reload_live2d_window(app: AppHandle) {
    let _ = app.emit_to("live2d", "live2d-reload", ());
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Live2DWindowStatePayload {
    detached: bool,
    char_id: String,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Live2DWindowLoadPayload {
    char_id: String,
    char_name: String,
}

fn close_live2d_window_internal(app: &AppHandle, state: &AppState) {
    *state.live2d_detached.lock().unwrap() = false;
    let char_id = state.live2d_id.lock().unwrap().clone();
    if let Some(win) = app.get_webview_window("live2d") {
        let _ = win.hide();
    }
    let _ = app.emit_to("live2d", "live2d-unload", ());
    let _ = app.emit_to(
        "main",
        "live2d-state-changed",
        Live2DWindowStatePayload {
            detached: false,
            char_id,
        },
    );
}

#[tauri::command]
fn get_live2d_state(state: State<AppState>) -> Live2DWindowStatePayload {
    Live2DWindowStatePayload {
        detached: *state.live2d_detached.lock().unwrap(),
        char_id: state.live2d_id.lock().unwrap().clone(),
    }
}

#[tauri::command]
fn open_live2d_window(
    app: AppHandle,
    state: State<AppState>,
    char_id: String,
    char_name: String,
) -> Result<(), String> {
    let Some(win) = app.get_webview_window("live2d") else {
        return Err("未找到独立 Live2D 窗口".to_string());
    };

    {
        *state.live2d_detached.lock().unwrap() = true;
        *state.live2d_id.lock().unwrap() = char_id.clone();
    }

    let need_position = !*state.live2d_positioned.lock().unwrap();
    if need_position {
        let (target_x, target_y) = if let Some(main_win) = app.get_webview_window("main") {
            let main_pos = main_win.outer_position().ok();
            let main_size = main_win.outer_size().ok();
            let l2d_size = win.outer_size().ok();
            let lw = l2d_size.map(|s| s.width as i32).unwrap_or(300);
            let lh = l2d_size.map(|s| s.height as i32).unwrap_or(440);
            if let (Some(mp), Some(ms)) = (main_pos, main_size) {
                let mon = get_monitor_work_area_for_point(
                    mp.x + (ms.width as i32) / 2,
                    mp.y + (ms.height as i32) / 2,
                );
                let margin = (18.0 * mon.scale.max(0.5)).round() as i32;
                let left_candidate = mp.x - lw - margin;
                let x = if left_candidate >= mon.left + margin {
                    left_candidate
                } else {
                    (mon.right - lw - margin).max(mon.left + margin)
                };
                let y = (mon.bottom - lh - margin).max(mon.top + margin);
                (x, y)
            } else {
                (180, 120)
            }
        } else {
            (180, 120)
        };
        let _ = win.set_position(tauri::Position::Physical(tauri::PhysicalPosition::new(
            target_x, target_y,
        )));
        *state.live2d_positioned.lock().unwrap() = true;
    }

    let _ = win.show();
    let _ = win.set_focus();
    if let Ok(hwnd) = win.hwnd() {
        let dark = state.config.lock().unwrap().theme != "light";
        set_window_liquid_glass(hwnd.0 as isize, false, dark);
    }

    let _ = app.emit_to(
        "live2d",
        "live2d-load",
        Live2DWindowLoadPayload {
            char_id: char_id.clone(),
            char_name,
        },
    );
    let _ = app.emit_to(
        "main",
        "live2d-state-changed",
        Live2DWindowStatePayload {
            detached: true,
            char_id,
        },
    );
    Ok(())
}

#[tauri::command]
fn close_live2d_window(app: AppHandle, state: State<AppState>) {
    close_live2d_window_internal(&app, &state);
}

#[tauri::command]
fn resize_live2d_window(app: AppHandle, width: f64, height: f64) -> Result<(), String> {
    let Some(win) = app.get_webview_window("live2d") else {
        return Err("未找到独立 Live2D 窗口".to_string());
    };
    win.set_size(tauri::Size::Logical(tauri::LogicalSize::new(
        width.clamp(220.0, 560.0),
        height.clamp(300.0, 760.0),
    )))
    .map_err(|e| format!("调整立绘窗口尺寸失败: {e}"))?;
    Ok(())
}

fn encode_thumb_png_data_url(w: u32, h: u32, rgba: &[u8]) -> Option<String> {
    use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
    let max_w = 240u32;
    let max_h = 150u32;
    let scale = (max_w as f64 / w as f64)
        .min(max_h as f64 / h as f64)
        .min(1.0);
    let dw = ((w as f64 * scale).round() as u32).max(1);
    let dh = ((h as f64 * scale).round() as u32).max(1);
    let mut thumb = vec![0u8; (dw * dh * 4) as usize];
    for ty in 0..dh {
        let sy = ((ty as u64 * h as u64) / dh as u64).min(h as u64 - 1) as usize;
        for tx in 0..dw {
            let sx = ((tx as u64 * w as u64) / dw as u64).min(w as u64 - 1) as usize;
            let si = (sy * w as usize + sx) * 4;
            let di = (ty as usize * dw as usize + tx as usize) * 4;
            thumb[di..di + 4].copy_from_slice(&rgba[si..si + 4]);
        }
    }
    let mut png_bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut png_bytes, dw, dh);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().ok()?;
        writer.write_image_data(&thumb).ok()?;
    }
    Some(format!("data:image/png;base64,{}", BASE64.encode(&png_bytes)))
}

fn push_clipboard_image_rgba(app: &AppHandle, w: u32, h: u32, rgba: Vec<u8>) -> Option<ClipboardImageEntry> {
    let thumb_data_url = encode_thumb_png_data_url(w, h, &rgba)?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let entry = ClipboardImageEntry {
        id: generate_id(),
        timestamp: now,
        width: w,
        height: h,
        thumb_data_url,
        rgba,
    };
    let st = app.state::<AppState>();
    let list = {
        let mut guard = st.clipboard_images.lock().unwrap();
        if guard
            .first()
            .map(|top| top.width == entry.width && top.height == entry.height && top.rgba == entry.rgba)
            .unwrap_or(false)
        {
            return Some(guard[0].clone());
        }
        guard.insert(0, entry.clone());
        guard.truncate(24);
        guard.clone()
    };
    let _ = app.emit_to("main", "clipboard-images-updated", &list);
    Some(entry)
}

fn decode_png_bytes_to_rgba(png_bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), String> {
    let decoder = png::Decoder::new(std::io::Cursor::new(png_bytes));
    let mut reader = decoder.read_info().map_err(|e| format!("解析图片失败: {e}"))?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).map_err(|e| format!("读取像素失败: {e}"))?;
    let raw = &buf[..info.buffer_size()];
    let rgba: Vec<u8> = match info.color_type {
        png::ColorType::Rgba => raw.to_vec(),
        png::ColorType::Rgb => raw
            .chunks_exact(3)
            .flat_map(|c| [c[0], c[1], c[2], 255])
            .collect(),
        png::ColorType::Grayscale => raw
            .iter()
            .flat_map(|&g| [g, g, g, 255])
            .collect(),
        png::ColorType::GrayscaleAlpha => raw
            .chunks_exact(2)
            .flat_map(|c| [c[0], c[0], c[0], c[1]])
            .collect(),
        _ => return Err("不支持的 PNG 色彩格式".to_string()),
    };
    Ok((info.width, info.height, rgba))
}

pub fn save_clipboard_image_bytes(app: &AppHandle, png_bytes: &[u8]) -> Result<ClipboardImageEntry, String> {
    let (width, height, rgba) = decode_png_bytes_to_rgba(png_bytes)?;
    let _ = set_clipboard_image_rgba(width, height, &rgba);
    push_clipboard_image_rgba(app, width, height, rgba)
        .ok_or_else(|| "生成缩略图失败".to_string())
}

#[tauri::command]
fn get_clipboard_images(state: State<AppState>) -> Vec<ClipboardImageEntry> {
    state.clipboard_images.lock().unwrap().clone()
}

#[tauri::command]
fn copy_clipboard_image(state: State<AppState>, id: String) -> Result<(), String> {
    let item = state
        .clipboard_images
        .lock()
        .unwrap()
        .iter()
        .find(|i| i.id == id)
        .cloned()
        .ok_or_else(|| "未找到该图片".to_string())?;
    set_clipboard_image_rgba(item.width, item.height, &item.rgba)
}

#[tauri::command]
fn remove_clipboard_image(state: State<AppState>, id: String) -> Vec<ClipboardImageEntry> {
    let mut guard = state.clipboard_images.lock().unwrap();
    guard.retain(|i| i.id != id);
    guard.clone()
}

#[tauri::command]
fn clear_clipboard_images(state: State<AppState>) -> Vec<ClipboardImageEntry> {
    let mut guard = state.clipboard_images.lock().unwrap();
    guard.clear();
    Vec::new()
}

#[derive(Debug, Clone, Serialize)]
pub struct QrScanResult {
    pub items: Vec<String>,
    pub width: u32,
    pub height: u32,
    pub preview_data_url: Option<String>,
    pub source: String,
}

fn scan_qr_luma(w: usize, h: usize, luma: &[u8]) -> Vec<String> {
    let mut img = rqrr::PreparedImage::prepare_from_greyscale(w, h, |x, y| luma[y * w + x]);
    let grids = img.detect_grids();
    let mut out = Vec::new();
    for grid in grids {
        if let Ok((_, content)) = grid.decode() {
            let trimmed = content.trim();
            if !trimmed.is_empty() && !out.iter().any(|existing: &String| existing == trimmed) {
                out.push(trimmed.to_string());
            }
        }
    }
    out
}

fn decode_qr_codes_from_rgba(w: u32, h: u32, rgba: &[u8]) -> Vec<String> {
    let wu = w as usize;
    let hu = h as usize;
    if wu == 0 || hu == 0 || rgba.len() < wu.saturating_mul(hu).saturating_mul(4) {
        return Vec::new();
    }
    let pixel_count = wu * hu;
    let luma: Vec<u8> = rgba[..pixel_count * 4]
        .chunks_exact(4)
        .map(|px| ((77u32 * px[0] as u32 + 150u32 * px[1] as u32 + 29u32 * px[2] as u32) >> 8) as u8)
        .collect();

    let found = scan_qr_luma(wu, hu, &luma);
    if !found.is_empty() {
        return found;
    }

    let inverted: Vec<u8> = luma.iter().map(|&v| 255u8 - v).collect();
    let found_inv = scan_qr_luma(wu, hu, &inverted);
    if !found_inv.is_empty() {
        return found_inv;
    }

    if wu > 1200 || hu > 1200 {
        let dw = wu / 2;
        let dh = hu / 2;
        if dw > 0 && dh > 0 {
            let mut down = Vec::with_capacity(dw * dh);
            for y in 0..dh {
                let row0 = (y * 2) * wu;
                let row1 = row0 + wu;
                for x in 0..dw {
                    let c0 = x * 2;
                    let sum = luma[row0 + c0] as u32
                        + luma[row0 + c0 + 1] as u32
                        + luma[row1 + c0] as u32
                        + luma[row1 + c0 + 1] as u32;
                    down.push((sum >> 2) as u8);
                }
            }
            let found_down = scan_qr_luma(dw, dh, &down);
            if !found_down.is_empty() {
                return found_down;
            }
            let down_inv: Vec<u8> = down.iter().map(|&v| 255u8 - v).collect();
            let found_down_inv = scan_qr_luma(dw, dh, &down_inv);
            if !found_down_inv.is_empty() {
                return found_down_inv;
            }
        }
    }

    Vec::new()
}

#[tauri::command]
fn scan_qr_from_clipboard(state: State<AppState>) -> Result<QrScanResult, String> {
    if let Some((w, h, rgba)) = get_clipboard_image_rgba() {
        let items = decode_qr_codes_from_rgba(w, h, &rgba);
        let preview_data_url = encode_thumb_png_data_url(w, h, &rgba);
        return Ok(QrScanResult {
            items,
            width: w,
            height: h,
            preview_data_url,
            source: "剪贴板截图".to_string(),
        });
    }
    if let Some(latest) = state.clipboard_images.lock().unwrap().first().cloned() {
        let items = decode_qr_codes_from_rgba(latest.width, latest.height, &latest.rgba);
        return Ok(QrScanResult {
            items,
            width: latest.width,
            height: latest.height,
            preview_data_url: Some(latest.thumb_data_url),
            source: "最近剪贴板截图".to_string(),
        });
    }
    Err("剪贴板中暂无截图或图片，请先截图（如 Win+Shift+S）或复制图片".to_string())
}

#[tauri::command]
fn scan_qr_from_clipboard_image(state: State<AppState>, id: String) -> Result<QrScanResult, String> {
    let item = state
        .clipboard_images
        .lock()
        .unwrap()
        .iter()
        .find(|i| i.id == id)
        .cloned()
        .ok_or_else(|| "未找到该剪贴板截图".to_string())?;
    let items = decode_qr_codes_from_rgba(item.width, item.height, &item.rgba);
    Ok(QrScanResult {
        items,
        width: item.width,
        height: item.height,
        preview_data_url: Some(item.thumb_data_url),
        source: "剪贴板历史截图".to_string(),
    })
}

static REGION_CAPTURE_ACTIVE: AtomicBool = AtomicBool::new(false);

#[tauri::command]
async fn scan_qr_from_screen(app: AppHandle) -> Result<Option<QrScanResult>, String> {
    if REGION_CAPTURE_ACTIVE
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return Err("正在框选截图中".to_string());
    }

    let (px, py) = app
        .get_webview_window("main")
        .and_then(|w| w.outer_position().ok())
        .map(|pos| (pos.x + 16, pos.y + 16))
        .unwrap_or_else(get_cursor_pos);

    let main_win = app.get_webview_window("main");
    let was_visible = main_win
        .as_ref()
        .and_then(|w| w.is_visible().ok())
        .unwrap_or(false);
    if was_visible {
        if let Some(ref w) = main_win {
            let _ = w.hide();
        }
    }

    let capture_res = tauri::async_runtime::spawn_blocking(move || {
        std::thread::sleep(Duration::from_millis(90));
        capture_screen_region_rgba_at_point(px, py)
    })
    .await
    .map_err(|e| format!("框选截图任务异常: {e}"))?;

    REGION_CAPTURE_ACTIVE.store(false, Ordering::SeqCst);
    if was_visible {
        if let Some(ref w) = main_win {
            let _ = w.show();
            let _ = w.set_focus();
        }
    }

    let Some((w, h, rgba)) = capture_res? else {
        return Ok(None);
    };
    let items = decode_qr_codes_from_rgba(w, h, &rgba);
    let preview_data_url = encode_thumb_png_data_url(w, h, &rgba);
    Ok(Some(QrScanResult {
        items,
        width: w,
        height: h,
        preview_data_url,
        source: "框选屏幕截图".to_string(),
    }))
}

#[tauri::command]
fn scan_qr_from_png_base64(png_base64: String, source: Option<String>) -> Result<QrScanResult, String> {
    use base64::engine::general_purpose::STANDARD;
    use base64::Engine;

    let raw_b64 = png_base64
        .split_once("base64,")
        .map(|(_, rest)| rest)
        .unwrap_or(png_base64.as_str())
        .trim();
    let png_bytes = STANDARD
        .decode(raw_b64)
        .map_err(|e| format!("图片编码解析失败: {e}"))?;
    let (w, h, rgba) = decode_png_bytes_to_rgba(&png_bytes)?;
    let items = decode_qr_codes_from_rgba(w, h, &rgba);
    let preview_data_url = encode_thumb_png_data_url(w, h, &rgba);
    Ok(QrScanResult {
        items,
        width: w,
        height: h,
        preview_data_url,
        source: source.unwrap_or_else(|| "导入图片".to_string()),
    })
}

#[tauri::command]
fn open_external_url(url: String) -> Result<(), String> {
    let trimmed = url.trim();
    if !(trimmed.starts_with("http://") || trimmed.starts_with("https://")) {
        return Err("仅支持打开 http/https 链接".to_string());
    }
    open_shell_target(trimmed)
}

#[tauri::command]
fn get_media_info_cmd() -> audio::MediaInfo {
    audio::get_media_info()
}

#[tauri::command]
fn media_control_cmd(action: String) -> Result<(), String> {
    audio::media_action(&action)
}

#[tauri::command]
fn list_audio_sessions_cmd() -> Vec<audio::AudioSessionInfo> {
    audio::list_audio_sessions()
}

#[tauri::command]
fn set_app_volume_cmd(pid: u32, volume: f32) -> Result<(), String> {
    audio::set_app_volume(pid, volume)
}

#[tauri::command]
fn set_app_mute_cmd(pid: u32, muted: bool) -> Result<(), String> {
    audio::set_app_mute(pid, muted)
}

#[tauri::command]
fn get_lan_bridge_status(state: State<AppState>) -> lan_bridge::LanBridgeStatus {
    state.lan_bridge.status()
}

#[tauri::command]
fn start_lan_bridge_cmd(app: AppHandle, state: State<AppState>) -> Result<lan_bridge::LanBridgeStatus, String> {
    lan_bridge::start_lan_bridge(&app, &state.lan_bridge)
}

#[tauri::command]
fn stop_lan_bridge_cmd(state: State<AppState>) -> lan_bridge::LanBridgeStatus {
    lan_bridge::stop_lan_bridge(&state.lan_bridge)
}

#[tauri::command]
fn add_workspace_group(
    app: AppHandle,
    state: State<AppState>,
    name: String,
) -> Result<AppConfig, String> {
    let trimmed = name.trim().to_string();
    if trimmed.is_empty() {
        return Err("分组名称不能为空".to_string());
    }
    let cfg = {
        let mut cfg_guard = state.config.lock().unwrap();
        if !cfg_guard.workspace_groups.iter().any(|g| g == &trimmed) {
            cfg_guard.workspace_groups.push(trimmed);
            save_config(&cfg_guard)?;
        }
        cfg_guard.clone()
    };
    emit_state(&app, &state);
    Ok(cfg)
}

#[tauri::command]
fn remove_workspace_group(
    app: AppHandle,
    state: State<AppState>,
    name: String,
) -> Result<AppConfig, String> {
    let trimmed = name.trim().to_string();
    let cfg = {
        let mut cfg_guard = state.config.lock().unwrap();
        cfg_guard.workspace_groups.retain(|g| g != &trimmed);
        for item in &mut cfg_guard.saved_apps {
            if item.group == trimmed {
                item.group.clear();
            }
        }
        save_config(&cfg_guard)?;
        cfg_guard.clone()
    };
    emit_state(&app, &state);
    Ok(cfg)
}

#[tauri::command]
fn get_clipboard_history(state: State<AppState>) -> Vec<ClipboardEntry> {
    state.clipboard_history.lock().unwrap().clone()
}

#[tauri::command]
fn copy_to_clipboard(text: String) -> Result<(), String> {
    set_clipboard_text(&text)
}

#[tauri::command]
fn remove_clipboard_item(
    app: AppHandle,
    state: State<AppState>,
    id: String,
) -> Vec<ClipboardEntry> {
    let list = {
        let mut guard = state.clipboard_history.lock().unwrap();
        guard.retain(|c| c.id != id);
        guard.clone()
    };
    let _ = app.emit_to("main", "clipboard-updated", &list);
    list
}

#[tauri::command]
fn clear_clipboard_history(app: AppHandle, state: State<AppState>) {
    let list = {
        let mut guard = state.clipboard_history.lock().unwrap();
        guard.clear();
        guard.clone()
    };
    let _ = app.emit_to("main", "clipboard-updated", &list);
}

#[tauri::command]
fn add_snippet(
    app: AppHandle,
    state: State<AppState>,
    title: String,
    content: String,
    tag: String,
) -> Result<Vec<SnippetItem>, String> {
    if title.trim().is_empty() || content.trim().is_empty() {
        return Err("标题与片段内容不能为空".to_string());
    }
    let list = {
        let mut cfg_guard = state.config.lock().unwrap();
        cfg_guard.snippets.insert(
            0,
            SnippetItem {
                id: generate_id(),
                title: title.trim().to_string(),
                content,
                tag: tag.trim().to_string(),
            },
        );
        save_config(&cfg_guard)?;
        cfg_guard.snippets.clone()
    };
    emit_state(&app, &state);
    Ok(list)
}

#[tauri::command]
fn update_snippet(
    app: AppHandle,
    state: State<AppState>,
    id: String,
    title: String,
    content: String,
    tag: String,
) -> Result<Vec<SnippetItem>, String> {
    if title.trim().is_empty() || content.trim().is_empty() {
        return Err("标题与片段内容不能为空".to_string());
    }
    let list = {
        let mut cfg_guard = state.config.lock().unwrap();
        let Some(item) = cfg_guard.snippets.iter_mut().find(|s| s.id == id) else {
            return Err("未找到对应片段".to_string());
        };
        item.title = title.trim().to_string();
        item.content = content;
        item.tag = tag.trim().to_string();
        save_config(&cfg_guard)?;
        cfg_guard.snippets.clone()
    };
    emit_state(&app, &state);
    Ok(list)
}

#[tauri::command]
fn remove_snippet(
    app: AppHandle,
    state: State<AppState>,
    id: String,
) -> Result<Vec<SnippetItem>, String> {
    let list = {
        let mut cfg_guard = state.config.lock().unwrap();
        cfg_guard.snippets.retain(|s| s.id != id);
        save_config(&cfg_guard)?;
        cfg_guard.snippets.clone()
    };
    emit_state(&app, &state);
    Ok(list)
}

#[tauri::command]
fn add_quick_action(
    app: AppHandle,
    state: State<AppState>,
    name: String,
    kind: String,
    target: String,
    note: String,
    actions: Option<Vec<QuickSubAction>>,
) -> Result<Vec<QuickAction>, String> {
    let valid_kind = match kind.as_str() {
        "url" | "folder" | "cmd" | "tool" => kind,
        _ => "url".to_string(),
    };
    let sub_actions = actions.unwrap_or_default();
    if name.trim().is_empty()
        || (valid_kind != "tool" && target.trim().is_empty())
        || (valid_kind == "tool" && target.trim().is_empty() && sub_actions.is_empty())
    {
        return Err("名称与目标内容不能为空".to_string());
    }
    let list = {
        let mut cfg_guard = state.config.lock().unwrap();
        cfg_guard.quick_actions.push(QuickAction {
            id: generate_id(),
            name: name.trim().to_string(),
            kind: valid_kind,
            target: target.trim().to_string(),
            note: note.trim().to_string(),
            status_url: String::new(),
            actions: sub_actions,
        });
        save_config(&cfg_guard)?;
        cfg_guard.quick_actions.clone()
    };
    emit_state(&app, &state);
    Ok(list)
}

#[tauri::command]
fn update_quick_action(
    app: AppHandle,
    state: State<AppState>,
    id: String,
    name: String,
    kind: String,
    target: String,
    note: String,
    actions: Option<Vec<QuickSubAction>>,
) -> Result<Vec<QuickAction>, String> {
    let valid_kind = match kind.as_str() {
        "url" | "folder" | "cmd" | "tool" => kind,
        _ => "url".to_string(),
    };
    if name.trim().is_empty() || (valid_kind != "tool" && target.trim().is_empty()) {
        return Err("名称与目标内容不能为空".to_string());
    }
    let list = {
        let mut cfg_guard = state.config.lock().unwrap();
        let Some(item) = cfg_guard.quick_actions.iter_mut().find(|q| q.id == id) else {
            return Err("未找到对应快捷入口".to_string());
        };
        let has_actions = actions
            .as_ref()
            .map(|v| !v.is_empty())
            .unwrap_or_else(|| !item.actions.is_empty());
        if valid_kind == "tool" && target.trim().is_empty() && !has_actions {
            return Err("工具集至少需要一个子动作或默认目标".to_string());
        }
        item.name = name.trim().to_string();
        item.kind = valid_kind;
        item.target = target.trim().to_string();
        item.note = note.trim().to_string();
        if let Some(next_actions) = actions {
            item.actions = next_actions;
        }
        save_config(&cfg_guard)?;
        cfg_guard.quick_actions.clone()
    };
    emit_state(&app, &state);
    Ok(list)
}

#[tauri::command]
fn remove_quick_action(
    app: AppHandle,
    state: State<AppState>,
    id: String,
) -> Result<Vec<QuickAction>, String> {
    let list = {
        let mut cfg_guard = state.config.lock().unwrap();
        cfg_guard.quick_actions.retain(|q| q.id != id);
        save_config(&cfg_guard)?;
        cfg_guard.quick_actions.clone()
    };
    emit_state(&app, &state);
    Ok(list)
}

fn probe_http_status(url: &str) -> bool {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return false;
    }
    let rest = trimmed.strip_prefix("http://").unwrap_or(trimmed);
    let (host_port, path) = match rest.find('/') {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, "/"),
    };
    let Ok(addrs) = host_port.to_socket_addrs() else {
        return false;
    };
    for addr in addrs {
        if let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(250)) {
            let _ = stream.set_read_timeout(Some(Duration::from_millis(400)));
            let _ = stream.set_write_timeout(Some(Duration::from_millis(250)));
            let req = format!(
                "GET {path} HTTP/1.0\r\nHost: {host_port}\r\nConnection: close\r\n\r\n"
            );
            if stream.write_all(req.as_bytes()).is_ok() {
                let mut buf = [0u8; 64];
                if let Ok(n) = stream.read(&mut buf) {
                    if n > 0 {
                        let head = String::from_utf8_lossy(&buf[..n]);
                        return head.starts_with("HTTP/1.")
                            && (head.contains(" 200 ") || head.contains(" 204 "));
                    }
                }
            }
        }
    }
    false
}

#[tauri::command]
async fn check_quick_actions_status(state: State<'_, AppState>) -> Result<HashMap<String, bool>, String> {
    let targets: Vec<(String, String)> = {
        let cfg_guard = state.config.lock().unwrap();
        cfg_guard
            .quick_actions
            .iter()
            .filter(|q| !q.status_url.trim().is_empty())
            .map(|q| (q.id.clone(), q.status_url.clone()))
            .collect()
    };
    tauri::async_runtime::spawn_blocking(move || {
        let mut result = HashMap::new();
        for (id, url) in targets {
            result.insert(id, probe_http_status(&url));
        }
        result
    })
    .await
    .map_err(|e| format!("状态探测任务失败: {e}"))
}

#[tauri::command]
async fn run_quick_action(
    state: State<'_, AppState>,
    id: String,
    sub_id: Option<String>,
) -> Result<String, String> {
    let action = {
        let cfg_guard = state.config.lock().unwrap();
        cfg_guard
            .quick_actions
            .iter()
            .find(|q| q.id == id)
            .cloned()
            .ok_or_else(|| "未找到对应快捷入口".to_string())?
    };
    tauri::async_runtime::spawn_blocking(move || {
        let (exec_kind, exec_target) = if let Some(sid) = sub_id {
            let sub = action
                .actions
                .into_iter()
                .find(|s| s.id == sid)
                .ok_or_else(|| "未找到对应子动作".to_string())?;
            if sub.kind == "toggle" {
                let is_running = !action.status_url.trim().is_empty()
                    && probe_http_status(&action.status_url);
                if is_running && !sub.stop_target.trim().is_empty() {
                    ("cmd".to_string(), sub.stop_target)
                } else {
                    ("cmd".to_string(), sub.target)
                }
            } else {
                (sub.kind, sub.target)
            }
        } else if !action.target.trim().is_empty() {
            (action.kind, action.target)
        } else if let Some(first) = action.actions.into_iter().next() {
            (first.kind, first.target)
        } else {
            return Err("该快捷入口未配置可执行目标".to_string());
        };
        match exec_kind.as_str() {
            "cmd" => run_powershell_command(&exec_target),
            _ => {
                open_shell_target(&exec_target)?;
                Ok(String::new())
            }
        }
    })
    .await
    .map_err(|e| format!("执行快捷任务失败: {e}"))?
}

fn setup_tray(app: &AppHandle) -> tauri::Result<()> {
    let toggle_item = MenuItem::with_id(app, "tray_toggle", "展开 / 收起", true, None::<&str>)?;
    let mode_item = MenuItem::with_id(app, "tray_mode", "切换极简图标条 / 胶囊", true, None::<&str>)?;
    let edge_item = MenuItem::with_id(app, "tray_edge", "切换左/右边缘", true, None::<&str>)?;
    let reset_item = MenuItem::with_id(app, "tray_reset", "重置停靠位置", true, None::<&str>)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let reload_item = MenuItem::with_id(app, "tray_reload", "重新加载配置", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "tray_quit", "退出 Infinex", true, None::<&str>)?;

    let menu = Menu::with_items(
        app,
        &[
            &toggle_item,
            &mode_item,
            &edge_item,
            &reset_item,
            &sep,
            &reload_item,
            &quit_item,
        ],
    )?;
    let icon = tauri::image::Image::from_bytes(include_bytes!("../icons/icon.png"))?;

    TrayIconBuilder::with_id("infinex-tray")
        .icon(icon)
        .tooltip("Infinex - 无限桌面工作台")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "tray_toggle" => {
                let state = app.state::<AppState>();
                let cur = *state.expanded.lock().unwrap();
                set_expanded_internal(app, &state, !cur);
            }
            "tray_mode" => {
                let state = app.state::<AppState>();
                let expanded = *state.expanded.lock().unwrap();
                let slim_count = *state.slim_count.lock().unwrap();
                let picked_exes: Vec<String> = state.picked_exes.lock().unwrap().iter().cloned().collect();
                hide_flyout_window(app);
                let (prev_mode, next_mode, cfg) = {
                    let mut cfg_guard = state.config.lock().unwrap();
                    let prev = cfg_guard.dock_mode.clone();
                    let next = if prev == "slim" { "pill" } else { "slim" };
                    cfg_guard.dock_mode = next.to_string();
                    let _ = save_config(&cfg_guard);
                    (prev, next.to_string(), cfg_guard.clone())
                };
                if !expanded && prev_mode != next_mode {
                    if let Some(window) = app.get_webview_window("main") {
                        if window.is_visible().unwrap_or(false) {
                            dispatch_dock_transition(
                                app,
                                &state,
                                &window,
                                &prev_mode,
                                &next_mode,
                                false,
                                cfg,
                                slim_count,
                                picked_exes,
                            );
                            return;
                        }
                        apply_window_geometry(&window, &state, &cfg, false, slim_count);
                    }
                }
                emit_state(app, &state);
            }
            "tray_edge" => {
                let state = app.state::<AppState>();
                let expanded = *state.expanded.lock().unwrap();
                let slim_count = *state.slim_count.lock().unwrap();
                hide_flyout_window(app);
                let cfg = {
                    let mut cfg_guard = state.config.lock().unwrap();
                    cfg_guard.edge = match cfg_guard.edge {
                        DockEdge::Right => DockEdge::Left,
                        DockEdge::Left => DockEdge::Right,
                    };
                    let _ = save_config(&cfg_guard);
                    cfg_guard.clone()
                };
                if let Some(window) = app.get_webview_window("main") {
                    apply_window_geometry(&window, &state, &cfg, expanded, slim_count);
                }
                emit_state(app, &state);
            }
            "tray_reset" => {
                let state = app.state::<AppState>();
                let expanded = *state.expanded.lock().unwrap();
                let slim_count = *state.slim_count.lock().unwrap();
                hide_flyout_window(app);
                let cfg = {
                    let mut cfg_guard = state.config.lock().unwrap();
                    cfg_guard.edge = DockEdge::Right;
                    cfg_guard.dock_y_ratio = 0.45;
                    cfg_guard.monitor_anchor = None;
                    let _ = save_config(&cfg_guard);
                    cfg_guard.clone()
                };
                if let Some(window) = app.get_webview_window("main") {
                    apply_window_geometry(&window, &state, &cfg, expanded, slim_count);
                }
                emit_state(app, &state);
            }
            "tray_reload" => {
                let state = app.state::<AppState>();
                let _ = reload_config_from_disk(app, &state);
            }
            "tray_quit" => {
                let state = app.state::<AppState>();
                state.shutting_down.store(true, Ordering::Relaxed);
                signal_wake_event(state.wake_event_raw);
                restore_all_hidden_windows(&state);
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                let state = app.state::<AppState>();
                let cur = *state.expanded.lock().unwrap();
                set_expanded_internal(app, &state, !cur);
            }
        })
        .build(app)?;

    Ok(())
}

fn spawn_collapsed_hittest_watcher(app: AppHandle) {
    std::thread::spawn(move || {
        let mut was_interactive = false;
        let mut was_slim_wave = false;
        let mut last_passthrough: Option<bool> = None;

        loop {
            let state = app.state::<AppState>();
            if state.shutting_down.load(Ordering::Relaxed) {
                break;
            }

            let expanded = *state.expanded.lock().unwrap();
            let transition_active = state.transition_active.load(Ordering::Relaxed);
            let (dock_mode, edge) = {
                let cfg = state.config.lock().unwrap();
                (cfg.dock_mode.clone(), cfg.edge)
            };
            let stage_opt = if !expanded && !transition_active {
                *state.stage_metrics.lock().unwrap()
            } else {
                None
            };
            let resizing = state.slim_resize.lock().unwrap().is_some();

            let Some(main_win) = app.get_webview_window("main") else {
                std::thread::sleep(Duration::from_millis(80));
                continue;
            };
            let Ok(hwnd) = main_win.hwnd() else {
                std::thread::sleep(Duration::from_millis(80));
                continue;
            };
            let hwnd_raw = hwnd.0 as isize;

            let Some(st) = stage_opt else {
                if last_passthrough != Some(false) {
                    set_window_click_through(hwnd_raw, false);
                    last_passthrough = Some(false);
                }
                was_interactive = false;
                if was_slim_wave {
                    was_slim_wave = false;
                    let _ = app.emit_to("main", "slim-wave-leave", ());
                }
                std::thread::sleep(Duration::from_millis(if transition_active { 24 } else { 80 }));
                continue;
            };

            let is_slim = dock_mode == "slim";
            if !is_slim && was_slim_wave {
                was_slim_wave = false;
                let _ = app.emit_to("main", "slim-wave-leave", ());
            }

            if resizing || (was_interactive && is_any_mouse_button_down()) {
                if last_passthrough != Some(false) {
                    set_window_click_through(hwnd_raw, false);
                    last_passthrough = Some(false);
                }
                std::thread::sleep(Duration::from_millis(16));
                continue;
            }

            let (cx, cy) = get_cursor_pos();
            let (inside, near_box) = if is_slim {
                let pad_in = if was_interactive {
                    (44.0 * st.scale).round() as i32
                } else {
                    2
                };
                let pad_v = if was_interactive {
                    (16.0 * st.scale).round() as i32
                } else {
                    2
                };
                let (hit_left, hit_right) = match edge {
                    DockEdge::Right => (st.slim_shell_x - pad_in, st.slim_shell_x + st.slim_shell_w + 2),
                    DockEdge::Left => (st.slim_shell_x - 2, st.slim_shell_x + st.slim_shell_w + pad_in),
                };
                let hit_top = st.slim_shell_y - pad_v;
                let hit_bottom = st.slim_shell_y + st.slim_shell_h + pad_v;
                (
                    cx >= hit_left && cx <= hit_right && cy >= hit_top && cy <= hit_bottom,
                    (
                        st.slim_shell_x - 100,
                        st.slim_shell_y - 100,
                        st.slim_shell_x + st.slim_shell_w + 100,
                        st.slim_shell_y + st.slim_shell_h + 100,
                    ),
                )
            } else {
                let pad = if was_interactive {
                    (4.0 * st.scale).round() as i32
                } else {
                    2
                };
                (
                    cx >= st.pill_hit_x - pad
                        && cx <= st.pill_hit_x + st.pill_hit_w + pad
                        && cy >= st.pill_hit_y - pad
                        && cy <= st.pill_hit_y + st.pill_hit_h + pad,
                    (
                        st.pill_hit_x - 100,
                        st.pill_hit_y - 100,
                        st.pill_hit_x + st.pill_hit_w + 100,
                        st.pill_hit_y + st.pill_hit_h + 100,
                    ),
                )
            };

            if inside {
                if last_passthrough != Some(false) {
                    set_window_click_through(hwnd_raw, false);
                    last_passthrough = Some(false);
                }
                if is_slim && !was_slim_wave {
                    was_slim_wave = true;
                    let pt = SlimCursorPoint {
                        x: (cx - st.win_x) as f64 / st.scale,
                        y: (cy - st.win_y) as f64 / st.scale,
                    };
                    let _ = app.emit_to("main", "slim-wave-enter", pt);
                }
                was_interactive = true;
            } else {
                if last_passthrough != Some(true) {
                    set_window_click_through(hwnd_raw, true);
                    last_passthrough = Some(true);
                }
                was_interactive = false;
                if is_slim && was_slim_wave {
                    was_slim_wave = false;
                    let _ = app.emit_to("main", "slim-wave-leave", ());
                }
            }

            let near = was_interactive
                || (cx >= near_box.0 && cx <= near_box.2 && cy >= near_box.1 && cy <= near_box.3);
            let medium = !near
                && (cx >= near_box.0 - 160
                    && cx <= near_box.2 + 160
                    && cy >= near_box.1 - 160
                    && cy <= near_box.3 + 160);
            let sleep_ms = if near {
                16
            } else if medium {
                48
            } else {
                100
            };
            std::thread::sleep(Duration::from_millis(sleep_ms));
        }
    });
}

fn spawn_pet_motion_and_hittest_watcher(app: AppHandle) {
    std::thread::spawn(move || {
        let mut last_passthrough: Option<bool> = None;
        let mut was_interactive = false;
        let mut last_tick = std::time::Instant::now();

        let next_rand = |seed: &mut u64| -> f64 {
            let mut x = *seed;
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            *seed = x;
            ((x >> 11) as f64) / ((1u64 << 53) as f64)
        };

        loop {
            let state = app.state::<AppState>();
            if state.shutting_down.load(Ordering::Relaxed) {
                break;
            }

            let detached = *state.pet_detached.lock().unwrap();
            if !detached {
                last_passthrough = None;
                was_interactive = false;
                std::thread::sleep(Duration::from_millis(120));
                last_tick = std::time::Instant::now();
                continue;
            }

            let Some(pet_win) = app.get_webview_window("pet") else {
                std::thread::sleep(Duration::from_millis(100));
                continue;
            };
            let Ok(hwnd) = pet_win.hwnd() else {
                std::thread::sleep(Duration::from_millis(100));
                continue;
            };
            let hwnd_raw = hwnd.0 as isize;
            let (Ok(pos), Ok(size)) = (pet_win.outer_position(), pet_win.outer_size()) else {
                std::thread::sleep(Duration::from_millis(60));
                continue;
            };

            let pw = size.width.max(1) as f64;
            let ph = size.height.max(1) as f64;
            let (cx, cy) = get_cursor_pos();
            let nx = (cx - pos.x) as f64 / pw;
            let ny = (cy - pos.y) as f64 / ph;

            let dragging = state.pet_drag.lock().unwrap().is_some();
            let in_pet_ellipse = {
                let dx = (nx - 0.50) / 0.34;
                let dy = (ny - 0.56) / 0.35;
                dx * dx + dy * dy <= 1.0
            };
            let in_topbar_zone = was_interactive && nx >= 0.06 && nx <= 0.94 && ny >= 0.0 && ny <= 0.22;
            let keep_active = dragging || (was_interactive && is_any_mouse_button_down());
            let interactive = keep_active || in_pet_ellipse || in_topbar_zone;

            if interactive {
                if last_passthrough != Some(false) {
                    set_window_click_through(hwnd_raw, false);
                    last_passthrough = Some(false);
                }
                if !was_interactive {
                    was_interactive = true;
                    let _ = app.emit_to("pet", "pet-hover-changed", true);
                }
            } else {
                if last_passthrough != Some(true) {
                    set_window_click_through(hwnd_raw, true);
                    last_passthrough = Some(true);
                }
                if was_interactive {
                    was_interactive = false;
                    let _ = app.emit_to("pet", "pet-hover-changed", false);
                }
            }

            let now = std::time::Instant::now();
            let dt = now.duration_since(last_tick).as_secs_f64().clamp(0.004, 0.05);
            last_tick = now;

            let roam_on = state.pet_roam.load(Ordering::Relaxed);
            let mut next_move: Option<(i32, i32)> = None;
            let mut moving_actively = false;

            if !dragging {
                let mut phys = state.pet_physics.lock().unwrap();
                if phys.flinging {
                    moving_actively = true;
                    phys.pos_x += phys.vx * dt;
                    phys.pos_y += phys.vy * dt;

                    let damp = 0.945_f64.powf(dt * 60.0);
                    phys.vx *= damp;
                    phys.vy *= damp;

                    let mon = get_monitor_work_area_for_point(
                        (phys.pos_x + pw * 0.5).round() as i32,
                        (phys.pos_y + ph * 0.5).round() as i32,
                    );
                    let min_x = mon.left as f64 - pw * 0.12;
                    let max_x = mon.right as f64 - pw * 0.88;
                    let min_y = mon.top as f64 - ph * 0.08;
                    let max_y = mon.bottom as f64 - ph * 0.88;

                    if phys.pos_x < min_x {
                        phys.pos_x = min_x;
                        phys.vx = phys.vx.abs() * 0.72;
                    } else if phys.pos_x > max_x {
                        phys.pos_x = max_x;
                        phys.vx = -phys.vx.abs() * 0.72;
                    }
                    if phys.pos_y < min_y {
                        phys.pos_y = min_y;
                        phys.vy = phys.vy.abs() * 0.72;
                    } else if phys.pos_y > max_y {
                        phys.pos_y = max_y;
                        phys.vy = -phys.vy.abs() * 0.72;
                    }

                    next_move = Some((phys.pos_x.round() as i32, phys.pos_y.round() as i32));
                    if (phys.vx * phys.vx + phys.vy * phys.vy).sqrt() < 22.0 {
                        phys.flinging = false;
                        phys.vx = 0.0;
                        phys.vy = 0.0;
                    }
                } else if roam_on && !interactive {
                    moving_actively = true;
                    // Sync position if user moved it with left-drag topbar
                    if (phys.pos_x - pos.x as f64).abs() > 4.0 || (phys.pos_y - pos.y as f64).abs() > 4.0 {
                        phys.pos_x = pos.x as f64;
                        phys.pos_y = pos.y as f64;
                    }
                    if let Some(wait_until) = phys.roam_wait_until {
                        if now < wait_until {
                            // Peaceful idle pause
                        } else {
                            phys.roam_wait_until = None;
                        }
                    }
                    if phys.roam_wait_until.is_none() {
                        if phys.roam_target.is_none() {
                            let mon = get_monitor_work_area_for_point(
                                pos.x + (pw * 0.5) as i32,
                                pos.y + (ph * 0.5) as i32,
                            );
                            let min_x = mon.left as f64 + 8.0;
                            let max_x = (mon.right as f64 - pw - 8.0).max(min_x);
                            let min_y = mon.top as f64 + 16.0;
                            let max_y = (mon.bottom as f64 - ph - 8.0).max(min_y);
                            let tx = min_x + next_rand(&mut phys.rng_seed) * (max_x - min_x);
                            let ty = min_y + next_rand(&mut phys.rng_seed) * (max_y - min_y);
                            phys.roam_target = Some((tx, ty));
                        }
                        if let Some((tx, ty)) = phys.roam_target {
                            let dx = tx - phys.pos_x;
                            let dy = ty - phys.pos_y;
                            let dist = (dx * dx + dy * dy).sqrt();
                            if dist < 12.0 {
                                phys.roam_target = None;
                                let pause_ms = 2600 + (next_rand(&mut phys.rng_seed) * 3200.0) as u64;
                                phys.roam_wait_until = Some(now + Duration::from_millis(pause_ms));
                            } else {
                                let speed = (dist * 0.75).clamp(48.0, 135.0);
                                phys.bob_phase += dt * 2.6;
                                let bob = phys.bob_phase.sin() * 14.0 * dt;
                                phys.pos_x += (dx / dist) * speed * dt;
                                phys.pos_y += (dy / dist) * speed * dt + bob;
                                next_move = Some((phys.pos_x.round() as i32, phys.pos_y.round() as i32));
                            }
                        }
                    }
                }
            }

            if let Some((mx, my)) = next_move {
                if mx != pos.x || my != pos.y {
                    let _ = pet_win.set_position(tauri::Position::Physical(
                        tauri::PhysicalPosition::new(mx, my),
                    ));
                }
            }

            let near = interactive || moving_actively || (nx >= -0.25 && nx <= 1.25 && ny >= -0.25 && ny <= 1.25);
            std::thread::sleep(Duration::from_millis(if moving_actively || interactive { 16 } else if near { 24 } else { 55 }));
        }
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(|s| s.as_str()) == Some("--watchdog") {
        if let Some(pid) = args.get(2).and_then(|s| s.parse::<u32>().ok()) {
            wait_for_process_exit(pid);
            restore_persisted_hidden_hwnds();
        }
        return;
    }

    let Some(instance_guard) = acquire_single_instance() else {
        return;
    };
    restore_persisted_hidden_hwnds();
    let prev_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        restore_persisted_hidden_hwnds();
        prev_hook(info);
    }));
    spawn_taskbar_watchdog();
    let wake_raw = instance_guard.wake_event_raw();

    let initial_cfg = load_config();
    let initial_picked: HashSet<String> = initial_cfg
        .saved_apps
        .iter()
        .map(|a| exe_match_key(&a.exe_path))
        .collect();
    let shutting_down = Arc::new(AtomicBool::new(false));
    let picking_mode = Arc::new(AtomicBool::new(false));
    let state = AppState {
        config: Mutex::new(initial_cfg),
        expanded: Mutex::new(false),
        slim_count: Mutex::new(0),
        picked_exes: Mutex::new(initial_picked),
        clipboard_history: Mutex::new(Vec::new()),
        clipboard_images: Mutex::new(Vec::new()),
        lan_bridge: lan_bridge::LanBridgeManager::new(),
        icon_cache: Mutex::new(HashMap::new()),
        hidden_hwnds: Mutex::new(HashMap::new()),
        shutting_down: shutting_down.clone(),
        picking_mode,
        drag_offset: Mutex::new(None),
        slim_resize: Mutex::new(None),
        stage_metrics: Mutex::new(None),
        transition_active: Arc::new(AtomicBool::new(false)),
        wake_event_raw: wake_raw,
        pet_detached: Mutex::new(false),
        pet_id: Mutex::new("muse-jolly".to_string()),
        pet_positioned: Mutex::new(false),
        pet_roam: Arc::new(AtomicBool::new(false)),
        pet_drag: Mutex::new(None),
        pet_physics: Mutex::new(PetPhysicsState::default()),
        live2d_detached: Mutex::new(false),
        live2d_id: Mutex::new(String::new()),
        live2d_positioned: Mutex::new(false),
        pet_html_cache: Mutex::new(HashMap::new()),
    };

    let app = tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            get_initial_state,
            get_runtime_snapshot,
            reload_config,
            open_config_dir,
            quit_app,
            get_app_menu_items,
            hide_app_menu,
            show_app_menu,
            reload_main_ui,
            list_taskbar_windows,
            set_expanded,
            commit_dock_transition,
            open_flyout_window,
            close_flyout_window,
            toggle_edge,
            set_dock_mode,
            set_hover_expand,
            update_slim_count,
            set_saved_view_mode,
            set_saved_section_height,
            begin_slim_resize,
            update_slim_resize,
            end_slim_resize,
            reset_slim_height,
            set_slim_quick_actions,
            set_persona_theme,
            set_persona_watermark,
            set_persona_custom_image,
            set_pinned,
            set_theme,
            set_accent_color,
            set_theme_effect,
            set_glass_mode,
            set_glass_opacity,
            drag_pill_to_cursor,
            save_dock_position,
            begin_panel_drag,
            drag_panel_to_cursor,
            end_panel_drag,
            add_saved_app,
            pick_apps_batch,
            revoke_picked_app,
            start_window_pick,
            update_saved_app,
            remove_saved_app,
            reorder_saved_apps,
            activate_or_launch,
            wake_or_focus_app,
            focus_taskbar_window,
            toggle_taskbar_window,
            toggle_window_topmost,
            minimize_target_window,
            close_target_window,
            capture_window_layout,
            restore_window_layout,
            launch_all_saved,
            set_autostart,
            set_active_tab,
            add_workspace_group,
            remove_workspace_group,
            get_clipboard_history,
            copy_to_clipboard,
            remove_clipboard_item,
            clear_clipboard_history,
            add_snippet,
            update_snippet,
            remove_snippet,
            add_quick_action,
            update_quick_action,
            remove_quick_action,
            check_quick_actions_status,
            run_quick_action,
            save_quick_note,
            add_todo,
            toggle_todo,
            remove_todo,
            clear_completed_todos,
            get_clipboard_images,
            copy_clipboard_image,
            remove_clipboard_image,
            clear_clipboard_images,
            scan_qr_from_clipboard,
            scan_qr_from_clipboard_image,
            scan_qr_from_screen,
            scan_qr_from_png_base64,
            open_external_url,
            get_media_info_cmd,
            media_control_cmd,
            list_audio_sessions_cmd,
            set_app_volume_cmd,
            set_app_mute_cmd,
            get_lan_bridge_status,
            start_lan_bridge_cmd,
            stop_lan_bridge_cmd,
            get_pet_state,
            open_pet_window,
            close_pet_window,
            resize_pet_window,
            set_pet_roam,
            get_pet_roam,
            begin_pet_drag,
            drag_pet_to_cursor,
            end_pet_drag,
            fetch_clean_pet_html,
            list_live2d_models,
            load_live2d_model,
            import_live2d_model_from_dir,
            import_live2d_model_files,
            delete_live2d_model,
            open_live2d_models_dir,
            get_live2d_motion_overrides,
            reload_live2d_window,
            get_live2d_state,
            open_live2d_window,
            close_live2d_window,
            resize_live2d_window,
        ])
        .setup(move |app| {
            setup_tray(app.handle())?;
            let state = app.state::<AppState>();
            sync_saved_apps_taskbar_visibility(&state);

            let initial_dark = state.config.lock().unwrap().theme != "light";
            for label in ["main", "flyout", "ctxmenu", "pet", "live2d"] {
                if let Some(w) = app.get_webview_window(label) {
                    if let Ok(hwnd) = w.hwnd() {
                        install_frameless_subclass(hwnd.0 as isize);
                        set_window_liquid_glass(hwnd.0 as isize, false, initial_dark);
                    }
                }
            }

            if let Some(window) = app.get_webview_window("main") {
                let cfg = state.config.lock().unwrap().clone();
                apply_window_geometry(&window, &state, &cfg, false, 0);
                let _ = window.show();
                if let Ok(hwnd) = window.hwnd() {
                    set_window_liquid_glass(hwnd.0 as isize, false, cfg.theme != "light");
                }
            }

            spawn_collapsed_hittest_watcher(app.handle().clone());
            spawn_pet_motion_and_hittest_watcher(app.handle().clone());

            let app_handle = app.handle().clone();
            let stop_flag = state.shutting_down.clone();
            std::thread::spawn(move || {
                while !stop_flag.load(Ordering::Relaxed) {
                    std::thread::sleep(Duration::from_millis(2000));
                    if stop_flag.load(Ordering::Relaxed) {
                        break;
                    }
                    let state = app_handle.state::<AppState>();
                    sync_saved_apps_taskbar_visibility(&state);
                }
            });

            let wake_app = app.handle().clone();
            let wake_stop = state.shutting_down.clone();
            std::thread::spawn(move || {
                while !wake_stop.load(Ordering::Relaxed) {
                    if wait_for_wake_event(wake_raw, 400) && !wake_stop.load(Ordering::Relaxed) {
                        let st = wake_app.state::<AppState>();
                        set_expanded_internal(&wake_app, &st, true);
                    }
                }
            });

            let cfg_app = app.handle().clone();
            let cfg_stop = state.shutting_down.clone();
            let cfg_path = config_file_path();
            std::thread::spawn(move || {
                let mut last_seen_fp = config_file_fingerprint(&cfg_path);
                while !cfg_stop.load(Ordering::Relaxed) {
                    std::thread::sleep(Duration::from_millis(2000));
                    if cfg_stop.load(Ordering::Relaxed) {
                        break;
                    }
                    let cur_fp = config_file_fingerprint(&cfg_path);
                    if cur_fp.is_some() && cur_fp != last_seen_fp {
                        if cur_fp == last_saved_fingerprint() {
                            last_seen_fp = cur_fp;
                            continue;
                        }
                        std::thread::sleep(Duration::from_millis(120));
                        let st = cfg_app.state::<AppState>();
                        let _ = reload_config_from_disk(&cfg_app, &st);
                        last_seen_fp = config_file_fingerprint(&cfg_path);
                    }
                }
            });

            let clip_app = app.handle().clone();
            let clip_stop = state.shutting_down.clone();
            std::thread::spawn(move || {
                let mut last_seq = get_clipboard_sequence_number();
                while !clip_stop.load(Ordering::Relaxed) {
                    std::thread::sleep(Duration::from_millis(750));
                    if clip_stop.load(Ordering::Relaxed) {
                        break;
                    }
                    let seq = get_clipboard_sequence_number();
                    if seq != last_seq {
                        last_seq = seq;
                        if let Some(text) = get_clipboard_text() {
                            let st = clip_app.state::<AppState>();
                            let now = SystemTime::now()
                                .duration_since(UNIX_EPOCH)
                                .map(|d| d.as_secs())
                                .unwrap_or(0);
                            let list = {
                                let mut guard = st.clipboard_history.lock().unwrap();
                                guard.retain(|e| e.content != text);
                                guard.insert(
                                    0,
                                    ClipboardEntry {
                                        id: generate_id(),
                                        content: text,
                                        timestamp: now,
                                    },
                                );
                                guard.truncate(60);
                                guard.clone()
                            };
                            let _ = clip_app.emit_to("main", "clipboard-updated", &list);
                        } else if let Some((w, h, rgba)) = get_clipboard_image_rgba() {
                            let _ = push_clipboard_image_rgba(&clip_app, w, h, rgba);
                        }
                    }
                }
            });
            Ok(())
        })
        .on_window_event(|window, event| match event {
            WindowEvent::CloseRequested { api, .. } => {
                if window.label() == "pet" {
                    api.prevent_close();
                    let app = window.app_handle();
                    let state = app.state::<AppState>();
                    close_pet_window_internal(app, &state);
                } else if window.label() == "live2d" {
                    api.prevent_close();
                    let app = window.app_handle();
                    let state = app.state::<AppState>();
                    close_live2d_window_internal(app, &state);
                }
            }
            WindowEvent::ScaleFactorChanged { .. } => {
                if window.label() != "main" {
                    return;
                }
                let app = window.app_handle();
                let state = app.state::<AppState>();
                if state.drag_offset.lock().unwrap().is_some()
                    || state.slim_resize.lock().unwrap().is_some()
                    || state.transition_active.load(Ordering::Relaxed)
                {
                    return;
                }
                let (cfg, expanded, slim_count) = {
                    let cfg = state.config.lock().unwrap().clone();
                    let expanded = *state.expanded.lock().unwrap();
                    let slim_count = *state.slim_count.lock().unwrap();
                    (cfg, expanded, slim_count)
                };
                if let Some(main_win) = app.get_webview_window("main") {
                    apply_window_geometry(&main_win, &state, &cfg, expanded, slim_count);
                }
            }
            WindowEvent::Focused(false) => {
                let label = window.label().to_string();
                if label != "main" && label != "flyout" {
                    return;
                }
                let app = window.app_handle().clone();
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_millis(90));
                    let main_focused = app
                        .get_webview_window("main")
                        .and_then(|w| w.is_focused().ok())
                        .unwrap_or(false);
                    let flyout_focused = app
                        .get_webview_window("flyout")
                        .and_then(|w| w.is_focused().ok())
                        .unwrap_or(false);
                    if !main_focused && !flyout_focused {
                        hide_flyout_window(&app);
                        let state = app.state::<AppState>();
                        let should_collapse = {
                            let expanded = *state.expanded.lock().unwrap();
                            let pinned = state.config.lock().unwrap().pinned;
                            let picking = state.picking_mode.load(Ordering::Relaxed);
                            let dragging = state.drag_offset.lock().unwrap().is_some();
                            let slim_resizing = state.slim_resize.lock().unwrap().is_some();
                            expanded && !pinned && !picking && !dragging && !slim_resizing
                        };
                        if should_collapse {
                            set_expanded_internal(&app, &state, false);
                        }
                    }
                });
            }
            _ => {}
        })
        .build(tauri::generate_context!())
        .expect("error while building Infinex");

    app.run(|app_handle, event| {
        if let RunEvent::Exit = event {
            let state = app_handle.state::<AppState>();
            state.shutting_down.store(true, Ordering::Relaxed);
            signal_wake_event(state.wake_event_raw);
            restore_all_hidden_windows(&state);
        }
    });
    drop(instance_guard);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slim_layout_right_and_left_overflow_stay_inside_monitor() {
        let mon = MonitorWorkArea {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
            scale: 1.0,
        };
        let mut cfg = AppConfig::default();
        cfg.dock_mode = "slim".to_string();
        cfg.edge = DockEdge::Right;
        cfg.dock_y_ratio = 0.5;
        let right = compute_slim_layout_for_monitor(&cfg, 6, mon);
        assert!(right.win_x <= right.shell_x);
        assert!(right.win_x >= mon.left);
        assert!(right.shell_x + right.shell_w <= right.win_x + right.win_w);
        assert_eq!(right.padding.right, 0.0);
        assert!(right.padding.left > 0.0);
        assert!(right.padding.top > 0.0);
        assert!(right.padding.bottom > 0.0);

        cfg.edge = DockEdge::Left;
        let left = compute_slim_layout_for_monitor(&cfg, 6, mon);
        assert_eq!(left.win_x, left.shell_x);
        assert_eq!(left.padding.left, 0.0);
        assert!(left.padding.right > 0.0);
        assert!(left.win_x + left.win_w <= mon.right);
    }

    #[test]
    fn slim_layout_clamps_padding_at_vertical_edges() {
        let mon = MonitorWorkArea {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
            scale: 1.0,
        };
        let mut cfg = AppConfig::default();
        cfg.dock_mode = "slim".to_string();
        cfg.edge = DockEdge::Right;
        cfg.dock_y_ratio = 0.0;
        let top_clamped = compute_slim_layout_for_monitor(&cfg, 4, mon);
        assert!(top_clamped.win_y >= mon.top);
        assert!(top_clamped.padding.top <= 6.0);
        assert!(top_clamped.shell_y >= top_clamped.win_y);

        cfg.dock_y_ratio = 1.0;
        let bottom_clamped = compute_slim_layout_for_monitor(&cfg, 4, mon);
        assert!(bottom_clamped.win_y + bottom_clamped.win_h <= mon.bottom);
        assert!(bottom_clamped.padding.bottom <= 6.0);
        assert!(bottom_clamped.shell_y + bottom_clamped.shell_h <= bottom_clamped.win_y + bottom_clamped.win_h);
    }

    #[test]
    fn dock_stage_contains_panel_slim_and_pill_inside_monitor() {
        let mon = MonitorWorkArea {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
            scale: 1.0,
        };
        let mut cfg = AppConfig::default();
        cfg.dock_y_ratio = 0.5;

        for glass in ["standard", "liquid"] {
            cfg.glass_mode = glass.to_string();
            for edge in [DockEdge::Right, DockEdge::Left] {
                cfg.edge = edge;
                let st = compute_dock_stage_for_monitor(&cfg, 6, mon);
                assert!(st.win_x >= mon.left);
                assert!(st.win_y >= mon.top);
                assert!(st.win_x + st.win_w <= mon.right);
                assert!(st.win_y + st.win_h <= mon.bottom);
                assert!(st.panel_shell_x >= st.win_x);
                assert!(st.panel_shell_x + st.panel_shell_w <= st.win_x + st.win_w);
                assert!(st.panel_shell_y >= st.win_y);
                assert!(st.panel_shell_y + st.panel_shell_h <= st.win_y + st.win_h);
                assert!(st.slim_shell_x >= st.win_x);
                assert!(st.slim_shell_x + st.slim_shell_w <= st.win_x + st.win_w);
                assert!(st.pill_hit_x >= st.win_x);
                assert!(st.pill_hit_x + st.pill_hit_w <= st.win_x + st.win_w);
            }
        }
    }

    #[test]
    fn dock_stage_clamps_to_monitor_at_vertical_extremes() {
        let mon = MonitorWorkArea {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
            scale: 1.25,
        };
        let mut cfg = AppConfig::default();
        cfg.glass_mode = "liquid".to_string();
        cfg.edge = DockEdge::Left;

        for ratio in [0.0, 1.0] {
            cfg.dock_y_ratio = ratio;
            let st = compute_dock_stage_for_monitor(&cfg, 8, mon);
            assert!(st.win_y >= mon.top);
            assert!(st.win_y + st.win_h <= mon.bottom);
            assert!(st.panel_shell_y >= st.win_y);
            assert!(st.panel_shell_y + st.panel_shell_h <= st.win_y + st.win_h);
        }
    }

    #[test]
    fn qr_decoder_handles_empty_and_blank_images() {
        assert!(decode_qr_codes_from_rgba(0, 0, &[]).is_empty());
        let blank = vec![255u8; 64 * 64 * 4];
        assert!(decode_qr_codes_from_rgba(64, 64, &blank).is_empty());
    }
}
