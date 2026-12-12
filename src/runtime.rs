use crate::{audio, config::*, lan_bridge, services::*, tools::Scan, win32::*};
use async_channel::Sender;
use serde::Serialize;
use std::{
    collections::{HashMap, HashSet},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc, Mutex, OnceLock,
    },
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use windows::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, WPARAM},
    System::DataExchange::AddClipboardFormatListener,
    UI::{
        Accessibility::*,
        Shell::{DefSubclassProc, SetWindowSubclass},
        WindowsAndMessaging::*,
    },
};

pub type ResultOf<T> = Result<T, String>;
pub enum Event {
    Command(String),
    Snapshot(Vec<TaskbarWindow>, HashSet<String>),
    Picked(ResultOf<Option<TaskbarWindow>>),
    Clipboard,
    Geometry,
    Message(ResultOf<String>),
    Scan(ResultOf<Option<Scan>>),
    Audio(audio::MediaInfo, Option<Vec<audio::AudioSessionInfo>>),
    Status(HashMap<String, bool>),
    Reload,
    Previews(String, Vec<(isize, String)>),
}

#[derive(Clone, Serialize)]
pub struct ClipboardEntry {
    pub id: String,
    pub timestamp: u64,
    pub content: String,
}

#[derive(Clone, Serialize)]
pub struct ClipImage {
    pub id: String,
    pub timestamp: u64,
    pub width: u32,
    pub height: u32,
    pub thumb_data_url: String,
    #[serde(skip)]
    pub png: Arc<Vec<u8>>,
}

pub struct AppState {
    pub events: Sender<Event>,
    pub picked_exes: Mutex<HashSet<String>>,
    pub hidden_hwnds: Mutex<HashMap<isize, String>>,
    pub icon_cache: Mutex<HashMap<String, Option<String>>>,
    pub clipboard_history: Mutex<Vec<ClipboardEntry>>,
    pub clipboard_images: Mutex<Vec<ClipImage>>,
    pub bridge: lan_bridge::LanBridgeManager,
    pub picking: AtomicBool,
    pub preview: bool,
    pub measure: bool,
    pub expanded: AtomicBool,
    pub media: AtomicBool,
    pub probes: Mutex<Vec<(String, String)>>,
    pub stop: AtomicBool,
    refresh: mpsc::SyncSender<()>,
    taskbar_lock: Mutex<()>,
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

impl AppState {
    pub fn start(
        cfg: &AppConfig,
        preview: bool,
        measure: bool,
        wake: isize,
        events: Sender<Event>,
    ) -> Arc<Self> {
        let (refresh, rx) = mpsc::sync_channel(1);
        let st = Arc::new(Self {
            picked_exes: Mutex::new(
                cfg.saved_apps
                    .iter()
                    .map(|a| exe_match_key(&a.exe_path))
                    .collect(),
            ),
            hidden_hwnds: Mutex::default(),
            icon_cache: Mutex::default(),
            clipboard_history: Mutex::default(),
            clipboard_images: Mutex::default(),
            bridge: lan_bridge::LanBridgeManager::new(),
            preview,
            measure,
            events,
            refresh,
            taskbar_lock: Mutex::new(()),
            picking: false.into(),
            stop: false.into(),
            expanded: false.into(),
            media: false.into(),
            probes: Mutex::default(),
        });
        if preview && !measure {
            return st;
        }
        let s = st.clone();
        thread::spawn(move || {
            while !s.stop.load(Ordering::Acquire) {
                let interval = if s.expanded.load(Ordering::Relaxed) {
                    5
                } else {
                    30
                };
                let periodic = rx.recv_timeout(Duration::from_secs(interval)).is_err();
                if s.stop.load(Ordering::Acquire) {
                    break;
                }
                if !periodic {
                    thread::sleep(Duration::from_millis(110));
                    while rx.try_recv().is_ok() {}
                }
                let targets = s.picked_exes.lock().unwrap().clone();
                if targets.is_empty() && !s.expanded.load(Ordering::Relaxed) {
                    continue;
                }
                let collapsed = !s.expanded.load(Ordering::Acquire);
                let windows =
                    taskbar_windows_matching(&s.icon_cache, collapsed.then_some(&targets));
                let running = find_running_process_match_keys(&targets);
                // Hide newly observed windows only. Reconcile occasionally if Explorer restarted.
                if !s.preview {
                    let _lock = s.taskbar_lock.lock().unwrap();
                    if s.stop.load(Ordering::Acquire) {
                        break;
                    }
                    let picked = s.picked_exes.lock().unwrap();
                    let mut tracked = s.hidden_hwnds.lock().unwrap();
                    let before = tracked.len();
                    tracked.retain(|h, _| is_window_alive(*h));
                    let mut hide = Vec::new();
                    let mut changed = before != tracked.len();
                    for w in &windows {
                        if picked.contains(&w.match_key) {
                            let new = tracked.get(&w.hwnd) != Some(&w.match_key);
                            if new {
                                tracked.insert(w.hwnd, w.match_key.clone());
                                changed = true
                            }
                            if new || periodic {
                                hide.push(w.hwnd)
                            }
                        }
                    }
                    if changed {
                        persist_hidden_hwnds(&tracked)
                    }
                    drop(tracked);
                    drop(picked);
                    if !hide.is_empty() {
                        set_windows_taskbar_visible(&hide, false)
                    }
                }
                let _ = s.events.try_send(Event::Snapshot(windows, running));
            }
        });
        let s = st.clone();
        thread::spawn(move || {
            while !s.stop.load(Ordering::Relaxed) && wake != 0 {
                if wait_for_wake_event(wake, u32::MAX) && !s.stop.load(Ordering::Relaxed) {
                    s.command("expand");
                }
            }
        });
        let s = st.clone();
        thread::spawn(move || {
            let path = config_file_path();
            let mut last = config_file_fingerprint(&path);
            while !s.stop.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_secs(2));
                let fp = config_file_fingerprint(&path);
                if fp.is_some() && fp != last {
                    last = fp;
                    if fp != last_saved_fingerprint() {
                        let _ = s.events.try_send(Event::Reload);
                    }
                }
                if s.expanded.load(Ordering::Acquire) {
                    let sessions = s
                        .media
                        .load(Ordering::Relaxed)
                        .then(audio::list_audio_sessions);
                    let _ = s
                        .events
                        .try_send(Event::Audio(audio::get_media_info(), sessions));
                    let probes = s.probes.lock().unwrap().clone();
                    if !probes.is_empty() {
                        let map = probes
                            .into_iter()
                            .map(|(id, url)| (id, probe_http_status(&url)))
                            .collect();
                        let _ = s.events.try_send(Event::Status(map));
                    }
                }
            }
        });
        st.refresh();
        st
    }
    pub fn shutdown(&self) {
        self.stop.store(true, Ordering::Release);
        if self.preview {
            return;
        }
        self.picking.store(false, Ordering::Release);
        self.refresh();
        lan_bridge::stop_lan_bridge(&self.bridge);
        let _lock = self.taskbar_lock.lock().unwrap();
        restore_all_hidden_windows(self);
    }
    pub fn refresh(&self) {
        let _ = self.refresh.try_send(());
    }
    pub fn command(&self, id: &str) {
        let _ = self.events.try_send(Event::Command(id.into()));
    }
    pub fn release(&self, path: &str) {
        let _lock = self.taskbar_lock.lock().unwrap();
        self.picked_exes
            .lock()
            .unwrap()
            .remove(&exe_match_key(path));
        if !self.preview {
            restore_exe_to_taskbar(self, path);
        }
    }
    pub fn work(&self, f: impl FnOnce() -> ResultOf<String> + Send + 'static) {
        if self.preview {
            return;
        }
        let events = self.events.clone();
        thread::spawn(move || {
            let _ = events.try_send(Event::Message(f()));
        });
    }
    fn record_clip(&self) {
        if let Some(text) = get_clipboard_text() {
            let mut guard = self.clipboard_history.lock().unwrap();
            guard.retain(|e| e.content != text);
            guard.insert(
                0,
                ClipboardEntry {
                    id: generate_id(),
                    timestamp: now(),
                    content: text,
                },
            );
            guard.truncate(60);
            let _ = self.events.try_send(Event::Clipboard);
        } else if let Some((w, h, rgba)) = get_clipboard_image_rgba() {
            let _ = self.add_image(w, h, &rgba);
        }
    }
    fn add_image(&self, w: u32, h: u32, rgba: &[u8]) -> ResultOf<()> {
        let thumb_data_url = encode_thumb_png_data_url(w, h, rgba).ok_or("无法生成缩略图")?;
        let png = Arc::new(crate::tools::encode_png(w, h, rgba)?);
        let mut images = self.clipboard_images.lock().unwrap();
        if images.first().is_some_and(|i| i.png == png) {
            return Ok(());
        }
        images.insert(
            0,
            ClipImage {
                id: generate_id(),
                width: w,
                height: h,
                timestamp: now(),
                thumb_data_url,
                png,
            },
        );
        images.truncate(24);
        let _ = self.events.try_send(Event::Clipboard);
        Ok(())
    }
    pub fn listen(self: &Arc<Self>, hwnd: isize) {
        if self.preview && !self.measure {
            return;
        }
        let (clip, rx) = mpsc::sync_channel(1);
        let _ = HOOKS.set(Hooks {
            clip,
            windows: self.refresh.clone(),
            events: self.events.clone(),
        });
        let subscribed = unsafe {
            let h = HWND(hwnd as _);
            SetWinEventHook(
                EVENT_OBJECT_DESTROY,
                EVENT_OBJECT_HIDE,
                None,
                Some(on_object),
                0,
                0,
                WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
            );
            SetWindowSubclass(h, Some(on_message), 77, 0).as_bool()
                && AddClipboardFormatListener(h).is_ok()
        };
        let s = self.clone();
        thread::spawn(move || {
            let mut seq = get_clipboard_sequence_number();
            loop {
                if subscribed {
                    if rx.recv().is_err() {
                        break;
                    }
                } else {
                    thread::sleep(Duration::from_millis(750))
                }
                if s.stop.load(Ordering::Acquire) {
                    break;
                }
                let next = get_clipboard_sequence_number();
                if next != seq {
                    seq = next;
                    thread::sleep(Duration::from_millis(25));
                    if !s.preview {
                        s.record_clip();
                    }
                }
            }
        });
    }
}

impl lan_bridge::BridgeHost for Arc<AppState> {
    fn state(&self) -> &AppState {
        self
    }
    fn texts_changed(&self, _: &[ClipboardEntry]) {
        let _ = self.events.try_send(Event::Clipboard);
    }
    fn push_png(&self, bytes: &[u8]) -> ResultOf<()> {
        let (w, h, rgba) = decode_png_bytes_to_rgba(bytes)?;
        set_clipboard_image_rgba(w, h, &rgba)?;
        self.add_image(w, h, &rgba)
    }
}

struct Hooks {
    clip: mpsc::SyncSender<()>,
    windows: mpsc::SyncSender<()>,
    events: Sender<Event>,
}
static HOOKS: OnceLock<Hooks> = OnceLock::new();

unsafe extern "system" fn on_object(
    _: HWINEVENTHOOK,
    _: u32,
    h: HWND,
    object: i32,
    child: i32,
    _: u32,
    _: u32,
) {
    if object == 0 && child == 0 && !h.0.is_null() && GetAncestor(h, GA_ROOT) == h {
        if let Some(hooks) = HOOKS.get() {
            let _ = hooks.windows.try_send(());
        }
    }
}
unsafe extern "system" fn on_message(
    h: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
    _: usize,
    _: usize,
) -> LRESULT {
    if let Some(hooks) = HOOKS.get() {
        match msg {
            WM_CLIPBOARDUPDATE => {
                let _ = hooks.clip.try_send(());
            }
            WM_DISPLAYCHANGE | WM_DPICHANGED | WM_SETTINGCHANGE => {
                let _ = hooks.events.try_send(Event::Geometry);
            }
            _ => {}
        }
    }
    DefSubclassProc(h, msg, w, l)
}

pub fn tray(events: Sender<Event>) -> Option<tray_icon::TrayIcon> {
    use tray_icon::{
        menu::{Menu, MenuEvent, MenuItem},
        Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent,
    };
    let menu = Menu::new();
    for (id, title) in [
        ("toggle", "展开 / 收起"),
        ("mode", "切换图标条 / 胶囊"),
        ("edge", "切换停靠边"),
        ("reset", "重置位置"),
        ("reload", "重新加载配置"),
        ("settings", "工作台设置"),
        ("quit", "退出 Infinex"),
    ] {
        menu.append(&MenuItem::with_id(id, title, true, None))
            .ok()?;
    }
    let tx = events.clone();
    MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
        let _ = tx.try_send(Event::Command(e.id.0));
    }));
    TrayIconEvent::set_event_handler(Some(move |e: TrayIconEvent| {
        if matches!(
            e,
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            }
        ) {
            let _ = events.try_send(Event::Command("toggle".into()));
        }
    }));
    let icon = image::load_from_memory(include_bytes!("../icons/icon.png"))
        .ok()?
        .into_rgba8();
    let (w, h) = icon.dimensions();
    TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .with_icon(Icon::from_rgba(icon.into_raw(), w, h).ok()?)
        .with_tooltip("Infinex · GPUI")
        .build()
        .ok()
}

/// Remove the default non-client margins even for narrow edge handles.
pub fn frameless(handle: isize) {
    install_frameless_subclass(handle);
    unsafe {
        let h = HWND(handle as _);
        let style = GetWindowLongW(h, GWL_STYLE) as u32;
        let _ = SetWindowLongW(h, GWL_STYLE, (style | WS_POPUP.0) as i32);
        let _ = SetWindowPos(
            h,
            None,
            0,
            0,
            0,
            0,
            SWP_NOACTIVATE | SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER,
        );
    }
}

pub fn visible(hwnd: isize, show: bool) {
    unsafe {
        let _ = ShowWindow(
            HWND(hwnd as _),
            if show { SW_SHOWNOACTIVATE } else { SW_HIDE },
        );
    }
}
