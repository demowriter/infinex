(() => {
  const { invoke } = window.__TAURI__.core;
  const { listen } = window.__TAURI__.event;
  const { getCurrentWindow } = window.__TAURI__.window;

  const PETS = [
    { id: "muse-jolly", name: "毛绒小团子", url: "https://cute.finiyang.com/play/muse-jolly-astra/" },
    { id: "grok-bot", name: "果冻圆球", url: "https://cute.finiyang.com/play/grok-bot-astra/" },
    { id: "deepseek-whale", name: "深海小蓝鲸", url: "https://cute.finiyang.com/play/deepseek-whale-astra/" },
    { id: "puffer-jelly", name: "果冻小河豚", url: "https://cute.finiyang.com/play/puffer-jelly-astra/" },
  ];

  const SIZES = [
    { label: "S", width: 240, height: 240 },
    { label: "M", width: 320, height: 320 },
    { label: "L", width: 420, height: 420 },
  ];

  let currentPetId = "muse-jolly";
  let loadedUrl = "";
  let loadSeq = 0;
  let sizeIndex = 1;

  async function loadPet(pet, force = false) {
    if (!pet) return;
    currentPetId = pet.id;
    const titleEl = document.getElementById("pet-title");
    const frame = document.getElementById("pet-frame");
    const shell = document.getElementById("pet-shell");
    if (titleEl) titleEl.textContent = pet.name;
    if (!frame) return;
    if (!force && loadedUrl === pet.url && frame.getAttribute("srcdoc")) return;

    const seq = ++loadSeq;
    loadedUrl = pet.url;
    shell?.classList.add("is-loading");
    try {
      const html = await invoke("fetch_clean_pet_html", { url: pet.url });
      if (seq !== loadSeq) return;
      frame.removeAttribute("src");
      frame.srcdoc = html;
      setTimeout(() => {
        if (seq === loadSeq) shell?.classList.remove("is-loading");
      }, 360);
    } catch (err) {
      if (seq !== loadSeq) return;
      console.error("fetch_clean_pet_html failed, fallback to url:", err);
      frame.removeAttribute("srcdoc");
      frame.src = pet.url;
      shell?.classList.remove("is-loading");
    }
  }

  function unloadPet() {
    loadSeq += 1;
    loadedUrl = "";
    const frame = document.getElementById("pet-frame");
    const shell = document.getElementById("pet-shell");
    shell?.classList.remove("is-loading");
    if (frame) {
      frame.removeAttribute("srcdoc");
      frame.src = "about:blank";
    }
  }

  window.addEventListener("DOMContentLoaded", async () => {
    const shell = document.getElementById("pet-shell");
    let hideTimer = null;
    const setHovered = (active) => {
      if (hideTimer) {
        clearTimeout(hideTimer);
        hideTimer = null;
      }
      if (active) {
        shell?.classList.add("is-hovered");
      } else {
        hideTimer = setTimeout(() => {
          shell?.classList.remove("is-hovered");
        }, 420);
      }
    };

    shell?.addEventListener("pointerenter", () => setHovered(true));
    shell?.addEventListener("pointerleave", () => setHovered(false));

    const startDragWindow = () => {
      getCurrentWindow().startDragging().catch((err) => console.error(err));
    };

    let rdragRaf = 0;
    window.addEventListener("message", (event) => {
      const data = event.data;
      if (!data || typeof data !== "object") return;
      if (data.type === "infinex-pet-hover") {
        setHovered(Boolean(data.active));
      } else if (data.type === "infinex-pet-drag") {
        startDragWindow();
      } else if (data.type === "infinex-pet-rdrag-start") {
        invoke("begin_pet_drag").catch(() => {});
      } else if (data.type === "infinex-pet-rdrag-move") {
        if (!rdragRaf) {
          rdragRaf = requestAnimationFrame(() => {
            rdragRaf = 0;
            invoke("drag_pet_to_cursor").catch(() => {});
          });
        }
      } else if (data.type === "infinex-pet-rdrag-end") {
        if (rdragRaf) {
          cancelAnimationFrame(rdragRaf);
          rdragRaf = 0;
        }
        invoke("end_pet_drag").catch(() => {});
      }
    });

    const dragArea = document.querySelector(".pet-drag-area");
    if (dragArea) {
      dragArea.addEventListener("mousedown", (e) => {
        if (e.button === 0) {
          e.preventDefault();
          startDragWindow();
        }
      });
    }

    let roamOn = false;
    const roamBtn = document.getElementById("btn-pet-roam");
    const syncRoamBtn = () => {
      if (!roamBtn) return;
      roamBtn.classList.toggle("is-on", roamOn);
      roamBtn.title = roamOn ? "正在全桌面自由漫游（点击暂停）" : "开启全桌面自由漫游";
    };
    roamBtn?.addEventListener("click", async () => {
      try {
        roamOn = await invoke("set_pet_roam", { enabled: !roamOn });
        syncRoamBtn();
      } catch (err) {
        console.error(err);
      }
    });

    await listen("pet-hover-changed", (event) => {
      setHovered(Boolean(event.payload));
    });

    await listen("pet-roam-changed", (event) => {
      roamOn = Boolean(event.payload);
      syncRoamBtn();
    });

    try {
      roamOn = Boolean(await invoke("get_pet_roam"));
      syncRoamBtn();
    } catch {
      // ignore
    }

    document.getElementById("btn-pet-switch")?.addEventListener("click", () => {
      const idx = PETS.findIndex((p) => p.id === currentPetId);
      const next = PETS[(idx + 1) % PETS.length];
      invoke("open_pet_window", {
        petId: next.id,
        petName: next.name,
        petUrl: next.url,
      }).catch((err) => console.error(err));
    });

    const sizeBtn = document.getElementById("btn-pet-size");
    sizeBtn?.addEventListener("click", () => {
      sizeIndex = (sizeIndex + 1) % SIZES.length;
      const preset = SIZES[sizeIndex];
      sizeBtn.textContent = preset.label;
      invoke("resize_pet_window", {
        width: preset.width,
        height: preset.height,
      }).catch((err) => console.error(err));
    });

    document.getElementById("btn-pet-dock")?.addEventListener("click", () => {
      invoke("close_pet_window").catch((err) => console.error(err));
    });

    await listen("pet-load", (event) => {
      const payload = event.payload || {};
      const matched = PETS.find((p) => p.id === payload.petId) || {
        id: payload.petId || "muse-jolly",
        name: payload.petName || "毛绒小团子",
        url: payload.petUrl || PETS[0].url,
      };
      loadPet(matched).catch((err) => console.error(err));
    });

    await listen("pet-unload", () => {
      unloadPet();
    });

    try {
      const info = await invoke("get_pet_state");
      if (info && info.detached && info.petId) {
        const matched = PETS.find((p) => p.id === info.petId) || PETS[0];
        loadPet(matched).catch((err) => console.error(err));
      }
    } catch {
      // ignore
    }
  });
})();
