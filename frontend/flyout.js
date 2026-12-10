const { invoke } = window.__TAURI__.core;
const { listen, emit } = window.__TAURI__.event;
let currentFlyoutMode = "list";
let leaveTimer = null;

document.body.addEventListener("pointerenter", () => {
  clearTimeout(leaveTimer);
  if (currentFlyoutMode === "preview") {
    emit("flyout-hover", true);
  }
});

document.body.addEventListener("pointerleave", () => {
  if (currentFlyoutMode === "preview") {
    emit("flyout-hover", false);
    clearTimeout(leaveTimer);
    leaveTimer = setTimeout(() => {
      invoke("close_flyout_window");
    }, 220);
  }
});

function createIconNode(dataUrl, fallbackName) {
  if (dataUrl) {
    const img = document.createElement("img");
    img.className = "app-icon";
    img.src = dataUrl;
    img.alt = "";
    img.draggable = false;
    return img;
  }
  const box = document.createElement("div");
  box.className = "app-icon";
  box.textContent = (fallbackName || "A").slice(0, 1).toUpperCase();
  return box;
}

function renderFlyoutData(payload) {
  if (!payload) return;
  const cardEl = document.getElementById("flyout-card");
  if (cardEl) {
    const alreadyOpen = cardEl.classList.contains("is-open") && !cardEl.classList.contains("is-closing");
    cardEl.classList.remove("is-closing");
    if (!alreadyOpen) {
      cardEl.classList.remove("is-open");
      void cardEl.offsetWidth;
      requestAnimationFrame(() => cardEl.classList.add("is-open"));
    }
  }
  document.body.classList.toggle("theme-light", payload.theme === "light");
  document.body.classList.toggle("theme-dark", payload.theme !== "light");
  document.body.classList.toggle("glass-liquid", payload.glass_mode === "liquid");
  const glassOp = Math.min(100, Math.max(0, Number(payload.glass_opacity ?? 38)));
  const stdOp = Math.min(100, Math.max(0, Number(payload.panel_opacity ?? 94)));
  document.documentElement.style.setProperty("--glass-alpha", (glassOp / 100).toFixed(2));
  document.documentElement.style.setProperty("--std-alpha", (stdOp / 100).toFixed(2));
  document.body.classList.toggle("flyout-side-right", payload.side === "right");
  document.body.classList.toggle("flyout-side-left", payload.side !== "right");
  if (window.DockMotion) {
    window.DockMotion.applyAccentTheme(payload.accent_color || "mono", payload.theme || "dark");
  }

  const isPreview = payload.mode === "preview";
  currentFlyoutMode = isPreview ? "preview" : "list";
  document.body.classList.toggle("flyout-preview-mode", isPreview);

  const titleWrap = document.getElementById("flyout-title-wrap");
  titleWrap.innerHTML = "";
  const countBadge = Object.assign(document.createElement("span"), {
    className: "badge",
    textContent: String((payload.windows || []).length),
  });
  titleWrap.append(
    createIconNode(payload.icon_data_url, payload.name),
    Object.assign(document.createElement("span"), {
      className: "flyout-app-name",
      textContent: payload.name,
    }),
    countBadge
  );

  const list = document.getElementById("flyout-list");
  list.innerHTML = "";
  list.className = isPreview ? "flyout-thumb-grid" : "flyout-list";
  list.classList.remove("content-fade");
  void list.offsetWidth;
  list.classList.add("content-fade");

  if (isPreview) {
    (payload.windows || []).forEach((win, idx) => {
      const card = document.createElement("div");
      card.className = "thumb-card";
      card.style.setProperty("--stagger", String(Math.min(idx, 8)));

      const head = document.createElement("div");
      head.className = "thumb-head";
      const title = document.createElement("span");
      title.className = "thumb-title";
      title.textContent = win.title || payload.name;

      const actions = document.createElement("div");
      actions.className = "thumb-actions";

      const pinBtn = document.createElement("button");
      pinBtn.className = `flyout-act-btn ${win.is_topmost ? "active" : ""}`;
      pinBtn.title = win.is_topmost ? "取消置顶" : "置顶窗口";
      pinBtn.textContent = "📌";
      pinBtn.addEventListener("click", async (e) => {
        e.stopPropagation();
        const nowTopmost = await invoke("toggle_window_topmost", { hwnd: win.hwnd });
        win.is_topmost = Boolean(nowTopmost);
        pinBtn.classList.toggle("active", win.is_topmost);
      });

      const closeBtn = document.createElement("button");
      closeBtn.className = "flyout-act-btn danger";
      closeBtn.title = "关闭窗口";
      closeBtn.textContent = "✕";
      closeBtn.addEventListener("click", async (e) => {
        e.stopPropagation();
        await invoke("close_target_window", { hwnd: win.hwnd });
        card.remove();
        const remaining = list.children.length;
        countBadge.textContent = String(remaining);
        if (remaining === 0) await invoke("close_flyout_window");
      });

      actions.append(pinBtn, closeBtn);
      head.append(title, actions);

      const stage = document.createElement("div");
      stage.className = "thumb-stage";
      if (win.preview_data_url) {
        const img = document.createElement("img");
        img.className = "thumb-img";
        img.src = win.preview_data_url;
        img.alt = "";
        img.draggable = false;
        stage.appendChild(img);
      } else {
        const ph = document.createElement("div");
        ph.className = "thumb-placeholder";
        ph.append(
          createIconNode(payload.icon_data_url, payload.name),
          Object.assign(document.createElement("span"), {
            textContent: win.minimized ? "已最小化 · 点击恢复" : "点击切换窗口",
          })
        );
        stage.appendChild(ph);
      }

      card.append(head, stage);
      card.addEventListener("click", async (e) => {
        if (window.DockMotion) window.DockMotion.spawnRipple(card, e);
        await invoke("toggle_taskbar_window", { hwnd: win.hwnd });
        await invoke("close_flyout_window");
      });
      list.appendChild(card);
    });
    return;
  }

  (payload.windows || []).forEach((win, idx) => {
    const item = document.createElement("div");
    item.className = "flyout-item";
    item.style.setProperty("--stagger", String(Math.min(idx, 10)));
    item.title = win.title;

    const dot = document.createElement("span");
    dot.className = "status-dot running";
    const text = document.createElement("span");
    text.className = "flyout-item-title";
    text.textContent = win.title;

    const actions = document.createElement("div");
    actions.className = "flyout-item-actions";

    const pinBtn = document.createElement("button");
    pinBtn.className = `flyout-act-btn ${win.is_topmost ? "active" : ""}`;
    pinBtn.title = win.is_topmost ? "取消窗口置顶" : "置顶该窗口";
    pinBtn.textContent = "📌";
    pinBtn.addEventListener("click", async (e) => {
      e.stopPropagation();
      const nowTopmost = await invoke("toggle_window_topmost", { hwnd: win.hwnd });
      win.is_topmost = Boolean(nowTopmost);
      pinBtn.classList.toggle("active", win.is_topmost);
      pinBtn.title = win.is_topmost ? "取消窗口置顶" : "置顶该窗口";
    });

    const minBtn = document.createElement("button");
    minBtn.className = "flyout-act-btn";
    minBtn.title = "最小化该窗口";
    minBtn.textContent = "–";
    minBtn.addEventListener("click", async (e) => {
      e.stopPropagation();
      await invoke("minimize_target_window", { hwnd: win.hwnd });
    });

    const closeBtn = document.createElement("button");
    closeBtn.className = "flyout-act-btn danger";
    closeBtn.title = "关闭该窗口";
    closeBtn.textContent = "✕";
    closeBtn.addEventListener("click", async (e) => {
      e.stopPropagation();
      await invoke("close_target_window", { hwnd: win.hwnd });
      item.remove();
      const remaining = list.children.length;
      countBadge.textContent = String(remaining);
      if (remaining === 0) {
        await invoke("close_flyout_window");
      }
    });

    actions.append(pinBtn, minBtn, closeBtn);
    item.append(dot, text, actions);
    item.addEventListener("click", async (e) => {
      if (window.DockMotion) window.DockMotion.spawnRipple(item, e);
      await invoke("toggle_taskbar_window", { hwnd: win.hwnd });
      await invoke("close_flyout_window");
    });
    list.appendChild(item);
  });
}

window.addEventListener("DOMContentLoaded", async () => {
  document.getElementById("flyout-close").addEventListener("click", () => {
    invoke("close_flyout_window");
  });

  window.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      invoke("close_flyout_window");
    }
  });

  await listen("flyout-data", (event) => {
    renderFlyoutData(event.payload);
  });

  await listen("flyout-closing", () => {
    const cardEl = document.getElementById("flyout-card");
    if (cardEl) {
      cardEl.classList.remove("is-open");
      cardEl.classList.add("is-closing");
    }
  });
});
