const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

const ICONS = {
  refresh:
    '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M13.2 8a5.2 5.2 0 1 1-1.6-3.7"/><path d="M13.4 2v3.1h-3.1"/></svg>',
  reload_config:
    '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M6.4 2.4H3.2v9.2h9.6V6.6"/><path d="M9.4 2.4h4.2v4.2"/><path d="M13.6 2.4 7.4 8.6"/></svg>',
  open_config_dir:
    '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"><path d="M2 4.4a1.4 1.4 0 0 1 1.4-1.4h2.7l1.4 1.6h4.1A1.4 1.4 0 0 1 13 6v5.2a1.4 1.4 0 0 1-1.4 1.4H3.4A1.4 1.4 0 0 1 2 11.2Z"/></svg>',
  toggle_pinned:
    '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M6 2.4h4l-.6 3.2 2.2 2.2H4.4l2.2-2.2Z"/><path d="M8 7.8v5.8"/></svg>',
  toggle_hover_expand:
    '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M2.4 6V3.4A1 1 0 0 1 3.4 2.4H6M10 2.4h2.6a1 1 0 0 1 1 1V6M13.6 10v2.6a1 1 0 0 1-1 1H10M6 13.6H3.4a1 1 0 0 1-1-1V10"/></svg>',
  toggle_edge:
    '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M3 5.6h10M10.4 3 13 5.6l-2.6 2.6"/><path d="M13 10.4H3M5.6 8 3 10.4 5.6 13"/></svg>',
  collapse:
    '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M2.6 6.4h7M7.2 4l2.4 2.4-2.4 2.4"/><path d="M13.4 12.4h-4"/></svg>',
  quit: '<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"><path d="M6.2 2.6H3.4a1 1 0 0 0-1 1v8.8a1 1 0 0 0 1 1h2.8"/><path d="M10.2 11.2 13.4 8l-3.2-3.2"/><path d="M13.4 8H6.4"/></svg>',
};

let menuItems = [];

function render() {
  const menu = document.getElementById("menu");
  if (!menu) return;
  menu.innerHTML = "";
  for (const item of menuItems) {
    if (item.separator) {
      const sep = document.createElement("div");
      sep.className = "sep";
      menu.appendChild(sep);
      continue;
    }
    const row = document.createElement("div");
    row.className = "item";
    if (item.danger) row.classList.add("danger");
    row.setAttribute("role", "menuitem");

    const icon = document.createElement("span");
    icon.className = "icon";
    icon.innerHTML = ICONS[item.id] || "";
    const label = document.createElement("span");
    label.className = "label";
    label.textContent = item.label;
    const tail = document.createElement("span");
    tail.className = "tail";
    tail.textContent = item.tail || (item.checked ? "✓" : "");

    row.append(icon, label, tail);
    row.addEventListener("pointerdown", (event) => {
      event.stopPropagation();
      void runItem(item);
    });
    menu.appendChild(row);
  }
}

async function hide() {
  try {
    await invoke("hide_app_menu");
  } catch {
    // ignore
  }
}

async function runItem(item) {
  await hide();
  try {
    switch (item.id) {
      case "refresh":
        await invoke("reload_main_ui");
        break;
      case "reload_config":
        await invoke("reload_config");
        break;
      case "open_config_dir":
        await invoke("open_config_dir");
        break;
      case "toggle_pinned":
        await invoke("set_pinned", { pinned: item.value });
        break;
      case "toggle_hover_expand":
        await invoke("set_hover_expand", { enabled: item.value });
        break;
      case "toggle_edge":
        await invoke("toggle_edge");
        break;
      case "collapse":
        await invoke("set_expanded", { expanded: false });
        break;
      case "quit":
        await invoke("quit_app");
        break;
      default:
        break;
    }
  } catch (err) {
    console.error(err);
  }
}

function applyCtxTheme(cfg) {
  if (!cfg) return;
  document.body.classList.toggle("theme-light", cfg.theme === "light");
  document.body.classList.toggle("glass-liquid", cfg.glass_mode === "liquid");
  const glassOp = Math.min(100, Math.max(0, Number(cfg.glass_opacity ?? 38)));
  const stdOp = Math.min(100, Math.max(0, Number(cfg.panel_opacity ?? 94)));
  document.documentElement.style.setProperty("--glass-alpha", (glassOp / 100).toFixed(2));
  document.documentElement.style.setProperty("--std-alpha", (stdOp / 100).toFixed(2));
}

listen("ctx-menu-data", (event) => {
  menuItems = event.payload || [];
  render();
});

listen("dock-state-changed", (event) => {
  applyCtxTheme(event.payload?.config);
});

document.addEventListener("keydown", (event) => {
  if (event.key === "Escape") void hide();
});

document.addEventListener("pointerdown", (event) => {
  if (!event.target.closest?.(".item")) void hide();
});

window.addEventListener("blur", () => {
  void hide();
});

window.addEventListener("DOMContentLoaded", async () => {
  try {
    const [items, st] = await Promise.all([
      invoke("get_app_menu_items"),
      invoke("get_state").catch(() => null),
    ]);
    menuItems = items;
    applyCtxTheme(st?.config);
  } catch {
    menuItems = [];
  }
  render();
});
