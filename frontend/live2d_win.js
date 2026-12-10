(() => {
  const { invoke } = window.__TAURI__.core;
  const { listen } = window.__TAURI__.event;
  const { getCurrentWindow } = window.__TAURI__.window;

  const SIZES = [
    { label: "S", width: 240, height: 350 },
    { label: "M", width: 300, height: 440 },
    { label: "L", width: 380, height: 560 },
  ];

  const DEFAULT_DIALOGUES = {
    head: ["摸头很舒服呢~", "发型不要弄乱啦！", "嘿嘿，被夸奖了吗？"],
    eyes: ["眨眨眼~", "在看哪里呢？", "专注盯着你哦！"],
    cheek: ["脸颊软软的吧？", "唔，有点害羞……", "别一直戳啦~"],
    mouth: ["要聊点什么吗？", "今天心情怎么样？", "嗯哼~"],
    body: ["随时在桌面陪着你哦。", "一起高效工作吧~", "点我干嘛呀？"],
  };

  const state = {
    characters: [],
    currentId: "",
    active: false,
    sizeIndex: 1,
    exprIndex: 0,
    motionIndex: -1,
    zoom: 1.06,
    panX: 0,
    panY: 0,
    renderer: null,
    physics: null,
    motion: null,
    motionOverrides: {},
    manifest: null,
    currentParams: null,
    targetExprParams: null,
    pointerNormX: 0,
    pointerNormY: 0,
    pointerActive: false,
    lastInteractAt: 0,
    windowFocused: document.hasFocus(),
    rafId: 0,
    lastFrameTs: 0,
    loadSeq: 0,
    manifestCache: new Map(),
    speechTimer: null,
    tempExprTimer: null,
    talkEndAt: 0,
  };

  function getEngine() {
    return window.Live2DEngine;
  }

  function getCurrentCharacter() {
    return state.characters.find((c) => c.id === state.currentId) || state.characters[0] || null;
  }

  function showSpeech(text) {
    const el = document.getElementById("l2d-speech");
    if (!el || !text) return;
    el.textContent = text;
    el.classList.add("visible");
    if (state.speechTimer) clearTimeout(state.speechTimer);
    state.speechTimer = setTimeout(() => {
      el.classList.remove("visible");
      state.speechTimer = null;
    }, 2400);
  }

  function pickLine(zone) {
    const ch = getCurrentCharacter();
    const bank =
      (ch && ch.dialogues && Array.isArray(ch.dialogues[zone]) && ch.dialogues[zone].length
        ? ch.dialogues[zone]
        : null) ||
      DEFAULT_DIALOGUES[zone] ||
      DEFAULT_DIALOGUES.body;
    return bank[Math.floor(Math.random() * bank.length)];
  }

  function applyExpressionByIndex(idx, temporaryMs = 0) {
    const engine = getEngine();
    if (!engine) return;
    const presets = engine.EXPRESSION_PRESETS;
    const preset = presets[((idx % presets.length) + presets.length) % presets.length];
    if (!temporaryMs) {
      state.exprIndex = presets.indexOf(preset);
    }
    state.targetExprParams = { ...engine.createDefaultParams(), ...preset.params };
    if (state.tempExprTimer) {
      clearTimeout(state.tempExprTimer);
      state.tempExprTimer = null;
    }
    if (temporaryMs > 0) {
      state.tempExprTimer = setTimeout(() => {
        state.tempExprTimer = null;
        applyExpressionByIndex(state.exprIndex, 0);
      }, temporaryMs);
    }
  }

  function applyExpressionById(id, temporaryMs = 0) {
    const engine = getEngine();
    if (!engine) return;
    const idx = engine.EXPRESSION_PRESETS.findIndex((e) => e.id === id);
    applyExpressionByIndex(idx >= 0 ? idx : 0, temporaryMs);
  }

  async function refreshMotionOverrides() {
    try {
      const ov = await invoke("get_live2d_motion_overrides");
      state.motionOverrides = ov && typeof ov === "object" ? ov : {};
      state.motion?.setOverrides(state.motionOverrides);
    } catch {
      // ignore
    }
  }

  async function refreshCharacters() {
    try {
      const items = await invoke("list_live2d_models");
      state.characters = Array.isArray(items)
        ? items.map((it) => ({
            id: it.id,
            name: it.name || it.id,
            dialogues: it.dialogues || null,
          }))
        : [];
    } catch {
      state.characters = [];
    }
    const switchBtn = document.getElementById("btn-l2d-switch");
    if (switchBtn) {
      switchBtn.style.display = state.characters.length > 1 ? "" : "none";
    }
  }

  function ensureRenderer() {
    const engine = getEngine();
    const canvas = document.getElementById("l2d-canvas");
    if (!engine || !canvas) return null;
    if (!state.renderer) {
      state.renderer = new engine.Live2DWebGLRenderer(canvas);
      state.physics = new engine.Live2DPhysicsEngine();
      state.motion = new engine.Live2DMotionPlayer();
      state.motion.setOverrides(state.motionOverrides);
      state.currentParams = engine.createDefaultParams();
      state.targetExprParams = engine.createDefaultParams();
    }
    return state.renderer;
  }

  async function loadCharacter(charId, charName) {
    await refreshCharacters();
    const matched = state.characters.find((c) => c.id === charId) || state.characters[0];
    if (!matched) {
      showSpeech("未找到任何外部角色资源");
      return;
    }

    state.currentId = matched.id;
    state.active = true;
    const titleEl = document.getElementById("l2d-title");
    const shell = document.getElementById("l2d-shell");
    if (titleEl) titleEl.textContent = charName || matched.name;

    const renderer = ensureRenderer();
    if (!renderer) return;

    const seq = ++state.loadSeq;
    shell?.classList.add("is-loading");
    try {
      let manifest = state.manifestCache.get(matched.id);
      if (!manifest) {
        manifest = await invoke("load_live2d_model", { id: matched.id });
        state.manifestCache.set(matched.id, manifest);
      }

      if (seq !== state.loadSeq || !state.active) return;
      await renderer.loadRig(manifest, "");
      if (seq !== state.loadSeq || !state.active) return;

      state.manifest = manifest;
      state.physics?.reset();
      applyExpressionByIndex(state.exprIndex, 0);
      shell?.classList.remove("is-loading");
      startLoop();
    } catch (err) {
      if (seq === state.loadSeq) {
        shell?.classList.remove("is-loading");
        showSpeech(`加载失败：${String(err)}`);
      }
    }
  }

  function replaceCanvasElement() {
    const oldCanvas = document.getElementById("l2d-canvas");
    if (!oldCanvas || !oldCanvas.parentNode) return;
    const fresh = document.createElement("canvas");
    fresh.id = "l2d-canvas";
    fresh.className = oldCanvas.className;
    oldCanvas.parentNode.replaceChild(fresh, oldCanvas);
  }

  function unloadCharacter() {
    state.active = false;
    state.loadSeq += 1;
    stopLoop();
    document.getElementById("l2d-shell")?.classList.remove("is-loading");
    if (state.renderer) {
      state.renderer.dispose();
      state.renderer = null;
      replaceCanvasElement();
    }
    state.physics = null;
    state.motion = null;
    state.manifest = null;
    state.currentParams = null;
    state.targetExprParams = null;
    state.manifestCache.clear();
  }

  function handleCanvasClick(clientX, clientY) {
    const canvas = document.getElementById("l2d-canvas");
    if (!canvas || !state.manifest) return;
    const rect = canvas.getBoundingClientRect();
    if (rect.width <= 0 || rect.height <= 0) return;

    const ndcX = ((clientX - rect.left) / rect.width) * 2 - 1;
    const ndcY = 1 - ((clientY - rect.top) / rect.height) * 2;
    const modelAspect = state.manifest.canvasWidth / state.manifest.canvasHeight;
    const viewAspect = rect.width / rect.height;
    const scaleX = viewAspect > modelAspect ? modelAspect / viewAspect : 1;
    const scaleY = viewAspect > modelAspect ? 1 : viewAspect / modelAspect;

    const normX = (ndcX - state.panX) / (state.zoom * scaleX);
    const normY = (ndcY - state.panY) / (state.zoom * scaleY);
    const u = (normX + 1) * 0.5;
    const v = (1 - normY) * 0.5;

    const eyeY = state.manifest.eyeLCenter ? state.manifest.eyeLCenter[1] : 0.16;
    const mouthY = state.manifest.mouthCenter ? state.manifest.mouthCenter[1] : 0.2;
    const headY = state.manifest.headPivot ? state.manifest.headPivot[1] : 0.22;

    let zone = "body";
    if (u >= 0.25 && u <= 0.75) {
      if (v >= 0.03 && v < eyeY - 0.03) zone = "head";
      else if (v >= eyeY - 0.03 && v < eyeY + 0.025 && Math.abs(u - 0.5) < 0.13) zone = "eyes";
      else if (v >= eyeY + 0.01 && v < headY + 0.02 && Math.abs(u - 0.5) >= 0.05 && Math.abs(u - 0.5) <= 0.16) zone = "cheek";
      else if (v >= mouthY - 0.02 && v <= mouthY + 0.035 && Math.abs(u - 0.5) < 0.07) zone = "mouth";
    }

    state.lastInteractAt = performance.now();
    state.talkEndAt = performance.now() + 1300;

    if (zone === "head") {
      applyExpressionById("happy", 2100);
      state.motion?.play(Math.random() < 0.5 ? "tilt" : "nod");
      state.physics?.triggerBlink();
    } else if (zone === "eyes") {
      applyExpressionById("surprised", 1800);
      state.motion?.play("cheer");
      state.physics?.triggerBlink();
    } else if (zone === "cheek") {
      applyExpressionById("shy", 2200);
      state.motion?.play("shy");
    } else if (zone === "mouth") {
      applyExpressionById("amused", 2000);
      state.motion?.play("shake");
    } else {
      applyExpressionById("smug", 1800);
      state.motion?.play("wave");
    }

    showSpeech(pickLine(zone));
  }

  function stepAnimation(now) {
    state.rafId = 0;
    if (!state.active) return;

    state.rafId = requestAnimationFrame(stepAnimation);

    const idleMs = now - state.lastInteractAt;
    const motionPlaying = Boolean(state.motion && state.motion.isPlaying());
    const targetFps = motionPlaying || state.pointerActive || idleMs < 2400 ? 60 : state.windowFocused ? 30 : 20;
    const minInterval = 1000 / targetFps;
    if (state.lastFrameTs && now - state.lastFrameTs < minInterval - 1) return;

    const dt = state.lastFrameTs ? Math.min(0.05, (now - state.lastFrameTs) / 1000) : 0.016;
    state.lastFrameTs = now;

    if (!state.renderer || !state.manifest || !state.currentParams || !state.targetExprParams) return;

    const t = now / 1000;
    const px = state.pointerNormX;
    const py = state.pointerNormY;
    const idleX = Math.sin(t * 0.72) * 2.6;
    const idleY = Math.sin(t * 0.52 + 1.1) * 1.6;
    const idleZ = Math.sin(t * 0.45) * 1.5;

    const targetAngleX = px * 24 + idleX;
    const targetAngleY = py * 18 + idleY;
    const targetAngleZ = -px * 9 + idleZ;
    const targetBodyX = px * 6.5 + idleX * 0.25;
    const targetBodyZ = -px * 3.8 + idleZ * 0.35;
    const targetGazeX = Math.max(-1, Math.min(1, px * 1.15));
    const targetGazeY = Math.max(-1, Math.min(1, py * 1.05));

    const smooth = 1 - Math.exp(-8.5 * dt);
    const exprSmooth = 1 - Math.exp(-9.5 * dt);
    const cur = state.currentParams;
    const tgt = state.targetExprParams;

    for (const key of Object.keys(tgt)) {
      if (
        key === "ParamAngleX" ||
        key === "ParamAngleY" ||
        key === "ParamAngleZ" ||
        key === "ParamBodyAngleX" ||
        key === "ParamBodyAngleZ" ||
        key === "ParamEyeBallX" ||
        key === "ParamEyeBallY" ||
        key === "ParamBreath"
      ) {
        continue;
      }
      cur[key] += (tgt[key] - cur[key]) * exprSmooth;
    }

    cur.ParamAngleX += (targetAngleX - cur.ParamAngleX) * smooth;
    cur.ParamAngleY += (targetAngleY - cur.ParamAngleY) * smooth;
    cur.ParamAngleZ += (targetAngleZ - cur.ParamAngleZ) * smooth;
    cur.ParamBodyAngleX += (targetBodyX - cur.ParamBodyAngleX) * smooth;
    cur.ParamBodyAngleZ += (targetBodyZ - cur.ParamBodyAngleZ) * smooth;
    cur.ParamEyeBallX += (targetGazeX - cur.ParamEyeBallX) * smooth;
    cur.ParamEyeBallY += (targetGazeY - cur.ParamEyeBallY) * smooth;

    const frameInput = { ...cur };
    if (now < state.talkEndAt) {
      const talkAmp = (0.32 + 0.26 * Math.sin(t * 21) + 0.16 * Math.sin(t * 33)) * Math.min(1, (state.talkEndAt - now) / 350);
      frameInput.ParamMouthOpenY = Math.max(frameInput.ParamMouthOpenY, Math.max(0, talkAmp));
    }

    if (state.motion) {
      state.motion.apply(dt, frameInput);
    }

    const finalParams = state.physics.update(
      dt,
      frameInput,
      {
        enabled: true,
        hairStiffness: 1.0,
        hairDamping: 1.0,
        eyeJellyIntensity: 1.0,
        clothIntensity: 1.0,
        earBounce: 1.0,
        breathEnabled: true,
        breathSpeed: 1.0,
        breathAmp: 0.9,
        autoBlink: true,
        blinkInterval: 3.4,
        ledPulse: true,
      },
      true
    );

    state.renderer.render(finalParams, {
      zoom: state.zoom,
      panX: state.panX,
      panY: state.panY,
      showMeshWireframe: false,
    });
  }

  function startLoop() {
    if (state.rafId) return;
    state.lastFrameTs = 0;
    state.rafId = requestAnimationFrame(stepAnimation);
  }

  function stopLoop() {
    if (state.rafId) {
      cancelAnimationFrame(state.rafId);
      state.rafId = 0;
    }
  }

  window.addEventListener("DOMContentLoaded", async () => {
    const shell = document.getElementById("l2d-shell");

    const startDragWindow = () => {
      getCurrentWindow().startDragging().catch((err) => console.error(err));
    };

    document.querySelector(".l2d-drag-area")?.addEventListener("mousedown", (e) => {
      if (e.button === 0) {
        e.preventDefault();
        startDragWindow();
      }
    });

    let downX = 0;
    let downY = 0;
    let pointerDown = false;
    let dragged = false;

    shell?.addEventListener("pointerdown", (e) => {
      if (e.button !== 0 || e.target.closest(".l2d-topbar")) return;
      pointerDown = true;
      dragged = false;
      downX = e.clientX;
      downY = e.clientY;
    });

    shell?.addEventListener("pointermove", (e) => {
      const canvas = document.getElementById("l2d-canvas");
      const rect = (canvas || shell).getBoundingClientRect();
      if (rect.width > 0 && rect.height > 0) {
        state.pointerActive = true;
        state.lastInteractAt = performance.now();
        state.pointerNormX = Math.max(-1, Math.min(1, ((e.clientX - rect.left) / rect.width) * 2 - 1));
        state.pointerNormY = Math.max(-1, Math.min(1, 1 - ((e.clientY - rect.top) / rect.height) * 2));
      }
      if (pointerDown && !dragged && Math.hypot(e.clientX - downX, e.clientY - downY) > 6) {
        dragged = true;
        pointerDown = false;
        startDragWindow();
      }
    });

    shell?.addEventListener("pointerup", (e) => {
      if (pointerDown && !dragged && !e.target.closest(".l2d-topbar")) {
        handleCanvasClick(e.clientX, e.clientY);
      }
      pointerDown = false;
      dragged = false;
    });

    shell?.addEventListener("pointerleave", () => {
      state.pointerActive = false;
      pointerDown = false;
      state.pointerNormX = 0;
      state.pointerNormY = 0;
    });

    shell?.addEventListener(
      "wheel",
      (e) => {
        e.preventDefault();
        state.lastInteractAt = performance.now();
        const factor = e.deltaY < 0 ? 1.07 : 0.93;
        state.zoom = Math.max(0.8, Math.min(2.2, state.zoom * factor));
      },
      { passive: false }
    );

    document.getElementById("btn-l2d-motion")?.addEventListener("click", () => {
      const engine = getEngine();
      if (!engine || !engine.MOTION_PRESETS || !state.motion) return;
      state.motionIndex = (state.motionIndex + 1) % engine.MOTION_PRESETS.length;
      const preset = engine.MOTION_PRESETS[state.motionIndex];
      const played = state.motion.play(preset.id);
      state.lastInteractAt = performance.now();
      showSpeech(played ? `动作：${preset.nameZh}${preset.loop ? "（循环）" : ""}` : "已停止动作");
    });

    document.getElementById("btn-l2d-expr")?.addEventListener("click", () => {
      const engine = getEngine();
      if (!engine) return;
      state.exprIndex = (state.exprIndex + 1) % engine.EXPRESSION_PRESETS.length;
      const preset = engine.EXPRESSION_PRESETS[state.exprIndex];
      applyExpressionByIndex(state.exprIndex, 0);
      showSpeech(`表情：${preset.nameZh}`);
    });

    document.getElementById("btn-l2d-switch")?.addEventListener("click", async () => {
      await refreshCharacters();
      if (state.characters.length <= 1) return;
      const idx = state.characters.findIndex((c) => c.id === state.currentId);
      const next = state.characters[(idx + 1) % state.characters.length];
      invoke("open_live2d_window", {
        charId: next.id,
        charName: next.name,
      }).catch((err) => console.error(err));
    });

    const sizeBtn = document.getElementById("btn-l2d-size");
    sizeBtn?.addEventListener("click", () => {
      state.sizeIndex = (state.sizeIndex + 1) % SIZES.length;
      const preset = SIZES[state.sizeIndex];
      sizeBtn.textContent = preset.label;
      invoke("resize_live2d_window", {
        width: preset.width,
        height: preset.height,
      }).catch((err) => console.error(err));
    });

    document.getElementById("btn-l2d-dock")?.addEventListener("click", () => {
      invoke("close_live2d_window").catch((err) => console.error(err));
    });

    window.addEventListener("focus", () => {
      state.windowFocused = true;
    });
    window.addEventListener("blur", () => {
      state.windowFocused = false;
    });

    await listen("live2d-load", (event) => {
      const payload = event.payload || {};
      refreshMotionOverrides().catch(() => {});
      loadCharacter(payload.charId, payload.charName).catch((err) => console.error(err));
    });

    await listen("live2d-reload", async () => {
      if (!state.active) return;
      state.manifestCache.clear();
      await refreshMotionOverrides();
      await refreshCharacters();
      const ch = getCurrentCharacter();
      if (ch) {
        await loadCharacter(ch.id, ch.name);
        showSpeech("角色资源已热刷新");
      }
    });

    await listen("live2d-unload", () => {
      unloadCharacter();
    });

    try {
      const info = await invoke("get_live2d_state");
      if (info && info.detached && info.charId) {
        await refreshMotionOverrides();
        await loadCharacter(info.charId, "");
      }
    } catch {
      // ignore
    }
  });
})();
