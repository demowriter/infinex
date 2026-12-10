const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const AUTO_LAUNCH_GROUP = "__auto_launch__";

const state = {
  expanded: false,
  config: {
    edge: "right",
    dock_y_ratio: 0.45,
    theme: "dark",
    accent_color: "mono",
    theme_effect: "none",
    pinned: false,
    dock_mode: "pill",
    hover_expand: false,
    workspace_groups: ["开发", "沟通"],
    snippets: [],
    quick_actions: [],
    active_tab: "windows",
    saved_view_mode: "small",
    saved_section_height: 226,
    slim_cols: 1,
    slim_height: null,
    slim_quick_actions: ["pick", "qr"],
    saved_apps: [],
    quick_note: "",
    todos: [],
  },
  autostart: false,
  pickedExes: new Set(),
  runningProcessKeys: new Set(),
  taskbarWindows: [],
  savedExpanded: true,
  savedSearchOpen: false,
  savedFilter: "",
  activeGroup: AUTO_LAUNCH_GROUP, // "__auto_launch__" | "" (all) | group name
  pickedSortDir: "asc",
  pickedViewMode: (localStorage.getItem("infinex_picked_view") || localStorage.getItem("dockpick_picked_view")) === "grid" ? "grid" : "list",
  editingId: null,
  dragSrcId: null,
  flyout: null,
  flyoutSide: "left",
  pickerOpen: false,
  pickerSelected: new Set(),
  pickerFilter: "",
  pickingMode: false,
};

let refreshTimer = null;
let toastTimer = null;
let hoverExpandTimer = null;
let previewHoverTimer = null;
let previewCloseTimer = null;
let flyoutHovered = false;

function normPath(p) {
  return (p || "").trim().replace(/\//g, "\\").toLowerCase();
}

function exeMatchKey(p) {
  const norm = normPath(p);
  const marker = "\\windowsapps\\";
  const pos = norm.indexOf(marker);
  if (pos >= 0) {
    const prefix = norm.slice(0, pos + marker.length);
    const after = norm.slice(pos + marker.length);
    const slash = after.indexOf("\\");
    const pkgDir = slash >= 0 ? after.slice(0, slash) : after;
    const rest = slash >= 0 ? after.slice(slash) : "";
    const dbl = pkgDir.indexOf("__");
    if (dbl > 0) {
      const beforePub = pkgDir.slice(0, dbl);
      const pubId = pkgDir.slice(dbl + 2);
      const us = beforePub.indexOf("_");
      if (us > 0 && pubId) {
        const pkgName = beforePub.slice(0, us);
        return `${prefix}${pkgName}___${pubId}${rest}`;
      }
    }
  }
  return norm;
}

function showToast(msg) {
  const el = document.getElementById("toast-msg");
  el.textContent = msg;
  el.classList.remove("hidden", "toast-out", "toast-in");
  void el.offsetWidth;
  el.classList.add("toast-in");
  clearTimeout(toastTimer);
  clearTimeout(el._outTimer);
  el._outTimer = setTimeout(() => {
    el.classList.remove("toast-in");
    el.classList.add("toast-out");
  }, 2180);
  toastTimer = setTimeout(() => {
    el.classList.add("hidden");
    el.classList.remove("toast-in", "toast-out");
    el.textContent = "";
  }, 2600);
}

window.DockHelpers = { state, showToast };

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

function groupWindowsByExe(windows) {
  const map = new Map();
  for (const win of windows) {
    const key = exeMatchKey(win.exe_path);
    if (!map.has(key)) {
      map.set(key, {
        normExe: key,
        exe_path: win.exe_path,
        process_name: win.process_name,
        icon_data_url: win.icon_data_url,
        windows: [],
        isTray: false,
      });
    }
    const group = map.get(key);
    group.windows.push(win);
    if (!group.icon_data_url && win.icon_data_url) {
      group.icon_data_url = win.icon_data_url;
    }
  }
  return Array.from(map.values());
}

function getSortedPickedGroups() {
  const savedByPath = new Map(
    (state.config.saved_apps || []).map((a) => [exeMatchKey(a.exe_path), a])
  );
  const pickedWindows = state.taskbarWindows.filter((w) =>
    state.pickedExes.has(exeMatchKey(w.exe_path))
  );
  const groups = groupWindowsByExe(pickedWindows);
  const seenKeys = new Set(groups.map((g) => g.normExe));

  for (const saved of state.config.saved_apps || []) {
    const key = exeMatchKey(saved.exe_path);
    if (state.pickedExes.has(key) && state.runningProcessKeys.has(key) && !seenKeys.has(key)) {
      seenKeys.add(key);
      groups.push({
        normExe: key,
        exe_path: saved.exe_path,
        process_name: saved.name,
        icon_data_url: saved.icon_data_url,
        windows: [],
        isTray: true,
      });
    }
  }

  groups.sort((a, b) => {
    const sa = savedByPath.get(a.normExe);
    const sb = savedByPath.get(b.normExe);
    const memDiff = (sb ? 1 : 0) - (sa ? 1 : 0);
    if (memDiff !== 0) return memDiff;
    const nameA = (sa ? sa.name : a.process_name) || "";
    const nameB = (sb ? sb.name : b.process_name) || "";
    const cmp = nameA.localeCompare(nameB, "zh-CN", { sensitivity: "base" });
    return state.pickedSortDir === "desc" ? -cmp : cmp;
  });
  return { groups, savedByPath };
}

function applyShellClasses() {
  const body = document.body;
  const isSlim = !state.expanded && state.config.dock_mode === "slim";
  const isPill = !state.expanded && state.config.dock_mode !== "slim";

  body.classList.toggle("is-expanded", state.expanded);
  body.classList.toggle("is-slim", isSlim);
  body.classList.toggle("is-collapsed", isPill);
  body.classList.toggle("edge-left", state.config.edge === "left");
  body.classList.toggle("edge-right", state.config.edge !== "left");
  body.classList.toggle("theme-light", state.config.theme === "light");
  body.classList.toggle("theme-dark", state.config.theme !== "light");
  const glassMode = state.config.glass_mode === "liquid" ? "liquid" : "standard";
  body.classList.toggle("glass-liquid", glassMode === "liquid");
  document.querySelectorAll("#glass-mode-pills .glass-pill").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.glass === glassMode);
  });
  const glassOpacity = Math.min(100, Math.max(0, Number(state.config.glass_opacity ?? 38)));
  const panelOpacity = Math.min(100, Math.max(0, Number(state.config.panel_opacity ?? 94)));
  const activeOpacity = glassMode === "liquid" ? glassOpacity : panelOpacity;
  document.documentElement.style.setProperty("--glass-alpha", (glassOpacity / 100).toFixed(2));
  document.documentElement.style.setProperty("--std-alpha", (panelOpacity / 100).toFixed(2));
  const opSlider = document.getElementById("glass-opacity-slider");
  const opVal = document.getElementById("glass-opacity-val");
  if (opSlider) {
    opSlider.value = String(activeOpacity);
    const pct = ((activeOpacity / 100) * 100).toFixed(1) + "%";
    opSlider.style.setProperty("--slider-pct", pct);
  }
  if (opVal) opVal.textContent = `${activeOpacity}%`;

  if (window.DockMotion) {
    const resolvedHex = window.DockMotion.applyAccentTheme(
      state.config.accent_color || "mono",
      state.config.theme || "dark"
    );
    const activeAccent = (state.config.accent_color || "mono").toLowerCase();
    document.querySelectorAll("#accent-popover .accent-swatch").forEach((sw) => {
      sw.classList.toggle("active", !state.config.persona_theme && sw.dataset.accent === activeAccent);
    });
    const colorInput = document.getElementById("accent-custom-input");
    if (colorInput && /^#[0-9a-f]{6}$/i.test(resolvedHex)) {
      colorInput.value = resolvedHex;
    }
  }

  applyPersonaTheme(state.config.persona_theme || "", state.config.persona_watermark !== false);

  if (window.DockEffects) {
    const activeEffect = window.DockEffects.setEffect(state.config.theme_effect || "none");
    document.querySelectorAll("#effect-pills .effect-pill").forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.effect === activeEffect);
    });
  }

  const slimCols = Math.min(3, Math.max(1, Number(state.config.slim_cols) || 1));
  body.classList.toggle("slim-cols-1", slimCols === 1);
  body.classList.toggle("slim-cols-2", slimCols === 2);
  body.classList.toggle("slim-cols-3", slimCols === 3);
  renderSlimQuickActions();

  const activeTab = state.config.active_tab || "windows";
  document.querySelectorAll(".rail-btn[data-tab]").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.tab === activeTab);
  });
  ["windows", "clipboard", "actions", "tools", "notes", "pet", "live2d"].forEach((tab) => {
    document.getElementById(`tab-${tab}`).classList.toggle("hidden", tab !== activeTab);
  });

  const prevShownTab = document.body.dataset.activeTab || "";
  document.body.dataset.activeTab = activeTab;
  if (prevShownTab && prevShownTab !== activeTab && window.DockMotion) {
    window.DockMotion.playPaneEnter(document.getElementById(`tab-${activeTab}`));
  }

  document.body.dataset.expanded = state.expanded ? "1" : "0";
  if (window.DockEffects) {
    window.DockEffects.sync();
  }
  if (window.DockPetTab) {
    window.DockPetTab.sync();
  }
  if (window.DockLive2DTab) {
    window.DockLive2DTab.sync();
  }

  const savedSection = document.getElementById("section-saved");
  savedSection.classList.toggle("collapsed", !state.savedExpanded);

  const viewMode = ["small", "large", "list"].includes(state.config.saved_view_mode)
    ? state.config.saved_view_mode
    : "small";
  const savedList = document.getElementById("saved-list");
  savedList.classList.toggle("view-small", viewMode === "small");
  savedList.classList.toggle("view-large", viewMode === "large");
  savedList.classList.toggle("view-list", viewMode === "list");
  const savedHeight = Math.min(
    440,
    Math.max(100, Number(state.config.saved_section_height) || 226)
  );
  savedList.style.maxHeight = `${savedHeight}px`;

  document.querySelectorAll("#saved-view-switcher .view-mode-btn").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.view === viewMode);
  });
  const searchActive = state.savedExpanded && state.savedSearchOpen;
  document.getElementById("btn-saved-search").classList.toggle("active", searchActive);
  document.getElementById("saved-search-wrap").classList.toggle("hidden", !searchActive);

  document.getElementById("btn-pin").classList.toggle("active", Boolean(state.config.pinned));
  document
    .getElementById("btn-dock-mode")
    .classList.toggle("active", state.config.dock_mode === "slim");
  document.getElementById("chk-autostart").checked = Boolean(state.autostart);
  document.getElementById("chk-hover-expand").checked = Boolean(state.config.hover_expand);
  document.getElementById("btn-crosshair").classList.toggle("picking", Boolean(state.pickingMode));
  document.getElementById("btn-picked-sort").textContent =
    state.pickedSortDir === "desc" ? "Z↑" : "A↓";

  const pickedList = document.getElementById("picked-list");
  if (pickedList) {
    pickedList.classList.toggle("view-grid", state.pickedViewMode === "grid");
    pickedList.classList.toggle("view-list", state.pickedViewMode !== "grid");
  }
  document.querySelectorAll("#picked-view-switcher .view-mode-btn").forEach((btn) => {
    btn.classList.toggle("active", btn.dataset.view === state.pickedViewMode);
  });

  if (window.DockMotion) {
    window.DockMotion.syncSlidingIndicator(
      document.querySelector(".module-rail"),
      ".rail-btn.active",
      "rail-indicator",
      "y"
    );
    window.DockMotion.syncSlidingIndicator(
      document.getElementById("workspace-bar"),
      ".ws-chip.active",
      "ws-indicator",
      "x"
    );
    window.DockMotion.syncSlidingIndicator(
      document.getElementById("saved-view-switcher"),
      ".view-mode-btn.active",
      "viewmode-indicator",
      "x"
    );
    window.DockMotion.syncSlidingIndicator(
      document.getElementById("picked-view-switcher"),
      ".view-mode-btn.active",
      "viewmode-indicator",
      "x"
    );
    window.DockMotion.syncSlidingIndicator(
      document.getElementById("glass-mode-pills"),
      ".glass-pill.active",
      "glassmode-indicator",
      "x"
    );
    window.DockMotion.syncSlidingIndicator(
      document.getElementById("effect-pills"),
      ".effect-pill.active",
      "effect-indicator",
      "x"
    );
  }
  if (window.DockWorkbench && window.DockWorkbench.syncIndicators) {
    requestAnimationFrame(() => window.DockWorkbench.syncIndicators());
  }
}

async function switchTab(tab) {
  // 先切界面再收浮窗，点击的反馈不等待 IPC 往返
  if (state.flyout) {
    closeFlyout().catch(() => {});
  }
  state.config.active_tab = tab;
  applyShellClasses();
  if (window.DockWorkbench && window.DockWorkbench.syncIndicators) {
    window.DockWorkbench.syncIndicators();
  }
  if (tab === "actions" && window.DockWorkbench) {
    window.DockWorkbench.refreshActionStatuses();
  }
  if (tab === "pet" && window.DockPetTab) {
    window.DockPetTab.sync();
  }
  if (tab === "live2d" && window.DockLive2DTab) {
    window.DockLive2DTab.sync();
  }
  try {
    state.config = await invoke("set_active_tab", { tab });
  } catch (err) {
    showToast(String(err));
  }
}

function cancelHoverPreview() {
  clearTimeout(previewHoverTimer);
  previewHoverTimer = null;
  clearTimeout(previewCloseTimer);
  previewCloseTimer = null;
}

function scheduleHoverPreview(info) {
  clearTimeout(previewCloseTimer);
  previewCloseTimer = null;
  clearTimeout(previewHoverTimer);
  // 同一应用的预览已开着时不再重复触发：避免「重建行 -> enter -> 再截图」空转
  if (state.flyout && state.flyout.preview && state.flyout.normExe === info.normExe) return;
  const alreadyPreviewing = Boolean(state.flyout && state.flyout.preview);
  const delay = alreadyPreviewing ? 95 : 260;
  previewHoverTimer = setTimeout(() => {
    previewHoverTimer = null;
    if (state.flyout && !state.flyout.preview) return;
    openFlyout({ ...info, preview: true });
  }, delay);
}

function schedulePreviewClose() {
  clearTimeout(previewHoverTimer);
  previewHoverTimer = null;
  clearTimeout(previewCloseTimer);
  previewCloseTimer = setTimeout(() => {
    previewCloseTimer = null;
    if (!flyoutHovered && state.flyout && state.flyout.preview) {
      closeFlyout();
    }
  }, 240);
}

async function openFlyout(info) {
  if (!info.preview && state.flyout && state.flyout.normExe === info.normExe && !state.flyout.preview) {
    await closeFlyout();
    return;
  }
  const matching = state.taskbarWindows.filter(
    (w) => exeMatchKey(w.exe_path) === info.normExe
  );
  if (matching.length === 0) {
    await closeFlyout();
    return;
  }
  state.flyout = info;
  const side = await invoke("open_flyout_window", {
    name: info.name,
    iconDataUrl: info.iconDataUrl,
    windows: matching.map((w) => ({ hwnd: w.hwnd, title: w.title })),
    anchorTopLogical: info.anchorTop || 12,
    preview: Boolean(info.preview),
  });
  state.flyoutSide = side || (state.config.edge === "left" ? "right" : "left");
  // 只是高亮变化：就地改 class，绝不重建列表，避免扫过时卡片跳动
  syncFlyoutHighlight();
}

async function closeFlyout() {
  if (!state.flyout) return;
  state.flyout = null;
  await invoke("close_flyout_window");
  syncFlyoutHighlight();
}

function applyStageLayout(stage) {
  if (!stage) return;
  const rootStyle = document.documentElement.style;
  const setRectVars = (prefix, r) => {
    if (!r) return;
    rootStyle.setProperty(`--${prefix}-x`, `${Number(r.x || 0).toFixed(2)}px`);
    rootStyle.setProperty(`--${prefix}-y`, `${Number(r.y || 0).toFixed(2)}px`);
    rootStyle.setProperty(`--${prefix}-w`, `${Number(r.w || 0).toFixed(2)}px`);
    rootStyle.setProperty(`--${prefix}-h`, `${Number(r.h || 0).toFixed(2)}px`);
  };
  setRectVars("panel", stage.panel);
  setRectVars("slim", stage.slim);
  setRectVars("pill", stage.pill);
  document.body.classList.toggle(
    "panel-settled-liquid",
    Boolean(stage.panel_is_settled_liquid)
  );
  if (stage.slim_padding) {
    applySlimPadding(stage.slim_padding);
  }
  if (window.DockMotion && window.DockMotion.invalidatePanelCardWave) {
    window.DockMotion.invalidatePanelCardWave(document.getElementById("saved-list"));
    window.DockMotion.invalidatePanelCardWave(document.getElementById("picked-list"));
  }
}

function applySlimPadding(padding) {
  if (!padding) return;
  const rootStyle = document.documentElement.style;
  rootStyle.setProperty("--slim-pad-left", `${Number(padding.left || 0).toFixed(2)}px`);
  rootStyle.setProperty("--slim-pad-right", `${Number(padding.right || 0).toFixed(2)}px`);
  rootStyle.setProperty("--slim-pad-top", `${Number(padding.top || 0).toFixed(2)}px`);
  rootStyle.setProperty("--slim-pad-bottom", `${Number(padding.bottom || 0).toFixed(2)}px`);
  const slimList = document.getElementById("slim-list");
  if (slimList && window.DockMotion && window.DockMotion.invalidateSlimWave) {
    window.DockMotion.invalidateSlimWave(slimList);
  }
}

function syncSlimScrollable(container) {
  if (!container) return;
  container.classList.remove("is-scrollable");
  const needScroll = container.scrollHeight > container.clientHeight + 2;
  container.classList.toggle("is-scrollable", needScroll);
  if (window.DockMotion && window.DockMotion.invalidateSlimWave) {
    window.DockMotion.invalidateSlimWave(container);
  }
}

function syncFlyoutHighlight() {
  const norm = state.flyout ? state.flyout.normExe : "";
  document.body.classList.toggle("has-flyout", Boolean(state.flyout));
  document.querySelectorAll("#picked-list .app-row").forEach((row) => {
    const isHere = Boolean(norm) && row.dataset.norm === norm;
    row.classList.toggle("flyout-active", isHere);
    const chip = row.querySelector(".win-count-chip");
    if (chip) {
      const n = row.dataset.winCount || "0";
      const text =
        state.flyoutSide === "right" && isHere
          ? `${n} ›`
          : state.config.edge === "left"
          ? `${n} ›`
          : `‹ ${n}`;
      if (chip.textContent !== text) chip.textContent = text;
    }
  });
  document.querySelectorAll("#saved-list .saved-tile").forEach((tile) => {
    tile.classList.toggle("flyout-active", Boolean(norm) && tile.dataset.norm === norm);
  });
  document.querySelectorAll("#slim-list .slim-item").forEach((btn) => {
    btn.classList.toggle("flyout-active", Boolean(norm) && btn.dataset.norm === norm);
  });
}

async function syncOpenFlyout() {
  if (!state.flyout || (!state.expanded && state.config.dock_mode !== "slim")) return;
  const matching = state.taskbarWindows.filter(
    (w) => exeMatchKey(w.exe_path) === state.flyout.normExe
  );
  if (matching.length === 0) {
    await closeFlyout();
    return;
  }
  const sig = matching.map((w) => `${w.hwnd}:${w.title}`).join("|");
  if (state.flyout.lastSig === sig) return;
  state.flyout.lastSig = sig;
  await invoke("open_flyout_window", {
    name: state.flyout.name,
    iconDataUrl: state.flyout.iconDataUrl,
    windows: matching.map((w) => ({ hwnd: w.hwnd, title: w.title })),
    anchorTopLogical: state.flyout.anchorTop || 12,
  });
}

function renderWorkspaceBar() {
  const bar = document.getElementById("workspace-bar");
  const groups = state.config.workspace_groups || [];
  if (
    state.activeGroup &&
    state.activeGroup !== AUTO_LAUNCH_GROUP &&
    !groups.includes(state.activeGroup)
  ) {
    state.activeGroup = AUTO_LAUNCH_GROUP;
  }
  const wsSig = `${state.activeGroup || ""}\u0003${groups.join("\u0004")}`;
  if (bar.dataset.wsSig === wsSig && bar.querySelector(".ws-chip")) return;
  bar.dataset.wsSig = wsSig;

  const existingInd = bar.querySelector(":scope > .ws-indicator");
  bar.innerHTML = "";
  if (existingInd) {
    bar.appendChild(existingInd);
  }

  const makeChip = (label, groupVal, removable, iconSvg = "") => {
    const chip = document.createElement("button");
    chip.className = `ws-chip ${state.activeGroup === groupVal ? "active" : ""}`;
    if (iconSvg) {
      chip.classList.add("ws-chip-icon");
      chip.setAttribute("data-tip", label);
      chip.setAttribute("aria-label", label);
      chip.innerHTML = iconSvg;
    } else {
      chip.textContent = label;
    }
    chip.addEventListener("click", () => {
      state.activeGroup = groupVal;
      renderWorkspaceBar();
      renderSavedApps();
      if (window.DockMotion) {
        window.DockMotion.triggerListEnter(document.getElementById("saved-list"));
      }
    });
    if (removable) {
      let armTimer = null;
      let delArmed = false;
      const del = document.createElement("span");
      del.className = "ws-del";
      del.title = "悬停 1 秒后生效，点击删除该场景分组";
      del.textContent = "×";

      chip.addEventListener("pointerenter", () => {
        clearTimeout(armTimer);
        delArmed = false;
        chip.classList.remove("del-armed");
        chip.classList.add("arming");
        armTimer = setTimeout(() => {
          delArmed = true;
          chip.classList.remove("arming");
          chip.classList.add("del-armed");
        }, 1000);
      });

      chip.addEventListener("pointerleave", () => {
        clearTimeout(armTimer);
        armTimer = null;
        delArmed = false;
        chip.classList.remove("arming", "del-armed");
      });

      del.addEventListener("click", async (e) => {
        if (!delArmed) return;
        e.stopPropagation();
        clearTimeout(armTimer);
        delArmed = false;
        state.config = await invoke("remove_workspace_group", { name: groupVal });
        if (state.activeGroup === groupVal) state.activeGroup = "";
        renderWorkspaceBar();
        renderSavedApps();
      });
      chip.appendChild(del);
    }
    return chip;
  };

  bar.appendChild(
    makeChip(
      "一键启动",
      AUTO_LAUNCH_GROUP,
      false,
      `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9.4 1.8 4.2 8.8h4l-1.3 5.4 5.2-7H8.1z"/></svg>`
    )
  );
  bar.appendChild(makeChip("全部", "", false));
  for (const g of groups) {
    bar.appendChild(makeChip(g, g, true));
  }

  const addBtn = document.createElement("button");
  addBtn.className = "ws-chip";
  addBtn.title = "新建场景分组";
  addBtn.textContent = "＋";
  addBtn.addEventListener("click", async () => {
    const name = window.prompt("输入新场景分组名称（如：测试、演示）:");
    if (!name || !name.trim()) return;
    try {
      state.config = await invoke("add_workspace_group", { name: name.trim() });
      state.activeGroup = name.trim();
      state.savedExpanded = true;
      applyShellClasses();
      renderWorkspaceBar();
      renderSavedApps();
    } catch (err) {
      showToast(String(err));
    }
  });
  bar.appendChild(addBtn);
  if (window.DockMotion) {
    window.DockMotion.syncSlidingIndicator(bar, ".ws-chip.active", "ws-indicator", "x");
  }
}

function renderSavedApps() {
  const container = document.getElementById("saved-list");
  const countEl = document.getElementById("saved-count");
  const allApps = state.config.saved_apps || [];
  const q = (state.savedFilter || "").trim().toLowerCase();
  const groupApps =
    state.activeGroup === AUTO_LAUNCH_GROUP
      ? allApps.filter((a) => Boolean(a.auto_launch))
      : state.activeGroup
      ? allApps.filter((a) => (a.group || "") === state.activeGroup)
      : allApps;
  const apps = q
    ? groupApps.filter(
        (a) =>
          (a.name || "").toLowerCase().includes(q) ||
          (a.exe_path || "").toLowerCase().includes(q) ||
          (a.group || "").toLowerCase().includes(q)
      )
    : groupApps;
  countEl.textContent = String(apps.length);

  // 数据没变就复用现有 DOM：避免 3s 轮询整表重建，保住悬浮/水波/磁吸状态
  const tileSig = [
    state.activeGroup || "",
    q,
    state.config.saved_view_mode || "small",
    apps
      .map((a) => {
        const norm = exeMatchKey(a.exe_path);
        let winCount = 0;
        for (const w of state.taskbarWindows) {
          if (exeMatchKey(w.exe_path) === norm) winCount++;
        }
        return [
          a.id,
          a.name,
          a.group || "",
          a.auto_launch ? 1 : 0,
          (a.icon_data_url || "").length,
          winCount,
          state.runningProcessKeys.has(norm) ? 1 : 0,
        ].join("|");
      })
      .join("~"),
  ].join("\u0005");
  if (container.dataset.tileSig === tileSig && container.firstElementChild) return;
  container.dataset.tileSig = tileSig;

  container.innerHTML = "";

  if (apps.length === 0) {
    const empty = document.createElement("div");
    empty.className = "empty-state";
    empty.textContent = q
      ? "没有匹配的已记忆应用"
      : state.activeGroup === AUTO_LAUNCH_GROUP
      ? "暂无勾选“一键启动”的应用，可切换到“全部”点击应用 ✎ 开启"
      : state.activeGroup
      ? `“${state.activeGroup}”分组暂无应用，可点击应用右上角 ✎ 分配`
      : "暂无已记忆项，可在下方点击 ☆ 收藏记忆";
    container.appendChild(empty);
    return;
  }

  const isListView = state.config.saved_view_mode === "list";

  apps.forEach((app, idx) => {
    const norm = exeMatchKey(app.exe_path);
    const matching = state.taskbarWindows.filter((w) => exeMatchKey(w.exe_path) === norm);
    const isRunning = matching.length > 0;
    const isTray = !isRunning && state.runningProcessKeys.has(norm);
    const isFlyoutHere = state.flyout && state.flyout.normExe === norm;

    const tile = document.createElement("div");
    tile.className = `saved-tile ${isListView ? "saved-list-row" : ""} ${
      isFlyoutHere ? "flyout-active" : ""
    }`;
    tile.style.setProperty("--stagger", String(Math.min(idx, 10)));
    tile.draggable = true;
    tile.dataset.id = app.id;
    tile.dataset.flip = app.id;
    tile.dataset.norm = norm;
    tile.title =
      matching.length > 1
        ? `${app.name}（${matching.length} 个窗口，点击展开）`
        : isRunning
        ? `${app.name}（运行中 · 点击置顶）`
        : isTray
        ? `${app.name}（托盘/后台运行中 · 点击唤醒）`
        : `${app.name}（未运行 · 点击启动）`;

    tile.addEventListener("dragstart", (e) => {
      state.dragSrcId = app.id;
      e.dataTransfer.effectAllowed = "move";
    });
    tile.addEventListener("dragover", (e) => {
      e.preventDefault();
      if (state.dragSrcId && state.dragSrcId !== app.id) {
        tile.classList.add("drag-over");
      }
    });
    tile.addEventListener("dragleave", () => {
      tile.classList.remove("drag-over");
    });
    tile.addEventListener("drop", async (e) => {
      e.preventDefault();
      tile.classList.remove("drag-over");
      const srcId = state.dragSrcId;
      state.dragSrcId = null;
      if (!srcId || srcId === app.id) return;
      const ids = state.config.saved_apps.map((x) => x.id);
      const fromIdx = ids.indexOf(srcId);
      const toIdx = ids.indexOf(app.id);
      if (fromIdx < 0 || toIdx < 0) return;
      ids.splice(fromIdx, 1);
      ids.splice(toIdx, 0, srcId);
      const flip = window.DockMotion ? window.DockMotion.beginFlip(container) : null;
      try {
        state.config.saved_apps = await invoke("reorder_saved_apps", { orderedIds: ids });
        renderSavedApps();
        if (flip) window.DockMotion.endFlip(container, flip);
      } catch (err) {
        showToast(String(err));
      }
    });

    const dot = document.createElement("span");
    dot.className = isRunning ? "tile-dot running" : isTray ? "tile-dot tray" : "tile-dot";

    const icon = createIconNode(app.icon_data_url, app.name);
    const nameEl = document.createElement("div");
    nameEl.className = "tile-name";
    nameEl.textContent = app.name;

    tile.append(dot, icon, nameEl);

    if (isListView) {
      if (app.group) {
        const gTag = document.createElement("span");
        gTag.className = "saved-list-group";
        gTag.textContent = app.group;
        tile.appendChild(gTag);
      }
      if (app.auto_launch) {
        const autoTag = document.createElement("span");
        autoTag.className = "saved-list-auto";
        autoTag.title = "参与一键启动";
        autoTag.textContent = "⚡";
        tile.appendChild(autoTag);
      }
    }

    if (matching.length > 1) {
      const cnt = document.createElement("span");
      cnt.className = "tile-count";
      cnt.textContent = String(matching.length);
      tile.appendChild(cnt);
    }

    const actions = document.createElement("div");
    actions.className = "tile-actions";

    const editBtn = document.createElement("button");
    editBtn.className = "tile-btn";
    editBtn.title = "编辑";
    editBtn.textContent = "✎";
    editBtn.addEventListener("click", (e) => {
      e.stopPropagation();
      openEditModal(app);
    });

    const delBtn = document.createElement("button");
    delBtn.className = "tile-btn danger";
    delBtn.title = "取消记忆";
    delBtn.textContent = "✕";
    delBtn.addEventListener("click", async (e) => {
      e.stopPropagation();
      try {
        state.config.saved_apps = await invoke("remove_saved_app", { id: app.id });
        renderAllLists();
        showToast(`已取消记忆 ${app.name}`);
      } catch (err) {
        showToast(String(err));
      }
    });

    actions.append(editBtn, delBtn);
    tile.appendChild(actions);

    tile.addEventListener("click", async (e) => {
      if (window.DockMotion) window.DockMotion.spawnRipple(tile, e);
      if (matching.length > 1) {
        const rect = tile.getBoundingClientRect();
        await openFlyout({
          normExe: norm,
          name: app.name,
          iconDataUrl: app.icon_data_url,
          anchorTop: rect.top - 10,
        });
        return;
      }
      await closeFlyout();
      try {
        const res = await invoke("activate_or_launch", { id: app.id });
        showToast(
          res === "focused"
            ? `已切换到 ${app.name}`
            : res === "woken"
            ? `已唤醒 ${app.name}`
            : `正在启动 ${app.name}`
        );
        setTimeout(refreshWindows, 700);
      } catch (err) {
        showToast(String(err));
      }
    });

    container.appendChild(tile);
  });
  if (window.DockMotion && window.DockMotion.attachPanelCardWave) {
    window.DockMotion.attachPanelCardWave(container, ".saved-tile");
  }
}

function renderPickedWindows() {
  const container = document.getElementById("picked-list");
  const countEl = document.getElementById("picked-count");
  const { groups, savedByPath } = getSortedPickedGroups();

  countEl.textContent = String(groups.length);

  const pickedSig = [
    state.config.edge || "right",
    groups
      .map((g) => {
        const saved = savedByPath.get(g.normExe);
        // 多窗口行只显示「N 个窗口」，窗口标题不参与签名：
        // 像 ComfyUI 这种标题/枚举顺序一直在变的窗口，否则会周期性重建整表
        const winKey =
          g.windows.length === 1
            ? `${g.windows[0].hwnd}:${g.windows[0].title}`
            : g.windows
                .map((w) => String(w.hwnd))
                .sort()
                .join(",");
        return [
          g.normExe,
          g.process_name,
          g.isTray ? 1 : 0,
          (g.icon_data_url || "").length,
          winKey,
          saved ? saved.name : "",
        ].join("|");
      })
      .join("~"),
  ].join("\u0005");
  if (container.dataset.pickedSig === pickedSig && container.firstElementChild) return;
  container.dataset.pickedSig = pickedSig;

  container.innerHTML = "";

  if (groups.length === 0) {
    const empty = document.createElement("div");
    empty.className = "empty-state";
    empty.textContent = "暂无已拾取的运行窗口\n点击右上角“🎯 拾取”或“＋ 添加”从任务栏收纳";
    container.appendChild(empty);
    return;
  }

  groups.forEach((group, idx) => {
    const saved = savedByPath.get(group.normExe);
    const displayName = saved ? saved.name : group.process_name;
    const isMemorized = Boolean(saved);
    const isFlyoutHere = state.flyout && state.flyout.normExe === group.normExe;

    const row = document.createElement("div");
    const isMulti = !group.isTray && group.windows.length > 1;
    row.className = `app-row ${isFlyoutHere ? "flyout-active" : ""} ${isMulti ? "multi-window" : ""} ${group.isTray ? "is-tray" : "is-running"}`;
    row.style.setProperty("--stagger", String(Math.min(idx, 10)));
    row.dataset.norm = group.normExe;
    row.dataset.winCount = String(group.windows.length);
    if (group.isTray) {
      row.title = `${displayName}（托盘/后台运行中 · 点击唤醒）`;
    } else {
      row.addEventListener("pointerenter", () => {
        const rect = row.getBoundingClientRect();
        scheduleHoverPreview({
          normExe: group.normExe,
          name: displayName,
          iconDataUrl: group.icon_data_url,
          anchorTop: rect.top - 10,
        });
      });
      row.addEventListener("pointerleave", schedulePreviewClose);
    }

    const dot = document.createElement("span");
    dot.className = group.isTray ? "status-dot tray" : "status-dot running";
    const icon = createIconNode(group.icon_data_url, displayName);

    const meta = document.createElement("div");
    meta.className = "app-meta";
    const titleEl = document.createElement("div");
    titleEl.className = "app-name";
    titleEl.textContent = group.isTray
      ? displayName
      : group.windows.length === 1
      ? group.windows[0].title
      : displayName;
    const subEl = document.createElement("div");
    subEl.className = "app-sub";
    subEl.textContent = group.isTray
      ? "托盘/后台运行中 · 点击唤醒"
      : group.windows.length === 1
      ? `${displayName} · ${isMemorized ? "已记忆" : "已收纳"}`
      : `${group.windows.length} 个窗口 · 点击查看具体窗口`;
    meta.append(titleEl, subEl);

    row.append(dot, icon, meta);

    if (group.windows.length > 1) {
      const chip = document.createElement("span");
      chip.className = "win-count-chip";
      chip.textContent =
        state.flyoutSide === "right" && isFlyoutHere
          ? `${group.windows.length} ›`
          : state.config.edge === "left"
          ? `${group.windows.length} ›`
          : `‹ ${group.windows.length}`;
      row.appendChild(chip);
    }

    const actions = document.createElement("div");
    actions.className = "row-actions";

    const starBtn = document.createElement("button");
    starBtn.className = `mini-btn star-btn ${isMemorized ? "memorized" : ""}`;
    starBtn.title = isMemorized ? "已加入启动记忆（点击取消记忆）" : "加入启动记忆";
    starBtn.textContent = isMemorized ? "★" : "☆";
    starBtn.addEventListener("click", async (e) => {
      e.stopPropagation();
      try {
        if (isMemorized) {
          state.config.saved_apps = await invoke("remove_saved_app", { id: saved.id });
          showToast(`已取消记忆 ${displayName}`);
        } else {
          if (window.DockMotion) window.DockMotion.triggerLikeBurst(starBtn);
          state.config.saved_apps = await invoke("add_saved_app", {
            name: group.process_name,
            exePath: group.exe_path,
            iconDataUrl: group.icon_data_url,
          });
          showToast(`已加入启动记忆 ${group.process_name}`);
        }
        renderAllLists();
      } catch (err) {
        showToast(String(err));
      }
    });

    const revokeBtn = document.createElement("button");
    revokeBtn.className = "mini-btn danger revoke-btn";
    revokeBtn.title = "撤销拾取（还原到原生任务栏）";
    revokeBtn.textContent = "✕";
    revokeBtn.addEventListener("click", async (e) => {
      e.stopPropagation();
      try {
        if (state.flyout && state.flyout.normExe === group.normExe) {
          await closeFlyout();
        }
        await invoke("revoke_picked_app", { exePath: group.exe_path });
        state.pickedExes.delete(group.normExe);
        renderAllLists();
        showToast(`已撤销 ${displayName}（已还原至原生任务栏）`);
      } catch (err) {
        showToast(String(err));
      }
    });

    if (!group.isTray && group.windows.length === 1) {
      const targetHwnd = group.windows[0].hwnd;
      const pinWinBtn = document.createElement("button");
      pinWinBtn.className = "mini-btn";
      pinWinBtn.title = "切换窗口置顶";
      pinWinBtn.textContent = "📌";
      pinWinBtn.addEventListener("click", async (e) => {
        e.stopPropagation();
        try {
          const isTop = await invoke("toggle_window_topmost", { hwnd: targetHwnd });
          pinWinBtn.classList.toggle("active", Boolean(isTop));
          showToast(isTop ? `已置顶 ${displayName}` : `已取消置顶 ${displayName}`);
        } catch (err) {
          showToast(String(err));
        }
      });

      actions.append(pinWinBtn);
    }

    actions.append(starBtn, revokeBtn);
    row.appendChild(actions);

    row.addEventListener("click", async (e) => {
      cancelHoverPreview();
      if (window.DockMotion) window.DockMotion.spawnRipple(row, e);
      if (group.isTray) {
        await closeFlyout();
        try {
          await invoke("wake_or_focus_app", { exePath: group.exe_path });
          showToast(`已唤醒 ${displayName}`);
          setTimeout(refreshWindows, 600);
        } catch (err) {
          showToast(String(err));
        }
        return;
      }
      if (group.windows.length > 1) {
        const rect = row.getBoundingClientRect();
        await openFlyout({
          normExe: group.normExe,
          name: displayName,
          iconDataUrl: group.icon_data_url,
          anchorTop: rect.top - 10,
          preview: false,
        });
      } else {
        await closeFlyout();
        await invoke("toggle_taskbar_window", { hwnd: group.windows[0].hwnd });
      }
    });

    container.appendChild(row);
  });
  if (window.DockMotion && window.DockMotion.attachPanelCardWave) {
    window.DockMotion.attachPanelCardWave(container, ".app-row");
  }
}

function renderSlimBar() {
  const container = document.getElementById("slim-list");
  const { groups, savedByPath } = getSortedPickedGroups();
  invoke("update_slim_count", { count: groups.length });

  const sig = groups
    .map((g) => {
      const saved = savedByPath.get(g.normExe);
      const name = saved ? saved.name : g.process_name;
      return `${g.normExe}:${g.windows.length}:${g.isTray ? 1 : 0}:${name}`;
    })
    .join("|");
  if (container.dataset.slimSig === sig) {
    syncSlimScrollable(container);
    return;
  }
  container.dataset.slimSig = sig;
  container.innerHTML = "";

  if (groups.length === 0) {
    const empty = document.createElement("div");
    empty.className = "slim-empty";
    empty.textContent = "空";
    container.appendChild(empty);
    syncSlimScrollable(container);
    return;
  }

  for (const group of groups) {
    const saved = savedByPath.get(group.normExe);
    const displayName = saved ? saved.name : group.process_name;
    const isFlyoutHere = state.flyout && state.flyout.normExe === group.normExe;

    const btn = document.createElement("button");
    btn.className = `slim-item ${group.isTray ? "is-tray" : ""}${
      isFlyoutHere ? " flyout-active" : ""
    }`;
    btn.dataset.norm = group.normExe;
    btn.dataset.label = group.isTray ? `${displayName} · 托盘` : displayName;
    if (!group.isTray) {
      btn.addEventListener("pointerenter", () => {
        const rect = btn.getBoundingClientRect();
        scheduleHoverPreview({
          normExe: group.normExe,
          name: displayName,
          iconDataUrl: group.icon_data_url,
          anchorTop: rect.top - 6,
        });
      });
      btn.addEventListener("pointerleave", schedulePreviewClose);
    }

    btn.appendChild(createIconNode(group.icon_data_url, displayName));

    if (group.isTray) {
      const trayDot = document.createElement("span");
      trayDot.className = "slim-tray-dot";
      trayDot.title = "托盘运行中";
      btn.appendChild(trayDot);
    } else if (group.windows.length > 1) {
      const badge = document.createElement("span");
      badge.className = "slim-badge";
      badge.textContent = String(group.windows.length);
      btn.appendChild(badge);
    }

    btn.addEventListener("click", async (e) => {
      cancelHoverPreview();
      if (window.DockMotion) {
        window.DockMotion.spawnRipple(btn, e);
        window.DockMotion.jellyBounce(btn);
      }
      if (group.isTray) {
        await closeFlyout();
        try {
          await invoke("wake_or_focus_app", { exePath: group.exe_path });
          setTimeout(refreshWindows, 600);
        } catch (err) {
          showToast(String(err));
        }
        return;
      }
      if (group.windows.length > 1) {
        const rect = btn.getBoundingClientRect();
        await openFlyout({
          normExe: group.normExe,
          name: displayName,
          iconDataUrl: group.icon_data_url,
          anchorTop: rect.top - 6,
          preview: false,
        });
      } else {
        await closeFlyout();
        await invoke("toggle_taskbar_window", { hwnd: group.windows[0].hwnd });
      }
    });

    container.appendChild(btn);
  }
  syncSlimScrollable(container);
  if (window.DockMotion && window.DockMotion.attachSlimDockWave) {
    window.DockMotion.attachSlimDockWave(container);
  }
}

function getUnpickedGroups() {
  const unpicked = state.taskbarWindows.filter(
    (w) => !state.pickedExes.has(exeMatchKey(w.exe_path))
  );
  return groupWindowsByExe(unpicked);
}

function updatePickerSelectionUI(filteredGroups) {
  const count = state.pickerSelected.size;
  const confirmBtn = document.getElementById("btn-picker-confirm");
  confirmBtn.textContent = `拾取选中 (${count})`;
  confirmBtn.disabled = count === 0;

  const chkAll = document.getElementById("chk-picker-all");
  if (filteredGroups.length === 0) {
    chkAll.checked = false;
    chkAll.indeterminate = false;
  } else {
    const selectedInView = filteredGroups.filter((g) => state.pickerSelected.has(g.normExe)).length;
    chkAll.checked = selectedInView === filteredGroups.length;
    chkAll.indeterminate = selectedInView > 0 && selectedInView < filteredGroups.length;
  }
}

function renderPickerPage() {
  const page = document.getElementById("picker-page");
  if (!state.pickerOpen) {
    page.classList.add("hidden");
    return;
  }
  page.classList.remove("hidden");

  const q = state.pickerFilter.trim().toLowerCase();
  const allGroups = getUnpickedGroups();
  const validKeys = new Set(allGroups.map((g) => g.normExe));
  for (const key of Array.from(state.pickerSelected)) {
    if (!validKeys.has(key)) state.pickerSelected.delete(key);
  }

  const filtered = allGroups.filter((g) => {
    if (!q) return true;
    return (
      g.process_name.toLowerCase().includes(q) ||
      g.windows.some((w) => w.title.toLowerCase().includes(q))
    );
  });

  const list = document.getElementById("picker-list");
  list.innerHTML = "";

  if (filtered.length === 0) {
    const empty = document.createElement("div");
    empty.className = "empty-state";
    empty.textContent = q ? "没有匹配的可拾取窗口" : "所有任务栏窗口均已拾取到 Infinex";
    list.appendChild(empty);
    updatePickerSelectionUI(filtered);
    return;
  }

  for (const group of filtered) {
    const isSel = state.pickerSelected.has(group.normExe);
    const row = document.createElement("div");
    row.className = `picker-row ${isSel ? "selected" : ""}`;

    const chk = document.createElement("input");
    chk.type = "checkbox";
    chk.className = "picker-checkbox";
    chk.checked = isSel;

    const icon = createIconNode(group.icon_data_url, group.process_name);
    const meta = document.createElement("div");
    meta.className = "app-meta";
    const nameEl = document.createElement("div");
    nameEl.className = "app-name";
    nameEl.textContent = group.process_name;
    const subEl = document.createElement("div");
    subEl.className = "app-sub";
    subEl.textContent =
      group.windows.length > 1
        ? `${group.windows.length} 个窗口 · ${group.windows[0].title}`
        : group.windows[0].title;
    meta.append(nameEl, subEl);

    row.append(chk, icon, meta);
    if (group.windows.length > 1) {
      const chip = document.createElement("span");
      chip.className = "win-count-chip";
      chip.textContent = `${group.windows.length} 窗口`;
      row.appendChild(chip);
    }

    const toggle = () => {
      if (state.pickerSelected.has(group.normExe)) {
        state.pickerSelected.delete(group.normExe);
      } else {
        state.pickerSelected.add(group.normExe);
      }
      renderPickerPage();
    };

    chk.addEventListener("click", (e) => {
      e.stopPropagation();
      toggle();
    });
    row.addEventListener("click", toggle);
    list.appendChild(row);
  }

  updatePickerSelectionUI(filtered);
}

function openPickerPage() {
  closeFlyout();
  state.pickerOpen = true;
  state.pickerSelected.clear();
  state.pickerFilter = "";
  document.getElementById("picker-search").value = "";
  document.getElementById("chk-picker-save").checked = false;
  refreshWindows();
  renderPickerPage();
  document.getElementById("picker-search").focus();
}

function closePickerPage() {
  state.pickerOpen = false;
  state.pickerSelected.clear();
  document.getElementById("picker-page").classList.add("hidden");
}

let lastRuntimeSnapshotSig = "";

function buildRuntimeSnapshotSig(windows, runningKeys) {
  const winPart = windows
    .map((w) => `${w.hwnd}|${w.exe_path || ""}|${w.title || ""}|${w.is_minimized ? 1 : 0}|${w.is_active ? 1 : 0}`)
    .join(";");
  const runPart = Array.from(runningKeys).sort().join(",");
  return `${winPart}##${runPart}`;
}

function renderAllLists() {
  lastRuntimeSnapshotSig = "";
  renderWorkspaceBar();
  renderSavedApps();
  renderPickedWindows();
  renderSlimBar();
  if (state.flyout) syncOpenFlyout();
  if (state.pickerOpen) renderPickerPage();
  if (window.DockWorkbench) window.DockWorkbench.renderAll();
}

async function refreshWindows() {
  try {
    const snap = await invoke("get_runtime_snapshot");
    const nextWindows = (snap && snap.taskbar_windows) || [];
    const nextRunning = new Set(
      ((snap && snap.running_process_keys) || []).map(exeMatchKey)
    );
    const sig = buildRuntimeSnapshotSig(nextWindows, nextRunning);
    if (sig === lastRuntimeSnapshotSig && !state.flyout && !state.pickerOpen) {
      return;
    }
    lastRuntimeSnapshotSig = sig;
    state.taskbarWindows = nextWindows;
    state.runningProcessKeys = nextRunning;
    renderSavedApps();
    renderPickedWindows();
    renderSlimBar();
    if (state.flyout) syncOpenFlyout();
    if (state.pickerOpen) renderPickerPage();
  } catch (err) {
    showToast(String(err));
  }
}

function syncPolling() {
  clearInterval(refreshTimer);
  refreshTimer = null;
  if (state.expanded || state.config.dock_mode === "slim") {
    refreshWindows();
    refreshTimer = setInterval(refreshWindows, 3000);
  }
}

function openEditModal(app) {
  state.editingId = app.id;
  document.getElementById("edit-name").value = app.name;
  document.getElementById("edit-args").value = app.args || "";
  document.getElementById("edit-autolaunch").checked = Boolean(app.auto_launch);

  const sel = document.getElementById("edit-group");
  sel.innerHTML = "";
  const noneOpt = document.createElement("option");
  noneOpt.value = "";
  noneOpt.textContent = "未分组";
  sel.appendChild(noneOpt);
  for (const g of state.config.workspace_groups || []) {
    const opt = document.createElement("option");
    opt.value = g;
    opt.textContent = g;
    sel.appendChild(opt);
  }
  sel.value = app.group || "";

  document.getElementById("edit-modal").classList.remove("hidden");
  document.getElementById("edit-name").focus();
}

function closeEditModal() {
  state.editingId = null;
  document.getElementById("edit-modal").classList.add("hidden");
}

function setupDragOrClick(el, onClickAction) {
  let pointerId = null;
  let startX = 0;
  let startY = 0;
  let dragging = false;
  let dragInFlight = false;

  el.addEventListener("pointerdown", (e) => {
    if (e.button !== 0) return;
    clearTimeout(hoverExpandTimer);
    pointerId = e.pointerId;
    startX = e.screenX;
    startY = e.screenY;
    dragging = false;
    el.setPointerCapture(pointerId);
  });

  el.addEventListener("pointermove", async (e) => {
    if (pointerId === null || e.pointerId !== pointerId) return;
    const dist = Math.hypot(e.screenX - startX, e.screenY - startY);
    if (dist > 4) dragging = true;
    if (dragging && !dragInFlight) {
      dragInFlight = true;
      try {
        await invoke("drag_pill_to_cursor");
      } finally {
        dragInFlight = false;
      }
    }
  });

  el.addEventListener("pointerup", async (e) => {
    if (pointerId === null || e.pointerId !== pointerId) return;
    el.releasePointerCapture(pointerId);
    pointerId = null;
    if (dragging) {
      await invoke("save_dock_position");
    } else {
      await onClickAction();
    }
  });

  el.addEventListener("pointercancel", () => {
    pointerId = null;
    dragging = false;
  });
}

function setupSlimResize() {
  const bindHandle = (el, direction) => {
    if (!el) return;
    let pointerId = null;
    let inFlight = false;

    el.addEventListener("pointerdown", async (e) => {
      if (e.button !== 0) return;
      e.stopPropagation();
      pointerId = e.pointerId;
      el.classList.add("active");
      el.setPointerCapture(pointerId);
      await invoke("begin_slim_resize", { direction });
    });

    el.addEventListener("pointermove", async (e) => {
      if (pointerId === null || e.pointerId !== pointerId || inFlight) return;
      inFlight = true;
      try {
        const nextCfg = await invoke("update_slim_resize");
        if (nextCfg) {
          state.config = nextCfg;
          applyShellClasses();
        }
      } finally {
        inFlight = false;
      }
    });

    const finish = async (e) => {
      if (pointerId === null || e.pointerId !== pointerId) return;
      el.releasePointerCapture(pointerId);
      pointerId = null;
      el.classList.remove("active");
      try {
        state.config = await invoke("end_slim_resize");
        applyShellClasses();
      } catch (err) {
        showToast(String(err));
      }
    };

    el.addEventListener("pointerup", finish);
    el.addEventListener("pointercancel", finish);
  };

  bindHandle(document.getElementById("slim-resize-h"), "horizontal");
  const topEl = document.getElementById("slim-resize-top");
  const bottomEl = document.getElementById("slim-resize-bottom");
  bindHandle(topEl, "top");
  bindHandle(bottomEl, "bottom");

  const resetHeight = async (e) => {
    e.stopPropagation();
    try {
      state.config = await invoke("reset_slim_height");
      applyShellClasses();
      showToast("极简图标条已恢复自适应高度");
    } catch (err) {
      showToast(String(err));
    }
  };
  if (topEl) topEl.addEventListener("dblclick", resetHeight);
  if (bottomEl) bottomEl.addEventListener("dblclick", resetHeight);
}

function setupSavedSplitter() {
  const splitter = document.getElementById("saved-splitter");
  const savedList = document.getElementById("saved-list");
  const panelBody = document.getElementById("tab-windows");
  if (!splitter || !savedList || !panelBody) return;

  let pointerId = null;
  let startY = 0;
  let startH = 226;

  splitter.addEventListener("pointerdown", (e) => {
    if (e.button !== 0 || !state.savedExpanded) return;
    pointerId = e.pointerId;
    startY = e.clientY;
    startH = savedList.getBoundingClientRect().height || state.config.saved_section_height || 226;
    splitter.classList.add("dragging");
    splitter.setPointerCapture(pointerId);
  });

  splitter.addEventListener("pointermove", (e) => {
    if (pointerId === null || e.pointerId !== pointerId) return;
    const maxAllowed = Math.min(440, Math.max(120, panelBody.clientHeight - 170));
    const nextH = Math.round(Math.min(maxAllowed, Math.max(100, startH + (e.clientY - startY))));
    savedList.style.maxHeight = `${nextH}px`;
  });

  const finish = async (e) => {
    if (pointerId === null || e.pointerId !== pointerId) return;
    splitter.releasePointerCapture(pointerId);
    pointerId = null;
    splitter.classList.remove("dragging");
    const curH = Math.round(
      parseFloat(savedList.style.maxHeight) || state.config.saved_section_height || 226
    );
    try {
      state.config = await invoke("set_saved_section_height", { height: curH });
    } catch (err) {
      showToast(String(err));
    }
  };

  splitter.addEventListener("pointerup", finish);
  splitter.addEventListener("pointercancel", finish);

  splitter.addEventListener("dblclick", async () => {
    if (!state.savedExpanded) return;
    try {
      state.config = await invoke("set_saved_section_height", { height: 226 });
      applyShellClasses();
      showToast("已恢复默认记忆区高度");
    } catch (err) {
      showToast(String(err));
    }
  });
}

function setupPillAndSlim() {
  const pill = document.getElementById("pill-view");
  setupDragOrClick(pill, () => invoke("set_expanded", { expanded: true }));

  pill.addEventListener("pointerenter", () => {
    if (!state.config.hover_expand || state.expanded) return;
    clearTimeout(hoverExpandTimer);
    hoverExpandTimer = setTimeout(() => {
      if (!state.expanded && state.config.hover_expand) {
        invoke("set_expanded", { expanded: true });
      }
    }, 220);
  });
  pill.addEventListener("pointerleave", () => {
    clearTimeout(hoverExpandTimer);
  });

  const slimHandle = document.getElementById("slim-expand-handle");
  setupDragOrClick(slimHandle, () => invoke("set_expanded", { expanded: true }));

  renderSlimQuickActions();

  document.getElementById("slim-to-pill-btn").addEventListener("click", async () => {
    try {
      state.config = await invoke("set_dock_mode", { mode: "pill" });
    } catch (err) {
      showToast(String(err));
    }
  });
}

const SLIM_QUICK_ACTION_CATALOG = [
  {
    id: "pick",
    label: "拾取",
    tip: "点击后点击桌面窗口直接拾取",
    svg: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5"><circle cx="8" cy="8" r="4.5"/><path d="M8 1.5v2.2M8 12.3v2.2M1.5 8h2.2M12.3 8h2.2" stroke-linecap="round"/><circle cx="8" cy="8" r="1" fill="currentColor"/></svg>`,
  },
  {
    id: "qr",
    label: "扫码",
    tip: "打开扫码识别（右键直接屏幕扫码）",
    svg: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><rect x="2.4" y="2.4" width="4.4" height="4.4" rx="0.8"/><rect x="9.2" y="2.4" width="4.4" height="4.4" rx="0.8"/><rect x="2.4" y="9.2" width="4.4" height="4.4" rx="0.8"/><path d="M9.2 9.2h1.8v1.8H9.2zM12.2 9.2h1.4M11 12.2h2.6v1.4H9.2"/></svg>`,
  },
  {
    id: "clipboard",
    label: "剪贴板",
    tip: "打开剪贴板历史",
    svg: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.45" stroke-linejoin="round"><rect x="3.2" y="3" width="9.6" height="11" rx="1.6"/><path d="M6 2.2h4v1.8H6z" stroke-linecap="round"/><path d="M5.4 7h5.2M5.4 9.6h3.6" stroke-linecap="round"/></svg>`,
  },
  {
    id: "notes",
    label: "便签",
    tip: "打开待办与随手记",
    svg: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.45" stroke-linejoin="round"><path d="M3.2 2.6h9.6v7.8L10 13.4H3.2z"/><path d="M10 10.4h2.8M5.5 6h5M5.5 8.5h3.5" stroke-linecap="round"/></svg>`,
  },
  {
    id: "actions",
    label: "快捷",
    tip: "打开快捷入口与脚本",
    svg: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.45" stroke-linecap="round" stroke-linejoin="round"><path d="M9.2 1.8L4 8.8h4l-1.2 5.4 5.2-7H8z"/></svg>`,
  },
  {
    id: "launch_all",
    label: "启动",
    tip: "一键启动已记忆应用",
    svg: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"><polygon points="4.5,3 12.5,8 4.5,13" fill="currentColor" stroke="none"/></svg>`,
  },
];

async function triggerSlimQuickAction(actionId, directScreenQr = false) {
  try {
    if (actionId === "pick") {
      await invoke("start_window_pick");
      return;
    }
    if (actionId === "launch_all") {
      document.getElementById("btn-launch-all")?.click();
      return;
    }
    if (actionId === "qr") {
      await invoke("set_expanded", { expanded: true });
      await switchTab("tools");
      window.DockWorkbench?.switchTool?.("qr");
      if (directScreenQr) {
        setTimeout(() => document.getElementById("btn-qr-screen")?.click(), 80);
      }
      return;
    }
    if (actionId === "clipboard" || actionId === "notes" || actionId === "actions") {
      await invoke("set_expanded", { expanded: true });
      await switchTab(actionId);
    }
  } catch (err) {
    showToast(String(err));
  }
}

function renderSlimQuickActions() {
  const container = document.getElementById("slim-quick-actions");
  const activeIds = Array.isArray(state.config.slim_quick_actions)
    ? state.config.slim_quick_actions
    : ["pick", "qr"];

  if (container) {
    const key = activeIds.join(",");
    if (container.dataset.renderedKey !== key) {
      container.dataset.renderedKey = key;
      container.innerHTML = "";
      for (const id of activeIds) {
        const meta = SLIM_QUICK_ACTION_CATALOG.find((item) => item.id === id);
        if (!meta) continue;
        const btn = document.createElement("button");
        btn.type = "button";
        btn.className = "slim-mini-btn";
        btn.dataset.slimAction = meta.id;
        btn.title = meta.tip;
        btn.setAttribute("aria-label", meta.label);
        btn.innerHTML = meta.svg;
        btn.addEventListener("click", () => triggerSlimQuickAction(meta.id, false));
        if (meta.id === "qr") {
          btn.addEventListener("contextmenu", (e) => {
            e.preventDefault();
            triggerSlimQuickAction("qr", true);
          });
        }
        container.appendChild(btn);
      }
    }
  }

  document.querySelectorAll("#slim-quick-pills .slim-quick-pill").forEach((pill) => {
    pill.classList.toggle("active", activeIds.includes(pill.dataset.slimQuick));
  });
}

function setupHeaderDrag() {
  const header = document.getElementById("panel-header");
  const shell = document.getElementById("panel-shell");
  let pointerId = null;
  let dragInFlight = false;

  header.addEventListener("pointerdown", async (e) => {
    if (e.button !== 0) return;
    if (e.target.closest(".header-actions")) return;
    pointerId = e.pointerId;
    header.classList.add("dragging");
    header.setPointerCapture(pointerId);
    state.flyout = null;
    await invoke("begin_panel_drag");
  });

  header.addEventListener("pointermove", async (e) => {
    if (pointerId === null || e.pointerId !== pointerId) return;
    if (dragInFlight) return;
    dragInFlight = true;
    try {
      const snapSide = await invoke("drag_panel_to_cursor");
      shell.classList.toggle("snap-hint-left", snapSide === "left");
      shell.classList.toggle("snap-hint-right", snapSide === "right");
    } finally {
      dragInFlight = false;
    }
  });

  const finishDrag = async (e) => {
    if (pointerId === null || e.pointerId !== pointerId) return;
    header.releasePointerCapture(pointerId);
    pointerId = null;
    header.classList.remove("dragging");
    shell.classList.remove("snap-hint-left", "snap-hint-right");
    await invoke("end_panel_drag");
  };

  header.addEventListener("pointerup", finishDrag);
  header.addEventListener("pointercancel", finishDrag);
}

function setupControls() {
  document.querySelectorAll(".rail-btn[data-tab]").forEach((btn) => {
    btn.addEventListener("click", () => switchTab(btn.dataset.tab));
  });

  document.getElementById("saved-toggle").addEventListener("click", () => {
    state.savedExpanded = !state.savedExpanded;
    applyShellClasses();
  });

  document.querySelectorAll("#saved-view-switcher .view-mode-btn").forEach((btn) => {
    btn.addEventListener("click", async () => {
      const mode = btn.dataset.view;
      try {
        state.config = await invoke("set_saved_view_mode", { mode });
        applyShellClasses();
        renderSavedApps();
      } catch (err) {
        showToast(String(err));
      }
    });
  });

  document.getElementById("btn-saved-search").addEventListener("click", () => {
    if (!state.savedExpanded) {
      state.savedExpanded = true;
      state.savedSearchOpen = true;
    } else {
      state.savedSearchOpen = !state.savedSearchOpen;
    }
    if (!state.savedSearchOpen) {
      state.savedFilter = "";
      document.getElementById("saved-search").value = "";
    }
    applyShellClasses();
    renderSavedApps();
    if (state.savedSearchOpen) {
      document.getElementById("saved-search").focus();
    }
  });

  document.getElementById("saved-search").addEventListener("input", (e) => {
    state.savedFilter = e.target.value;
    renderSavedApps();
  });

  document.getElementById("btn-dock-mode").addEventListener("click", async () => {
    const nextMode = state.config.dock_mode === "slim" ? "pill" : "slim";
    state.config = await invoke("set_dock_mode", { mode: nextMode });
    applyShellClasses();
    syncPolling();
    showToast(nextMode === "slim" ? "收起态已切换为：极简图标条" : "收起态已切换为：贴边细胶囊");
  });

  document.getElementById("btn-collapse").addEventListener("click", () => {
    invoke("set_expanded", { expanded: false });
  });

  document.getElementById("btn-edge").addEventListener("click", async () => {
    state.flyout = null;
    state.config = await invoke("toggle_edge");
    state.flyoutSide = state.config.edge === "left" ? "right" : "left";
    applyShellClasses();
    renderAllLists();
    if (state.expanded && state.config.active_tab === "actions" && window.DockWorkbench) {
      window.DockWorkbench.refreshActionStatuses();
    }
    if (state.expanded && state.config.active_tab === "pet" && window.DockPetTab) {
      window.DockPetTab.sync();
    }
    if (state.expanded && state.config.active_tab === "live2d" && window.DockLive2DTab) {
      window.DockLive2DTab.sync();
    }
  });

  const refreshBtn = document.getElementById("btn-refresh");
  refreshBtn.addEventListener("click", () => {
    refreshBtn.classList.remove("spin-once");
    void refreshBtn.offsetWidth;
    refreshBtn.classList.add("spin-once");
    refreshWindows();
    showToast("已刷新窗口列表");
  });

  document.getElementById("btn-pin").addEventListener("click", async () => {
    state.config = await invoke("set_pinned", { pinned: !state.config.pinned });
    applyShellClasses();
    showToast(state.config.pinned ? "已钉住面板" : "已取消钉住");
  });

  const accentBtn = document.getElementById("btn-accent");
  const accentPopover = document.getElementById("accent-popover");
  accentBtn.addEventListener("click", (e) => {
    e.stopPropagation();
    const isHidden = accentPopover.classList.toggle("hidden");
    accentBtn.classList.toggle("active", !isHidden);
    if (!isHidden) {
      const btnRect = accentBtn.getBoundingClientRect();
      const popRect = accentPopover.getBoundingClientRect();
      if (popRect.width > 0 && popRect.height > 0) {
        const ox = Math.round(btnRect.left + btnRect.width / 2 - popRect.left);
        const oy = Math.round(btnRect.top + btnRect.height / 2 - popRect.top);
        accentPopover.style.transformOrigin = `${ox}px ${oy}px`;
      }
      accentPopover.classList.remove("is-liquid-unfolding");
      void accentPopover.offsetWidth;
      accentPopover.classList.add("is-liquid-unfolding");
      if (window.DockMotion) {
        window.DockMotion.syncSlidingIndicator(
          document.getElementById("glass-mode-pills"),
          ".glass-pill.active",
          "glassmode-indicator",
          "x"
        );
        window.DockMotion.syncSlidingIndicator(
          document.getElementById("effect-pills"),
          ".effect-pill.active",
          "effect-indicator",
          "x"
        );
      }
    }
  });
  accentPopover.addEventListener("click", (e) => e.stopPropagation());
  document.addEventListener("click", () => {
    if (!accentPopover.classList.contains("hidden")) {
      accentPopover.classList.add("hidden");
      accentBtn.classList.remove("active");
    }
  });
  document.querySelectorAll("#accent-popover .accent-swatch").forEach((sw) => {
    sw.addEventListener("click", async () => {
      const color = sw.dataset.accent;
      try {
        state.config = await invoke("set_accent_color", { color });
        if (window.DockMotion) {
          window.DockMotion.runViewTransition(() => applyShellClasses());
        } else {
          applyShellClasses();
        }
      } catch (err) {
        showToast(String(err));
      }
    });
  });
  const customAccentInput = document.getElementById("accent-custom-input");
  customAccentInput.addEventListener("input", (e) => {
    if (window.DockMotion) {
      window.DockMotion.applyAccentTheme(e.target.value, state.config.theme || "dark");
    }
  });
  customAccentInput.addEventListener("change", async (e) => {
    try {
      state.config = await invoke("set_accent_color", { color: e.target.value });
      applyShellClasses();
    } catch (err) {
      showToast(String(err));
    }
  });

  const effectPills = document.getElementById("effect-pills");
  if (effectPills && window.DockEffects) {
    effectPills.innerHTML = "";
    for (const fx of window.DockEffects.list()) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "effect-pill";
      btn.dataset.effect = fx.id;
      btn.setAttribute("data-tip", fx.label);
      btn.setAttribute("aria-label", fx.label);
      btn.innerHTML = fx.icon || fx.shortLabel || fx.label;
      btn.addEventListener("click", async () => {
        try {
          state.config = await invoke("set_theme_effect", { effect: fx.id });
          applyShellClasses();
          showToast(`主题特效：${fx.label}`);
        } catch (err) {
          showToast(String(err));
        }
      });
      effectPills.appendChild(btn);
    }
  }

  const slimQuickPills = document.getElementById("slim-quick-pills");
  if (slimQuickPills) {
    slimQuickPills.innerHTML = "";
    for (const item of SLIM_QUICK_ACTION_CATALOG) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "slim-quick-pill";
      btn.dataset.slimQuick = item.id;
      btn.title = item.tip;
      btn.innerHTML = `${item.svg}<span>${item.label}</span>`;
      btn.addEventListener("click", async () => {
        const current = Array.isArray(state.config.slim_quick_actions)
          ? [...state.config.slim_quick_actions]
          : ["pick", "qr"];
        const idx = current.indexOf(item.id);
        let next;
        if (idx >= 0) {
          next = current.filter((x) => x !== item.id);
        } else {
          const desired = [...current, item.id];
          next = SLIM_QUICK_ACTION_CATALOG.map((c) => c.id).filter((id) =>
            desired.includes(id)
          );
        }
        try {
          state.config = await invoke("set_slim_quick_actions", { actions: next });
          renderSlimQuickActions();
          showToast(
            idx >= 0 ? `已从胶囊底部移除「${item.label}」` : `已添加「${item.label}」到胶囊底部`
          );
        } catch (err) {
          showToast(String(err));
        }
      });
      slimQuickPills.appendChild(btn);
    }
    renderSlimQuickActions();
  }

  document.querySelectorAll("#glass-mode-pills .glass-pill").forEach((btn) => {
    btn.addEventListener("click", async () => {
      const mode = btn.dataset.glass === "liquid" ? "liquid" : "standard";
      try {
        state.config = await invoke("set_glass_mode", { mode });
        applyShellClasses();
        showToast(mode === "liquid" ? "面板材质：液态玻璃" : "面板材质：标准磨砂");
      } catch (err) {
        showToast(String(err));
      }
    });
  });

  const glassOpacitySlider = document.getElementById("glass-opacity-slider");
  const glassOpacityVal = document.getElementById("glass-opacity-val");
  if (glassOpacitySlider) {
    glassOpacitySlider.addEventListener("input", () => {
      const val = Math.min(100, Math.max(0, Number(glassOpacitySlider.value) || 38));
      const pct = ((val / 100) * 100).toFixed(1) + "%";
      glassOpacitySlider.style.setProperty("--slider-pct", pct);
      const cssVar = state.config.glass_mode === "liquid" ? "--glass-alpha" : "--std-alpha";
      document.documentElement.style.setProperty(cssVar, (val / 100).toFixed(2));
      if (glassOpacityVal) glassOpacityVal.textContent = `${val}%`;
    });
    glassOpacitySlider.addEventListener("change", async () => {
      const val = Math.min(100, Math.max(0, Number(glassOpacitySlider.value) || 38));
      try {
        state.config = await invoke("set_glass_opacity", { opacity: val });
        applyShellClasses();
      } catch (err) {
        showToast(String(err));
      }
    });
  }

  const themeBtn = document.getElementById("btn-theme");
  themeBtn.addEventListener("click", async () => {
    themeBtn.classList.remove("spin-once");
    void themeBtn.offsetWidth;
    themeBtn.classList.add("spin-once");
    const next = state.config.theme === "light" ? "dark" : "light";
    state.config = await invoke("set_theme", { theme: next });
    if (window.DockMotion) {
      window.DockMotion.runViewTransition(() => applyShellClasses());
    } else {
      applyShellClasses();
    }
  });

  document.getElementById("btn-save-layout").addEventListener("click", async () => {
    try {
      const count = await invoke("capture_window_layout", {
        group: state.activeGroup || null,
      });
      showToast(count > 0 ? `已记住 ${count} 个应用的窗口位置与大小` : "没有运行中的对应应用");
    } catch (err) {
      showToast(String(err));
    }
  });

  document.getElementById("btn-restore-layout").addEventListener("click", async () => {
    try {
      const count = await invoke("restore_window_layout", {
        group: state.activeGroup || null,
      });
      showToast(count > 0 ? `已恢复 ${count} 个应用的窗口排版` : "暂无可恢复的窗口排版记忆");
    } catch (err) {
      showToast(String(err));
    }
  });

  document.getElementById("btn-launch-all").addEventListener("click", async () => {
    try {
      const count = await invoke("launch_all_saved", {
        group: state.activeGroup || null,
      });
      showToast(count > 0 ? `已启动 ${count} 个应用` : "当前分组勾选应用均已在运行");
      setTimeout(refreshWindows, 800);
    } catch (err) {
      showToast(String(err));
    }
  });

  document.querySelectorAll("#picked-view-switcher .view-mode-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      state.pickedViewMode = btn.dataset.view === "grid" ? "grid" : "list";
      localStorage.setItem("infinex_picked_view", state.pickedViewMode);
      applyShellClasses();
      if (window.DockMotion) {
        window.DockMotion.triggerListEnter(document.getElementById("picked-list"));
      }
    });
  });

  document.getElementById("btn-picked-sort").addEventListener("click", () => {
    state.pickedSortDir = state.pickedSortDir === "asc" ? "desc" : "asc";
    applyShellClasses();
    renderPickedWindows();
    renderSlimBar();
    showToast(
      state.pickedSortDir === "asc"
        ? "已拾取窗口：按名称升序（记忆置顶）"
        : "已拾取窗口：按名称降序（记忆置顶）"
    );
  });

  document.getElementById("btn-crosshair").addEventListener("click", async () => {
    try {
      await invoke("start_window_pick");
    } catch (err) {
      showToast(String(err));
    }
  });


  document.getElementById("btn-open-picker").addEventListener("click", openPickerPage);
  document.getElementById("btn-picker-back").addEventListener("click", closePickerPage);
  document.getElementById("btn-picker-cancel").addEventListener("click", closePickerPage);

  document.getElementById("picker-search").addEventListener("input", (e) => {
    state.pickerFilter = e.target.value;
    renderPickerPage();
  });

  document.getElementById("chk-picker-all").addEventListener("change", (e) => {
    const q = state.pickerFilter.trim().toLowerCase();
    const filtered = getUnpickedGroups().filter(
      (g) =>
        !q ||
        g.process_name.toLowerCase().includes(q) ||
        g.windows.some((w) => w.title.toLowerCase().includes(q))
    );
    if (e.target.checked) {
      for (const g of filtered) state.pickerSelected.add(g.normExe);
    } else {
      for (const g of filtered) state.pickerSelected.delete(g.normExe);
    }
    renderPickerPage();
  });

  document.getElementById("btn-picker-confirm").addEventListener("click", async () => {
    const groups = getUnpickedGroups();
    const items = groups
      .filter((g) => state.pickerSelected.has(g.normExe))
      .map((g) => ({
        name: g.process_name,
        exe_path: g.exe_path,
        icon_data_url: g.icon_data_url,
      }));
    if (items.length === 0) return;
    const alsoSave = document.getElementById("chk-picker-save").checked;
    try {
      state.config.saved_apps = await invoke("pick_apps_batch", { items, alsoSave });
      for (const item of items) state.pickedExes.add(exeMatchKey(item.exe_path));
      closePickerPage();
      await refreshWindows();
      showToast(
        alsoSave
          ? `已拾取并记忆 ${items.length} 个应用`
          : `已拾取 ${items.length} 个应用（已从原生任务栏隐藏）`
      );
    } catch (err) {
      showToast(String(err));
    }
  });

  const triggerSwitchStretch = (inputEl) => {
    const lbl = inputEl.closest(".switch-label");
    if (!lbl) return;
    lbl.classList.add("stretching");
    setTimeout(() => lbl.classList.remove("stretching"), 200);
  };

  document.getElementById("chk-autostart").addEventListener("change", async (e) => {
    triggerSwitchStretch(e.target);
    try {
      state.autostart = await invoke("set_autostart", { enabled: e.target.checked });
      showToast(state.autostart ? "已开启开机自启" : "已关闭开机自启");
    } catch (err) {
      e.target.checked = !e.target.checked;
      showToast(String(err));
    }
  });

  document.getElementById("chk-hover-expand").addEventListener("change", async (e) => {
    triggerSwitchStretch(e.target);
    try {
      state.config = await invoke("set_hover_expand", { enabled: e.target.checked });
      applyShellClasses();
      showToast(state.config.hover_expand ? "已开启贴边悬停自动展开" : "已关闭悬停自动展开");
    } catch (err) {
      e.target.checked = !e.target.checked;
      showToast(String(err));
    }
  });

  document.getElementById("edit-cancel").addEventListener("click", closeEditModal);
  document.getElementById("edit-save").addEventListener("click", async () => {
    if (!state.editingId) return;
    const name = document.getElementById("edit-name").value;
    const args = document.getElementById("edit-args").value;
    const autoLaunch = document.getElementById("edit-autolaunch").checked;
    const group = document.getElementById("edit-group").value;
    try {
      state.config.saved_apps = await invoke("update_saved_app", {
        id: state.editingId,
        name,
        args,
        autoLaunch,
        group,
      });
      closeEditModal();
      renderAllLists();
      showToast("已保存设置");
    } catch (err) {
      showToast(String(err));
    }
  });

  window.addEventListener("keydown", (e) => {
    if (e.ctrlKey && !e.shiftKey && !e.altKey) {
      const tabMap = { "1": "windows", "2": "clipboard", "3": "actions", "4": "tools", "5": "notes", "6": "pet", "7": "live2d" };
      if (tabMap[e.key]) {
        e.preventDefault();
        switchTab(tabMap[e.key]);
        return;
      }
    }
    if (e.key === "Escape") {
      const pop = document.getElementById("accent-popover");
      if (pop && !pop.classList.contains("hidden")) {
        pop.classList.add("hidden");
        document.getElementById("btn-accent").classList.remove("active");
        return;
      }
      if (window.DockWorkbench && window.DockWorkbench.closeModalsIfOpen()) {
        return;
      }
      if (!document.getElementById("edit-modal").classList.contains("hidden")) {
        closeEditModal();
      } else if (state.savedSearchOpen) {
        state.savedSearchOpen = false;
        state.savedFilter = "";
        document.getElementById("saved-search").value = "";
        applyShellClasses();
        renderSavedApps();
      } else if (state.pickerOpen) {
        closePickerPage();
      } else if (state.flyout) {
        closeFlyout();
      } else if (state.expanded) {
        invoke("set_expanded", { expanded: false });
      }
    }
  });
}

async function init() {
  setupPillAndSlim();
  setupSlimResize();
  setupSavedSplitter();
  setupHeaderDrag();
  setupControls();

  await listen("dock-stage-layout", (event) => {
    if (event.payload) applyStageLayout(event.payload);
  });

  await listen("dock-transition", (event) => {
    const payload = event.payload;
    if (!payload) return;
    const wasExpanded = state.expanded;
    const prevMode = state.config.dock_mode;
    state.expanded = Boolean(payload.expanded);
    if (payload.config) state.config = payload.config;
    if (Array.isArray(payload.picked_exes)) {
      state.pickedExes = new Set(payload.picked_exes.map(exeMatchKey));
    }
    if (typeof payload.autostart === "boolean") state.autostart = payload.autostart;
    if (!state.expanded && state.config.dock_mode !== "slim") {
      state.flyout = null;
    }

    if (payload.from_mode === "slim") {
      cancelHoverPreview();
      const slimList = document.getElementById("slim-list");
      if (slimList && window.DockMotion && window.DockMotion.triggerSlimWaveLeave) {
        window.DockMotion.triggerSlimWaveLeave(slimList, true);
      }
    }

    if (payload.stage) applyStageLayout(payload.stage);
    applyShellClasses();
    renderAllLists();

    if (
      payload.to_mode === "panel" &&
      window.DockEffects &&
      window.DockEffects.prepareForExpand
    ) {
      window.DockEffects.prepareForExpand();
    }

    const finalize = () => {
      invoke("commit_dock_transition", { gen: payload.gen }).catch(() => {});
      if (state.expanded && state.config.active_tab === "actions" && window.DockWorkbench) {
        window.DockWorkbench.refreshActionStatuses();
      }
      if (wasExpanded !== state.expanded || prevMode !== state.config.dock_mode) {
        syncPolling();
      }
      if (window.DockMotion) {
        window.DockMotion.syncSlidingIndicator(
          document.querySelector(".module-rail"),
          ".rail-btn.active",
          "rail-indicator",
          "y"
        );
        window.DockMotion.syncSlidingIndicator(
          document.getElementById("workspace-bar"),
          ".ws-chip.active",
          "ws-indicator",
          "x"
        );
        window.DockMotion.syncSlidingIndicator(
          document.getElementById("saved-view-switcher"),
          ".view-mode-btn.active",
          "viewmode-indicator",
          "x"
        );
        window.DockMotion.syncSlidingIndicator(
          document.getElementById("picked-view-switcher"),
          ".view-mode-btn.active",
          "viewmode-indicator",
          "x"
        );
        if (window.DockMotion.invalidateSlimWave) {
          window.DockMotion.invalidateSlimWave(document.getElementById("slim-list"));
        }
        if (window.DockMotion.invalidatePanelCardWave) {
          window.DockMotion.invalidatePanelCardWave(document.getElementById("saved-list"));
          window.DockMotion.invalidatePanelCardWave(document.getElementById("picked-list"));
        }
      }
      if (window.DockWorkbench && window.DockWorkbench.syncIndicators) {
        window.DockWorkbench.syncIndicators();
      }
      if (window.DockEffects) {
        window.DockEffects.sync();
      }
    };

    if (window.DockMotion && window.DockMotion.playDockMorph) {
      window.DockMotion.playDockMorph({
        fromMode: payload.from_mode,
        toMode: payload.to_mode,
        stage: payload.stage,
        isLeftEdge: state.config.edge === "left",
        isLiquid: state.config.glass_mode === "liquid",
        onFinish: finalize,
      });
    } else {
      finalize();
    }
  });

  await listen("dock-state-changed", (event) => {
    const payload = event.payload;
    if (!payload) return;
    const wasExpanded = state.expanded;
    const prevMode = state.config.dock_mode;
    const prevTab = state.config.active_tab;
    state.expanded = Boolean(payload.expanded);
    if (payload.config) state.config = payload.config;
    if (Array.isArray(payload.picked_exes)) {
      state.pickedExes = new Set(payload.picked_exes.map(exeMatchKey));
    }
    if (typeof payload.autostart === "boolean") state.autostart = payload.autostart;
    if (payload.stage) {
      applyStageLayout(payload.stage);
    } else if (payload.slim_padding) {
      applySlimPadding(payload.slim_padding);
    }
    if (!state.expanded && state.config.dock_mode !== "slim") {
      state.flyout = null;
    }
    applyShellClasses();
    renderAllLists();
    const isMorphing = document.body.classList.contains("is-morphing");
    if (
      window.DockMotion &&
      !isMorphing &&
      ((!wasExpanded && state.expanded) || prevTab !== state.config.active_tab)
    ) {
      const tab = state.config.active_tab || "windows";
      if (tab === "windows") {
        window.DockMotion.triggerListEnter(document.getElementById("saved-list"));
        window.DockMotion.triggerListEnter(document.getElementById("picked-list"));
      } else if (tab === "clipboard") {
        window.DockMotion.triggerListEnter(document.getElementById("clip-list"));
      } else if (tab === "actions") {
        window.DockMotion.triggerListEnter(document.getElementById("actions-list"));
      } else if (tab === "notes") {
        window.DockMotion.triggerListEnter(document.getElementById("todo-list"));
      }
    }
    if (state.expanded && state.config.active_tab === "actions" && window.DockWorkbench) {
      window.DockWorkbench.refreshActionStatuses();
    }
    if (state.expanded && state.config.active_tab === "pet" && window.DockPetTab) {
      window.DockPetTab.sync();
    }
    if (state.expanded && state.config.active_tab === "live2d" && window.DockLive2DTab) {
      window.DockLive2DTab.sync();
    }
    if (wasExpanded !== state.expanded || prevMode !== state.config.dock_mode) {
      syncPolling();
    }
  });

  await listen("slim-layout-metrics", (event) => {
    if (event.payload) applySlimPadding(event.payload);
  });

  await listen("slim-wave-enter", (event) => {
    const slimList = document.getElementById("slim-list");
    const pt = event.payload;
    if (slimList && pt && window.DockMotion && window.DockMotion.triggerSlimWaveEnter) {
      window.DockMotion.triggerSlimWaveEnter(slimList, pt.x, pt.y);
    }
  });

  await listen("slim-wave-leave", () => {
    const slimList = document.getElementById("slim-list");
    if (slimList && window.DockMotion && window.DockMotion.triggerSlimWaveLeave) {
      window.DockMotion.triggerSlimWaveLeave(slimList);
    }
    schedulePreviewClose();
  });

  await listen("flyout-closed", () => {
    flyoutHovered = false;
    if (state.flyout) {
      state.flyout = null;
      syncFlyoutHighlight();
    }
  });

  await listen("flyout-hover", (event) => {
    flyoutHovered = Boolean(event.payload);
    if (flyoutHovered) {
      clearTimeout(previewCloseTimer);
      previewCloseTimer = null;
    } else {
      schedulePreviewClose();
    }
  });

  await listen("clipboard-updated", (event) => {
    if (window.DockWorkbench) {
      window.DockWorkbench.onClipboardUpdated(event.payload);
    }
  });

  await listen("clipboard-images-updated", (event) => {
    if (window.DockWorkbench && window.DockWorkbench.onClipboardImagesUpdated) {
      window.DockWorkbench.onClipboardImagesUpdated(event.payload);
    }
  });

  await listen("pick-mode-changed", (event) => {
    const payload = event.payload;
    if (!payload) return;
    state.pickingMode = Boolean(payload.active);
    applyShellClasses();
    if (payload.message) showToast(payload.message);
    if (!payload.active && payload.picked_name) {
      refreshWindows();
    }
  });

  const initial = await invoke("get_initial_state");
  state.expanded = Boolean(initial.expanded);
  state.config = initial.config || state.config;
  state.autostart = Boolean(initial.autostart);
  state.pickedExes = new Set((initial.picked_exes || []).map(exeMatchKey));
  state.runningProcessKeys = new Set((initial.running_process_keys || []).map(exeMatchKey));
  state.taskbarWindows = initial.taskbar_windows || [];
  state.flyoutSide = state.config.edge === "left" ? "right" : "left";
  if (initial.stage) {
    applyStageLayout(initial.stage);
  } else if (initial.slim_padding) {
    applySlimPadding(initial.slim_padding);
  }

  applyShellClasses();
  renderAllLists();
  if (window.DockWorkbench) {
    await window.DockWorkbench.init();
  }
  syncPolling();
  window.addEventListener("resize", () => {
    syncSlimScrollable(document.getElementById("slim-list"));
    if (window.DockMotion) {
      window.DockMotion.syncSlidingIndicator(
        document.querySelector(".module-rail"),
        ".rail-btn.active",
        "rail-indicator",
        "y"
      );
      window.DockMotion.syncSlidingIndicator(
        document.getElementById("workspace-bar"),
        ".ws-chip.active",
        "ws-indicator",
        "x"
      );
    }
    if (window.DockWorkbench && window.DockWorkbench.syncIndicators) {
      window.DockWorkbench.syncIndicators();
    }
  });
}

function initFloatingTooltips() {
  let tip = document.getElementById("dp-tooltip");
  if (!tip) {
    tip = document.createElement("div");
    tip.id = "dp-tooltip";
    tip.className = "dp-tooltip";
    document.body.appendChild(tip);
  }
  let activeEl = null;
  const show = (el) => {
    const text = el?.getAttribute?.("data-tip");
    if (!text) return;
    activeEl = el;
    tip.textContent = text;
    tip.classList.add("visible");
    const rect = el.getBoundingClientRect();
    const tipRect = tip.getBoundingClientRect();
    const left = Math.max(6, Math.min(rect.left + rect.width / 2 - tipRect.width / 2, window.innerWidth - tipRect.width - 6));
    const top = Math.min(rect.bottom + 6, window.innerHeight - tipRect.height - 6);
    tip.style.left = `${left}px`;
    tip.style.top = `${top}px`;
  };
  const hide = (el) => {
    if (el && activeEl && el !== activeEl) return;
    activeEl = null;
    tip.classList.remove("visible");
  };
  document.addEventListener("pointerover", (e) => {
    const target = e.target?.closest?.("[data-tip]");
    if (target) show(target);
  });
  document.addEventListener("pointerout", (e) => {
    const target = e.target?.closest?.("[data-tip]");
    if (target && !target.contains(e.relatedTarget)) hide(target);
  });
  document.addEventListener("focusin", (e) => {
    const target = e.target?.closest?.("[data-tip]");
    if (target) show(target);
  });
  document.addEventListener("focusout", (e) => {
    const target = e.target?.closest?.("[data-tip]");
    if (target) hide(target);
  });
}

// ---------- 右键菜单（独立窗口，避开屏幕边缘裁剪） ----------
function initContextMenu() {
  document.addEventListener("contextmenu", (event) => {
    const editable = event.target?.closest?.("input, textarea, [contenteditable='true']");
    if (editable) return; // 输入框保留系统菜单，便于复制粘贴
    event.preventDefault();
    invoke("show_app_menu").catch(() => {});
  });
}

// ---------- 专属主题 · Gemini 元素周期表 / 豆包角色卡 / 通用图片上传裁切 ----------
const GEMINI_PERSONAS = {
  "gemini-hydrogen": {
    id: "gemini-hydrogen",
    group: "gemini",
    num: 1,
    sym: "H",
    name: "GEMINI · HYDROGEN",
    desc: "星宫紫罗兰 × 星耀暖金 · 华丽星殿基调",
    c1: "#c084fc",
    c2: "#fcd34d",
    banner: "assets/gemini/hydrogen-full.webp",
    avatar: "assets/gemini/hydrogen-full.webp",
  },
  "gemini-carbon": {
    id: "gemini-carbon",
    group: "gemini",
    num: 6,
    sym: "C",
    name: "GEMINI · CARBON",
    desc: "黑曜丝绒 × 熔金琥珀 × 暮光紫 · 暗夜歌剧基调",
    c1: "#f59e0b",
    c2: "#a78bfa",
    banner: "assets/gemini/carbon-full.webp",
    avatar: "assets/gemini/carbon-full.webp",
  },
  "gemini-neon": {
    id: "gemini-neon",
    group: "gemini",
    num: 10,
    sym: "Ne",
    name: "GEMINI · NEON",
    desc: "深夜赛博 × 电光青 × 霓虹粉紫 · 元气脉冲基调",
    c1: "#00e5ff",
    c2: "#e879f9",
    banner: "assets/gemini/neon-full.webp",
    avatar: "assets/gemini/neon-full.webp",
  },
  "gemini-argon": {
    id: "gemini-argon",
    group: "gemini",
    num: 18,
    sym: "Ar",
    name: "GEMINI · ARGON",
    desc: "冷冽冰晶 × 冰川蓝 × 钛银 · 未来科研玻璃基调",
    c1: "#7dd3fc",
    c2: "#cbd5e1",
    banner: "assets/gemini/argon-full.webp",
    avatar: "assets/gemini/argon-full.webp",
  },
};

const ALL_PERSONAS = {
  ...GEMINI_PERSONAS,
  doubao: {
    id: "doubao",
    group: "doubao",
    sym: "豆包",
    tag: "DOUBAO · SCARLET",
    title: "绯红织绒 · 暖铜学院",
    name: "豆包 · SCARLET",
    desc: "深焙可可暗玻璃 × 绯红主光 × 暖铜金星轨",
    c1: "#f43f5e",
    c2: "#e5a95c",
    banner: "assets/doubao/doubao-full.webp",
    avatar: "assets/doubao/doubao-full.webp",
  },
  gpt: {
    id: "gpt",
    group: "gpt",
    sym: "GPT",
    tag: "GPT · ASTRAL",
    title: "星穹银龙 · 苍穹神谕",
    name: "GPT · ASTRAL",
    desc: "星夜黑曜暗玻璃 × 月辉银白主光 × 苍穹星轨",
    c1: "#e2e8f0",
    c2: "#93c5fd",
    banner: "assets/gpt/gpt-full.webp",
    avatar: "assets/gpt/gpt-full.webp",
  },
  claude: {
    id: "claude",
    group: "claude",
    sym: "Claude",
    tag: "CLAUDE · AMBER",
    title: "暖陶书卷 · 秘典学者",
    name: "CLAUDE · AMBER",
    desc: "胡桃书阁暗玻璃 × 暖陶琥珀烛光 × 羊皮金星轨",
    c1: "#d97757",
    c2: "#f5c29b",
    banner: "assets/claude/claude-full.webp",
    avatar: "assets/claude/claude-full.webp",
  },
  deepseek: {
    id: "deepseek",
    group: "deepseek",
    sym: "DeepSeek",
    tag: "DEEPSEEK · WHALE",
    title: "深海鲸蓝 · 潮汐女仆",
    name: "DEEPSEEK · WHALE",
    desc: "深渊海蓝暗玻璃 × 水波冰青主光 × 鲸尾星轨",
    c1: "#38bdf8",
    c2: "#60a5fa",
    banner: "assets/deepseek/deepseek-full.webp",
    avatar: "assets/deepseek/deepseek-full.webp",
  },
};

// AI 专属主题集合注册表（后续新增品牌只需补齐角色数据并设 comingSoon: false）
const AI_BRANDS = [
  {
    id: "gemini",
    label: "Gemini",
    icon: "✦",
    mode: "ptable",
    c1: "#38bdf8",
    c2: "#c084fc",
    comingSoon: false,
  },
  {
    id: "doubao",
    label: "豆包",
    icon: "●",
    mode: "card",
    personaId: "doubao",
    c1: "#f43f5e",
    c2: "#e5a95c",
    comingSoon: false,
  },
  {
    id: "gpt",
    label: "GPT",
    icon: "◎",
    mode: "card",
    personaId: "gpt",
    c1: "#e2e8f0",
    c2: "#93c5fd",
    comingSoon: false,
  },
  {
    id: "claude",
    label: "Claude",
    icon: "◆",
    mode: "card",
    personaId: "claude",
    c1: "#d97757",
    c2: "#f5c29b",
    comingSoon: false,
  },
  {
    id: "deepseek",
    label: "DeepSeek",
    icon: "◈",
    mode: "card",
    personaId: "deepseek",
    c1: "#38bdf8",
    c2: "#60a5fa",
    comingSoon: false,
  },
];

const AI_BRAND_MAP = AI_BRANDS.reduce((acc, b) => {
  acc[b.id] = b;
  return acc;
}, {});

const GEMINI_BY_NUM = Object.values(GEMINI_PERSONAS).reduce((acc, p) => {
  acc[p.num] = p;
  return acc;
}, {});

let geminiPreviewId = "gemini-neon";
let aiHubViewMode = "gallery"; // "gallery" | "gemini"

function getPersonaImageUrl(personaId, kind) {
  const customMap = (state.config && state.config.persona_custom_images) || {};
  if (customMap[personaId]) return customMap[personaId];
  const p = ALL_PERSONAS[personaId];
  if (!p) return "";
  return kind === "banner" ? p.banner : p.avatar;
}

function hasCustomPersonaImage(personaId) {
  const customMap = (state.config && state.config.persona_custom_images) || {};
  return Boolean(customMap[personaId]);
}

// 标准 7 周期主副族元素坐标 [原子序数, 符号, 行(1-7), 列(1-18)]
const PTABLE_ELEMENTS = [
  [1,"H",1,1],[2,"He",1,18],
  [3,"Li",2,1],[4,"Be",2,2],[5,"B",2,13],[6,"C",2,14],[7,"N",2,15],[8,"O",2,16],[9,"F",2,17],[10,"Ne",2,18],
  [11,"Na",3,1],[12,"Mg",3,2],[13,"Al",3,13],[14,"Si",3,14],[15,"P",3,15],[16,"S",3,16],[17,"Cl",3,17],[18,"Ar",3,18],
  [19,"K",4,1],[20,"Ca",4,2],[21,"Sc",4,3],[22,"Ti",4,4],[23,"V",4,5],[24,"Cr",4,6],[25,"Mn",4,7],[26,"Fe",4,8],[27,"Co",4,9],[28,"Ni",4,10],[29,"Cu",4,11],[30,"Zn",4,12],[31,"Ga",4,13],[32,"Ge",4,14],[33,"As",4,15],[34,"Se",4,16],[35,"Br",4,17],[36,"Kr",4,18],
  [37,"Rb",5,1],[38,"Sr",5,2],[39,"Y",5,3],[40,"Zr",5,4],[41,"Nb",5,5],[42,"Mo",5,6],[43,"Tc",5,7],[44,"Ru",5,8],[45,"Rh",5,9],[46,"Pd",5,10],[47,"Ag",5,11],[48,"Cd",5,12],[49,"In",5,13],[50,"Sn",5,14],[51,"Sb",5,15],[52,"Te",5,16],[53,"I",5,17],[54,"Xe",5,18],
  [55,"Cs",6,1],[56,"Ba",6,2],[57,"La",6,3],[72,"Hf",6,4],[73,"Ta",6,5],[74,"W",6,6],[75,"Re",6,7],[76,"Os",6,8],[77,"Ir",6,9],[78,"Pt",6,10],[79,"Au",6,11],[80,"Hg",6,12],[81,"Tl",6,13],[82,"Pb",6,14],[83,"Bi",6,15],[84,"Po",6,16],[85,"At",6,17],[86,"Rn",6,18],
  [87,"Fr",7,1],[88,"Ra",7,2],[89,"Ac",7,3],[104,"Rf",7,4],[105,"Db",7,5],[106,"Sg",7,6],[107,"Bh",7,7],[108,"Hs",7,8],[109,"Mt",7,9],[110,"Ds",7,10],[111,"Rg",7,11],[112,"Cn",7,12],[113,"Nh",7,13],[114,"Fl",7,14],[115,"Mc",7,15],[116,"Lv",7,16],[117,"Ts",7,17],[118,"Og",7,18],
];

function applyPersonaTheme(personaId, watermarkOn) {
  const body = document.body;
  const root = document.documentElement;
  const persona = ALL_PERSONAS[personaId] || null;

  body.classList.remove(
    "persona-gemini-hydrogen",
    "persona-gemini-neon",
    "persona-gemini-argon",
    "persona-gemini-carbon",
    "persona-doubao",
    "persona-gpt",
    "persona-claude",
    "persona-deepseek"
  );
  body.classList.toggle("has-persona-theme", Boolean(persona));
  body.classList.toggle("persona-watermark-on", Boolean(persona && watermarkOn));

  const wm = document.getElementById("persona-watermark");
  const hubBtn = document.getElementById("btn-exclusive-ai-hub");
  const hubBadge = document.getElementById("ai-hub-active-badge");
  const wmBtn = document.getElementById("btn-persona-watermark");
  if (wmBtn) {
    const on = Boolean(watermarkOn);
    wmBtn.classList.toggle("active", on);
    wmBtn.setAttribute("aria-pressed", on ? "true" : "false");
    wmBtn.title = on ? "角色背景水印：已开启（点击关闭）" : "角色背景水印：已关闭（点击开启）";
  }

  if (persona) {
    body.classList.add(`persona-${persona.id}`);
    if (window.DockMotion) {
      window.DockMotion.applyAccentTheme(persona.c1, state.config.theme || "dark");
    }
    root.style.setProperty("--accent-2", persona.c2);
    if (wm) wm.style.backgroundImage = `url("${getPersonaImageUrl(persona.id, "avatar")}")`;
  } else {
    root.style.removeProperty("--accent-2");
    if (wm) wm.style.backgroundImage = "";
  }

  if (hubBtn) hubBtn.classList.toggle("active", Boolean(persona));
  if (hubBadge) {
    if (!persona) {
      hubBadge.textContent = "AI 集合";
    } else if (persona.group === "gemini") {
      hubBadge.textContent = `Gemini · ${persona.sym}`;
    } else {
      const brand = AI_BRAND_MAP[persona.group];
      hubBadge.textContent = brand ? brand.label : persona.sym;
    }
  }

  syncAiPersonaHubUI();
}

function updateGeminiPreviewCard(persona) {
  const p = persona || GEMINI_PERSONAS[state.config.persona_theme] || GEMINI_PERSONAS[geminiPreviewId] || GEMINI_PERSONAS["gemini-neon"];
  geminiPreviewId = p.id;
  const bg = document.getElementById("gemini-preview-bg");
  const orb = document.getElementById("gemini-preview-orb");
  const name = document.getElementById("gemini-preview-name");
  const desc = document.getElementById("gemini-preview-desc");
  const card = document.getElementById("gemini-preview-card");
  const resetBtn = document.getElementById("btn-gemini-reset-img");
  if (bg) bg.style.backgroundImage = `url("${getPersonaImageUrl(p.id, "banner")}")`;
  if (orb) orb.textContent = p.sym;
  if (name) name.textContent = p.name;
  if (desc) desc.textContent = p.desc;
  if (card) {
    card.style.setProperty("--preview-c1", p.c1);
    card.style.setProperty("--preview-c2", p.c2);
  }
  if (resetBtn) resetBtn.classList.toggle("hidden", !hasCustomPersonaImage(p.id));
}

function syncGeminiPtableSelection() {
  const activeId = state.config.persona_theme || "";
  document.querySelectorAll("#gemini-ptable-grid .pt-cell.is-unlocked").forEach((cell) => {
    cell.classList.toggle("is-selected", cell.dataset.persona === activeId);
  });
  updateGeminiPreviewCard(GEMINI_PERSONAS[activeId] || GEMINI_PERSONAS[geminiPreviewId] || GEMINI_PERSONAS["gemini-neon"]);
}

function renderAiGalleryGrid() {
  const grid = document.getElementById("ai-gallery-grid");
  if (!grid) return;
  const activeId = state.config.persona_theme || "";
  const activePersona = ALL_PERSONAS[activeId] || null;
  const activeGemini = GEMINI_PERSONAS[activeId] || GEMINI_PERSONAS[geminiPreviewId] || GEMINI_PERSONAS["gemini-neon"];

  grid.innerHTML = "";
  const frag = document.createDocumentFragment();

  for (const brand of AI_BRANDS) {
    const isGemini = brand.mode === "ptable";
    const persona = isGemini ? activeGemini : (brand.personaId ? ALL_PERSONAS[brand.personaId] : null);
    const isActive = Boolean(activePersona && activePersona.group === brand.id);
    const c1 = (isGemini && isActive && activePersona.c1) || (persona && persona.c1) || brand.c1;
    const c2 = (isGemini && isActive && activePersona.c2) || (persona && persona.c2) || brand.c2;
    const imgUrl = persona ? getPersonaImageUrl(persona.id, "banner") : "";
    const hasCustom = !isGemini && persona ? hasCustomPersonaImage(persona.id) : false;

    const card = document.createElement("div");
    card.className = `ai-gallery-card${isActive ? " is-active" : ""}${brand.comingSoon ? " is-soon" : ""}`;
    card.role = "listitem";
    card.tabIndex = 0;
    card.style.setProperty("--card-c1", c1);
    card.style.setProperty("--card-c2", c2);

    const badgeText = isGemini
      ? (isActive ? `✦ ${activePersona.sym} · 启用中` : "元素周期表 (4)")
      : (isActive ? "✓ 启用中" : (brand.comingSoon ? "Soon" : ""));

    const subText = isGemini
      ? (isActive ? activePersona.name.replace("GEMINI · ", "") : "H · C · Ne · Ar")
      : (persona ? persona.title.split("·")[0].trim() : "敬请期待");

    card.innerHTML = `
      <div class="ai-gallery-poster" style="${imgUrl ? `background-image:url('${imgUrl}')` : ""}"></div>
      <div class="ai-gallery-scrim"></div>
      <div class="ai-gallery-top">
        ${badgeText ? `<span class="ai-gallery-badge${isActive ? " is-active" : ""}">${badgeText}</span>` : `<span></span>`}
        ${!isGemini && persona && !brand.comingSoon ? `
          <div class="ai-gallery-tools">
            <button type="button" class="ai-gallery-tool-btn" data-action="upload" title="上传并裁切自定义全身图">裁切</button>
            ${hasCustom ? `<button type="button" class="ai-gallery-tool-btn subtle" data-action="reset" title="恢复默认立绘">↺</button>` : ""}
          </div>
        ` : (isGemini ? `<span class="ai-gallery-enter" aria-hidden="true">›</span>` : "")}
      </div>
      <div class="ai-gallery-bottom">
        <div class="ai-gallery-name"><span class="ai-gallery-icon">${brand.icon}</span><span>${brand.label}</span></div>
        <div class="ai-gallery-sub">${subText}</div>
      </div>
    `;

    card.addEventListener("click", async (e) => {
      const toolBtn = e.target?.closest?.(".ai-gallery-tool-btn");
      if (toolBtn && persona) {
        e.stopPropagation();
        const act = toolBtn.dataset.action;
        if (act === "upload") {
          triggerPersonaImageUpload(persona.id);
        } else if (act === "reset") {
          try {
            state.config = await invoke("set_persona_custom_image", { theme: persona.id, dataUrl: "" });
            applyShellClasses();
            showToast(`已恢复${brand.label}默认图片`);
          } catch (err) {
            showToast(String(err));
          }
        }
        return;
      }
      if (brand.comingSoon) return;
      if (isGemini) {
        aiHubViewMode = "gemini";
        renderGeminiPtableGrid();
        syncAiPersonaHubUI();
      } else if (persona) {
        try {
          state.config = await invoke("set_persona_theme", { theme: persona.id });
          applyShellClasses();
          showToast(`已切换专属主题：${persona.name}`);
        } catch (err) {
          showToast(String(err));
        }
      }
    });

    card.addEventListener("keydown", (e) => {
      if (e.key === "Enter" || e.key === " ") {
        e.preventDefault();
        card.click();
      }
    });

    frag.appendChild(card);
  }

  grid.appendChild(frag);
}

function syncAiPersonaHubUI() {
  const activeId = state.config.persona_theme || "";
  const isGeminiView = aiHubViewMode === "gemini";

  const galleryView = document.getElementById("ai-view-gallery");
  const geminiView = document.getElementById("ai-view-gemini");
  const backBtn = document.getElementById("ai-hub-back");
  const titleEl = document.getElementById("ai-hub-title");

  if (galleryView) galleryView.classList.toggle("hidden", isGeminiView);
  if (geminiView) geminiView.classList.toggle("hidden", !isGeminiView);
  if (backBtn) backBtn.classList.toggle("hidden", !isGeminiView);
  if (titleEl) titleEl.textContent = isGeminiView ? "Gemini 元素周期表" : "AI 专属主题";

  if (isGeminiView) {
    syncGeminiPtableSelection();
  } else {
    renderAiGalleryGrid();
  }

  const clearBtn = document.getElementById("btn-clear-persona");
  if (clearBtn) clearBtn.disabled = !activeId;
}

function renderGeminiPtableGrid() {
  const grid = document.getElementById("gemini-ptable-grid");
  if (!grid || grid.dataset.built === "1") return;
  grid.dataset.built = "1";
  const frag = document.createDocumentFragment();
  for (const [num, sym, row, col] of PTABLE_ELEMENTS) {
    const persona = GEMINI_BY_NUM[num];
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = persona ? "pt-cell is-unlocked" : "pt-cell";
    btn.style.gridRow = String(row);
    btn.style.gridColumn = String(col);
    btn.innerHTML = `<span class="pt-num">${num}</span><span class="pt-sym">${sym}</span>`;
    if (persona) {
      btn.dataset.persona = persona.id;
      btn.style.setProperty("--el-c1", persona.c1);
      btn.style.setProperty("--el-c2", persona.c2);
      btn.title = `${persona.name} — 点击启用`;
      btn.addEventListener("mouseenter", () => updateGeminiPreviewCard(persona));
      btn.addEventListener("focus", () => updateGeminiPreviewCard(persona));
      btn.addEventListener("click", async () => {
        try {
          state.config = await invoke("set_persona_theme", { theme: persona.id });
          applyShellClasses();
          showToast(`已切换专属主题：${persona.name}`);
        } catch (err) {
          showToast(String(err));
        }
      });
    } else {
      btn.disabled = true;
      btn.title = `${num} ${sym} · 暂未解锁`;
    }
    frag.appendChild(btn);
  }
  grid.appendChild(frag);
  grid.addEventListener("mouseleave", () => {
    updateGeminiPreviewCard(GEMINI_PERSONAS[state.config.persona_theme] || GEMINI_PERSONAS[geminiPreviewId] || GEMINI_PERSONAS["gemini-neon"]);
  });
  syncGeminiPtableSelection();
}

function openAiPersonaModal() {
  const pop = document.getElementById("accent-popover");
  if (pop) pop.classList.add("hidden");
  aiHubViewMode = "gallery";
  renderGeminiPtableGrid();
  syncAiPersonaHubUI();
  document.getElementById("ai-persona-modal")?.classList.remove("hidden");
}

function closeAiPersonaModal() {
  document.getElementById("ai-persona-modal")?.classList.add("hidden");
}

// ---------- 交互式图片上传与裁切器 ----------
const cropState = {
  targetPersonaId: "",
  img: null,
  zoom: 1,
  minScale: 1,
  ox: 0,
  oy: 0,
  dragging: false,
  dragStartX: 0,
  dragStartY: 0,
  startOx: 0,
  startOy: 0,
};

function clampCropOffset(canvasW, canvasH) {
  if (!cropState.img) return;
  const scale = cropState.minScale * cropState.zoom;
  const drawW = cropState.img.naturalWidth * scale;
  const drawH = cropState.img.naturalHeight * scale;
  const maxX = Math.max(0, (drawW - canvasW) / 2);
  const maxY = Math.max(0, (drawH - canvasH) / 2);
  cropState.ox = Math.max(-maxX, Math.min(maxX, cropState.ox));
  cropState.oy = Math.max(-maxY, Math.min(maxY, cropState.oy));
}

function renderCropCanvas() {
  const canvas = document.getElementById("persona-crop-canvas");
  if (!canvas || !cropState.img) return;
  const ctx = canvas.getContext("2d");
  if (!ctx) return;
  const w = canvas.width;
  const h = canvas.height;
  clampCropOffset(w, h);

  ctx.clearRect(0, 0, w, h);
  ctx.fillStyle = "#0b0e18";
  ctx.fillRect(0, 0, w, h);

  const scale = cropState.minScale * cropState.zoom;
  const drawW = cropState.img.naturalWidth * scale;
  const drawH = cropState.img.naturalHeight * scale;
  const x = (w - drawW) / 2 + cropState.ox;
  const y = (h - drawH) / 2 + cropState.oy;
  ctx.drawImage(cropState.img, x, y, drawW, drawH);

  // 三分线参考网格
  ctx.save();
  ctx.strokeStyle = "rgba(255, 255, 255, 0.24)";
  ctx.lineWidth = 1;
  ctx.beginPath();
  ctx.moveTo(w / 3, 0);
  ctx.lineTo(w / 3, h);
  ctx.moveTo((w * 2) / 3, 0);
  ctx.lineTo((w * 2) / 3, h);
  ctx.moveTo(0, h / 3);
  ctx.lineTo(w, h / 3);
  ctx.moveTo(0, (h * 2) / 3);
  ctx.lineTo(w, (h * 2) / 3);
  ctx.stroke();
  ctx.restore();
}

function resetCropView() {
  const canvas = document.getElementById("persona-crop-canvas");
  if (!canvas || !cropState.img) return;
  cropState.minScale = Math.max(
    canvas.width / cropState.img.naturalWidth,
    canvas.height / cropState.img.naturalHeight
  );
  cropState.zoom = 1;
  cropState.ox = 0;
  cropState.oy = 0;
  const slider = document.getElementById("persona-crop-zoom");
  if (slider) {
    slider.value = "100";
    slider.style.setProperty("--slider-pct", "0%");
  }
  renderCropCanvas();
}

function triggerPersonaImageUpload(personaId) {
  cropState.targetPersonaId = personaId;
  const input = document.getElementById("persona-file-input");
  if (!input) return;
  input.value = "";
  input.click();
}

function closePersonaCropModal() {
  document.getElementById("persona-crop-modal")?.classList.add("hidden");
  cropState.img = null;
}

function exportCroppedDataUrl() {
  const canvas = document.getElementById("persona-crop-canvas");
  if (!canvas || !cropState.img) return "";
  const outW = 500;
  const outH = 750;
  const out = document.createElement("canvas");
  out.width = outW;
  out.height = outH;
  const ctx = out.getContext("2d");
  if (!ctx) return "";
  const ratio = outW / canvas.width;
  const scale = cropState.minScale * cropState.zoom * ratio;
  const drawW = cropState.img.naturalWidth * scale;
  const drawH = cropState.img.naturalHeight * scale;
  const x = (outW - drawW) / 2 + cropState.ox * ratio;
  const y = (outH - drawH) / 2 + cropState.oy * ratio;
  ctx.drawImage(cropState.img, x, y, drawW, drawH);
  let url = out.toDataURL("image/webp", 0.86);
  if (!url.startsWith("data:image/webp")) {
    url = out.toDataURL("image/jpeg", 0.86);
  }
  return url;
}

function initExclusiveThemeUI() {
  document.getElementById("btn-exclusive-ai-hub")?.addEventListener("click", openAiPersonaModal);
  document.getElementById("ai-persona-close")?.addEventListener("click", closeAiPersonaModal);
  document.getElementById("ai-hub-back")?.addEventListener("click", () => {
    aiHubViewMode = "gallery";
    syncAiPersonaHubUI();
  });

  document.getElementById("ai-persona-modal")?.addEventListener("click", (e) => {
    if (e.target === e.currentTarget) closeAiPersonaModal();
  });

  document.getElementById("btn-persona-watermark")?.addEventListener("click", async () => {
    try {
      const next = !Boolean(state.config.persona_watermark);
      state.config = await invoke("set_persona_watermark", { enabled: next });
      applyShellClasses();
      showToast(next ? "已开启角色背景水印" : "已关闭角色背景水印");
    } catch (err) {
      showToast(String(err));
    }
  });

  document.getElementById("btn-clear-persona")?.addEventListener("click", async () => {
    try {
      state.config = await invoke("set_persona_theme", { theme: "" });
      applyShellClasses();
      showToast("已恢复默认主题");
    } catch (err) {
      showToast(String(err));
    }
  });

  document.getElementById("btn-gemini-upload-img")?.addEventListener("click", () => {
    triggerPersonaImageUpload(geminiPreviewId || "gemini-neon");
  });
  document.getElementById("btn-gemini-reset-img")?.addEventListener("click", async () => {
    const pid = geminiPreviewId || "gemini-neon";
    try {
      state.config = await invoke("set_persona_custom_image", { theme: pid, dataUrl: "" });
      applyShellClasses();
      showToast("已恢复默认角色图片");
    } catch (err) {
      showToast(String(err));
    }
  });

  // 文件选择 -> 加载到裁切弹窗
  document.getElementById("persona-file-input")?.addEventListener("change", (e) => {
    const file = e.target.files && e.target.files[0];
    if (!file) return;
    const reader = new FileReader();
    reader.onload = () => {
      const img = new Image();
      img.onload = () => {
        cropState.img = img;
        const p = ALL_PERSONAS[cropState.targetPersonaId];
        const titleEl = document.getElementById("persona-crop-title");
        if (titleEl) titleEl.textContent = p ? `裁切 · ${p.name}` : "裁切角色卡图片";
        document.getElementById("persona-crop-modal")?.classList.remove("hidden");
        resetCropView();
      };
      img.onerror = () => showToast("无法读取所选图片");
      img.src = String(reader.result || "");
    };
    reader.readAsDataURL(file);
  });

  // 裁切画布拖拽 + 滚轮缩放
  const cropCanvas = document.getElementById("persona-crop-canvas");
  if (cropCanvas) {
    cropCanvas.addEventListener("pointerdown", (e) => {
      cropState.dragging = true;
      cropState.dragStartX = e.clientX;
      cropState.dragStartY = e.clientY;
      cropState.startOx = cropState.ox;
      cropState.startOy = cropState.oy;
      cropCanvas.setPointerCapture(e.pointerId);
    });
    cropCanvas.addEventListener("pointermove", (e) => {
      if (!cropState.dragging) return;
      cropState.ox = cropState.startOx + (e.clientX - cropState.dragStartX);
      cropState.oy = cropState.startOy + (e.clientY - cropState.dragStartY);
      renderCropCanvas();
    });
    const endDrag = () => {
      cropState.dragging = false;
    };
    cropCanvas.addEventListener("pointerup", endDrag);
    cropCanvas.addEventListener("pointercancel", endDrag);
    cropCanvas.addEventListener(
      "wheel",
      (e) => {
        e.preventDefault();
        const delta = e.deltaY < 0 ? 0.12 : -0.12;
        cropState.zoom = Math.max(1, Math.min(3.5, cropState.zoom + delta));
        const slider = document.getElementById("persona-crop-zoom");
        if (slider) {
          slider.value = String(Math.round(cropState.zoom * 100));
          slider.style.setProperty("--slider-pct", `${(((cropState.zoom - 1) / 2.5) * 100).toFixed(1)}%`);
        }
        renderCropCanvas();
      },
      { passive: false }
    );
  }

  document.getElementById("persona-crop-zoom")?.addEventListener("input", (e) => {
    const val = Number(e.target.value) || 100;
    cropState.zoom = Math.max(1, Math.min(3.5, val / 100));
    e.target.style.setProperty("--slider-pct", `${(((val - 100) / 250) * 100).toFixed(1)}%`);
    renderCropCanvas();
  });

  document.getElementById("persona-crop-reset")?.addEventListener("click", resetCropView);
  document.getElementById("persona-crop-reselect")?.addEventListener("click", () => {
    triggerPersonaImageUpload(cropState.targetPersonaId);
  });
  document.getElementById("persona-crop-close")?.addEventListener("click", closePersonaCropModal);
  document.getElementById("persona-crop-cancel")?.addEventListener("click", closePersonaCropModal);
  document.getElementById("persona-crop-modal")?.addEventListener("click", (e) => {
    if (e.target === e.currentTarget) closePersonaCropModal();
  });

  document.getElementById("persona-crop-save")?.addEventListener("click", async () => {
    const dataUrl = exportCroppedDataUrl();
    if (!dataUrl || !cropState.targetPersonaId) return;
    try {
      state.config = await invoke("set_persona_custom_image", {
        theme: cropState.targetPersonaId,
        dataUrl,
      });
      applyShellClasses();
      closePersonaCropModal();
      showToast("角色卡图片已裁切并保存");
    } catch (err) {
      showToast(String(err));
    }
  });

  document.addEventListener("keydown", (e) => {
    if (e.key === "Escape") {
      if (!document.getElementById("persona-crop-modal")?.classList.contains("hidden")) {
        closePersonaCropModal();
      } else if (!document.getElementById("ai-persona-modal")?.classList.contains("hidden")) {
        closeAiPersonaModal();
      }
    }
  });
}

window.addEventListener("DOMContentLoaded", () => {
  initFloatingTooltips();
  initContextMenu();
  initExclusiveThemeUI();
  init();
});
