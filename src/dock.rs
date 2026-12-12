use crate::design as css;
use crate::{
    audio,
    config::*,
    forms::Form,
    hwnd,
    input::{Edited, Input, Submit},
    monitor, placement,
    runtime::{self, AppState, Event, ResultOf},
    settings::Crop,
    tools::{self, Source},
    ui::*,
    win32::*,
    Rect,
};
use gpui::{prelude::*, *};
use std::{
    collections::{HashMap, HashSet},
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
    time::{Duration, Instant},
};

pub const PAGES: [(&str, &str); 5] = [
    ("windows", "窗口"),
    ("clipboard", "剪贴"),
    ("actions", "快捷"),
    ("tools", "工具"),
    ("notes", "便签"),
];
pub const QUICK: [(&str, &str); 6] = [
    ("pick", "拾取"),
    ("qr", "扫码"),
    ("clipboard", "剪贴"),
    ("notes", "便签"),
    ("actions", "快捷"),
    ("launch_all", "启动"),
];
pub type Cx<'a> = Context<'a, Dock>;

/// Read only the user's appearance and shortcuts. No real note, history or command data in previews.
pub fn preview_config() -> AppConfig {
    let source = load_config();
    AppConfig {
        edge: DockEdge::Left,
        monitor_anchor: None,
        active_tab: "windows".into(),
        quick_note: String::new(),
        todos: vec![],
        snippets: vec![],
        quick_actions: vec![],
        ..source
    }
}
pub struct Dock {
    pub cfg: AppConfig,
    pub(crate) brand: Entity<crate::brand::Brand>,
    pub st: Arc<AppState>,
    pub expanded: bool,
    pub page: String,
    pub inputs: HashMap<&'static str, Entity<Input>>,
    pub form: Option<Form>,
    pub wins: Vec<TaskbarWindow>,
    pub running: HashSet<String>,
    pub group: Option<String>,
    pub selected: HashSet<String>,
    pub grid: bool,
    pub reverse: bool,
    pub search: bool,
    pub saved_open: bool,
    pub clips: usize,
    pub action_filter: &'static str,
    pub backdrop: crate::settings::Backdrop,
    pub todos: bool,
    pub tool: String,
    pub status: HashMap<String, bool>,
    pub output: String,
    pub generated: Vec<String>,
    pub media: Option<audio::MediaInfo>,
    pub volume_drag: Option<u32>,
    pub sessions: Vec<audio::AudioSessionInfo>,
    pub scan: Option<tools::Scan>,
    pub generated_qr: Option<String>,
    pub scanning: bool,
    pub crop: Option<Crop>,
    pub auto: bool,
    pub hover: Option<String>,
    pub popup: Arc<AtomicU64>,
    pub popup_active: Arc<std::sync::atomic::AtomicBool>,
    pub focus: FocusHandle,
    pub drag: bool,
    pub rect: Rect,
    pub stage: Rect,
    pub hint: Option<(String, f32)>,
    pub meter: Option<Entity<crate::motion::Meter>>,
    slim_transition: Entity<crate::brand::Brand>,
    pub bounce: Option<(usize, Instant)>,
    foreground: ForegroundExecutor,
    pub toast: String,
    pub notice_id: u64,
    pub anim: Instant,
    pub list_enter: Option<Instant>,
    pub reorder: Option<(Instant, HashMap<String, usize>)>,
    pub hold: Option<(&'static str, Instant)>,
    pub wave: crate::motion::CardWave,
    pub(crate) pointer: Entity<crate::motion::PointerFx>,
    pub lens_watch: Option<Task<()>>,
    pub lens: crate::motion::Lens,
    pill: crate::motion::Spring,
    pill_enter: Option<Instant>,
    pill_width: f32,
    pub shape: crate::shape::Shape,
    morph: Option<(Instant, bool, Rect)>,
    morph_from: f32,
    compact_switch: Option<(Instant, Rect)>,

    tab_move: Option<(Instant, usize)>,
    pub effect: Option<Entity<crate::effects::Atmosphere>>,
    pub clock: Option<Task<()>>,
    pub time_result: String,
    pub modal: bool,
    pub appearance_open: bool,
    pub hub: Option<crate::settings::Hub>,
    pub gemini_preview: usize,
    pub adjusting_alpha: bool,
    pub last_fp: Option<ConfigFingerprint>,
    _tray: Option<tray_icon::TrayIcon>,
    saving: Option<Task<()>>,
}
impl Dock {
    pub fn new(
        cfg: AppConfig,
        st: Arc<AppState>,
        rx: async_channel::Receiver<Event>,
        w: &mut Window,
        cx: &mut Cx,
    ) -> Self {
        let preview = st.preview;
        let page = cfg.active_tab.clone();
        let mut inputs = HashMap::new();
        for (key, hint, h) in [
            ("find", "搜索已记忆的应用或路径", 34.),
            ("picker", "搜索窗口名称、标题或路径", 34.),
            ("clip", "搜索内容、片段名称或标签", 34.),
            ("action", "搜索快捷入口与脚本", 34.),
            ("note", "在这里随手记录，输入后自动保存…", 304.),
            ("todo", "添加待办，按回车确认", 36.),
            ("json", "输入 JSON 或带转义的字符串", 306.),
            ("time", "时间戳或 2026-12-12 09:30:00", 36.),
            ("codec", "输入需要转换的内容", 144.),
            ("codec-out", "转换结果", 144.),
            ("qr", "输入网址或文字生成二维码", 64.),
            ("accent", "#70B8FF", 34.),
        ] {
            let initial = if key == "note" { &cfg.quick_note } else { "" };
            let input = Input::new(hint, initial, h, cx);
            cx.subscribe(&input, move |d, i, _: &Edited, cx| {
                if key == "note" {
                    d.cfg.quick_note = i.read(cx).value.clone();
                    d.saving = Some(cx.spawn(async move |this, cx| {
                        cx.background_executor()
                            .timer(Duration::from_millis(350))
                            .await;
                        let _ = this.update(cx, |d, c| {
                            d.save();
                            d.saving = None;
                            c.notify()
                        });
                    }));
                }
                cx.notify()
            })
            .detach();
            if key == "todo" {
                cx.subscribe(&input, |d, _, _: &Submit, c| d.add_todo(c))
                    .detach()
            }
            inputs.insert(key, input);
        }
        let focus = cx.focus_handle();
        w.focus(&focus, cx);
        st.listen(hwnd(w));
        let tray = if preview {
            None
        } else {
            runtime::tray(st.events.clone())
        };
        let expanded = preview && !st.measure;
        let rect = placement(&cfg, monitor(&cfg), expanded, 0);
        let stage = crate::dock_stage(&cfg, monitor(&cfg), 0);
        let (wins, running) = if expanded {
            let keys = st.picked_exes.lock().unwrap().clone();
            let windows = list_taskbar_windows(&st.icon_cache)
                .into_iter()
                .filter(|w| keys.contains(&w.match_key))
                .collect();
            (windows, find_running_process_match_keys(&keys))
        } else {
            (Vec::new(), HashSet::new())
        };
        let brand = cx.new(|c| crate::brand::Brand::new(!expanded, c));
        let d = Self {
            brand,
            cfg,
            st,
            page,
            focus,
            inputs,
            _tray: tray,
            rect,
            stage,
            hint: None,
            bounce: None,
            meter: None,
            slim_transition: cx.new(|c| crate::brand::Brand::new(true, c)),
            running,
            expanded,
            foreground: cx.foreground_executor().clone(),
            form: None,
            wins,
            group: Some("__auto_launch__".into()),
            selected: HashSet::new(),
            grid: false,
            reverse: false,
            search: false,
            saved_open: true,
            clips: 0,
            action_filter: "all",
            backdrop: Default::default(),
            todos: true,
            tool: "json".into(),
            status: HashMap::new(),
            output: String::new(),
            generated: vec![],
            media: None,
            volume_drag: None,
            sessions: vec![],
            scan: None,
            generated_qr: None,
            scanning: false,
            crop: None,
            auto: if preview {
                is_autostart_enabled()
            } else {
                autostart_is_current_exe()
            },
            popup: Arc::default(),
            popup_active: Arc::default(),
            hover: None,
            drag: false,
            toast: String::new(),
            notice_id: 0,
            clock: None,
            effect: None,
            time_result: String::new(),
            anim: Instant::now(),
            list_enter: None,
            reorder: None,
            hold: None,
            wave: Default::default(),
            pointer: cx.new(|_| Default::default()),
            lens_watch: None,
            lens: Default::default(),
            pill: Default::default(),
            pill_enter: None,
            pill_width: css::PILL_W,
            shape: Default::default(),
            morph: None,
            morph_from: 0.,
            compact_switch: None,

            tab_move: None,
            modal: false,
            appearance_open: false,
            hub: None,
            gemini_preview: 2,
            adjusting_alpha: false,
            saving: None,
            last_fp: if preview {
                None
            } else {
                config_file_fingerprint(&config_file_path())
            },
        };
        cx.on_app_quit(|d, _| {
            d.flush();
            async {}
        })
        .detach();
        d.style(w);
        cx.spawn_in(w, async move |this, cx| {
            while let Ok(event) = rx.recv().await {
                if this.update_in(cx, |d, w, c| d.event(event, w, c)).is_err() {
                    break;
                }
            }
        })
        .detach();
        cx.observe_window_activation(w, |d, w, c| {
            if d.expanded && !w.is_window_active() && !d.modal {
                c.spawn_in(w, async move |this, cx| {
                    cx.background_executor()
                        .timer(Duration::from_millis(140))
                        .await;
                    let _ = this.update_in(cx, |d, w, c| {
                        if !w.is_window_active()
                            && d.expanded
                            && !d.cfg.pinned
                            && !d.st.preview
                            && !d.drag
                            && !d.modal
                            && !d.scanning
                            && !d.popup_active.load(Ordering::Relaxed)
                            && !d.st.picking.load(Ordering::Relaxed)
                            && d.form.is_none()
                        {
                            d.expand(false, w, c);
                        }
                    });
                })
                .detach()
            }
        })
        .detach();
        d.sync_background();
        d
    }
    pub fn style(&self, w: &Window) {
        w.set_background_appearance(if self.cfg.glass_mode != "liquid" {
            WindowBackgroundAppearance::Blurred
        } else {
            WindowBackgroundAppearance::Transparent
        });
    }
    pub fn sync_background(&self) {
        self.st.expanded.store(self.expanded, Ordering::Release);
        self.st.media.store(
            self.expanded && self.page == "tools" && self.tool == "media",
            Ordering::Release,
        );
        *self.st.probes.lock().unwrap() = if self.expanded && self.page == "actions" {
            self.cfg
                .quick_actions
                .iter()
                .filter(|a| !a.status_url.trim().is_empty())
                .map(|a| (a.id.clone(), a.status_url.clone()))
                .collect()
        } else {
            vec![]
        };
    }
    pub fn text(&self, key: &str, cx: &App) -> String {
        self.inputs[key].read(cx).value.clone()
    }
    pub fn set_text(&self, key: &str, value: String, cx: &mut App) {
        self.inputs[key].update(cx, |i, c| i.set(value, c))
    }
    pub fn save(&mut self) {
        self.sync_background();
        if self.st.preview {
            return;
        }
        let path = config_file_path();
        if config_file_fingerprint(&path) != self.last_fp {
            self.toast = "配置已被外部修改，请先重新加载".into();
            return;
        }
        match save_config(&self.cfg) {
            Ok(()) => self.last_fp = last_saved_fingerprint(),
            Err(e) => self.toast = e,
        }
    }
    fn reload(&mut self, w: &mut Window, c: &mut Cx) {
        if self.st.preview {
            return;
        }
        let path = config_file_path();
        match load_config_strict(&path) {
            Ok(cfg) => {
                let keys: HashSet<_> = cfg
                    .saved_apps
                    .iter()
                    .map(|a| exe_match_key(&a.exe_path))
                    .collect();
                for a in &self.cfg.saved_apps {
                    if !keys.contains(&exe_match_key(&a.exe_path)) {
                        self.st.release(&a.exe_path)
                    }
                }
                self.st.picked_exes.lock().unwrap().extend(keys);
                self.set_text("note", cfg.quick_note.clone(), c);
                self.cfg = cfg;
                self.last_fp = config_file_fingerprint(&path);
                self.st.refresh();
                self.style(w);
                self.reflow(w);
                self.sync_background();
                self.notify("配置已重新加载", c);
            }
            Err(e) => self.notify(e, c),
        }
    }
    pub fn notify(&mut self, text: impl Into<String>, c: &mut Cx) {
        self.toast = text.into();
        self.notice_id += 1;
        let id = self.notice_id;
        c.notify();
        c.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(2900))
                .await;
            let _ = this.update(cx, |d, c| {
                if d.notice_id == id {
                    d.toast.clear();
                    c.notify()
                }
            });
        })
        .detach()
    }
    pub fn report(&mut self, result: ResultOf<()>, success: &str, c: &mut Cx) {
        match result {
            Ok(()) => self.notify(success, c),
            Err(e) => self.notify(e, c),
        }
    }
    pub fn copy(&mut self, text: &str, c: &mut Cx) {
        if self.st.preview {
            self.notify("预览模式不会改动剪贴板", c);
            return;
        }
        let result = set_clipboard_text(text);
        if result.is_ok() {
            self.pointer.update(c, |s, c| s.celebrate(0x34d399, c));
        }
        self.report(result, "已复制", c)
    }
    pub fn reflow(&mut self, w: &Window) {
        let mon = monitor(&self.cfg);
        let count = self.groups().len();
        let stage = crate::dock_stage(&self.cfg, mon, count);
        if self.rect.w == 0 || stage != self.stage {
            self.stage = stage;
            stage.apply(hwnd(w), &self.foreground)
        }
        self.rect = placement(&self.cfg, mon, self.expanded, count);
    }
    pub fn stagger(&self, index: usize, delay: f32) -> (f32, f32) {
        let Some(start) = self.list_enter else {
            return (0., 1.);
        };
        let t =
            ((start.elapsed().as_secs_f32() - index.min(10) as f32 * delay) / 0.26).clamp(0., 1.);
        let remain = (1. - t).powi(3);
        (6. * remain, 1. - remain)
    }
    pub fn in_transition(&self) -> bool {
        self.morph.is_some()
    }
    fn progress(&self) -> f32 {
        let Some((start, opening, _)) = self.morph else {
            return if self.expanded { 1. } else { 0. };
        };

        let speed = if opening { 0.62 } else { 0.71 };
        let v = crate::motion::spring(start.elapsed().as_secs_f32() * speed, opening).clamp(0., 1.);
        self.morph_from + ((if opening { 1. } else { 0. }) - self.morph_from) * v
    }
    fn expand(&mut self, value: bool, w: &mut Window, c: &mut Cx) {
        if self.morph.is_some_and(|(_, target, _)| target == value) {
            return;
        }
        self.volume_drag = None;
        self.compact_switch = None;
        self.morph_from = self.progress();
        self.hint = None;
        self.bounce = None;
        self.close_popup();
        self.appearance_open = false;
        if self.hub.take().is_some() {
            self.crop = None;
        }
        self.hold = None;
        self.pill_enter = None;
        self.pill_width =
            css::PILL_W + (css::PILL_HOVER - css::PILL_W) * self.pill.at(Instant::now()).0;
        self.pill = Default::default();
        self.lens_watch = None;
        self.lens = Default::default();
        self.pointer.update(c, |s, c| s.reset(c));
        self.wave = Default::default();
        if self.expanded && !value {
            if matches!(self.morph, Some((_, false, _))) {
                return;
            }
            self.flush();
            let start = Instant::now();
            let end = placement(&self.cfg, monitor(&self.cfg), false, self.groups().len());
            self.morph = Some((start, false, end));
            c.spawn_in(w, async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(295))
                    .await;
                let _ = this.update_in(cx, |d, w, c| {
                    if matches!(d.morph,Some((t,false,_)) if t==start) {
                        d.morph = None;
                        d.commit_shape(false, w, c);
                    }
                });
            })
            .detach();
            c.notify();
            return;
        }
        self.morph = if value && (!self.expanded || self.morph.is_some()) {
            Some((Instant::now(), true, self.morph.map_or(self.rect, |m| m.2)))
        } else {
            None
        };
        self.commit_shape(value, w, c)
    }
    fn commit_shape(&mut self, value: bool, w: &mut Window, c: &mut Cx) {
        self.expanded = value;
        if !value {
            self.sessions.clear();
            self.media = None;
            let picked = self.st.picked_exes.lock().unwrap();
            self.wins.retain(|win| picked.contains(&win.match_key));
        }
        self.brand.update(c, |b, c| {
            b.resize(!value, c);
            if !value && self.cfg.dock_mode == "slim" {
                b.entered(false, c)
            }
        });
        self.anim = Instant::now();
        if value {
            if !self.st.measure {
                w.activate_window();
            }
            w.focus(&self.focus, c);
            self.st.refresh()
        } else {
            self.flush();
            self.hover = None
        }
        self.sync_background();
        self.reflow(w);
        c.notify()
    }
    pub fn flush(&mut self) {
        if self.saving.take().is_some() {
            self.save()
        }
    }
    fn event(&mut self, event: Event, w: &mut Window, c: &mut Cx) {
        match event {
            Event::Command(cmd) => self.command(&cmd, w, c),
            Event::Snapshot(wins, running) => {
                if self.running == running
                    && self.wins.len() == wins.len()
                    && self.wins.iter().zip(&wins).all(|(a, b)| {
                        a.hwnd == b.hwnd && a.title == b.title && a.exe_path == b.exe_path
                    })
                {
                    return;
                }
                self.wins = wins;
                self.running = running;
                self.reflow(w);
                if !self.expanded && self.cfg.dock_mode != "slim" {
                    return;
                }
            }
            Event::Picked(r) => {
                self.st.picking.store(false, Ordering::Relaxed);
                match r {
                    Ok(Some(win)) => {
                        self.st
                            .picked_exes
                            .lock()
                            .unwrap()
                            .insert(win.match_key.clone());
                        self.notify(format!("已拾取 {}", win.process_name), c);
                        self.st.refresh();
                    }
                    Ok(None) => self.notify("已取消拾取", c),
                    Err(e) => self.notify(e, c),
                }
            }
            Event::Clipboard => {
                if !self.expanded || self.page != "clipboard" {
                    return;
                }
            }
            Event::Geometry => {
                self.rect.w = 0;
                self.reflow(w)
            }
            Event::Message(r) => {
                match r {
                    Ok(v) if v.len() > 55 || v.contains('\n') => self.output = v,
                    Ok(v) if v.is_empty() => self.notify("操作完成", c),
                    Ok(v) => self.notify(v, c),
                    Err(v) if v.len() > 50 => {
                        self.output = v;
                        self.notify("操作失败，查看输出", c)
                    }
                    Err(e) => self.notify(e, c),
                }
                self.st.refresh()
            }
            Event::Scan(result) => {
                self.scanning = false;
                runtime::visible(hwnd(w), true);
                w.activate_window();
                match result {
                    Ok(Some(res)) => self.scan = Some(res),
                    Ok(None) => self.notify("已取消", c),
                    Err(e) => self.notify(e, c),
                }
            }
            Event::Audio(m, s) => {
                if !self.expanded {
                    return;
                }
                if let Some(v) = s {
                    if self.volume_drag.is_none() {
                        self.sessions = v
                    }
                } else if self.media.as_ref().is_some_and(|v| {
                    v.title == m.title
                        && v.playing == m.playing
                        && v.artist == m.artist
                        && v.has_session == m.has_session
                }) {
                    return;
                }
                self.media = Some(m);
            }
            Event::Status(map) => {
                if map == self.status {
                    return;
                }
                self.status = map
            }
            Event::Reload => self.reload(w, c),
            Event::Previews(key, items) => self.open_previews(key, items, w, c),
        }
        c.notify()
    }
    pub fn command(&mut self, cmd: &str, w: &mut Window, c: &mut Cx) {
        use crate::settings::Hub;
        if self.hub.is_some() && matches!(cmd, "back" | "hub-close") {
            if self.crop.take().is_none() || cmd == "hub-close" {
                self.hub = if cmd == "back" && self.hub == Some(Hub::Gemini) {
                    Some(Hub::Gallery)
                } else {
                    None
                };
            }
            w.focus(&self.focus, c);
            c.notify();
            return;
        }
        if self.appearance_open && matches!(cmd, "back" | "appearance") {
            self.appearance_open = false;
            w.focus(&self.focus, c);
            c.notify();
            return;
        }
        match cmd {
            "personas" | "gemini" => {
                self.appearance_open = false;
                self.crop = None;
                self.hub = Some(if cmd == "gemini" {
                    Hub::Gemini
                } else {
                    Hub::Gallery
                });
                self.gemini_preview = css::GEMINI
                    .iter()
                    .position(|v| v.0 == self.cfg.persona_theme)
                    .unwrap_or(2);
                self.anim = Instant::now();
                w.focus(&self.focus, c);
            }
            "appearance" => {
                self.appearance_open = true;
                self.close_popup();
                self.anim = Instant::now();
            }
            "quit" => {
                self.flush();
                c.quit()
            }
            "expand" => self.expand(true, w, c),
            "collapse" => self.expand(false, w, c),
            "toggle" => self.expand(!self.expanded, w, c),
            "reload" => self.reload(w, c),
            "refresh" => {
                self.st.refresh();
                self.notify("已刷新", c)
            }
            "mode" | "edge" | "reset" | "pin" | "hover" | "theme" | "glass" | "watermark" => {
                match cmd {
                    "mode" => {
                        if !self.expanded {
                            self.compact_switch = Some((Instant::now(), self.rect));
                            self.pointer.update(c, |s, c| s.reset(c));
                            self.brand.update(c, |b, c| b.resize(true, c));
                        }
                        self.hint = None;
                        self.pill_enter = None;
                        self.pill = Default::default();
                        self.lens = Default::default();
                        self.cfg.dock_mode = if self.cfg.dock_mode == "pill" {
                            "slim"
                        } else {
                            "pill"
                        }
                        .into()
                    }
                    "edge" => {
                        self.cfg.edge = if self.cfg.edge == DockEdge::Left {
                            DockEdge::Right
                        } else {
                            DockEdge::Left
                        }
                    }
                    "reset" => {
                        self.cfg.dock_y_ratio = 0.45;
                        self.cfg.edge = DockEdge::Right;
                        self.cfg.monitor_anchor = None;
                        self.cfg.slim_height = None
                    }
                    "pin" => self.cfg.pinned = !self.cfg.pinned,
                    "hover" => self.cfg.hover_expand = !self.cfg.hover_expand,
                    "theme" => {
                        self.cfg.theme = if self.cfg.theme == "dark" {
                            "light"
                        } else {
                            "dark"
                        }
                        .into()
                    }
                    "glass" => {
                        self.cfg.glass_mode = if self.cfg.glass_mode == "liquid" {
                            "standard"
                        } else {
                            "liquid"
                        }
                        .into()
                    }
                    _ => self.cfg.persona_watermark = !self.cfg.persona_watermark,
                }
                self.save();
                self.reflow(w);
                if cmd == "glass" {
                    self.style(w)
                }
            }
            "config" => {
                if !self.st.preview {
                    if let Some(p) = config_file_path().parent() {
                        self.report(open_shell_target(&p.to_string_lossy()), "已打开配置目录", c)
                    }
                }
            }
            "menu" => self.menu(w, c),
            "back" => {
                if self.form.take().is_none() && self.crop.take().is_none() {
                    if self.page == "picker" {
                        self.page = "windows".into()
                    } else if self.page == "settings" {
                        self.page = self.cfg.active_tab.clone()
                    } else if self.search {
                        self.search = false;
                        self.set_text("find", String::new(), c)
                    } else {
                        self.expand(false, w, c)
                    }
                }
                w.focus(&self.focus, c);
                self.sync_background()
            }
            "settings" | "windows" | "clipboard" | "actions" | "tools" | "notes" | "picker"
            | "qr" | "audio" => {
                self.appearance_open = false;
                self.hub = None;
                self.form = None;
                self.crop = None;
                if self.expanded && self.page != cmd {
                    self.hold = None;
                    self.list_enter = Some(Instant::now());
                    self.tab_move = PAGES
                        .iter()
                        .position(|&(k, _)| k == self.page)
                        .map(|old| (Instant::now(), old));
                }
                if matches!(self.morph, Some((_, false, _))) {
                    self.morph = None;
                }
                self.wave = Default::default();
                self.page = match cmd {
                    "qr" => {
                        self.tool = "qr".into();
                        "tools"
                    }
                    "audio" => {
                        self.tool = "media".into();
                        "tools"
                    }
                    _ => cmd,
                }
                .into();
                if cmd == "picker" {
                    self.selected.clear();
                    self.set_text("picker", String::new(), c)
                }
                if !matches!(cmd, "picker" | "settings") && self.cfg.active_tab != self.page {
                    self.cfg.active_tab = self.page.clone();
                    self.save()
                }
                if !self.expanded {
                    self.expand(true, w, c)
                } else {
                    w.focus(&self.focus, c)
                }
                self.sync_background();
            }
            "pick" => self.pick(c),
            "launch_all" => self.launch_all(c),
            "screen" => {
                self.command("qr", w, c);
                self.start_scan(Source::Screen, w, c)
            }
            _ => {}
        }
        c.notify()
    }
    pub fn start_scan(&mut self, source: Source, w: &mut Window, c: &mut Cx) {
        if self.scanning || self.st.preview {
            return;
        }
        self.scanning = true;
        self.scan = None;
        self.notify("正在识别二维码…", c);
        if matches!(source, Source::Screen) {
            runtime::visible(hwnd(w), false)
        }
        let tx = self.st.events.clone();
        std::thread::spawn(move || {
            let _ = tx.try_send(Event::Scan(tools::scan(source)));
        });
    }
    pub fn drag_start(&mut self, kind: &'static str, w: &Window, c: &mut Cx) {
        if self.drag {
            return;
        }
        self.drag = true;
        self.pill_enter = None;
        self.close_popup();
        let (x, y) = get_cursor_pos();
        let original = self.rect;
        let stage = self.stage;
        let start_height = self.cfg.saved_section_height;
        let start_cols = self.cfg.slim_cols as i32;
        let handle = hwnd(w);
        c.spawn_in(w, async move |this, cx| {
            let mut moved = false;
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(16))
                    .await;
                let down = is_any_mouse_button_down();
                let (a, b) = get_cursor_pos();
                let (dx, dy) = (a - x, b - y);
                moved |= dx.abs() + dy.abs() > 4;
                if down && !moved {
                    continue;
                }
                if this
                    .update_in(cx, |d, w, c| {
                        if moved {
                            let mon = get_monitor_work_area_for_point(a, b);
                            let scale = mon.scale;
                            match kind {
                                "divider" => {
                                    d.cfg.saved_section_height =
                                        (start_height + (dy as f64 / scale) as i32).clamp(100, 440)
                                }
                                "width" => {
                                    let sign = if d.cfg.edge == DockEdge::Right { -1 } else { 1 };
                                    d.cfg.slim_cols = (start_cols
                                        + ((sign * dx) as f64 / (44. * scale)).round() as i32)
                                        .clamp(1, 3)
                                        as u8;
                                    d.reflow(w);
                                }
                                "top" | "bottom" => {
                                    let delta = if kind == "top" { -dy } else { dy };
                                    let h = (original.h + delta).clamp(
                                        (116. * scale) as i32,
                                        (mon.bottom - mon.top - 16).max((116. * scale) as i32),
                                    );
                                    d.cfg.slim_height = Some((h as f64 / scale).round() as i32);
                                    let cy = if kind == "top" {
                                        original.y + original.h - h / 2
                                    } else {
                                        original.y + h / 2
                                    };
                                    d.cfg.dock_y_ratio = ((cy - mon.top) as f64
                                        / (mon.bottom - mon.top) as f64)
                                        .clamp(0., 1.);
                                    d.reflow(w)
                                }
                                _ => {
                                    d.cfg.dock_y_ratio =
                                        ((original.y + dy + original.h / 2 - mon.top) as f64
                                            / (mon.bottom - mon.top) as f64)
                                            .clamp(0., 1.);
                                    d.cfg.edge = if a < (mon.left + mon.right) / 2 {
                                        DockEdge::Left
                                    } else {
                                        DockEdge::Right
                                    };
                                    d.cfg.monitor_anchor = Some((a, b));
                                    if down {
                                        Rect {
                                            x: stage.x + dx,
                                            y: stage.y + dy,
                                            ..stage
                                        }
                                        .apply(handle, &d.foreground)
                                    } else {
                                        d.rect.w = 0;
                                        d.reflow(w)
                                    }
                                }
                            }
                        }
                        if !down {
                            d.drag = false;
                            if moved {
                                d.save()
                            } else if kind == "expand" {
                                d.expand(true, w, c)
                            }
                        }
                        c.notify()
                    })
                    .is_err()
                    || !down
                {
                    break;
                }
            }
        })
        .detach()
    }
    fn drag_handle(&self, node: Div, id: &'static str, c: &Cx) -> Stateful<Div> {
        node.id(id).cursor_pointer().on_mouse_down(
            MouseButton::Left,
            c.listener(move |d, e: &MouseDownEvent, w, c| {
                if matches!(id, "top" | "bottom") && e.click_count == 2 {
                    d.cfg.slim_height = None;
                    d.reflow(w);
                    d.save();
                    c.notify()
                } else {
                    d.drag_start(id, w, c)
                }
            }),
        )
    }
    pub fn pill_hover(&mut self, inside: bool, w: &mut Window, c: &mut Cx) {
        if self.expanded {
            return;
        }
        let now = Instant::now();
        self.pill.aim(if inside { 1. } else { 0. }, now);
        self.pill_enter = inside.then_some(now);
        c.notify();
        if inside && self.cfg.hover_expand {
            c.spawn_in(w, async move |this, cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(220))
                    .await;
                let _ = this.update_in(cx, |d, w, c| {
                    if d.pill_enter == Some(now)
                        && !d.drag
                        && !d.expanded
                        && d.cfg.hover_expand
                        && d.cfg.dock_mode == "pill"
                    {
                        d.expand(true, w, c)
                    }
                });
            })
            .detach()
        }
    }
    fn collapsed(&self, ui: &Ui, w: &mut Window, c: &Cx, pill: bool) -> AnyElement {
        let p = ui.p;
        let now = Instant::now();
        if pill {
            if self.pill.moving(now) {
                w.request_animation_frame()
            }
            let t = self.pill.at(now).0.clamp(0., 1.06);
            let right = self.cfg.edge == DockEdge::Right;
            let r = px(if p.liquid { 12. } else { 10. });
            let halo = |color: Rgba, blur: f32| BoxShadow {
                color: color.into(),
                offset: point(px(0.), px(0.)),
                blur_radius: px(blur),
                spread_radius: px(0.),
                inset: false,
            };
            let pill = row()
                .justify_center()
                .w(px(css::PILL_W + (css::PILL_HOVER - css::PILL_W) * t))
                .h(px(css::PILL_H))
                .when(right, |el| el.rounded_l(r).border_l_1())
                .when(!right, |el| el.rounded_r(r).border_r_1())
                .border_t_1()
                .border_b_1()
                .border_color(if t > 0.01 {
                    fade(p.accent, 0.36 + 0.59 * t)
                } else {
                    p.rim
                })
                .bg(gradient(180., p.base, p.bg))
                .shadow(vec![halo(fade(p.accent, 0.28 * t), 10.)])
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .bg(gradient(180., rgba(0xffffff36), rgba(0xffffff04)))
                        .when(right, |el| el.rounded_l(r))
                        .when(!right, |el| el.rounded_r(r)),
                )
                .child(
                    div()
                        .w(px(3. + 0.6 * t))
                        .h(px(css::GLOW_H + (css::GLOW_HOVER - css::GLOW_H) * t))
                        .rounded_full()
                        .bg(p.accent)
                        .shadow(vec![halo(fade(p.accent, 0.48 + 0.42 * t), 7. + 4. * t)]),
                );
            return self
                .drag_handle(
                    row()
                        .size_full()
                        .when(right, |d| d.justify_end())
                        .child(pill),
                    "expand",
                    c,
                )
                .on_hover(c.listener(|d, inside: &bool, w, c| d.pill_hover(*inside, w, c)))
                .into_any_element();
        }
        if self.lens.moving(now)
            || self
                .bounce
                .is_some_and(|(_, start)| start.elapsed().as_millis() < 480)
        {
            w.request_animation_frame()
        }
        let mut quick = row().w_full().justify_center().flex_wrap().gap(px(4.));
        for id in self
            .cfg
            .slim_quick_actions
            .iter()
            .map(String::as_str)
            .chain(["mode"])
        {
            let label = QUICK
                .iter()
                .find(|(k, _)| *k == id)
                .map_or("胶囊", |(_, s)| *s);
            let node = row()
                .w(px(css::SLIM_BTN))
                .h(px(css::SLIM_BTN_H))
                .rounded(px(7.))
                .justify_center()
                .border_1()
                .border_color(p.line)
                .bg(p.input)
                .hover(move |s| s.bg(p.hover));
            let node = if id == "mode" {
                node.text_color(p.dim)
                    .child(if self.cfg.edge == DockEdge::Left {
                        "◂"
                    } else {
                        "▸"
                    })
            } else {
                node.child(glyph(&format!("slim-{id}"), 12., p.dim))
            };
            let key = id.to_owned();
            let text = if id == "qr" {
                "扫码 · 右键识别屏幕"
            } else {
                label
            };
            quick = quick.child(
                ui.click(node, move |d, w, c| d.command(&key, w, c))
                    .when(id == "qr", |el| {
                        el.on_mouse_down(
                            MouseButton::Right,
                            c.listener(|d, _, w, c| {
                                c.stop_propagation();
                                d.command("screen", w, c)
                            }),
                        )
                    })
                    .on_hover(c.listener(move |d, on: &bool, w, c| {
                        if *on && !d.expanded {
                            d.hint = Some((text.into(), w.mouse_position().y.into()));
                            d.watch_lens(w, c);
                        } else if d.hint.as_ref().is_some_and(|v| v.0 == text) {
                            d.hint = None;
                        }
                        c.notify()
                    })),
            );
        }
        let vertical = |id, top| {
            self.drag_handle(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .h(px(5.))
                    .rounded_full()
                    .when(top, |d| d.top_0())
                    .when(!top, |d| d.bottom_0())
                    .hover(move |s| s.bg(p.wash)),
                id,
                c,
            )
        };
        let shell = p
            .bevel(col().size_full(), css::RADIUS)
            .rounded(px(css::RADIUS))
            .border_1()
            .border_color(p.rim)
            .bg(gradient(p.angle, p.bg, p.base))
            .px(px(2.))
            .py(px(5.))
            .gap(px(6.))
            .items_center()
            .relative()
            .child(
                self.drag_handle(
                    row()
                        .w_full()
                        .justify_center()
                        .h(px(css::SLIM_HANDLE))
                        .child(if self.expanded {
                            self.slim_transition.clone()
                        } else {
                            self.brand.clone()
                        }),
                    "expand",
                    c,
                ),
            )
            .child(self.slim_icons(ui, c))
            .child(quick)
            .child(vertical("top", true))
            .child(vertical("bottom", false))
            .child(
                self.drag_handle(
                    div()
                        .absolute()
                        .top(px(32.))
                        .bottom(px(32.))
                        .w(px(4.))
                        .when(self.cfg.edge == DockEdge::Right, |d| d.left_0())
                        .when(self.cfg.edge == DockEdge::Left, |d| d.right_0())
                        .hover(move |d| d.bg(p.wash)),
                    "width",
                    c,
                ),
            );
        div()
            .size_full()
            .p(px(4.))
            .when(self.cfg.edge == DockEdge::Right, |d| {
                d.pl(px(4. + crate::shape::BLEED))
            })
            .when(self.cfg.edge == DockEdge::Left, |d| {
                d.pr(px(4. + crate::shape::BLEED))
            })
            .child(shell)
            .into_any_element()
    }
    fn panel(&self, ui: &Ui, w: &Window, c: &Cx) -> Div {
        let p = ui.p;
        let mut header = row()
            .w_full()
            .h(px(css::HEADER))
            .px(px(css::INSET))
            .gap(px(4.))
            .border_b_1()
            .border_color(p.line)
            .child(
                self.drag_handle(
                    row()
                        .flex_1()
                        .gap(px(6.))
                        .h_full()
                        .child(self.brand.clone())
                        .child(
                            div()
                                .font_family("Segoe UI Variable")
                                .text_size(px(css::BRAND))
                                .font_weight(FontWeight::BOLD)
                                .child("Infinex"),
                        ),
                    "move",
                    c,
                ),
            );
        for (icon, id, tooltip, active) in [
            (
                "btn-dock-mode",
                "mode",
                "切换收起形态",
                self.cfg.dock_mode == "slim",
            ),
            ("btn-edge", "edge", "切换停靠边缘", false),
            ("btn-refresh", "refresh", "刷新窗口状态", false),
            ("btn-pin", "pin", "钉住面板", self.cfg.pinned),
            (
                "accent",
                "appearance",
                "主题色、特效和玻璃材质",
                self.appearance_open,
            ),
            ("btn-theme", "theme", "切换明暗主题", false),
            ("btn-collapse", "collapse", "收起到桌面边缘 · Esc", false),
        ] {
            let mut node = row()
                .size(px(css::HEADER_BTN))
                .justify_center()
                .rounded(px(7.))
                .when(active, |d| d.bg(p.wash))
                .hover(move |s| s.bg(p.hover));
            node = if icon == "accent" {
                node.child(
                    div()
                        .size(px(12.))
                        .rounded_full()
                        .border_1()
                        .bg(p.accent)
                        .border_color(fade(p.secondary, 0.8)),
                )
            } else {
                node.child(glyph(icon, 14., if active { p.accent } else { p.dim }))
            };
            header = header.child(tip(
                ui.click(node, move |d, w, c| d.command(id, w, c)),
                tooltip,
            ))
        }
        let mut tabs = col()
            .id("rail")
            .overflow_y_scroll()
            .flex_none()
            .w(px(css::RAIL))
            .py(px(8.))
            .items_center()
            .gap(px(css::TAB_GAP))
            .border_r_1()
            .border_color(p.line);
        let mut sliding = false;
        if let (Some((start, old)), Some(next)) = (
            self.tab_move,
            PAGES.iter().position(|&(id, _)| id == self.page),
        ) {
            let age = start.elapsed().as_secs_f32();
            if age < 0.32 && old != next {
                sliding = true;
                w.request_animation_frame();
                let t = crate::motion::spring(age, true);
                let index = old as f32 + (next as f32 - old as f32) * t;
                let marker = div()
                    .absolute()
                    .left(px(4.))
                    .top(px(8. + index * (css::TAB_H + css::TAB_GAP)))
                    .w(px(css::TAB_W))
                    .h(px(css::TAB_H))
                    .rounded(px(9.));
                tabs = tabs.child(p.selection(marker, true));
            }
        }
        for (i, (id, name)) in PAGES.into_iter().enumerate() {
            let active = self.page == id;
            let ink = if active { p.accent } else { p.dim };
            let tab = col()
                .relative()
                .flex_none()
                .items_center()
                .justify_center()
                .w(px(css::TAB_W))
                .h(px(css::TAB_H))
                .rounded(px(9.))
                .gap(px(3.))
                .text_size(px(css::TAB_FONT))
                .line_height(px(13.))
                .text_color(ink)
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .hover(move |d| d.bg(p.hover));
            tabs = tabs.child(tip(
                ui.click(
                    p.selection(tab, active && !sliding)
                        .child(glyph(id, css::TAB_ICON, ink))
                        .child(name),
                    move |d, w, c| d.command(id, w, c),
                ),
                format!("{name} · Ctrl+{}", i + 1),
            ));
        }
        let body = if let Some(form) = &self.form {
            form.render(ui, &self.cfg.workspace_groups)
        } else if let Some(crop) = self.crop.as_ref().filter(|_| self.hub.is_none()) {
            crop.render(ui, c)
        } else {
            match self.page.as_str() {
                "windows" => self.window_page(ui, c),
                "picker" => self.picker_page(ui, c),
                "settings" => self.settings_page(ui, c, false),
                "clipboard" => self.clip_page(ui, c),
                "actions" => self.action_page(ui, c),
                "notes" => self.notes_page(ui, c),
                _ => self.tools_page(ui, c),
            }
        };
        let mut panel = col()
            .size_full()
            .relative()
            .gap_0()
            .overflow_hidden()
            .rounded(px(if p.liquid {
                css::GLASS_RADIUS
            } else {
                css::RADIUS
            }))
            .border_1()
            .border_color(p.rim)
            .bg(gradient(p.angle, p.bg, p.base));
        panel = self.decorate(panel, ui, w, c);
        let enter = self.tab_move.map_or(1., |(start, _)| {
            (start.elapsed().as_secs_f32() / 0.22).min(1.)
        });
        if enter < 1. {
            w.request_animation_frame()
        }
        let middle = row()
            .flex_1()
            .min_h_0()
            .items_stretch()
            .gap_0()
            .child(tabs)
            .child(
                col()
                    .flex_1()
                    .min_h_0()
                    .px(px(css::INSET))
                    .py(px(css::TOP))
                    .relative()
                    .top(px(6. * (1. - enter).powi(3)))
                    .opacity(0.45 + 0.55 * enter)
                    .child(body),
            );
        panel = panel.child(header).child(middle);
        if self.media.as_ref().is_some_and(|m| m.has_session)
            && !(self.page == "tools" && self.tool == "media")
        {
            panel = panel.child(div().px(px(12.)).py(px(3.)).child(self.media_bar(ui)))
        }
        let mut footer = row()
            .flex_none()
            .h(px(css::FOOTER))
            .w_full()
            .justify_between()
            .px(px(css::INSET))
            .border_t_1()
            .border_color(if self.cfg.theme_effect == "shadow" {
                rgba(0xc084fc45)
            } else {
                p.line
            });
        for (name, active, id) in [
            ("开机自启", self.auto, "autorun"),
            ("悬停展开", self.cfg.hover_expand, "hover"),
        ] {
            let track = row()
                .h(px(17.))
                .w(px(32.))
                .px(px(2.))
                .rounded_full()
                .border_1()
                .border_color(if active { p.accent } else { p.line })
                .bg(if active { p.accent } else { p.tint })
                .when(active, |d| d.justify_end())
                .child(
                    div()
                        .size(px(11.5))
                        .rounded_full()
                        .bg(gradient(
                            155.,
                            rgb(0xffffff),
                            if active { rgb(0xe0e5ed) } else { rgb(0x91969e) },
                        ))
                        .shadow_sm(),
                );
            footer = footer.child(
                ui.click(
                    row()
                        .gap(px(7.))
                        .text_color(p.dim)
                        .text_size(px(11.5))
                        .child(track)
                        .child(name),
                    move |d, w, c| {
                        if id == "autorun" {
                            if d.st.preview {
                                d.notify("预览模式不会修改启动项", c)
                            } else {
                                d.report(set_autostart_enabled(!d.auto), "启动项已更新", c);
                                d.auto = autostart_is_current_exe()
                            }
                        } else {
                            d.command(id, w, c)
                        }
                    },
                ),
            )
        }
        panel = panel.child(footer);
        if self.appearance_open {
            let a = (self.anim.elapsed().as_secs_f32() / 0.22).min(1.);
            if a < 1. {
                w.request_animation_frame()
            }
            let ease = 1. - (1. - a).powi(3);
            let height =
                (f32::from(w.viewport_size().height) - css::HEADER - 20.).clamp(150., 450.);
            let base = if p.light {
                rgb(0xf9f8f6)
            } else {
                rgb(0x17171c)
            };
            let surface = col()
                .id("appearance-panel")
                .absolute()
                .occlude()
                .top(px(css::HEADER - 6. * (1. - ease)))
                .right(px(12.))
                .w(px(245.))
                .h(px(height))
                .p(px(11.))
                .rounded(px(15.))
                .border_1()
                .border_color(p.rim)
                .bg(gradient(
                    155.,
                    fade(base, 0.985),
                    if p.light {
                        rgba(0xeceffbfa)
                    } else {
                        rgba(0x17182bfa)
                    },
                ))
                .shadow_lg()
                .opacity(0.4 + ease * 0.6)
                .child(self.settings_page(ui, c, true));
            panel = panel
                .child(
                    ui.click(
                        div().absolute().inset_0().bg(rgba(0x0d0a121f)),
                        |d, w, c| d.command("back", w, c),
                    )
                    .occlude(),
                )
                .child(surface)
        }
        if let Some(hub) = self.hub {
            let age = (self.anim.elapsed().as_secs_f32() / 0.21).min(1.);
            if age < 1. {
                w.request_animation_frame()
            }
            panel = panel
                .child(
                    ui.click(
                        div().absolute().inset_0().bg(rgba(0x080811a8)),
                        |d, w, c| d.command("hub-close", w, c),
                    )
                    .occlude(),
                )
                .child(self.theme_hub(
                    ui,
                    c,
                    hub,
                    self.rect.relative_to(self.stage, w.scale_factor()).size,
                    age,
                ));
        }
        if !self.toast.is_empty() {
            panel = panel.child(
                row()
                    .absolute()
                    .bottom(px(45.))
                    .left(px(15.))
                    .right(px(15.))
                    .justify_center()
                    .child(
                        div()
                            .bg(rgba(0x101018f0))
                            .text_color(rgb(0xffffff))
                            .text_size(px(11.5))
                            .px(px(12.))
                            .py(px(7.))
                            .rounded(px(9.))
                            .max_w_full()
                            .child(self.toast.clone()),
                    ),
            )
        }
        panel
    }
}
impl Render for Dock {
    fn render(&mut self, w: &mut Window, c: &mut Cx) -> impl IntoElement {
        if self
            .hold
            .is_some_and(|(_, start)| start.elapsed().as_millis() < 750)
        {
            w.request_animation_frame()
        }
        if let Some(start) = self.list_enter {
            if self.expanded && start.elapsed().as_millis() < 450 {
                w.request_animation_frame()
            } else {
                self.list_enter = None
            }
        }
        if let Some((start, _)) = &self.reorder {
            if self.expanded && start.elapsed().as_millis() < 360 {
                w.request_animation_frame()
            } else {
                self.reorder = None
            }
        }
        let playing = self.expanded
            && self
                .media
                .as_ref()
                .is_some_and(|m| m.has_session && m.playing);
        if playing && self.meter.is_none() {
            self.meter = Some(c.new(crate::motion::Meter::new))
        } else if !playing {
            self.meter = None
        }
        self.update_animation(w, c);
        self.update_backdrop(w, c);
        let ui = Ui::new(&self.cfg, c, self.pointer.clone());
        if c.try_global::<Palette>() != Some(&ui.p) {
            c.set_global(ui.p);
            self.brand.update(c, |_, c| c.notify());
        }
        if self
            .morph
            .is_some_and(|(start, opening, _)| opening && start.elapsed().as_millis() >= 340)
        {
            self.morph = None;
        }
        let now = Instant::now();
        let t = self.progress();
        let right = self.cfg.edge == DockEdge::Right;
        let pill = self.cfg.dock_mode == "pill";
        let slim = !self.expanded && !pill;
        let scale = w.scale_factor();
        let large = self.rect.relative_to(self.stage, scale);
        let small = self
            .morph
            .map_or(self.rect, |m| m.2)
            .relative_to(self.stage, scale);
        let compact_bounds = |small: Bounds<Pixels>, pill: bool| {
            let mut compact = small;
            if pill {
                let width = if self.expanded {
                    self.pill_width
                } else {
                    css::PILL_W
                        + (css::PILL_HOVER - css::PILL_W) * self.pill.at(now).0.clamp(0., 1.06)
                };
                compact.origin.x = if right {
                    small.right() - px(width)
                } else {
                    small.left()
                };
                compact.origin.y = small.center().y - px(css::PILL_H * 0.5);
                compact.size = size(px(width), px(css::PILL_H));
            } else {
                compact.origin += point(
                    px(4. + if right { crate::shape::BLEED } else { 0. }),
                    px(4.),
                );
                compact.size.width -= px(8. + crate::shape::BLEED);
                compact.size.height -= px(8.);
            }
            compact
        };
        let compact = compact_bounds(small, pill);
        let end_radius = if ui.p.liquid {
            css::GLASS_RADIUS
        } else {
            css::RADIUS
        };
        let start_radius = if pill { 10. } else { css::RADIUS };
        let mut radius = start_radius + (end_radius - start_radius) * t;
        let mut outline = Bounds::from_corners(
            compact.origin + (large.origin - compact.origin) * t,
            compact.bottom_right() + (large.bottom_right() - compact.bottom_right()) * t,
        );
        // The edge-facing end of a pill is square. Extend only the native mask
        // past the desktop edge so the visible half keeps its rounded corners.
        if pill && t < 1. {
            let extra = px(start_radius * (1. - t));
            if !right {
                outline.origin.x -= extra
            }
            outline.size.width += extra;
        }
        let layer = |b: Bounds<Pixels>| {
            div()
                .absolute()
                .left(b.left())
                .top(b.top())
                .w(b.size.width)
                .h(b.size.height)
        };
        let mut content = div().relative().size_full();
        if self.morph.is_some() {
            w.request_animation_frame()
        }
        let opening = self.morph.is_some_and(|m| m.1);
        let (mut bar_alpha, panel_alpha) = crate::motion::morph_opacity(t, opening);
        if let Some((start, source)) = self.compact_switch {
            let elapsed = start.elapsed().as_secs_f32();
            if elapsed >= 0.30 || self.expanded {
                self.compact_switch = None;
            } else {
                w.request_animation_frame();
                let k = crate::motion::spring(elapsed * 0.72, true).clamp(0., 1.);
                let source = source.relative_to(self.stage, scale);
                let mut old = compact_bounds(source, !pill);
                if !pill {
                    if !right {
                        old.origin.x -= px(10.)
                    }
                    old.size.width += px(10.);
                }
                let old_r = if pill { css::RADIUS } else { 10. };
                radius = old_r + (start_radius - old_r) * k;
                outline = Bounds::from_corners(
                    old.origin + (outline.origin - old.origin) * k,
                    old.bottom_right() + (outline.bottom_right() - old.bottom_right()) * k,
                );
                let (from, to) = crate::motion::morph_opacity(k, true);
                bar_alpha = to;
                if k < 1. {
                    content = content.child(
                        layer(outline)
                            .rounded(px(radius))
                            .bg(fade(ui.p.bg, ui.p.bg.a * (1. - from) * (1. - to))),
                    );
                }
                if from > 0. {
                    content = content.child(
                        layer(source)
                            .opacity(from)
                            .child(self.collapsed(&ui, w, c, !pill)),
                    );
                }
            }
        }
        if self.morph.is_some() && t > 0. && t < 1. {
            let weight = (1. - bar_alpha) * (1. - panel_alpha);
            content = content.child(
                layer(outline)
                    .rounded(px(radius))
                    .bg(gradient(
                        ui.p.angle,
                        fade(ui.p.bg, ui.p.bg.a * weight),
                        fade(ui.p.base, ui.p.base.a * weight),
                    ))
                    .border_1()
                    .border_color(fade(ui.p.rim, ui.p.rim.a * weight)),
            );
        }
        if bar_alpha > 0. {
            content = content.child(
                layer(small)
                    .opacity(bar_alpha)
                    .child(self.collapsed(&ui, w, c, pill)),
            );
        }
        if panel_alpha > 0. {
            content = content.child(
                layer(large)
                    .opacity(panel_alpha)
                    .child(self.panel(&ui, w, c)),
            );
        }
        if self.compact_switch.is_some() || (self.morph.is_some() && t > 0. && t < 1.) {
            content = content.child(div().absolute().inset_0().id("transition-shield").occlude());
        }
        let mut hint_bounds = None;
        if slim && !self.drag && !self.popup_active.load(Ordering::Relaxed) {
            if let Some((text, cy)) = &self.hint {
                let width = (text
                    .chars()
                    .map(|ch| if ch.is_ascii() { 7. } else { 12. })
                    .sum::<f32>()
                    + 20.)
                    .min(208.);
                let x = if right {
                    f32::from(compact.left()) - width - 31.
                } else {
                    f32::from(compact.right()) + 31.
                };
                let origin = point(
                    px(x.clamp(0., (f32::from(w.viewport_size().width) - width).max(0.))),
                    px((cy - 13.).clamp(0., (f32::from(w.viewport_size().height) - 26.).max(0.))),
                );
                let bounds = Bounds::new(origin, size(px(width), px(26.)));
                hint_bounds = Some(bounds);
                let hint = row()
                    .absolute()
                    .left(origin.x)
                    .top(origin.y)
                    .w(bounds.size.width)
                    .h(bounds.size.height)
                    .rounded(px(8.))
                    .border_1()
                    .border_color(ui.p.rim)
                    .bg(if ui.p.light {
                        rgb(0xf5f6fc)
                    } else {
                        rgb(0x20212d)
                    })
                    .justify_center()
                    .px(px(6.))
                    .child(div().truncate().text_size(px(11.)).child(text.clone()));
                content = content.child(hint)
            }
        }
        div()
            .size_full()
            .font_family("Segoe UI Variable")
            .text_size(px(12.5))
            .line_height(px(20.))
            .text_color(ui.p.fg)
            .id("dock-stage")
            .on_hover(c.listener(|d, inside: &bool, _, c| {
                if !inside && d.hint.take().is_some() {
                    c.notify()
                }
                if !inside && d.lens.release() {
                    d.hover = None;
                    c.notify()
                }
                if d.expanded || d.cfg.dock_mode == "slim" {
                    d.brand.update(c, |b, c| b.entered(*inside, c))
                }
            }))
            .track_focus(&self.focus)
            .on_key_down(c.listener(|d, e: &KeyDownEvent, w, c| {
                let key = &e.keystroke;
                if key.key == "escape" {
                    d.command("back", w, c)
                }
                if key.modifiers.control && !key.modifiers.shift && !key.modifiers.alt {
                    if let Ok(n) = key.key.parse::<usize>() {
                        if (1..=PAGES.len()).contains(&n) {
                            d.command(PAGES[n - 1].0, w, c)
                        }
                    }
                    if key.key == "v"
                        && d.page == "tools"
                        && d.tool == "qr"
                        && d.focus.is_focused(w)
                    {
                        d.start_scan(Source::Clipboard, w, c)
                    }
                }
            }))
            .on_mouse_down(
                MouseButton::Right,
                c.listener(|d, _, w, c| d.command("menu", w, c)),
            )
            .child(content)
            .child(self.pointer.clone())
            .child(self.shape.clip(
                outline,
                radius,
                slim && self.compact_switch.is_none(),
                hint_bounds,
            ))
    }
}
