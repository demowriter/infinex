//! Native services shared by both Infinex shells.
use crate::{
    config::{config_file_path, exe_match_key, QuickAction, SavedApp},
    win32::*,
    AppState,
};
use std::{
    collections::{HashMap, HashSet},
    io::{Read, Write},
    net::{TcpStream, ToSocketAddrs},
    time::Duration,
};

pub(crate) fn hidden_hwnds_file_path() -> std::path::PathBuf {
    let cfg_path = config_file_path();
    cfg_path
        .parent()
        .map(|p| p.join("hidden_hwnds.txt"))
        .unwrap_or_else(|| std::env::temp_dir().join("infinex_hidden_hwnds.txt"))
}

pub(crate) fn persist_hidden_hwnds(map: &HashMap<isize, String>) {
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

pub(crate) fn restore_persisted_hidden_hwnds() {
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

pub(crate) fn spawn_taskbar_watchdog() {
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

pub(crate) fn hide_exe_from_taskbar(state: &AppState, exe_path: &str) {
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

pub(crate) fn restore_exe_to_taskbar(state: &AppState, exe_path: &str) {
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

pub(crate) fn restore_all_hidden_windows(state: &AppState) {
    let hwnds: Vec<isize> = if let Ok(mut guard) = state.hidden_hwnds.lock() {
        let list: Vec<isize> = guard.drain().map(|(hwnd, _)| hwnd).collect();
        persist_hidden_hwnds(&guard);
        list
    } else {
        Vec::new()
    };
    set_windows_taskbar_visible(&hwnds, true);
}

pub(crate) fn sync_saved_apps_taskbar_visibility(state: &AppState) {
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

pub(crate) fn activate_target(
    exe_path: &str,
    display_name: Option<&str>,
    launch_target: Option<&str>,
    args: &str,
    hide_immediately: bool,
) -> Result<String, String> {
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
        if hide_immediately {
            set_windows_taskbar_visible(&[hwnd], false);
        }
        return Ok("focused".to_string());
    }

    if is_process_running_for_exe(exe_path) {
        if launch_target.map(|s| !s.trim().is_empty()).unwrap_or(false) {
            launch_target_or_exe(exe_path, launch_target, args)?;
            std::thread::sleep(Duration::from_millis(180));
            if let Some(hwnd) = find_window_by_exe(exe_path) {
                focus_window(hwnd);
                if hide_immediately {
                    set_windows_taskbar_visible(&[hwnd], false);
                }
            } else if let Some(hwnd) = find_hidden_window_by_exe(exe_path) {
                winop_log("activate:hidden-found-with-target", hwnd);
                restore_hidden_window(hwnd);
                if hide_immediately {
                    set_windows_taskbar_visible(&[hwnd], false);
                }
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
                    if hide_immediately {
                        set_windows_taskbar_visible(&[hwnd], false);
                    }
                } else if let Some(hwnd) = hidden_hwnd {
                    winop_log("activate:tray-woke-fallback-hidden", hwnd);
                    restore_hidden_window(hwnd);
                    if hide_immediately {
                        set_windows_taskbar_visible(&[hwnd], false);
                    }
                }
            } else if let Some(hwnd) = hidden_hwnd {
                winop_log("activate:hidden-found", hwnd);
                restore_hidden_window(hwnd);
                if hide_immediately {
                    set_windows_taskbar_visible(&[hwnd], false);
                }
            } else {
                winop_log("activate:no-hidden-window->relaunch", 0);
                log_exe_windows(exe_path);
                launch_target_or_exe(exe_path, None, args)?;
            }
        }
        return Ok("woken".to_string());
    }

    launch_target_or_exe(exe_path, launch_target, args)?;
    Ok("launched".to_string())
}

pub(crate) fn matches_group(item: &SavedApp, group: &Option<String>) -> bool {
    match group.as_deref().map(str::trim) {
        Some("__auto_launch__") => item.auto_launch,
        Some(g) if !g.is_empty() => item.group == g,
        _ => true,
    }
}

pub(crate) fn encode_thumb_png_data_url(w: u32, h: u32, rgba: &[u8]) -> Option<String> {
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
    Some(format!(
        "data:image/png;base64,{}",
        BASE64.encode(&png_bytes)
    ))
}

pub(crate) fn decode_png_bytes_to_rgba(png_bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), String> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(png_bytes));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder
        .read_info()
        .map_err(|e| format!("解析图片失败: {e}"))?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader
        .next_frame(&mut buf)
        .map_err(|e| format!("读取像素失败: {e}"))?;
    let raw = &buf[..info.buffer_size()];
    let rgba: Vec<u8> = match info.color_type {
        png::ColorType::Rgba => raw.to_vec(),
        png::ColorType::Rgb => raw
            .chunks_exact(3)
            .flat_map(|c| [c[0], c[1], c[2], 255])
            .collect(),
        png::ColorType::Grayscale => raw.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::GrayscaleAlpha => raw
            .chunks_exact(2)
            .flat_map(|c| [c[0], c[0], c[0], c[1]])
            .collect(),
        _ => return Err("不支持的 PNG 色彩格式".to_string()),
    };
    Ok((info.width, info.height, rgba))
}

pub(crate) fn scan_qr_luma(w: usize, h: usize, luma: &[u8]) -> Vec<String> {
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

pub(crate) fn decode_qr_codes_from_rgba(w: u32, h: u32, rgba: &[u8]) -> Vec<String> {
    let wu = w as usize;
    let hu = h as usize;
    if wu == 0 || hu == 0 || rgba.len() < wu.saturating_mul(hu).saturating_mul(4) {
        return Vec::new();
    }
    let pixel_count = wu * hu;
    let luma: Vec<u8> = rgba[..pixel_count * 4]
        .chunks_exact(4)
        .map(|px| {
            ((77u32 * px[0] as u32 + 150u32 * px[1] as u32 + 29u32 * px[2] as u32) >> 8) as u8
        })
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

pub(crate) fn probe_http_status(url: &str) -> bool {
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
            let req =
                format!("GET {path} HTTP/1.0\r\nHost: {host_port}\r\nConnection: close\r\n\r\n");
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

pub(crate) fn execute_action(
    action: QuickAction,
    sub_id: Option<String>,
) -> Result<String, String> {
    let (exec_kind, exec_target) = if let Some(sid) = sub_id {
        let sub = action
            .actions
            .into_iter()
            .find(|s| s.id == sid)
            .ok_or_else(|| "未找到对应子动作".to_string())?;
        if sub.kind == "toggle" {
            let is_running =
                !action.status_url.trim().is_empty() && probe_http_status(&action.status_url);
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
}
