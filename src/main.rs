#![windows_subsystem = "windows"]
//! The native executable does not link Tauri, Wry or WebView2.
mod audio;
mod brand;
#[allow(dead_code)]
mod config;
mod design;
mod diagnostics;
mod dock;
mod effects;
mod forms;
mod geometry;
mod glyph;
mod input;
mod lan_bridge;
mod motion;
mod popup;
mod runtime;
#[allow(dead_code)]
mod services;
mod settings;
mod shape;
mod tools;
mod ui;
#[allow(dead_code)]
mod win32;
mod windows_page;
mod workbench;

use gpui::*;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use runtime::{AppState, ClipboardEntry};

use config::{AppConfig, DockEdge};
use win32::MonitorWorkArea;

fn hwnd(w: &Window) -> isize {
    match HasWindowHandle::window_handle(w).unwrap().as_raw() {
        RawWindowHandle::Win32(h) => h.hwnd.get(),
        _ => unreachable!(),
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct Rect {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}
impl Rect {
    fn union(self, other: Self) -> Self {
        let x = self.x.min(other.x);
        let y = self.y.min(other.y);
        Self {
            x,
            y,
            w: (self.x + self.w).max(other.x + other.w) - x,
            h: (self.y + self.h).max(other.y + other.h) - y,
        }
    }
    fn relative_to(self, stage: Self, scale: f32) -> Bounds<Pixels> {
        let units = |v: i32| px(v as f32 / scale);
        Bounds::new(
            point(units(self.x - stage.x), units(self.y - stage.y)),
            size(units(self.w), units(self.h)),
        )
    }
    fn options(self, scale: f64) -> WindowOptions {
        let logical = |v: i32| px((v as f64 / scale) as f32);
        let bounds = Bounds::new(
            point(logical(self.x), logical(self.y)),
            size(logical(self.w), logical(self.h)),
        );
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            kind: WindowKind::PopUp,
            titlebar: None,
            window_min_size: Some(size(px(1.), px(1.))),
            is_resizable: false,
            is_minimizable: false,
            is_movable: false,
            focus: false,
            window_background: WindowBackgroundAppearance::Transparent,
            ..Default::default()
        }
    }
    // WM_SIZE must reach GPUI after the view update has released the window.
    // Otherwise the swap chain resizes while GPUI still lays out the old viewport.
    fn apply(self, handle: isize, executor: &ForegroundExecutor) {
        executor
            .spawn(async move {
                win32::set_window_bounds_atomic(handle, self.x, self.y, self.w, self.h);
            })
            .detach();
    }
}
fn monitor(cfg: &AppConfig) -> MonitorWorkArea {
    cfg.monitor_anchor
        .map(|(x, y)| win32::get_monitor_work_area_for_point(x, y))
        .unwrap_or_else(win32::get_primary_monitor_work_area)
}
fn placement(cfg: &AppConfig, mon: MonitorWorkArea, expanded: bool, count: usize) -> Rect {
    placement_as(cfg, mon, expanded, count, cfg.dock_mode == "slim")
}
fn placement_as(
    cfg: &AppConfig,
    mon: MonitorWorkArea,
    expanded: bool,
    count: usize,
    slim: bool,
) -> Rect {
    let scale = mon.scale.max(0.5);
    let units = |n: i32| (scale * n as f64).round() as i32;
    use geometry::*;
    let width = (mon.right - mon.left).max(1);
    let height = (mon.bottom - mon.top).max(1);
    let (w, h, gap, margin) = if expanded {
        let pad = units(12);
        let raw_h = EXPANDED_H.min((height as f64 / scale - 24.).max(320.));
        (
            units(EXPANDED_W as i32) - pad,
            (raw_h * scale).round() as i32 - pad,
            units(10),
            units(6) + units(8),
        )
    } else if slim {
        let h = slim_logical_height(cfg, count, height as f64 / scale);
        (
            units(slim_logical_width(cfg.slim_cols) as i32) + units(shape::BLEED as i32),
            (h * scale).round() as i32,
            units(4),
            units(6),
        )
    } else {
        (
            units(COLLAPSED_W as i32),
            units(COLLAPSED_H as i32),
            0,
            units(6),
        )
    };
    let gap = gap.min(width / 4);
    let margin = margin.min(height / 4);
    let w = w.min(width - gap * 2);
    let h = h.min(height - margin * 2);
    let x = if cfg.edge == DockEdge::Left {
        mon.left + gap
    } else {
        mon.right - gap - w
    };
    let y = (mon.top + (height as f64 * cfg.dock_y_ratio).round() as i32 - h / 2)
        .clamp(mon.top + margin, mon.bottom - margin - h);
    Rect { x, y, w, h }
}
// Retain one swap chain during morphs. The visible and hit-tested area is the
// rounded Win32 region, never the transparent remainder of this rectangle.
fn dock_stage(cfg: &AppConfig, mon: MonitorWorkArea, count: usize) -> Rect {
    placement(cfg, mon, true, count)
        .union(placement_as(cfg, mon, false, count, false))
        .union(placement_as(cfg, mon, false, count, true))
}
fn error(text: &str) {
    use windows::{
        core::{w, PCWSTR},
        Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR},
    };
    let msg: Vec<u16> = text.encode_utf16().chain([0]).collect();
    unsafe {
        MessageBoxW(
            None,
            PCWSTR(msg.as_ptr()),
            w!("Infinex · GPUI"),
            MB_ICONERROR,
        );
    }
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let watcher = args.get(1).map(String::as_str);
    if matches!(watcher, Some("--watchdog" | "--measure-watch")) {
        if let Some(pid) = args.get(2).and_then(|p| p.parse().ok()) {
            win32::wait_for_process_exit(pid);
            if watcher == Some("--watchdog") {
                services::restore_persisted_hidden_hwnds();
            }
        }
        return;
    }
    let bench = args.iter().any(|a| a == "--bench-effects");
    let check = bench || args.iter().any(|a| a == "--check-ui");
    let measure = check || args.iter().any(|a| a == "--measure");
    let preview = measure || args.iter().any(|a| a == "--preview");
    if measure && !check {
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::process::Command::new(exe)
                .arg("--measure-watch")
                .arg(std::process::id().to_string())
                .spawn();
        }
    }
    let guard = if preview {
        None
    } else {
        let Some(g) = win32::acquire_single_instance() else {
            return;
        };
        services::restore_persisted_hidden_hwnds();
        services::spawn_taskbar_watchdog();
        Some(g)
    };
    let cfg = if preview {
        dock::preview_config()
    } else {
        let path = config::config_file_path();
        if path.exists() {
            match config::load_config_strict(&path) {
                Ok(c) => c,
                Err(e) => {
                    error(&e);
                    return;
                }
            }
        } else {
            AppConfig::default()
        }
    };
    let wake = guard.as_ref().map_or(0, |g| g.wake_event_raw());
    let (tx, rx) = async_channel::unbounded();
    let st = AppState::start(&cfg, preview, measure, wake, tx);
    let native = st.clone();
    gpui_platform::application().run(move |cx| {
        let mon = monitor(&cfg);
        let rect = dock_stage(&cfg, mon, 0);
        if measure && !check {
            cx.spawn(async move |cx| {
                cx.background_executor()
                    .timer(std::time::Duration::from_secs(36))
                    .await;
                cx.update(|cx| cx.quit());
            })
            .detach();
        }
        let mut opts = rect.options(mon.scale);
        opts.show = !measure;
        if preview && !measure {
            opts.kind = WindowKind::Normal;
        }
        let task = cx.open_window(opts, move |w, cx| {
            w.set_window_title(if preview {
                "Infinex GPUI Preview"
            } else {
                "Infinex GPUI"
            });
            let h = hwnd(w);
            w.on_window_should_close(cx, |_, cx| {
                cx.quit();
                true
            });
            runtime::frameless(h);
            rect.apply(h, cx.foreground_executor());
            cx.new(|cx| dock::Dock::new(cfg, native, rx, w, cx))
        });
        cx.spawn(async move |cx| match task.await {
            Ok(dock) if bench => {
                if let Err(e) = diagnostics::bench_effects(dock, cx).await {
                    eprintln!("bench: {e}");
                    std::process::exit(2)
                }
                cx.update(|cx| cx.quit());
            }
            Ok(dock) if check => {
                if let Err(e) = diagnostics::check(dock, cx).await {
                    eprintln!("GPUI regression: {e}");
                    std::process::exit(2)
                }
                cx.update(|cx| cx.quit());
            }
            Ok(_) => {}
            Err(e) => {
                if measure {
                    eprintln!("{e}");
                    std::process::exit(3)
                }
                error(&format!("GPUI 窗口创建失败 · {e}"));
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
    });
    st.shutdown();
    if wake != 0 {
        win32::signal_wake_event(wake)
    }
    drop(guard);
}

#[cfg(test)]
mod tests {
    use super::{placement, AppConfig, DockEdge, MonitorWorkArea};
    #[test]
    fn native_shell_excludes_webview_padding() {
        let cfg = AppConfig {
            edge: DockEdge::Right,
            ..Default::default()
        };
        let mon = MonitorWorkArea {
            left: 0,
            right: 2560,
            top: 0,
            bottom: 1410,
            scale: 1.75,
        };
        let r = placement(&cfg, mon, true, 0);
        assert_eq!((r.w, r.h), (707, 1099));
        assert_eq!(mon.right - r.x - r.w, 18);
        for cols in 1..=3 {
            let cfg = AppConfig {
                dock_mode: "slim".into(),
                slim_cols: cols,
                ..Default::default()
            };
            let width = placement(&cfg, mon, false, 4).w
                - (crate::shape::BLEED * mon.scale as f32).round() as i32;
            assert_eq!(width, [109, 182, 256][cols as usize - 1]);
        }
    }
    #[test]
    fn placement_stays_in_work_area() {
        for scale in [1., 1.25, 1.5, 1.75, 2.] {
            let m = MonitorWorkArea {
                left: -1920,
                right: 0,
                top: -210,
                bottom: 842,
                scale,
            };
            for edge in [DockEdge::Left, DockEdge::Right] {
                for ratio in [0., 0.45, 1.] {
                    for expanded in [false, true] {
                        for dock_mode in ["slim", "pill"] {
                            let cfg = AppConfig {
                                edge,
                                dock_y_ratio: ratio,
                                dock_mode: dock_mode.into(),
                                slim_cols: 3,
                                ..Default::default()
                            };
                            let r = placement(&cfg, m, expanded, 99);
                            let stage = super::dock_stage(&cfg, m, 99);
                            assert_eq!(stage.union(r), stage);
                            let mut other = cfg.clone();
                            other.dock_mode =
                                if dock_mode == "pill" { "slim" } else { "pill" }.into();
                            assert_eq!(stage, super::dock_stage(&other, m, 99));
                            assert!(
                                r.x >= m.left
                                    && r.x + r.w <= m.right
                                    && r.y >= m.top
                                    && r.y + r.h <= m.bottom
                            );
                        }
                    }
                }
            }
        }
    }
}
