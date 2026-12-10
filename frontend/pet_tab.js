(() => {
  const { invoke } = window.__TAURI__.core;
  const { listen } = window.__TAURI__.event;

  const PET_CATALOG = [
    {
      id: "muse-jolly",
      name: "毛绒小团子",
      url: "https://cute.finiyang.com/play/muse-jolly-astra/",
    },
    {
      id: "grok-bot",
      name: "果冻圆球",
      url: "https://cute.finiyang.com/play/grok-bot-astra/",
    },
    {
      id: "deepseek-whale",
      name: "深海小蓝鲸",
      url: "https://cute.finiyang.com/play/deepseek-whale-astra/",
    },
    {
      id: "puffer-jelly",
      name: "果冻小河豚",
      url: "https://cute.finiyang.com/play/puffer-jelly-astra/",
    },
  ];

  const petState = {
    currentId: "muse-jolly",
    detached: false,
    loadedUrl: "",
    loadSeq: 0,
    unloadTimer: null,
    htmlCache: new Map(),
  };

  function getCurrentPet() {
    return PET_CATALOG.find((p) => p.id === petState.currentId) || PET_CATALOG[0];
  }

  function isPetTabVisible() {
    const pane = document.getElementById("tab-pet");
    const expanded = document.body.classList.contains("is-expanded");
    return Boolean(expanded && pane && !pane.classList.contains("hidden"));
  }

  function clearPendingUnload() {
    if (petState.unloadTimer) {
      clearTimeout(petState.unloadTimer);
      petState.unloadTimer = null;
    }
  }

  function unloadInlinePetImmediate() {
    clearPendingUnload();
    const frame = document.getElementById("pet-inline-frame");
    const stage = document.getElementById("pet-stage");
    petState.loadSeq += 1;
    stage?.classList.remove("is-loading");
    if (frame && (petState.loadedUrl || frame.getAttribute("srcdoc"))) {
      frame.removeAttribute("srcdoc");
      frame.src = "about:blank";
      petState.loadedUrl = "";
    }
  }

  function scheduleInlineUnload() {
    if (!petState.loadedUrl || petState.unloadTimer) return;
    // 离开萌物页或收起面板 2.5s 后自动释放 WebGL iframe，避免后台持续占用 CPU/GPU
    petState.unloadTimer = setTimeout(() => {
      petState.unloadTimer = null;
      if (!isPetTabVisible() && !petState.detached) {
        unloadInlinePetImmediate();
      }
    }, 2500);
  }

  async function loadInlinePet(pet, force = false) {
    clearPendingUnload();
    const frame = document.getElementById("pet-inline-frame");
    const stage = document.getElementById("pet-stage");
    if (!frame || !pet) return;
    if (!force && petState.loadedUrl === pet.url && frame.getAttribute("srcdoc")) return;

    const seq = ++petState.loadSeq;
    petState.loadedUrl = pet.url;
    stage?.classList.add("is-loading");
    try {
      let html = !force ? petState.htmlCache.get(pet.url) : null;
      if (!html) {
        html = await invoke("fetch_clean_pet_html", { url: pet.url });
        petState.htmlCache.set(pet.url, html);
      }
      if (seq !== petState.loadSeq || petState.detached || !isPetTabVisible()) return;
      frame.removeAttribute("src");
      frame.srcdoc = html;
      setTimeout(() => {
        if (seq === petState.loadSeq) stage?.classList.remove("is-loading");
      }, 360);
    } catch (err) {
      if (seq !== petState.loadSeq || petState.detached || !isPetTabVisible()) return;
      console.error("fetch_clean_pet_html failed, fallback to url:", err);
      frame.removeAttribute("srcdoc");
      frame.src = pet.url;
      stage?.classList.remove("is-loading");
    }
  }

  function renderPetUi() {
    const frame = document.getElementById("pet-inline-frame");
    const stage = document.getElementById("pet-stage");
    const detachedCard = document.getElementById("pet-detached-card");
    const detachBtn = document.getElementById("btn-pet-detach");
    const reloadBtn = document.getElementById("btn-pet-reload");
    const descEl = document.getElementById("pet-detached-desc");
    if (!frame || !detachedCard || !detachBtn) return;

    document.querySelectorAll(".pet-chip[data-pet-id]").forEach((chip) => {
      chip.classList.toggle("active", chip.dataset.petId === petState.currentId);
    });

    const pet = getCurrentPet();
    if (petState.detached) {
      unloadInlinePetImmediate();
      frame.classList.add("hidden");
      detachedCard.classList.remove("hidden");
      detachBtn.textContent = "收回面板";
      detachBtn.title = "关闭独立桌宠并收回到当前页面";
      if (reloadBtn) reloadBtn.classList.add("hidden");
      if (descEl) {
        descEl.textContent = `「${pet.name}」已作为纯净透明桌宠独立悬浮在桌面，悬停顶部可拖拽或切换。`;
      }
    } else {
      detachedCard.classList.add("hidden");
      frame.classList.remove("hidden");
      detachBtn.textContent = "脱离为桌宠";
      detachBtn.title = "一键脱离主面板，作为纯净透明桌面宠物独立悬浮";
      if (reloadBtn) reloadBtn.classList.remove("hidden");

      if (isPetTabVisible()) {
        loadInlinePet(pet, false).catch((err) => console.error(err));
      } else {
        scheduleInlineUnload();
      }
    }
  }

  async function selectPet(petId) {
    const target = PET_CATALOG.find((p) => p.id === petId);
    if (!target) return;
    petState.currentId = target.id;
    renderPetUi();
    if (petState.detached) {
      await invoke("open_pet_window", {
        petId: target.id,
        petName: target.name,
        petUrl: target.url,
      });
    }
  }

  async function toggleDetach() {
    const pet = getCurrentPet();
    if (petState.detached) {
      await invoke("close_pet_window");
    } else {
      await invoke("open_pet_window", {
        petId: pet.id,
        petName: pet.name,
        petUrl: pet.url,
      });
    }
  }

  async function init() {
    document.querySelectorAll(".pet-chip[data-pet-id]").forEach((chip) => {
      chip.addEventListener("click", () => {
        selectPet(chip.dataset.petId).catch((err) => console.error(err));
      });
    });

    const detachBtn = document.getElementById("btn-pet-detach");
    if (detachBtn) {
      detachBtn.addEventListener("click", () => {
        toggleDetach().catch((err) => console.error(err));
      });
    }

    const reattachBtn = document.getElementById("btn-pet-reattach");
    if (reattachBtn) {
      reattachBtn.addEventListener("click", () => {
        invoke("close_pet_window").catch((err) => console.error(err));
      });
    }

    const focusBtn = document.getElementById("btn-pet-focus");
    if (focusBtn) {
      focusBtn.addEventListener("click", () => {
        const pet = getCurrentPet();
        invoke("open_pet_window", {
          petId: pet.id,
          petName: pet.name,
          petUrl: pet.url,
        }).catch((err) => console.error(err));
      });
    }

    const reloadBtn = document.getElementById("btn-pet-reload");
    if (reloadBtn) {
      reloadBtn.addEventListener("click", () => {
        const pet = getCurrentPet();
        if (!petState.detached) {
          loadInlinePet(pet, true).catch((err) => console.error(err));
        }
      });
    }

    await listen("pet-state-changed", (event) => {
      const payload = event.payload || {};
      petState.detached = Boolean(payload.detached);
      if (payload.petId && PET_CATALOG.some((p) => p.id === payload.petId)) {
        petState.currentId = payload.petId;
      }
      renderPetUi();
    });

    try {
      const info = await invoke("get_pet_state");
      if (info) {
        petState.detached = Boolean(info.detached);
        if (info.petId && PET_CATALOG.some((p) => p.id === info.petId)) {
          petState.currentId = info.petId;
        }
      }
    } catch {
      // ignore if backend not ready
    }

    renderPetUi();
  }

  window.DockPetTab = {
    sync: renderPetUi,
    catalog: PET_CATALOG,
  };

  window.addEventListener("DOMContentLoaded", () => {
    init().catch((err) => console.error(err));
  });
})();
