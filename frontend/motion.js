(function () {
  const ACCENT_PRESETS = {
    mono: { label: "极简黑白", dark: "#fafafa", light: "#18181b" },
    sky: { label: "晴空蓝", dark: "#38bdf8", light: "#0284c7" },
    indigo: { label: "靛蓝", dark: "#818cf8", light: "#4f46e5" },
    violet: { label: "暮光紫", dark: "#a78bfa", light: "#7c3aed" },
    emerald: { label: "翡翠绿", dark: "#34d399", light: "#059669" },
    amber: { label: "琥珀金", dark: "#fbbf24", light: "#d97706" },
    rose: { label: "珊瑚粉", dark: "#fb7185", light: "#e11d48" },
  };

  const REDUCED_QUERY =
    typeof window.matchMedia === "function"
      ? window.matchMedia("(prefers-reduced-motion: reduce)")
      : null;

  function prefersReduced() {
    return Boolean(REDUCED_QUERY && REDUCED_QUERY.matches);
  }

  function parseHex(hex) {
    const m = /^#([0-9a-f]{6})$/i.exec((hex || "").trim());
    if (!m) return null;
    const n = parseInt(m[1], 16);
    return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
  }

  function resolveAccentHex(accentColor, theme) {
    const key = (accentColor || "mono").trim().toLowerCase();
    const isLight = theme === "light";
    if (ACCENT_PRESETS[key]) {
      return isLight ? ACCENT_PRESETS[key].light : ACCENT_PRESETS[key].dark;
    }
    if (parseHex(key)) return key;
    return isLight ? ACCENT_PRESETS.mono.light : ACCENT_PRESETS.mono.dark;
  }

  function applyAccentTheme(accentColor, theme) {
    const key = (accentColor || "mono").trim().toLowerCase();
    const isLight = theme === "light";
    const hex = resolveAccentHex(key, theme);
    const rgb = parseHex(hex) || (isLight ? [24, 24, 27] : [250, 250, 250]);
    const [r, g, b] = rgb;
    const lum = (0.299 * r + 0.587 * g + 0.114 * b) / 255;
    const contrastInk = lum > 0.62 ? "#0b0b0c" : "#ffffff";

    const style = document.body.style;
    if (key === "mono") {
      const ink = isLight ? "#18181b" : "#fafafa";
      const inv = isLight ? "#fafafa" : "#0b0b0c";
      style.setProperty("--accent", ink);
      style.setProperty("--accent-strong", ink);
      style.setProperty("--accent-ink", ink);
      style.setProperty("--accent-soft", isLight ? "rgba(24, 24, 27, 0.08)" : "rgba(250, 250, 250, 0.1)");
      style.setProperty("--accent-bd", isLight ? "rgba(24, 24, 27, 0.24)" : "rgba(250, 250, 250, 0.24)");
      style.setProperty("--accent-glow", isLight ? "rgba(24, 24, 27, 0.22)" : "rgba(250, 250, 250, 0.28)");
      style.setProperty("--pill-active-bg", ink);
      style.setProperty("--pill-active-fg", inv);
      style.setProperty("--cta-bg", ink);
      style.setProperty("--cta-fg", inv);
    } else {
      style.setProperty("--accent", hex);
      style.setProperty("--accent-strong", hex);
      style.setProperty("--accent-ink", hex);
      style.setProperty("--accent-soft", `rgba(${r}, ${g}, ${b}, ${isLight ? 0.13 : 0.16})`);
      style.setProperty("--accent-bd", `rgba(${r}, ${g}, ${b}, ${isLight ? 0.36 : 0.42})`);
      style.setProperty("--accent-glow", `rgba(${r}, ${g}, ${b}, ${isLight ? 0.32 : 0.42})`);
      style.setProperty("--pill-active-bg", hex);
      style.setProperty("--pill-active-fg", contrastInk);
      style.setProperty("--cta-bg", hex);
      style.setProperty("--cta-fg", contrastInk);
    }
    return hex;
  }

  function syncSlidingIndicator(container, activeSelector, indicatorClass, axis = "x") {
    if (!container) return;
    let ind = container.querySelector(`:scope > .${indicatorClass}`);
    let isNew = false;
    if (!ind) {
      ind = document.createElement("div");
      ind.className = `sliding-indicator ${indicatorClass}`;
      ind.style.transition = "none";
      container.prepend(ind);
      isNew = true;
    }

    if (!ind._phys) {
      ind._phys = {
        x: 0,
        y: 0,
        w: 0,
        h: 0,
        tx: 0,
        ty: 0,
        tw: 0,
        th: 0,
        vel: 0,
        raf: 0,
        lastTs: 0,
        hasPos: false,
        moved: false,
        glowTimer: 0,
      };
    }

    const st = ind._phys;
    const damp = (k, dt) => 1 - Math.exp(-k * Math.min(dt, 0.05));

    const triggerLandingGlow = () => {
      if (!st.moved) return;
      st.moved = false;
      if (st.glowTimer) {
        clearTimeout(st.glowTimer);
        st.glowTimer = 0;
      }
      ind.classList.remove("is-landing-glow");
      void ind.offsetWidth;
      ind.classList.add("is-landing-glow");
      st.glowTimer = setTimeout(() => {
        ind.classList.remove("is-landing-glow");
        st.glowTimer = 0;
      }, 720);
    };

    const draw = () => {
      const absV = Math.min(1, Math.abs(st.vel));
      const sx = axis === "y" ? 1 - 0.05 * absV : 1 + 0.2 * absV;
      const sy = axis === "y" ? 1 + 0.2 * absV : 1 - 0.05 * absV;
      ind.style.width = `${st.w.toFixed(2)}px`;
      ind.style.height = `${st.h.toFixed(2)}px`;
      ind.style.transform = `translate3d(${st.x.toFixed(2)}px, ${st.y.toFixed(
        2
      )}px, 0) scale(${sx.toFixed(4)}, ${sy.toFixed(4)})`;
      ind.classList.toggle("is-liquid-gliding", absV > 0.04);
    };

    const step = (ts) => {
      if (document.hidden) {
        st.raf = 0;
        st.lastTs = 0;
        return;
      }
      const dt = st.lastTs ? Math.min(0.032, (ts - st.lastTs) / 1000) : 0.016;
      st.lastTs = ts;

      const fPos = damp(15.5, dt);
      const fVel = damp(14.0, dt);
      const prevMain = axis === "y" ? st.y : st.x;

      st.x += (st.tx - st.x) * fPos;
      st.y += (st.ty - st.y) * fPos;
      st.w += (st.tw - st.w) * fPos;
      st.h += (st.th - st.h) * fPos;

      const curMain = axis === "y" ? st.y : st.x;
      const instVel = Math.max(-1, Math.min(1, (curMain - prevMain) / Math.max(dt, 0.004) / 360));
      st.vel += (instVel - st.vel) * fVel;

      draw();

      const err =
        Math.abs(st.tx - st.x) +
        Math.abs(st.ty - st.y) +
        Math.abs(st.tw - st.w) +
        Math.abs(st.th - st.h);
      if (err > 0.2 || Math.abs(st.vel) > 0.015) {
        st.raf = requestAnimationFrame(step);
      } else {
        st.x = st.tx;
        st.y = st.ty;
        st.w = st.tw;
        st.h = st.th;
        st.vel = 0;
        draw();
        ind.style.willChange = "";
        st.raf = 0;
        st.lastTs = 0;
        triggerLandingGlow();
      }
    };

    const update = () => {
      const active = container.querySelector(activeSelector);
      if (!active || active.offsetWidth === 0 || active.offsetHeight === 0) {
        ind.style.opacity = "0";
        st.hasPos = false;
        if (st.raf) {
          cancelAnimationFrame(st.raf);
          st.raf = 0;
          st.lastTs = 0;
        }
        return;
      }

      st.tx = axis === "y" ? 0 : active.offsetLeft;
      st.ty = axis === "y" ? active.offsetTop : 0;
      st.tw = active.offsetWidth;
      st.th = active.offsetHeight;
      ind.style.opacity = "1";

      if (isNew || !st.hasPos || prefersReduced()) {
        st.x = st.tx;
        st.y = st.ty;
        st.w = st.tw;
        st.h = st.th;
        st.vel = 0;
        st.hasPos = true;
        draw();
        if (isNew) {
          void ind.offsetWidth;
          ind.style.transition = "";
          isNew = false;
        }
        return;
      }

      const delta =
        Math.abs(st.tx - st.x) +
        Math.abs(st.ty - st.y) +
        Math.abs(st.tw - st.w) +
        Math.abs(st.th - st.h);
      if (delta >= 2) {
        st.moved = true;
      }
      if (delta < 0.25 && !st.raf) {
        st.x = st.tx;
        st.y = st.ty;
        st.w = st.tw;
        st.h = st.th;
        st.vel = 0;
        draw();
        return;
      }

      ind.style.willChange = "transform, width, height";
      if (!st.raf) {
        st.lastTs = 0;
        st.raf = requestAnimationFrame(step);
      }
    };

    if (prefersReduced()) {
      ind.style.transition = "none";
      update();
      return;
    }
    requestAnimationFrame(update);
  }

  function triggerListEnter(container) {
    if (!container || prefersReduced()) return;
    container.classList.remove("enter-anim");
    void container.offsetWidth;
    container.classList.add("enter-anim");
    clearTimeout(container._enterAnimTimer);
    container._enterAnimTimer = setTimeout(() => {
      container.classList.remove("enter-anim");
    }, 450);
  }

  function playPaneEnter(pane, className) {
    if (!pane || prefersReduced()) return;
    const klass = className || "pane-swap";
    pane.classList.remove(klass);
    void pane.offsetWidth;
    pane.classList.add(klass);
    clearTimeout(pane._paneTimer);
    pane._paneTimer = setTimeout(() => pane.classList.remove(klass), 380);
  }

  /**
   * 磁吸微倾斜：指针坐标聚合到一帧内计算，且只在进入时读取一次布局。
   */
  function attachMagnet(el, strength = 3.5) {
    if (!el || el.dataset.magnetBound || prefersReduced()) return;
    el.dataset.magnetBound = "1";

    let rect = null;
    let raf = 0;
    let px = 0;
    let py = 0;

    const apply = () => {
      raf = 0;
      if (!rect || !rect.width || !rect.height) return;
      const nx = ((px - rect.left) / rect.width) * 2 - 1;
      const ny = ((py - rect.top) / rect.height) * 2 - 1;
      el.style.transform = `translate3d(${(nx * strength).toFixed(2)}px, ${(
        ny * strength -
        1.5
      ).toFixed(2)}px, 0) scale(1.035)`;
    };

    el.addEventListener("pointerenter", () => {
      rect = el.getBoundingClientRect();
    });

    el.addEventListener(
      "pointermove",
      (e) => {
        if (!rect) rect = el.getBoundingClientRect();
        px = e.clientX;
        py = e.clientY;
        if (!raf) raf = requestAnimationFrame(apply);
      },
      { passive: true }
    );

    const clear = () => {
      if (raf) {
        cancelAnimationFrame(raf);
        raf = 0;
      }
      el.style.transform = "";
    };

    el.addEventListener("pointerleave", () => {
      clear();
      rect = null;
    });
    el.addEventListener("pointerup", clear);
    el.addEventListener("pointercancel", clear);
  }

  function spawnRipple(el, event) {
    if (!el || prefersReduced()) return;
    const now = performance.now();
    // 同一次点击里 click 处理器可能再次调用，这里做去重
    if (el._rippleAt && now - el._rippleAt < 280) return;
    el._rippleAt = now;

    const cs = getComputedStyle(el);
    if (cs.display === "none" || cs.visibility === "hidden") return;
    if (cs.overflow === "visible" && el.dataset.ripple !== "on") return;
    if (cs.position === "static") el.style.position = "relative";

    const rect = el.getBoundingClientRect();
    if (!rect.width || !rect.height) return;

    const size = Math.max(rect.width, rect.height, 24) * 1.9;
    const px =
      event && typeof event.clientX === "number" ? event.clientX : rect.left + rect.width / 2;
    const py =
      event && typeof event.clientY === "number" ? event.clientY : rect.top + rect.height / 2;
    const x = Math.min(Math.max(px - rect.left, 0), rect.width);
    const y = Math.min(Math.max(py - rect.top, 0), rect.height);

    const ripple = document.createElement("span");
    ripple.className = "ui-ripple";
    // 行内绝对定位：卡片容器里的 `.xxx > *` 规则会把子元素改成 relative，
    // 那样水波会变成有巨大宽高的 flex 项，把卡片撑满整个面板
    ripple.style.position = "absolute";
    ripple.style.width = `${size}px`;
    ripple.style.height = `${size}px`;
    ripple.style.left = `${x - size / 2}px`;
    ripple.style.top = `${y - size / 2}px`;
    el.appendChild(ripple);

    const cleanup = () => ripple.remove();
    ripple.addEventListener("animationend", cleanup, { once: true });
    setTimeout(cleanup, 620);
  }

  function triggerLikeBurst(el) {
    if (!el) return;
    el.classList.remove("bursting");
    void el.offsetWidth;
    el.classList.add("bursting");

    if (prefersReduced()) return;

    const angles = [0, 60, 120, 180, 240, 300];
    const dots = [];
    for (const deg of angles) {
      const dot = document.createElement("span");
      dot.className = "burst-dot";
      const rad = (deg * Math.PI) / 180;
      dot.style.setProperty("--bx", `${Math.cos(rad) * 14}px`);
      dot.style.setProperty("--by", `${Math.sin(rad) * 14}px`);
      el.appendChild(dot);
      dots.push(dot);
    }
    setTimeout(() => {
      el.classList.remove("bursting");
      dots.forEach((d) => d.remove());
    }, 520);
  }

  function flashCopyState(btn, copiedText = "✓ 已复制") {
    if (!btn) return;
    if (!btn.dataset.origHtml) {
      btn.dataset.origHtml = btn.innerHTML;
    }
    clearTimeout(btn._copyTimer);
    btn.classList.add("copied");
    btn.textContent = copiedText;
    btn._copyTimer = setTimeout(() => {
      btn.classList.remove("copied");
      if (btn.dataset.origHtml) {
        btn.innerHTML = btn.dataset.origHtml;
      }
    }, 1300);
  }

  function bindHoldToConfirm(btn, options) {
    if (!btn || btn.dataset.holdBound) return;
    btn.dataset.holdBound = "1";
    const duration = (options && options.duration) || 750;
    const onConfirm = (options && options.onConfirm) || (() => {});
    const circle = btn.querySelector(".hold-ring-circle");
    const label = btn.querySelector(".hold-label");
    const origLabel = label ? label.textContent : "";
    const circumference = 37.7; // 2 * PI * 6
    let raf = null;
    let start = 0;
    let holding = false;

    const reset = () => {
      holding = false;
      cancelAnimationFrame(raf);
      btn.classList.remove("holding");
      if (!btn.classList.contains("confirmed")) {
        if (circle) circle.style.strokeDashoffset = String(circumference);
        if (label) label.textContent = origLabel;
      }
    };

    const tick = async (now) => {
      if (!holding) return;
      const p = Math.min(1, (now - start) / duration);
      if (circle) circle.style.strokeDashoffset = String(circumference * (1 - p));
      if (p >= 1) {
        holding = false;
        btn.classList.remove("holding");
        btn.classList.add("confirmed");
        if (label) label.textContent = "已清空";
        try {
          await onConfirm();
        } finally {
          setTimeout(() => {
            btn.classList.remove("confirmed");
            if (circle) circle.style.strokeDashoffset = String(circumference);
            if (label) label.textContent = origLabel;
          }, 1100);
        }
        return;
      }
      raf = requestAnimationFrame(tick);
    };

    btn.addEventListener("pointerdown", (e) => {
      if (e.button !== 0 || btn.classList.contains("confirmed")) return;
      holding = true;
      start = performance.now();
      btn.classList.add("holding");
      if (label) label.textContent = "按住...";
      raf = requestAnimationFrame(tick);
    });
    btn.addEventListener("pointerup", reset);
    btn.addEventListener("pointerleave", reset);
    btn.addEventListener("pointercancel", reset);
  }

  function runViewTransition(updateFn) {
    if (prefersReduced()) {
      updateFn();
      return;
    }
    if (typeof document.startViewTransition === "function") {
      try {
        document.startViewTransition(() => {
          updateFn();
        });
        return;
      } catch {
        // fallback below
      }
    }
    updateFn();
  }

  /**
   * 悬浮跟随光斑：指针事件聚合到 rAF 内，且对同一元素只读一次布局。
   */
  function initGlobalHoverFX() {
    if (window.__dockHoverFXBound) return;
    window.__dockHoverFXBound = true;

    const selector =
      ".saved-tile, .app-row, .slim-item, .wb-card, .todo-item, .flyout-item, .picker-row, .action-pill-btn, .tool-act-btn, .sub-act-btn, .rail-btn, .ws-chip, .subtab-btn, .icon-btn, .mini-btn, .view-mode-btn";

    let pending = null;
    let raf = 0;
    let lastTarget = null;
    let lastRect = null;
    let lastX = 0;
    let lastY = 0;
    let lastShell = null;
    let lastShellRect = null;

    const flush = () => {
      raf = 0;
      const p = pending;
      pending = null;
      if (!p) return;

      if (document.body.classList.contains("glass-liquid") && p.target && p.target.closest) {
        const shell = p.target.closest(".panel-shell, .slim-shell, .flyout-card");
        if (shell) {
          if (shell !== lastShell) {
            lastShell = shell;
            lastShellRect = shell.getBoundingClientRect();
          }
          if (lastShellRect && lastShellRect.width > 0 && lastShellRect.height > 0) {
            const gx = Math.max(0, Math.min(100, ((p.x - lastShellRect.left) / lastShellRect.width) * 100));
            const gy = Math.max(0, Math.min(100, ((p.y - lastShellRect.top) / lastShellRect.height) * 100));
            shell.style.setProperty("--lg-x", `${gx.toFixed(1)}%`);
            shell.style.setProperty("--lg-y", `${gy.toFixed(1)}%`);
          }
        }
      }

      const target = p.target && p.target.closest ? p.target.closest(selector) : null;
      if (!target) {
        lastTarget = null;
        lastRect = null;
        return;
      }
      if (target !== lastTarget) {
        lastTarget = target;
        lastRect = target.getBoundingClientRect();
        lastX = -999;
        lastY = -999;
      }
      const rect = lastRect;
      if (!rect || !rect.width || !rect.height) return;
      if (Math.abs(p.x - lastX) < 1.2 && Math.abs(p.y - lastY) < 1.2) return;
      lastX = p.x;
      lastY = p.y;
      target.style.setProperty("--mx", `${(((p.x - rect.left) / rect.width) * 100).toFixed(1)}%`);
      target.style.setProperty("--my", `${(((p.y - rect.top) / rect.height) * 100).toFixed(1)}%`);
    };

    document.addEventListener(
      "pointermove",
      (e) => {
        pending = { x: e.clientX, y: e.clientY, target: e.target };
        if (!raf) raf = requestAnimationFrame(flush);
      },
      { passive: true }
    );

    // 滚动/缩放后元素位置会变，作废缓存的矩形
    document.addEventListener(
      "scroll",
      () => {
        lastTarget = null;
        lastRect = null;
        lastShell = null;
        lastShellRect = null;
      },
      true
    );
    window.addEventListener("resize", () => {
      lastTarget = null;
      lastRect = null;
      lastShell = null;
      lastShellRect = null;
    });
  }

  /**
   * 全局按压反馈：指针按下即出水波（不必等 click），开关拉伸回弹。
   */
  function initGlobalPress() {
    if (window.__dockPressBound) return;
    window.__dockPressBound = true;

    const pressable =
      "button, .saved-tile, .app-row, .slim-item, .flyout-item, .picker-row, .ws-chip, .todo-item, .wb-card, .clip-img-card, .rail-btn, .subtab-btn";

    let stretchLabel = null;

    const clearStretch = () => {
      if (!stretchLabel) return;
      clearTimeout(stretchLabel._stretchTimer);
      stretchLabel.classList.remove("stretching");
      stretchLabel = null;
    };

    document.addEventListener(
      "pointerdown",
      (e) => {
        if (e.pointerType === "mouse" && e.button !== 0) return;
        const el = e.target && e.target.closest ? e.target.closest(pressable) : null;
        if (!el) return;
        if (el.disabled || el.getAttribute("aria-disabled") === "true") return;
        if (el.dataset.noRipple === "1") return;

        const label = el.closest(".switch-label");
        if (label) {
          clearStretch();
          stretchLabel = label;
          label.classList.add("stretching");
          label._stretchTimer = setTimeout(clearStretch, 200);
        }

        spawnRipple(el, e);
      },
      { passive: true }
    );

    document.addEventListener("pointerup", clearStretch, true);
    document.addEventListener("pointercancel", clearStretch, true);
  }

  /**
   * 列表重排 FLIP：记录旧位置 -> 调用方重建 DOM -> 用 transform 平滑归位。
   */
  function beginFlip(container) {
    const map = new Map();
    if (!container || prefersReduced()) return map;
    for (const el of container.children) {
      const key = el.dataset && el.dataset.flip;
      if (!key) continue;
      map.set(key, el.getBoundingClientRect());
    }
    return map;
  }

  function endFlip(container, prev) {
    if (!container || !prev || prev.size === 0 || prefersReduced()) return;
    for (const el of container.children) {
      const key = el.dataset && el.dataset.flip;
      if (!key) continue;
      const before = prev.get(key);
      if (!before) {
        el.animate(
          [
            { opacity: 0, transform: "translate3d(0, -6px, 0) scale(0.98)" },
            { opacity: 1, transform: "none" },
          ],
          { duration: 220, easing: "cubic-bezier(0.16, 1, 0.3, 1)" }
        );
        continue;
      }
      const now = el.getBoundingClientRect();
      const dy = before.top - now.top;
      const dx = before.left - now.left;
      if (Math.abs(dy) < 1 && Math.abs(dx) < 1) continue;
      el.animate(
        [
          { transform: `translate3d(${dx}px, ${dy}px, 0)` },
          { transform: "translate3d(0, 0, 0)" },
        ],
        { duration: 360, easing: "cubic-bezier(0.34, 1.35, 0.64, 1)" }
      );
    }
  }

  function initAmbientPause() {
    if (window.__dockAmbientPauseBound) return;
    window.__dockAmbientPauseBound = true;
    const sync = () => {
      document.body.classList.toggle("fx-paused", Boolean(document.hidden));
    };
    document.addEventListener("visibilitychange", sync);
    // 窗口由隐藏切换为显示时，WebView2 不一定派发 visibilitychange，
    // 这里用 focus / pageshow / 延时补一次，避免 fx-paused 永久驻留
    window.addEventListener("focus", sync);
    window.addEventListener("pageshow", sync);
    setTimeout(sync, 300);
    setTimeout(sync, 1200);
    sync();
  }

  /**
   * 侧边极简 dock 破框波浪放大：
   * - 单列模式采用连续余弦钟形曲线 + 成对无重叠间距展开 + 指针连续锁定
   * - 向屏幕内侧破框凸出，并在最前图标旁弹簧跟随悬浮名称药丸
   */
  function attachSlimDockWave(container) {
    if (!container || prefersReduced()) return;
    if (container.__slimWaveState) {
      container.__slimWaveState.dirty = true;
      return;
    }

    const slimView = container.closest("#slim-view") || container;
    const shell = container.closest(".slim-shell");
    const tooltip = shell ? shell.querySelector("#slim-wave-tooltip") : null;
    const lens = shell ? shell.querySelector("#slim-liquid-lens") : null;

    const state = {
      active: false,
      hostInside: false,
      leftAt: 0,
      pointerX: 0,
      pointerY: 0,
      raf: 0,
      lastTs: 0,
      items: new WeakMap(),
      tipX: 0,
      tipY: 0,
      tipVx: 0,
      tipVy: 0,
      tipOp: 0,
      tipText: "",
      lensX: 0,
      lensY: 0,
      lensW: 44,
      lensH: 44,
      lensVx: 0,
      lensVy: 0,
      lensOp: 0,
      cache: null,
      dirty: true,
    };
    container.__slimWaveState = state;

    const invalidate = () => {
      state.dirty = true;
    };
    state.invalidate = invalidate;

    const buildCache = () => {
      const rect = container.getBoundingClientRect();
      const shellRect = shell ? shell.getBoundingClientRect() : rect;
      const scrollTop = container.scrollTop || 0;
      const scrollLeft = container.scrollLeft || 0;
      const entries = [];
      let minOx = Infinity;
      let maxOx = -Infinity;

      for (const el of container.children) {
        if (!el.classList || !el.classList.contains("slim-item")) continue;
        const ox = el.offsetLeft;
        const oy = el.offsetTop;
        const w = el.offsetWidth || 36;
        const h = el.offsetHeight || 36;
        if (ox < minOx) minOx = ox;
        if (ox > maxOx) maxOx = ox;
        entries.push({
          btn: el,
          ox,
          oy,
          w,
          h,
          cx: rect.left + ox + w / 2 - scrollLeft,
          cy: rect.top + oy + h / 2 - scrollTop,
          z: el.style.zIndex || "",
          near: el.classList.contains("is-wave-near"),
          peak: el.classList.contains("is-wave-peak"),
        });
      }

      state.cache = {
        entries,
        listTop: rect.top,
        listBottom: rect.bottom,
        listLeft: rect.left,
        shellRect,
        minOx: Number.isFinite(minOx) ? minOx : 0,
        maxOx: Number.isFinite(maxOx) ? maxOx : 0,
      };
      state.dirty = false;
    };

    container.addEventListener("scroll", invalidate, { passive: true });
    window.addEventListener("resize", invalidate);
    new MutationObserver(invalidate).observe(container, { childList: true });

    const step = (ts) => {
      if (document.hidden) {
        state.raf = 0;
        state.lastTs = 0;
        return;
      }

      const dt = state.lastTs ? Math.min(0.032, (ts - state.lastTs) / 1000) : 0.016;
      state.lastTs = ts;

      if (state.dirty || !state.cache) buildCache();
      const { entries, listLeft, shellRect, minOx, maxOx } = state.cache;
      const n = entries.length;
      if (n === 0) {
        if (tooltip) tooltip.style.opacity = "0";
        state.tipOp = 0;
        state.raf = 0;
        state.lastTs = 0;
        return;
      }

      const isLeftEdge = document.body.classList.contains("edge-left");
      const dir = isLeftEdge ? 1 : -1;
      const isSingleCol = document.body.classList.contains("slim-cols-1");
      const stiffness = 340;
      const damping = 26;

      const targetScales = new Float64Array(n);
      const targetXs = new Float64Array(n);
      const targetYs = new Float64Array(n);

      let nearest = null;
      let nearestIdx = -1;
      let nearestDist = Infinity;

      if (isSingleCol) {
        const radius = 118;
        for (let i = 0; i < n; i++) {
          const entry = entries[i];
          const baseScale = entry.btn.classList.contains("flyout-active") ? 1.07 : 1;
          let w = 0;
          if (state.active) {
            const dist = Math.abs(state.pointerY - entry.cy);
            if (dist < nearestDist) {
              nearestDist = dist;
              nearest = entry;
              nearestIdx = i;
            }
            if (dist < radius) {
              w = 0.5 * (1 + Math.cos((Math.PI * dist) / radius));
            }
          }
          targetScales[i] = Math.max(baseScale, 1 + 0.56 * w);
          targetXs[i] = dir * 10 * w;
        }

        if (state.active && n > 1) {
          const prefix = new Float64Array(n);
          for (let j = 0; j < n - 1; j++) {
            const dhJ = 36 * (targetScales[j] - 1);
            const dhNext = 36 * (targetScales[j + 1] - 1);
            const extraGap = Math.max(0, 0.5 * (dhJ + dhNext) - 3.5);
            prefix[j + 1] = prefix[j] + extraGap;
          }

          let ptrShift = prefix[0];
          if (state.pointerY <= entries[0].cy) {
            ptrShift = prefix[0];
          } else if (state.pointerY >= entries[n - 1].cy) {
            ptrShift = prefix[n - 1];
          } else {
            for (let k = 0; k < n - 1; k++) {
              const y0 = entries[k].cy;
              const y1 = entries[k + 1].cy;
              if (state.pointerY >= y0 && state.pointerY <= y1) {
                const span = Math.max(1, y1 - y0);
                const t = (state.pointerY - y0) / span;
                ptrShift = prefix[k] + (prefix[k + 1] - prefix[k]) * t;
                break;
              }
            }
          }

          for (let i = 0; i < n; i++) {
            targetYs[i] = prefix[i] - ptrShift;
          }
        }
      } else {
        const radius = 96;
        for (let i = 0; i < n; i++) {
          const entry = entries[i];
          const baseScale = entry.btn.classList.contains("flyout-active") ? 1.07 : 1;
          let w = 0;
          let dy = 0;
          if (state.active) {
            const dx = state.pointerX - entry.cx;
            dy = state.pointerY - entry.cy;
            const dist = Math.hypot(dx, dy);
            if (dist < nearestDist) {
              nearestDist = dist;
              nearest = entry;
              nearestIdx = i;
            }
            if (dist < radius) {
              w = 0.5 * (1 + Math.cos((Math.PI * dist) / radius));
            }
          }
          const isInwardCol = isLeftEdge
            ? Math.abs(entry.ox - maxOx) < 2
            : Math.abs(entry.ox - minOx) < 2;
          targetScales[i] = Math.max(baseScale, 1 + 0.3 * w);
          targetXs[i] = (isInwardCol ? dir * 6 : dir * 2) * w;
          targetYs[i] = state.active && Math.abs(dy) > 4 ? Math.sign(-dy) * 5 * w * (1 - w) : 0;
        }
      }

      let moving = false;
      for (let i = 0; i < n; i++) {
        const entry = entries[i];
        const btn = entry.btn;
        let st = state.items.get(btn);
        if (!st) {
          st = { s: 1, vs: 0, x: 0, vx: 0, y: 0, vy: 0, jy: 0, jv: 0, tf: "" };
          state.items.set(btn, st);
        }

        const tsVal = targetScales[i];
        const txVal = targetXs[i];
        const tyVal = targetYs[i];

        const ax = (txVal - st.x) * stiffness - st.vx * damping;
        const ay = (tyVal - st.y) * stiffness - st.vy * damping;
        const as = (tsVal - st.s) * stiffness - st.vs * damping;

        st.vx += ax * dt;
        st.vy += ay * dt;
        st.vs += as * dt;
        st.x += st.vx * dt;
        st.y += st.vy * dt;
        st.s += st.vs * dt;

        // 果冻弹跳：欠阻尼弹簧回零，冲量由点击注入
        if (st.jy !== 0 || st.jv !== 0) {
          const aj = -st.jy * 300 - st.jv * 11;
          st.jv += aj * dt;
          st.jy += st.jv * dt;
          if (Math.abs(st.jy) < 0.06 && Math.abs(st.jv) < 0.6) {
            st.jy = 0;
            st.jv = 0;
          }
        }

        if (
          Math.abs(st.x - txVal) > 0.02 ||
          Math.abs(st.y - tyVal) > 0.02 ||
          Math.abs(st.s - tsVal) > 0.001 ||
          Math.abs(st.vx) > 0.05 ||
          Math.abs(st.vy) > 0.05 ||
          Math.abs(st.vs) > 0.005 ||
          Math.abs(st.jy) > 0.05 ||
          Math.abs(st.jv) > 0.5
        ) {
          moving = true;
        }

        const jStretch = Math.min(0.12, Math.abs(st.jv) * 0.0004);
        const avx = Math.min(1, Math.abs(st.vx) / 260);
        const avy = Math.min(1, Math.abs(st.vy) / 260);
        const sx = st.s * (1 - jStretch * 0.62 + 0.1 * avx - 0.03 * avy);
        const sy = st.s * (1 + jStretch + 0.1 * avy - 0.03 * avx);
        const tf = `translate3d(${st.x.toFixed(2)}px,${(st.y + st.jy).toFixed(
          2
        )}px,0) scale(${sx.toFixed(3)}, ${sy.toFixed(3)})`;
        if (tf !== st.tf) {
          st.tf = tf;
          btn.style.transform = tf;
        }

        const z =
          st.jy < -0.6
            ? "38"
            : st.s > 1.02
            ? String(Math.round(10 + (st.s - 1) * 40))
            : "";
        if (z !== entry.z) {
          entry.z = z;
          btn.style.zIndex = z;
        }

        const isNear = st.s > 1.12;
        if (isNear !== entry.near) {
          entry.near = isNear;
          btn.classList.toggle("is-wave-near", isNear);
        }

        const isPeak = Boolean(state.active && entry === nearest && nearestDist < 48);
        if (isPeak !== entry.peak) {
          entry.peak = isPeak;
          btn.classList.toggle("is-wave-peak", isPeak);
        }
      }

      if (tooltip) {
        const hasFlyout = document.body.classList.contains("has-flyout");
        const label = nearest ? nearest.btn.dataset.label || "" : "";
        const showTip = Boolean(
          state.active && nearest && nearestDist < 54 && !hasFlyout && label
        );

        if (showTip) {
          if (state.tipText !== label) {
            state.tipText = label;
            tooltip.textContent = label;
          }
          const st = state.items.get(nearest.btn) || { s: 1, x: 0, y: 0, jy: 0 };
          const staticLeft = listLeft + nearest.ox - shellRect.left;
          let protrusion = 0;
          if (!isLeftEdge) {
            const animLeft = isSingleCol
              ? staticLeft - nearest.w * (st.s - 1) + st.x
              : staticLeft - (nearest.w * 0.5) * (st.s - 1) + st.x;
            protrusion = Math.max(0, -animLeft);
          } else {
            const shellW = shellRect.width || 54;
            const staticRight = staticLeft + nearest.w;
            const animRight = isSingleCol
              ? staticRight + nearest.w * (st.s - 1) + st.x
              : staticRight + (nearest.w * 0.5) * (st.s - 1) + st.x;
            protrusion = Math.max(0, animRight - shellW);
          }

          const targetTipX = dir * (protrusion + 12);
          const iconCenterY = nearest.cy - shellRect.top + st.y + st.jy;
          const tipH = tooltip.offsetHeight || 22;
          const targetTipY = iconCenterY - tipH / 2;

          if (state.tipOp < 0.04) {
            state.tipX = targetTipX;
            state.tipY = targetTipY;
            state.tipVx = 0;
            state.tipVy = 0;
          } else {
            const atx = (targetTipX - state.tipX) * 460 - state.tipVx * 30;
            const aty = (targetTipY - state.tipY) * 460 - state.tipVy * 30;
            state.tipVx += atx * dt;
            state.tipVy += aty * dt;
            state.tipX += state.tipVx * dt;
            state.tipY += state.tipVy * dt;
          }
          state.tipOp = Math.min(1, state.tipOp + dt * 12);
          tooltip.style.opacity = state.tipOp.toFixed(3);
          const tipScale = 0.92 + 0.08 * state.tipOp;
          tooltip.style.transform = `translate3d(${state.tipX.toFixed(
            2
          )}px, ${state.tipY.toFixed(2)}px, 0) scale(${tipScale.toFixed(3)})`;
          if (
            Math.abs(state.tipX - targetTipX) > 0.1 ||
            Math.abs(state.tipY - targetTipY) > 0.1 ||
            state.tipOp < 0.99
          ) {
            moving = true;
          }
        } else {
          state.tipOp = Math.max(0, state.tipOp - dt * 10);
          tooltip.style.opacity = state.tipOp.toFixed(3);
          if (state.tipOp > 0.01) moving = true;
        }
      }

      if (lens) {
        const showLens = Boolean(state.active && nearest && nearestDist < 58);
        if (showLens) {
          const nst = state.items.get(nearest.btn) || { s: 1, x: 0, y: 0, jy: 0 };
          const tw = 86;
          const th = 86;
          const tcx = listLeft + nearest.ox + nearest.w * 0.5 - shellRect.left + nst.x * 0.45;
          const tcy = nearest.cy - shellRect.top + nst.y + nst.jy;
          const tx = tcx - tw * 0.5;
          const ty = tcy - th * 0.5;
          if (state.lensOp < 0.04) {
            state.lensX = tx;
            state.lensY = ty;
          } else {
            const k = 1 - Math.exp(-15.0 * Math.min(dt, 0.05));
            state.lensX += (tx - state.lensX) * k;
            state.lensY += (ty - state.lensY) * k;
          }
          state.lensOp = Math.min(1, state.lensOp + dt * 10);
          lens.style.opacity = state.lensOp.toFixed(3);
          lens.style.width = `${tw}px`;
          lens.style.height = `${th}px`;
          lens.style.transform = `translate3d(${state.lensX.toFixed(2)}px, ${state.lensY.toFixed(2)}px, 0)`;
          if (
            Math.abs(state.lensX - tx) > 0.1 ||
            Math.abs(state.lensY - ty) > 0.1 ||
            state.lensOp < 0.99
          ) {
            moving = true;
          }
        } else {
          state.lensOp = Math.max(0, state.lensOp - dt * 10);
          lens.style.opacity = state.lensOp.toFixed(3);
          if (state.lensOp > 0.01) moving = true;
        }
      }

      if (state.active || moving) {
        state.raf = requestAnimationFrame(step);
      } else {
        for (const entry of entries) {
          const btn = entry.btn;
          const st = state.items.get(btn);
          if (st) {
            st.s = 1;
            st.vs = 0;
            st.x = 0;
            st.vx = 0;
            st.y = 0;
            st.vy = 0;
            st.jy = 0;
            st.jv = 0;
            st.tf = "";
          }
          btn.style.transform = "";
          btn.style.zIndex = "";
          entry.z = "";
          entry.near = false;
          entry.peak = false;
          btn.classList.remove("is-wave-near", "is-wave-peak");
        }
        if (tooltip) {
          state.tipOp = 0;
          state.tipVx = 0;
          state.tipVy = 0;
          tooltip.style.opacity = "0";
          tooltip.style.transform = "";
        }
        if (lens) {
          state.lensOp = 0;
          state.lensVx = 0;
          state.lensVy = 0;
          lens.style.opacity = "0";
          lens.style.transform = "";
        }
        state.raf = 0;
        state.lastTs = 0;
      }
    };

    const wake = () => {
      if (!state.raf) {
        state.lastTs = 0;
        state.raf = requestAnimationFrame(step);
      }
    };

    // 点击时的果冻弹跳：给该图标注入一个向上冲量，交给上面的欠阻尼弹簧回弹
    const bounce = (btn) => {
      if (!btn || !container.contains(btn)) return;
      let st = state.items.get(btn);
      if (!st) {
        st = { s: 1, vs: 0, x: 0, vx: 0, y: 0, vy: 0, jy: 0, jv: 0, tf: "" };
        state.items.set(btn, st);
      }
      st.jy = 0;
      const spaceTop = btn.offsetTop - (container.scrollTop || 0);
      const target = Math.max(3, Math.min(12, spaceTop - 2));
      st.jv = -target * 17.3;
      wake();
    };
    container.__slimDockBounce = bounce;

    const handlePointerMove = (clientX, clientY, targetEl) => {
      if (
        targetEl &&
        typeof targetEl.closest === "function" &&
        (targetEl.closest("#slim-expand-handle") || targetEl.closest(".slim-bottom"))
      ) {
        if (state.active) {
          state.active = false;
          wake();
        }
        return;
      }
      if (state.dirty || !state.cache) buildCache();
      const { listTop, listBottom, shellRect } = state.cache;
      const isLeftEdge = document.body.classList.contains("edge-left");
      const inX = isLeftEdge
        ? clientX >= shellRect.left - 8 && clientX <= shellRect.right + 52
        : clientX >= shellRect.left - 52 && clientX <= shellRect.right + 8;
      const inY = clientY >= listTop - 10 && clientY <= listBottom + 10;
      if (inX && inY) {
        state.active = true;
        state.pointerX = clientX;
        state.pointerY = clientY;
        wake();
      } else if (state.active) {
        state.active = false;
        wake();
      }
    };

    document.addEventListener(
      "pointermove",
      (e) => {
        if (e.pointerType !== "mouse") return;
        if (
          !document.body.classList.contains("is-slim") ||
          document.body.classList.contains("is-morphing")
        ) {
          return;
        }
        if (!state.hostInside && state.leftAt > 0 && performance.now() - state.leftAt < 220) {
          return;
        }
        handlePointerMove(e.clientX, e.clientY, e.target);
      },
      { passive: true }
    );

    const handleLeave = () => {
      state.active = false;
      wake();
    };
    slimView.addEventListener("pointerleave", handleLeave);
    document.addEventListener("pointerleave", handleLeave);
    window.addEventListener("blur", handleLeave);

    state.enterFromHost = (clientX, clientY) => {
      if (document.body.classList.contains("is-morphing")) return;
      state.hostInside = true;
      state.leftAt = 0;
      state.dirty = true;
      buildCache();
      const { listTop, listBottom } = state.cache;
      if (clientY >= listTop - 10 && clientY <= listBottom + 10) {
        state.active = true;
        state.pointerX = clientX;
        state.pointerY = clientY;
        wake();
      }
    };

    state.leaveFromHost = (immediate = false) => {
      state.hostInside = false;
      state.leftAt = performance.now();
      state.active = false;
      if (!immediate) {
        wake();
        return;
      }
      if (state.raf) {
        cancelAnimationFrame(state.raf);
        state.raf = 0;
        state.lastTs = 0;
      }
      if (state.cache) {
        for (const entry of state.cache.entries) {
          const btn = entry.btn;
          const st = state.items.get(btn);
          if (st) {
            st.s = 1;
            st.vs = 0;
            st.x = 0;
            st.vx = 0;
            st.y = 0;
            st.vy = 0;
            st.jy = 0;
            st.jv = 0;
            st.tf = "";
          }
          btn.style.transform = "";
          btn.style.zIndex = "";
          entry.z = "";
          entry.near = false;
          entry.peak = false;
          btn.classList.remove("is-wave-near", "is-wave-peak");
        }
      }
      if (tooltip) {
        state.tipOp = 0;
        state.tipVx = 0;
        state.tipVy = 0;
        tooltip.style.opacity = "0";
        tooltip.style.transform = "";
      }
      if (lens) {
        state.lensOp = 0;
        state.lensVx = 0;
        state.lensVy = 0;
        lens.style.opacity = "0";
        lens.style.transform = "";
      }
    };
  }

  function triggerSlimWaveEnter(container, clientX, clientY) {
    const st = container && container.__slimWaveState;
    if (st && st.enterFromHost) st.enterFromHost(clientX, clientY);
  }

  function triggerSlimWaveLeave(container, immediate = false) {
    const st = container && container.__slimWaveState;
    if (st && st.leaveFromHost) st.leaveFromHost(immediate);
  }

  function invalidateSlimWave(container) {
    const st = container && container.__slimWaveState;
    if (st && st.invalidate) st.invalidate();
  }

  /**
   * 主面板卡片（已记忆启动项 / 已拾取窗口）轻量化破框波浪放大：
   * 仅作轻幅度抬升、周边微扩散与浮起阴影，静止或拖拽时归零清理内联样式。
   */
  function attachPanelCardWave(container, itemSelector) {
    if (!container || prefersReduced()) return;
    if (container.__cardWaveState) {
      container.__cardWaveState.dirty = true;
      return;
    }

    if (getComputedStyle(container).position === "static") {
      container.style.position = "relative";
    }

    const state = {
      active: false,
      hostInside: false,
      leftAt: 0,
      pointerX: 0,
      pointerY: 0,
      pressedEl: null,
      raf: 0,
      lastTs: 0,
      items: new WeakMap(),
      cache: null,
      dirty: true,
    };
    container.__cardWaveState = state;

    const invalidate = () => {
      state.dirty = true;
    };
    state.invalidate = invalidate;

    const buildCache = () => {
      const rect = container.getBoundingClientRect();
      const scrollTop = container.scrollTop || 0;
      const scrollLeft = container.scrollLeft || 0;
      const entries = [];
      for (const el of container.children) {
        if (!el.matches || !el.matches(itemSelector)) continue;
        const w = el.offsetWidth || 0;
        const h = el.offsetHeight || 0;
        entries.push({
          el,
          cx: rect.left + el.offsetLeft + w / 2 - scrollLeft,
          cy: rect.top + el.offsetTop + h / 2 - scrollTop,
          z: el.style.zIndex || "",
          near: el.classList.contains("is-card-wave-near"),
          peak: el.classList.contains("is-card-wave-peak"),
        });
      }
      state.cache = { entries };
      state.dirty = false;
    };

    const getModeParams = () => {
      if (container.id === "saved-list" && !container.classList.contains("view-list")) {
        if (container.classList.contains("view-large")) {
          return { mode: "grid", radius: 148, maxScale: 1.1, liftY: -4.0, push: 2.5, peakDist: 52 };
        }
        return { mode: "grid", radius: 128, maxScale: 1.14, liftY: -4.5, push: 2.5, peakDist: 44 };
      }
      if (container.id === "picked-list" && container.classList.contains("view-grid")) {
        return { mode: "grid", radius: 155, maxScale: 1.075, liftY: -3.5, push: 2.0, peakDist: 56 };
      }
      return { mode: "list", radius: 115, maxScale: 1.032, liftY: -2.5, push: 2.0, peakDist: 38 };
    };

    container.addEventListener("scroll", invalidate, { passive: true });
    window.addEventListener("resize", invalidate);
    new MutationObserver(invalidate).observe(container, {
      childList: true,
      attributes: true,
      attributeFilter: ["class"],
    });

    const step = (ts) => {
      if (document.hidden) {
        state.raf = 0;
        state.lastTs = 0;
        return;
      }

      const dt = state.lastTs ? Math.min(0.032, (ts - state.lastTs) / 1000) : 0.016;
      state.lastTs = ts;

      if (state.dirty || !state.cache) buildCache();
      const entries = state.cache.entries;
      const n = entries.length;
      if (n === 0) {
        state.raf = 0;
        state.lastTs = 0;
        return;
      }

      const cfg = getModeParams();
      const isGrid = cfg.mode === "grid";
      const nearThresh = isGrid ? 1.018 : 1.008;
      const stiffness = 320;
      const damping = 26;

      let nearest = null;
      let nearestDist = Infinity;
      const targets = new Array(n);

      for (let i = 0; i < n; i++) {
        const entry = entries[i];
        let tx = 0;
        let ty = 0;
        let tsVal = 1;
        let dist = Infinity;

        if (state.active) {
          const dx = state.pointerX - entry.cx;
          const dy = state.pointerY - entry.cy;
          dist = isGrid ? Math.hypot(dx, dy) : Math.abs(dy);
          if (dist < nearestDist) {
            nearestDist = dist;
            nearest = entry;
          }
          if (dist < cfg.radius) {
            const w = 0.5 * (1 + Math.cos((Math.PI * dist) / cfg.radius));
            tsVal = 1 + (cfg.maxScale - 1) * w;
            if (isGrid) {
              tx = dist > 4 ? Math.sign(entry.cx - state.pointerX) * cfg.push * w * (1 - w) : 0;
              ty =
                cfg.liftY * w +
                (dist > 4 ? Math.sign(entry.cy - state.pointerY) * (cfg.push * 0.8) * w * (1 - w) : 0);
            } else {
              ty =
                cfg.liftY * w +
                (dist > 4 ? Math.sign(entry.cy - state.pointerY) * cfg.push * w * (1 - w) : 0);
            }
          }
        }

        if (state.pressedEl === entry.el) {
          tsVal *= 0.965;
        }
        targets[i] = { tx, ty, ts: tsVal };
      }

      let moving = false;
      for (let i = 0; i < n; i++) {
        const entry = entries[i];
        const el = entry.el;
        const { tx, ty, ts: tsVal } = targets[i];
        let st = state.items.get(el);
        if (!st) {
          st = { s: 1, vs: 0, x: 0, vx: 0, y: 0, vy: 0, tf: "" };
          state.items.set(el, st);
        }

        const ax = (tx - st.x) * stiffness - st.vx * damping;
        const ay = (ty - st.y) * stiffness - st.vy * damping;
        const as = (tsVal - st.s) * stiffness - st.vs * damping;

        st.vx += ax * dt;
        st.vy += ay * dt;
        st.vs += as * dt;
        st.x += st.vx * dt;
        st.y += st.vy * dt;
        st.s += st.vs * dt;

        const activeMove =
          Math.abs(st.x - tx) > 0.03 ||
          Math.abs(st.y - ty) > 0.03 ||
          Math.abs(st.s - tsVal) > 0.001 ||
          Math.abs(st.vx) > 0.05 ||
          Math.abs(st.vy) > 0.05 ||
          Math.abs(st.vs) > 0.005;

        if (activeMove) {
          moving = true;
        }

        const atRest =
          !state.active &&
          state.pressedEl !== el &&
          !activeMove &&
          Math.abs(st.x) < 0.04 &&
          Math.abs(st.y) < 0.04 &&
          Math.abs(st.s - 1) < 0.0015;

        if (atRest) {
          st.x = 0;
          st.y = 0;
          st.s = 1;
          st.vx = 0;
          st.vy = 0;
          st.vs = 0;
          if (st.tf !== "") {
            st.tf = "";
            el.style.transform = "";
          }
          if (entry.z !== "") {
            entry.z = "";
            el.style.zIndex = "";
          }
          if (entry.near) {
            entry.near = false;
            el.classList.remove("is-card-wave-near");
          }
          if (entry.peak) {
            entry.peak = false;
            el.classList.remove("is-card-wave-peak");
          }
          continue;
        }

        const tf = `translate3d(${st.x.toFixed(2)}px, ${st.y.toFixed(
          2
        )}px, 0) scale(${st.s.toFixed(3)})`;
        if (tf !== st.tf) {
          st.tf = tf;
          el.style.transform = tf;
        }

        const isPeak = Boolean(state.active && entry === nearest && nearestDist < cfg.peakDist);
        const isNear = st.s > nearThresh;

        const z = isPeak
          ? "20"
          : isNear
          ? String(Math.round(10 + Math.min(6, ((st.s - 1) / Math.max(0.02, cfg.maxScale - 1)) * 6)))
          : "";
        if (z !== entry.z) {
          entry.z = z;
          el.style.zIndex = z;
        }
        if (isNear !== entry.near) {
          entry.near = isNear;
          el.classList.toggle("is-card-wave-near", isNear);
        }
        if (isPeak !== entry.peak) {
          entry.peak = isPeak;
          el.classList.toggle("is-card-wave-peak", isPeak);
        }
      }

      if (state.active || state.pressedEl || moving) {
        state.raf = requestAnimationFrame(step);
      } else {
        state.raf = 0;
        state.lastTs = 0;
      }
    };

    const wake = () => {
      if (!state.raf) {
        state.lastTs = 0;
        state.raf = requestAnimationFrame(step);
      }
    };

    const clearImmediately = () => {
      state.active = false;
      state.pressedEl = null;
      if (state.raf) {
        cancelAnimationFrame(state.raf);
        state.raf = 0;
        state.lastTs = 0;
      }
      if (!state.cache) return;
      for (const entry of state.cache.entries) {
        const el = entry.el;
        const st = state.items.get(el);
        if (st) {
          st.x = 0;
          st.y = 0;
          st.s = 1;
          st.vx = 0;
          st.vy = 0;
          st.vs = 0;
          st.tf = "";
        }
        el.style.transform = "";
        el.style.zIndex = "";
        entry.z = "";
        entry.near = false;
        entry.peak = false;
        el.classList.remove("is-card-wave-near", "is-card-wave-peak");
      }
    };

    container.addEventListener(
      "pointermove",
      (e) => {
        if (e.pointerType !== "mouse") return;
        state.active = true;
        state.pointerX = e.clientX;
        state.pointerY = e.clientY;
        wake();
      },
      { passive: true }
    );

    container.addEventListener("pointerleave", () => {
      state.active = false;
      state.pressedEl = null;
      wake();
    });

    container.addEventListener("pointerdown", (e) => {
      if (e.button !== 0) return;
      const item = e.target && e.target.closest ? e.target.closest(itemSelector) : null;
      if (item && container.contains(item)) {
        state.pressedEl = item;
        wake();
      }
    });

    const releasePress = () => {
      if (state.pressedEl) {
        state.pressedEl = null;
        wake();
      }
    };
    window.addEventListener("pointerup", releasePress);
    window.addEventListener("pointercancel", releasePress);

    container.addEventListener("dragstart", clearImmediately);
    container.addEventListener("dragend", invalidate);
  }

  function invalidatePanelCardWave(container) {
    const st = container && container.__cardWaveState;
    if (st && st.invalidate) st.invalidate();
  }

  function jellyBounce(el) {
    if (!el || prefersReduced()) return;
    const container = el.parentElement;
    const fn = container && container.__slimDockBounce;
    if (fn) fn(el);
  }

  let dockMorphState = null;

  function clamp01(v) {
    return v < 0 ? 0 : v > 1 ? 1 : v;
  }

  function smoothstep(edge0, edge1, x) {
    const t = clamp01((x - edge0) / Math.max(1e-5, edge1 - edge0));
    return t * t * (3 - 2 * t);
  }

  function clearDockMorphDom(suppressTransition = true) {
    const frame = document.getElementById("dock-morph-frame");
    const panelView = document.getElementById("panel-view");
    const slimView = document.getElementById("slim-view");
    const pillView = document.getElementById("pill-view");
    const wasMorphing = document.body.classList.contains("is-morphing");
    if (suppressTransition && wasMorphing) {
      document.body.classList.add("morph-no-transition");
    }
    document.body.classList.remove(
      "is-morphing",
      "morph-show-panel",
      "morph-show-slim",
      "morph-show-pill",
      "morph-to-panel",
      "morph-to-slim",
      "morph-to-pill"
    );
    if (frame) {
      frame.style.transform = "";
      frame.style.transformOrigin = "";
      frame.style.width = "";
      frame.style.height = "";
      frame.style.borderRadius = "";
      frame.style.removeProperty("--lg-x");
      frame.style.removeProperty("--lg-y");
    }
    for (const el of [panelView, slimView, pillView]) {
      if (!el) continue;
      el.style.transform = "";
      el.style.transformOrigin = "";
      el.style.clipPath = "";
      el.style.opacity = "";
    }
    if (suppressTransition && wasMorphing) {
      void document.body.offsetWidth;
      document.body.classList.remove("morph-no-transition");
    }
  }

  function cancelDockMorph() {
    if (dockMorphState && dockMorphState.raf) {
      cancelAnimationFrame(dockMorphState.raf);
    }
    dockMorphState = null;
    clearDockMorphDom();
  }

  function resolveModeGeometry(mode, stage, isLeftEdge, isLiquid, useLivePill) {
    if (mode === "panel") {
      const r = stage.panel;
      const rad = isLiquid ? 20 : 14;
      return {
        natRect: r,
        visRect: r,
        radii: [rad, rad, rad, rad],
      };
    }
    if (mode === "slim") {
      const rad = isLiquid ? 18 : 14;
      return {
        natRect: stage.slim,
        visRect: stage.slim_shell,
        radii: [rad, rad, rad, rad],
      };
    }
    const basePill = stage.pill;
    let visRect = stage.pill_visual;
    if (useLivePill) {
      const pillEl = document.querySelector("#pill-view .edge-pill");
      if (pillEl) {
        const rect = pillEl.getBoundingClientRect();
        if (rect.width >= 6 && rect.height >= 20) {
          visRect = { x: rect.left, y: rect.top, w: rect.width, h: rect.height };
        }
      }
    }
    const r = isLiquid ? 12 : 10;
    return {
      natRect: basePill,
      visRect,
      radii: isLeftEdge ? [0, r, r, 0] : [r, 0, 0, r],
    };
  }

  function applyViewMorph(viewEl, geom, box, radii, scale, opacity) {
    if (!viewEl || !geom || !geom.natRect || !geom.visRect) return;
    if (opacity <= 0.005) {
      if (viewEl.style.opacity !== "0") {
        viewEl.style.opacity = "0";
      }
      return;
    }
    const { natRect, visRect } = geom;
    const s = Math.max(0.15, scale);
    const dxVis = visRect.x - natRect.x;
    const dyVis = visRect.y - natRect.y;
    const tx = box.x + box.w / 2 - (natRect.x + (dxVis + visRect.w / 2) * s);
    const ty = box.y + box.h / 2 - (natRect.y + (dyVis + visRect.h / 2) * s);
    const ox = natRect.x + tx;
    const oy = natRect.y + ty;
    const cl = Math.max(0, (box.x - ox) / s);
    const ct = Math.max(0, (box.y - oy) / s);
    const cr = Math.max(0, (ox + natRect.w * s - (box.x + box.w)) / s);
    const cb = Math.max(0, (oy + natRect.h * s - (box.y + box.h)) / s);

    viewEl.style.transformOrigin = "0 0";
    viewEl.style.transform = `translate3d(${tx.toFixed(2)}px, ${ty.toFixed(
      2
    )}px, 0) scale(${s.toFixed(4)})`;
    if (cl <= 0.5 && ct <= 0.5 && cr <= 0.5 && cb <= 0.5) {
      if (viewEl.style.clipPath !== "") {
        viewEl.style.clipPath = "";
      }
    } else {
      viewEl.style.clipPath = `inset(${ct.toFixed(1)}px ${cr.toFixed(1)}px ${cb.toFixed(
        1
      )}px ${cl.toFixed(1)}px)`;
    }
    viewEl.style.opacity = clamp01(opacity).toFixed(3);
  }

  function morphCurves(fromMode, toMode, p) {
    const t = clamp01(p);
    if (toMode === "panel") {
      return {
        fromScale: 1 + 0.14 * t,
        fromOp: 1 - smoothstep(0.0, 0.36, t),
        toScale: 0.76 + 0.24 * p,
        toOp: smoothstep(0.1, 0.68, t),
      };
    }
    if (fromMode === "panel") {
      return {
        fromScale: 1 - 0.26 * t,
        fromOp: 1 - smoothstep(0.0, 0.54, t),
        toScale: toMode === "slim" ? 1.12 - 0.12 * p : 0.88 + 0.12 * p,
        toOp: smoothstep(0.4, 0.9, t),
      };
    }
    if (fromMode === "slim" && toMode === "pill") {
      return {
        fromScale: 1 - 0.26 * t,
        fromOp: 1 - smoothstep(0.0, 0.44, t),
        toScale: 0.86 + 0.14 * p,
        toOp: smoothstep(0.46, 0.92, t),
      };
    }
    return {
      fromScale: 1 + 0.16 * t,
      fromOp: 1 - smoothstep(0.0, 0.34, t),
      toScale: 0.76 + 0.24 * p,
      toOp: smoothstep(0.2, 0.82, t),
    };
  }

  function playDockMorph(opts) {
    const { fromMode, toMode, stage, isLeftEdge, isLiquid, onFinish } = opts || {};
    const finishCb = typeof onFinish === "function" ? onFinish : () => {};
    if (!stage || !fromMode || !toMode || fromMode === toMode || prefersReduced()) {
      cancelDockMorph();
      finishCb();
      return;
    }

    const frame = document.getElementById("dock-morph-frame");
    const viewMap = {
      panel: document.getElementById("panel-view"),
      slim: document.getElementById("slim-view"),
      pill: document.getElementById("pill-view"),
    };
    const fromView = viewMap[fromMode];
    const toView = viewMap[toMode];
    if (!frame || !fromView || !toView) {
      cancelDockMorph();
      finishCb();
      return;
    }

    const prev = dockMorphState;
    const fromGeom = resolveModeGeometry(fromMode, stage, isLeftEdge, isLiquid, !prev && fromMode === "pill");
    const toGeom = resolveModeGeometry(toMode, stage, isLeftEdge, isLiquid, false);

    if (prev && prev.raf) {
      cancelAnimationFrame(prev.raf);
    }

    const startRect = prev
      ? { x: prev.bx, y: prev.by, w: prev.bw, h: prev.bh }
      : fromGeom.visRect;
    const startVel = prev
      ? { vx: prev.vx, vy: prev.vy, vw: prev.vw, vh: prev.vh }
      : { vx: 0, vy: 0, vw: 0, vh: 0 };
    const startRadii = prev ? prev.curRadii.slice() : fromGeom.radii.slice();

    const spring =
      toMode === "panel"
        ? { stiffness: 460, damping: 34 }
        : fromMode === "panel"
        ? { stiffness: 500, damping: 36 }
        : { stiffness: 450, damping: 33 };

    const st = {
      raf: 0,
      lastTs: 0,
      startTs: 0,
      bx: startRect.x,
      by: startRect.y,
      bw: startRect.w,
      bh: startRect.h,
      vx: startVel.vx,
      vy: startVel.vy,
      vw: startVel.vw,
      vh: startVel.vh,
      p: 0,
      vp: 0,
      curRadii: startRadii.slice(),
    };
    dockMorphState = st;

    clearDockMorphDom(false);
    document.body.classList.add(
      "is-morphing",
      `morph-show-${fromMode}`,
      `morph-show-${toMode}`,
      `morph-to-${toMode}`
    );

    const targetShell = toView.querySelector(".panel-shell, .slim-shell");
    if (targetShell) {
      const lgX = targetShell.style.getPropertyValue("--lg-x");
      const lgY = targetShell.style.getPropertyValue("--lg-y");
      if (lgX) frame.style.setProperty("--lg-x", lgX);
      if (lgY) frame.style.setProperty("--lg-y", lgY);
    }

    const draw = () => {
      const box = { x: st.bx, y: st.by, w: st.bw, h: st.bh };
      const pt = clamp01(st.p);
      for (let i = 0; i < 4; i++) {
        st.curRadii[i] = startRadii[i] + (toGeom.radii[i] - startRadii[i]) * pt;
      }

      frame.style.transform = `translate3d(${box.x.toFixed(2)}px, ${box.y.toFixed(2)}px, 0)`;
      frame.style.width = `${box.w.toFixed(2)}px`;
      frame.style.height = `${box.h.toFixed(2)}px`;
      frame.style.borderRadius = `${st.curRadii[0].toFixed(2)}px ${st.curRadii[1].toFixed(
        2
      )}px ${st.curRadii[2].toFixed(2)}px ${st.curRadii[3].toFixed(2)}px`;

      const c = morphCurves(fromMode, toMode, st.p);
      applyViewMorph(fromView, fromGeom, box, st.curRadii, c.fromScale, c.fromOp);
      applyViewMorph(toView, toGeom, box, st.curRadii, c.toScale, c.toOp);
    };

    const step = (ts) => {
      if (dockMorphState !== st) return;
      if (!st.startTs) st.startTs = ts;
      const dt = st.lastTs ? Math.min(0.032, (ts - st.lastTs) / 1000) : 0.016;
      st.lastTs = ts;

      const { stiffness, damping } = spring;
      const target = toGeom.visRect;

      const ax = (target.x - st.bx) * stiffness - st.vx * damping;
      const ay = (target.y - st.by) * stiffness - st.vy * damping;
      const aw = (target.w - st.bw) * stiffness - st.vw * damping;
      const ah = (target.h - st.bh) * stiffness - st.vh * damping;
      const ap = (1 - st.p) * stiffness - st.vp * damping;

      st.vx += ax * dt;
      st.vy += ay * dt;
      st.vw += aw * dt;
      st.vh += ah * dt;
      st.vp += ap * dt;

      st.bx += st.vx * dt;
      st.by += st.vy * dt;
      st.bw = Math.max(6, st.bw + st.vw * dt);
      st.bh = Math.max(6, st.bh + st.vh * dt);
      st.p += st.vp * dt;

      draw();

      const maxErr = Math.max(
        Math.abs(target.x - st.bx),
        Math.abs(target.y - st.by),
        Math.abs(target.w - st.bw),
        Math.abs(target.h - st.bh)
      );
      const maxVel = Math.max(
        Math.abs(st.vx),
        Math.abs(st.vy),
        Math.abs(st.vw),
        Math.abs(st.vh)
      );
      const settled =
        ts - st.startTs > 380 ||
        (Math.abs(1 - st.p) < 0.003 &&
          Math.abs(st.vp) < 0.01 &&
          maxErr < 0.35 &&
          maxVel < 1.5);

      if (settled) {
        dockMorphState = null;
        clearDockMorphDom();
        finishCb();
        return;
      }

      st.raf = requestAnimationFrame(step);
    };

    draw();
    st.raf = requestAnimationFrame(step);
  }

  // =========================================================================
  // 16. 双核星轨无限引力（Orbital Singularity Infinity）品牌动态徽标
  //     优化版：静态底盘与星头离屏缓存（0 逐帧梯度分配）+ 24/60fps 自适应 + 空闲休眠
  // =========================================================================
  function initOrbitalInfinityBrands() {
    const slimCanvas = document.getElementById("slim-orbital-canvas");
    const brandCanvas = document.getElementById("brand-orbital-canvas");
    if (!slimCanvas && !brandCanvas) return;

    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    const items = [];

    function makeOffscreen(w, h) {
      const c = document.createElement("canvas");
      c.width = Math.max(1, Math.round(w * dpr));
      c.height = Math.max(1, Math.round(h * dpr));
      return { canvas: c, ctx: c.getContext("2d"), w, h };
    }

    function setupCanvas(canvas, kind, cssW, cssH) {
      if (!canvas) return;
      canvas.width = Math.round(cssW * dpr);
      canvas.height = Math.round(cssH * dpr);
      const ctx = canvas.getContext("2d");
      if (!ctx) return;
      const isSlim = kind === "slim";
      items.push({
        canvas,
        ctx,
        kind,
        isSlim,
        w: cssW,
        h: cssH,
        rx: isSlim ? 13.8 : 9.6,
        ry: isSlim ? 16.0 : 11.4,
        scale: isSlim ? 0.35 : 0.25,
        tilt: isSlim ? -0.09 : -0.04,
        baseCache: makeOffscreen(cssW, cssH),
        headCache1: makeOffscreen(isSlim ? 10 : 7, isSlim ? 10 : 7),
        headCache2: makeOffscreen(isSlim ? 10 : 7, isSlim ? 10 : 7),
        cacheKey: "",
      });
    }

    setupCanvas(slimCanvas, "slim", 40, 40);
    setupCanvas(brandCanvas, "brand", 26, 18);
    if (!items.length) return;

    const IDLE_SLEEP_MS = 8000;
    let slimHovered = false;
    let pointerInside = false;
    let lastActiveTs = performance.now();

    function markActive() {
      lastActiveTs = performance.now();
      ensureRunning();
    }

    const slimBtn = document.getElementById("slim-expand-handle");
    if (slimBtn) {
      slimBtn.addEventListener("mouseenter", () => {
        slimHovered = true;
        markActive();
      });
      slimBtn.addEventListener("mouseleave", () => {
        slimHovered = false;
        lastActiveTs = performance.now();
      });
      slimBtn.addEventListener("focus", () => {
        slimHovered = true;
        markActive();
      });
      slimBtn.addEventListener("blur", () => {
        slimHovered = false;
      });
    }

    document.addEventListener("pointerenter", () => {
      pointerInside = true;
      markActive();
    });
    document.addEventListener("pointerleave", () => {
      pointerInside = false;
      lastActiveTs = performance.now();
    });
    document.addEventListener(
      "pointermove",
      () => {
        pointerInside = true;
        const now = performance.now();
        if (now - lastActiveTs > 400) {
          lastActiveTs = now;
          ensureRunning();
        }
      },
      { passive: true }
    );
    window.addEventListener("focus", markActive);

    function parseHexOrRgb(raw) {
      const s = (raw || "").trim();
      if (s.startsWith("#")) {
        const hex = s.slice(1);
        if (hex.length === 3) {
          return [
            parseInt(hex[0] + hex[0], 16),
            parseInt(hex[1] + hex[1], 16),
            parseInt(hex[2] + hex[2], 16),
          ];
        }
        if (hex.length >= 6) {
          return [
            parseInt(hex.slice(0, 2), 16),
            parseInt(hex.slice(2, 4), 16),
            parseInt(hex.slice(4, 6), 16),
          ];
        }
      }
      const m = s.match(/rgba?\((\d+)[,\s]+(\d+)[,\s]+(\d+)/i);
      if (m) return [Number(m[1]), Number(m[2]), Number(m[3])];
      return [167, 139, 250];
    }

    function mixRgb(a, b, t) {
      return [
        Math.round(a[0] + (b[0] - a[0]) * t),
        Math.round(a[1] + (b[1] - a[1]) * t),
        Math.round(a[2] + (b[2] - a[2]) * t),
      ];
    }

    function rgba(rgb, a) {
      return `rgba(${rgb[0]}, ${rgb[1]}, ${rgb[2]}, ${a})`;
    }

    function deriveCompanionColor(rgb) {
      const max = Math.max(rgb[0], rgb[1], rgb[2]);
      const min = Math.min(rgb[0], rgb[1], rgb[2]);
      if (max - min < 22) return [148, 163, 184];
      return mixRgb([rgb[2], Math.min(255, rgb[1] + 24), Math.min(255, rgb[0] + 40)], [96, 165, 250], 0.42);
    }

    function lemniscate(t, rx, ry, tilt) {
      const x0 = rx * Math.cos(t);
      const y0 = ry * Math.sin(2 * t) * 0.5;
      const ct = Math.cos(tilt);
      const st = Math.sin(tilt);
      return {
        x: x0 * ct - y0 * st,
        y: x0 * st + y0 * ct,
      };
    }

    let accentRgb = [167, 139, 250];
    let accent2Rgb = [96, 165, 250];
    let lightRgb = [236, 244, 255];
    let paletteKey = "";
    let lastPaletteCheck = 0;

    function refreshPalette(now, isLight) {
      if (now - lastPaletteCheck < 600 && paletteKey) return;
      lastPaletteCheck = now;
      const cs = getComputedStyle(document.documentElement);
      const raw = cs.getPropertyValue("--accent").trim();
      const raw2 = cs.getPropertyValue("--accent-2").trim();
      const nextKey = `${raw}|${raw2}|${isLight ? 1 : 0}`;
      if (nextKey === paletteKey) return;
      paletteKey = nextKey;
      accentRgb = parseHexOrRgb(raw);
      accent2Rgb = raw2 ? parseHexOrRgb(raw2) : deriveCompanionColor(accentRgb);
      lightRgb = mixRgb(accentRgb, [255, 255, 255], 0.72);
    }

    function rebuildItemCaches(item, isLight) {
      if (item.cacheKey === paletteKey) return;
      item.cacheKey = paletteKey;

      const { baseCache, headCache1, headCache2, w, h, rx, ry, scale, tilt, isSlim } = item;
      const cx = w / 2;
      const cy = h / 2;
      const bctx = baseCache.ctx;
      bctx.save();
      bctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      bctx.clearRect(0, 0, w, h);

      // 1) 静态无硬边柔光能量井
      const wellR = isSlim ? 19.2 : 12.2;
      const well = bctx.createRadialGradient(cx, cy, 0, cx, cy, wellR);
      if (isLight) {
        well.addColorStop(0, "rgba(15, 23, 42, 0.38)");
        well.addColorStop(0.42, rgba(accentRgb, 0.22));
        well.addColorStop(0.76, rgba(accentRgb, 0.06));
        well.addColorStop(1, rgba(accentRgb, 0));
      } else {
        well.addColorStop(0, "rgba(3, 5, 16, 0.72)");
        well.addColorStop(0.42, rgba(accentRgb, 0.25));
        well.addColorStop(0.76, rgba(accentRgb, 0.08));
        well.addColorStop(1, rgba(accentRgb, 0));
      }
      bctx.fillStyle = well;
      bctx.beginPath();
      bctx.arc(cx, cy, wellR, 0, Math.PI * 2);
      bctx.fill();

      // 2) 左右双引力光核（静态发光底座）
      const focusDist = rx * 0.56;
      for (const dir of [-1, 1]) {
        const fx = cx + Math.cos(tilt) * focusDist * dir;
        const fy = cy + Math.sin(tilt) * focusDist * dir;
        const fr = isSlim ? 4.8 : 3.0;
        const fg = bctx.createRadialGradient(fx, fy, 0, fx, fy, fr);
        fg.addColorStop(0, "rgba(255, 255, 255, 0.88)");
        fg.addColorStop(0.3, rgba(dir < 0 ? accentRgb : accent2Rgb, 0.72));
        fg.addColorStop(1, rgba(accentRgb, 0));
        bctx.fillStyle = fg;
        bctx.beginPath();
        bctx.arc(fx, fy, fr, 0, Math.PI * 2);
        bctx.fill();
      }

      // 3) 精密星轨刻线
      bctx.beginPath();
      for (let i = 0; i <= 64; i++) {
        const t = (i / 64) * Math.PI * 2;
        const p = lemniscate(t, rx, ry, tilt);
        if (i === 0) bctx.moveTo(cx + p.x, cy + p.y);
        else bctx.lineTo(cx + p.x, cy + p.y);
      }
      bctx.strokeStyle = rgba(lightRgb, isLight ? 0.34 : 0.24);
      bctx.lineWidth = Math.max(0.85, 1.5 * scale);
      bctx.stroke();
      bctx.restore();

      // 4) 缓存两颗耀眼星头 Sprite（运行期 0 梯度分配）
      const buildHead = (cache, col) => {
        const hctx = cache.ctx;
        const hw = cache.w;
        const hh = cache.h;
        const hr = Math.min(hw, hh) * 0.48;
        hctx.save();
        hctx.setTransform(dpr, 0, 0, dpr, 0, 0);
        hctx.clearRect(0, 0, hw, hh);
        const hg = hctx.createRadialGradient(hw / 2, hh / 2, 0, hw / 2, hh / 2, hr);
        hg.addColorStop(0, "rgba(255, 255, 255, 1)");
        hg.addColorStop(0.34, rgba(col, 0.85));
        hg.addColorStop(1, rgba(col, 0));
        hctx.fillStyle = hg;
        hctx.beginPath();
        hctx.arc(hw / 2, hh / 2, hr, 0, Math.PI * 2);
        hctx.fill();
        hctx.restore();
      };
      buildHead(headCache1, accentRgb);
      buildHead(headCache2, accent2Rgb);
    }

    function drawOrbital(item, phase, isLight) {
      rebuildItemCaches(item, isLight);
      const { ctx, w, h, rx, ry, scale, tilt, isSlim, baseCache, headCache1, headCache2 } = item;
      const cx = w / 2;
      const cy = h / 2;

      ctx.save();
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.clearRect(0, 0, w, h);

      // 一次性贴上缓存好的能量井 + 双核 + 星轨底线
      ctx.drawImage(baseCache.canvas, 0, 0, w, h);

      // 双高能星轨拖尾（轻量化 14 / 10 段）+ 缓存星头贴图
      const streams = [
        { head: phase * 1.65, col: accentRgb, sprite: headCache1 },
        { head: phase * 1.65 + Math.PI, col: accent2Rgb, sprite: headCache2 },
      ];
      const tailSteps = isSlim ? 14 : 10;
      ctx.lineCap = "round";
      for (const st of streams) {
        for (let i = 0; i < tailSteps; i++) {
          const frac = i / tailSteps;
          const t0 = st.head - frac * 2.15;
          const t1 = st.head - (frac + 1 / tailSteps) * 2.15;
          const p0 = lemniscate(t0, rx, ry, tilt);
          const p1 = lemniscate(t1, rx, ry, tilt);
          const fade = Math.pow(1 - frac, 1.8);
          const col = mixRgb([255, 255, 255], st.col, Math.min(1, frac * 1.7));

          ctx.beginPath();
          ctx.moveTo(cx + p0.x, cy + p0.y);
          ctx.lineTo(cx + p1.x, cy + p1.y);
          ctx.strokeStyle = rgba(col, fade * 0.96);
          ctx.lineWidth = Math.max(0.7, (3.4 * fade + 0.6) * scale);
          ctx.stroke();
        }

        const hp = lemniscate(st.head, rx, ry, tilt);
        const sw = st.sprite.w;
        const sh = st.sprite.h;
        ctx.drawImage(st.sprite.canvas, cx + hp.x - sw / 2, cy + hp.y - sh / 2, sw, sh);
      }

      // 环绕微尘星粒（仅胶囊顶部）
      if (isSlim) {
        for (let i = 0; i < 6; i++) {
          const t = phase * (0.65 + (i % 3) * 0.18) + i * 1.37;
          const p = lemniscate(t, rx * (0.94 + (i % 2) * 0.12), ry * (0.94 + (i % 3) * 0.08), tilt);
          const twinkle = 0.35 + 0.65 * Math.abs(Math.sin(phase * 2.2 + i * 1.9));
          const pr = 0.85 * (0.7 + 0.5 * twinkle);
          ctx.fillStyle = rgba(lightRgb, twinkle * 0.85);
          ctx.beginPath();
          ctx.arc(cx + p.x, cy + p.y, pr, 0, Math.PI * 2);
          ctx.fill();
        }
      }

      ctx.restore();
    }

    let phase = 0.6;
    let speedMult = 1.0;
    let lastTs = performance.now();
    let lastDrawTs = 0;
    let rafId = 0;

    function shouldAnimate() {
      const b = document.body;
      if (document.hidden || b.classList.contains("fx-paused") || b.classList.contains("is-morphing")) {
        return false;
      }
      if (b.classList.contains("is-collapsed") && !b.classList.contains("is-slim")) {
        return false;
      }
      return true;
    }

    function isIdleSleep(now) {
      if (slimHovered || pointerInside) return false;
      return now - lastActiveTs > IDLE_SLEEP_MS;
    }

    function renderFrame(now, advance) {
      const b = document.body;
      const isLight = b.classList.contains("theme-light");
      const showSlim = b.classList.contains("is-slim");
      const showBrand = !b.classList.contains("is-collapsed") && !showSlim;

      refreshPalette(now, isLight);

      if (advance) {
        const dt = Math.min((now - lastTs) / 1000, 0.08);
        const targetSpeed = slimHovered && showSlim ? 2.35 : 1.0;
        speedMult += (targetSpeed - speedMult) * Math.min(1, dt * 6);
        phase += dt * speedMult;
      }
      lastTs = now;
      lastDrawTs = now;

      for (const item of items) {
        if (item.isSlim && showSlim) {
          drawOrbital(item, phase, isLight);
        } else if (!item.isSlim && showBrand) {
          drawOrbital(item, phase, isLight);
        }
      }
    }

    function tick(now) {
      rafId = 0;
      if (!shouldAnimate()) return;
      if (prefersReduced()) {
        renderFrame(now, false);
        return;
      }
      if (isIdleSleep(now)) {
        // 空闲休眠：停止 rAF 循环，GPU/CPU 占用降至 0%
        return;
      }
      // 悬停时满帧 60fps；常态 24fps（间隔 ~42ms），兼顾丝滑与极低 GPU 合成开销
      const minInterval = slimHovered ? 0 : 42;
      if (now - lastDrawTs >= minInterval) {
        renderFrame(now, true);
      }
      rafId = requestAnimationFrame(tick);
    }

    function ensureRunning() {
      if (!shouldAnimate()) return;
      const now = performance.now();
      if (isIdleSleep(now) || prefersReduced()) {
        renderFrame(now, false);
        return;
      }
      if (!rafId) {
        lastTs = now;
        lastDrawTs = 0;
        rafId = requestAnimationFrame(tick);
      }
    }

    const obs = new MutationObserver(() => {
      lastPaletteCheck = 0;
      lastActiveTs = performance.now();
      ensureRunning();
    });
    obs.observe(document.body, { attributes: true, attributeFilter: ["class"] });
    obs.observe(document.documentElement, { attributes: true, attributeFilter: ["style", "class"] });
    document.addEventListener("visibilitychange", () => {
      if (!document.hidden) markActive();
    });

    ensureRunning();
  }

  initGlobalHoverFX();
  initGlobalPress();
  initAmbientPause();
  initOrbitalInfinityBrands();

  window.DockMotion = {
    ACCENT_PRESETS,
    resolveAccentHex,
    applyAccentTheme,
    syncSlidingIndicator,
    triggerListEnter,
    playPaneEnter,
    attachMagnet,
    attachSlimDockWave,
    triggerSlimWaveEnter,
    triggerSlimWaveLeave,
    invalidateSlimWave,
    attachPanelCardWave,
    invalidatePanelCardWave,
    playDockMorph,
    cancelDockMorph,
    jellyBounce,
    spawnRipple,
    triggerLikeBurst,
    flashCopyState,
    bindHoldToConfirm,
    runViewTransition,
    beginFlip,
    endFlip,
    prefersReduced,
  };
})();
