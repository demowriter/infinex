//! Noninteractive regression check. Render into an invisible GPUI window.
//! No screenshot, desktop input, clipboard capture, autostart or taskbar changes.
use crate::{dock::Dock, forms::Form};
use gpui::*;
use std::time::Duration;

pub async fn check(dock: WindowHandle<Dock>, cx: &mut AsyncApp) -> Result<(), String> {
    let handle: AnyWindowHandle = dock.into();
    for mode in [
        "slim",
        "expand",
        "windows",
        "picker",
        "clipboard",
        "hold",
        "actions",
        "notes",
        "playing",
        "paused",
        "tools",
        "time",
        "codec",
        "gen",
        "media",
        "lan",
        "qr",
        "appearance",
        "personas",
        "gemini",
        "H",
        "C",
        "Ne",
        "Ar",
        "back",
        "hub-close",
        "settings",
        "light",
        "spring",
        "summer",
        "autumn",
        "winter",
        "shadow",
        "standard",
        "liquid",
        "small",
        "motion",
        "large",
        "list",
        "grid",
        "snippets",
        "images",
        "pad",
        "form",
        "collapse",
        "pill",
        "skim",
        "leave",
        "dwell",
        "slim",
        "lens-left",
        "lens-right",
        "rest",
        "hint-left",
        "hint-right",
        "to-pill",
        "to-slim",
        "expand",
        "collapse",
    ] {
        dock.update(cx, |d, w, c| {
            assert!(d.st.preview && d.st.measure);
            match mode {
                "to-pill"|"to-slim"=>{
                    let before=d.stage;
                    d.command("mode",w,c);
                    assert_eq!(before,d.stage);
                    assert_eq!(d.cfg.dock_mode,if mode=="to-pill"{"pill"}else{"slim"});
                }
                "hint-left"|"hint-right"=>{
                    d.cfg.edge=if mode=="hint-left"{crate::config::DockEdge::Left}else{crate::config::DockEdge::Right};
                    d.reflow(w);c.notify()
                }
                "clipboard"=>{
                    d.st.clipboard_history.lock().unwrap().push(crate::runtime::ClipboardEntry{id:"t".into(),timestamp:1,content:"sample".into()});
                    let pixels=vec![255;16*16*4];
                    d.st.clipboard_images.lock().unwrap().push(crate::runtime::ClipImage{
                        id:"i".into(),timestamp:1,width:16,height:16,
                        thumb_data_url:crate::services::encode_thumb_png_data_url(16,16,&pixels).unwrap(),
                        png:std::sync::Arc::new(crate::tools::encode_png(16,16,&pixels).unwrap())});
                    d.cfg.snippets.push(crate::config::SnippetItem{id:"s".into(),title:"sample".into(),content:"sample".into(),tag:"test".into()});
                    d.command(mode,w,c)
                }
                "notes"=>{
                    d.cfg.todos.push(crate::config::TodoItem{id:"test".into(),text:"完成示例".into(),done:true,created_at:0});
                    d.command(mode,w,c)
                }
                "playing"|"paused"=>{
                    d.media=Some(crate::audio::MediaInfo{has_session:true,playing:mode=="playing",title:"示例".into(),artist:"Test".into(),app_id:"test".into()});c.notify()
                }
                "actions"=>{
                    d.cfg.quick_actions=vec![serde_json::from_value(serde_json::json!({
                        "id":"sample","name":"测试看板","kind":"tool","note":"状态和描述",
                        "actions":[{"id":"start","label":"启动","kind":"toggle","target":"sample"},{"id":"open","label":"打开","kind":"folder","target":"example"}]
                    })).unwrap()];
                    d.command(mode,w,c)
                }
                "H"|"C"|"Ne"|"Ar"=>{
                    assert!(d.hub==Some(crate::settings::Hub::Gemini));
                    d.gemini_preview=crate::design::GEMINI.iter().position(|e|e.2==mode).unwrap();
                    d.cfg.persona_theme=crate::design::GEMINI[d.gemini_preview].0.into();c.notify()
                }
                "lens-left" | "lens-right" | "rest" => {
                    d.page = "check-lens".into();
                    d.cfg.slim_cols = 1;
                    d.cfg.slim_height = Some(360);
                    let left = mode == "lens-left";
                    d.cfg.edge = if left {
                        crate::config::DockEdge::Left
                    } else {
                        crate::config::DockEdge::Right
                    };
                    d.reflow(w);
                    let centers = [0., 42., 84., 126.].map(|y| point(px(30.), px(y)));
                    if mode=="rest"{assert!(d.lens.raised());
                        // Skip the GPUI leave event. A hidden window cannot be under the cursor.
                        d.watch_lens(w,c)}else{
                        d.lens = Default::default();
                        d.lens.aim(&centers, Some(centers[1]), 1, left);
                    }
                    c.notify();
                }
                "skim" | "leave" | "dwell" => {
                    d.cfg.hover_expand = true;
                    d.pill_hover(mode != "leave", w, c)
                }
                "hold" => {
                    d.hold = Some(("清空文本历史", std::time::Instant::now()));
                    c.notify()
                }
                "motion" => {
                    let b = Bounds::new(point(px(60.), px(124.)), size(px(62.), px(48.)));
                    d.pointer.update(c, |s, c| s.hit(b, b.center(), true, c));
                    d.wave.target((1, 0), true, c);
                    c.notify()
                }
                "slim" | "pill" => {
                    d.cfg.dock_mode = mode.into();
                    d.command("collapse", w, c)
                }
                "time" | "codec" | "gen" | "media" | "lan" | "qr" => {
                    if mode=="media"{
                        d.sessions=vec![crate::audio::AudioSessionInfo{pid:0,name:"Test".into(),exe_path:String::new(),icon_data_url:None,volume:0.42,muted:false,active:true}];
                    }
                    d.tool = mode.into();
                    d.command("tools", w, c)
                }
                "light" => d.command("theme", w, c),
                "spring" | "summer" | "autumn" | "winter" | "shadow" => {
                    d.cfg.theme_effect = mode.into();
                    d.command("windows", w, c)
                }
                "standard" | "liquid" => {
                    d.cfg.glass_mode = mode.into();
                    d.style(w);
                    c.notify()
                }
                "large" | "list" | "small" => {
                    d.cfg.saved_view_mode = mode.into();
                    c.notify()
                }
                "grid" => {
                    d.grid = true;
                    c.notify()
                }
                "snippets" | "images" => {
                    d.clips = if mode == "snippets" { 2 } else { 1 };
                    d.command("clipboard", w, c)
                }
                "pad" => {
                    d.todos = false;
                    d.set_text("note", "中文 · Latin · 🚀".into(), c);
                    d.command("notes", w, c)
                }
                "form" => {
                    d.form = Some(Form::action(None, c));
                    c.notify()
                }
                "collapse" => {
                    d.form = None;
                    d.command(mode, w, c)
                }
                _ => d.command(mode, w, c),
            }
        })
        .map_err(|e| e.to_string())?;
        cx.background_executor()
            .timer(Duration::from_millis(85))
            .await;
        if mode.starts_with("hint-") {
            dock.update(cx, |d, _, c| {
                d.hint = Some(("扫码 · 右键识别屏幕".into(), 126.));
                c.notify()
            })
            .map_err(|e| e.to_string())?;
        }
        for _ in 0..2 {
            handle
                .update(cx, |_, w, c| {
                    w.refresh();
                    w.draw(c).clear(c)
                })
                .map_err(|e| e.to_string())?;
            cx.background_executor()
                .timer(Duration::from_millis(18))
                .await;
        }
        if matches!(
            mode,
            "collapse" | "slim" | "expand" | "leave" | "dwell" | "rest" | "to-pill" | "to-slim"
        ) {
            cx.background_executor()
                .timer(Duration::from_millis(if mode == "rest" {
                    550
                } else {
                    260
                }))
                .await;
            handle
                .update(cx, |_, w, c| {
                    w.refresh();
                    w.draw(c).clear(c)
                })
                .map_err(|e| e.to_string())?;
        }
        // Window masks are applied by the foreground executor after paint.
        if mode == "rest" {
            cx.background_executor()
                .timer(Duration::from_millis(35))
                .await;
        }
        let (rect, actual, effect, expanded) = dock
            .update(cx, |d, w, _| {
                let size = w.viewport_size();
                (
                    d.stage,
                    (
                        f32::from(size.width) * w.scale_factor(),
                        f32::from(size.height) * w.scale_factor(),
                    ),
                    d.effect.is_some(),
                    d.expanded,
                )
            })
            .map_err(|e| e.to_string())?;
        if mode == "rest" {
            dock.update(cx, |d, _, _| {
                assert!(
                    !d.lens.raised() && d.lens_watch.is_none(),
                    "lens fallback failed to stop"
                );
            })
            .map_err(|e| e.to_string())?;
        }
        if matches!(
            mode,
            "lens-left" | "lens-right" | "rest" | "hint-left" | "hint-right"
        ) {
            if mode.starts_with("hint-") {
                let active = dock
                    .update(cx, |d, _, _| d.hint.is_some())
                    .map_err(|e| e.to_string())?;
                if !active {
                    return Err(format!("{mode} lost hover before checking label"));
                }
            }
            let (l, r, corner, scale) = dock
                .update(cx, |_, w, _| unsafe {
                    use windows::Win32::{
                        Foundation::{HWND, RECT},
                        Graphics::Gdi::*,
                    };
                    let region = CreateRectRgn(0, 0, 0, 0);
                    let mut area = RECT::default();
                    GetWindowRgn(HWND(crate::hwnd(w) as _), region);
                    GetRgnBox(region, &mut area);
                    let corner = PtInRegion(region, 1, 1).as_bool();
                    let _ = DeleteObject(HGDIOBJ(region.0));
                    (area.left, area.right, corner, w.scale_factor())
                })
                .map_err(|e| e.to_string())?;
            let extent = (r - l) as f32 / scale;
            if corner
                || l < 0
                || r > rect.w
                || if mode.starts_with("hint-") {
                    extent < 180.
                } else if mode == "rest" {
                    (extent - 54.).abs() > 1.5
                } else {
                    extent < 68.
                }
            {
                return Err(format!("{mode}: expected native rounded region with correct overflow, got {l}..{r}, width={extent}, corner={corner}"));
            }
        }
        if mode == "dwell" && !expanded {
            return Err("hover did not expand".into());
        }
        if matches!(mode, "collapse" | "slim" | "pill" | "leave") && expanded {
            return Err(format!("still expanded after {mode}"));
        }
        if (rect.w as f32 - actual.0).abs() > 1.
            || (rect.h as f32 - actual.1).abs() > 1.
            || (!expanded && effect)
        {
            return Err(format!(
                "{mode} expected {}x{} got {:?} effect {effect}",
                rect.w, rect.h, actual
            ));
        }
        eprintln!("ok {mode} {}x{}", rect.w, rect.h);
    }
    Ok(())
}

// Hidden draw-list CPU comparison. Does not measure GPU presentation or desktop composition.
pub async fn bench_effects(dock: WindowHandle<Dock>, cx: &mut AsyncApp) -> Result<(), String> {
    fn cpu() -> f64 {
        use windows::Win32::{
            Foundation::FILETIME,
            System::Threading::{GetCurrentProcess, GetProcessTimes},
        };
        let mut f = [FILETIME::default(); 4];
        let [a, b, k, u] = &mut f;
        unsafe { GetProcessTimes(GetCurrentProcess(), a, b, k, u).unwrap() };
        let ticks = |t: &FILETIME| (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64;
        (ticks(k) + ticks(u)) as f64 * 1e-7
    }
    let handle: AnyWindowHandle = dock.into();
    dock.update(cx, |d, w, c| {
        assert!(d.st.measure && d.st.preview);
        d.cfg.persona_theme = "gemini-carbon".into();
        d.cfg.glass_mode = "liquid".into();
        d.cfg.theme_effect = "none".into();
        d.command("expand", w, c);
    })
    .map_err(|e| e.to_string())?;
    let draw = |cx: &mut AsyncApp| {
        handle
            .update(cx, |_, w, c| w.draw(c).clear(c))
            .map_err(|e| e.to_string())
    };
    for _ in 0..10 {
        cx.background_executor()
            .timer(Duration::from_millis(150))
            .await;
        draw(cx)?;
    }
    for (kind, fps) in [("none", 0), ("shadow", 12), ("shadow", 24), ("none", 0)] {
        dock.update(cx, |d, _, c| {
            d.cfg.theme_effect = kind.into();
            c.notify()
        })
        .map_err(|e| e.to_string())?;
        draw(cx)?;
        cx.background_executor()
            .timer(Duration::from_millis(400))
            .await;
        draw(cx)?;
        let begin = std::time::Instant::now();
        let start = cpu();
        let mut frames = 0;
        while begin.elapsed().as_secs_f64() < 6. {
            let target = if fps == 0 {
                6.
            } else {
                (frames + 1) as f64 / fps as f64
            };
            cx.background_executor()
                .timer(Duration::from_secs_f64(target).saturating_sub(begin.elapsed()))
                .await;
            if fps != 0 {
                draw(cx)?;
                frames += 1;
            }
        }
        eprintln!(
            "{} target={} draws={} seconds={:.3} cpu_ms={:.2}",
            kind,
            fps,
            frames,
            begin.elapsed().as_secs_f64(),
            (cpu() - start) * 1000.
        );
    }
    Ok(())
}
