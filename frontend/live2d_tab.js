(() => {
  const { invoke } = window.__TAURI__.core;
  const { listen } = window.__TAURI__.event;

  const DEFAULT_DIALOGUES = {
    head: ["摸头很舒服呢~", "发型不要弄乱啦！", "嘿嘿，被夸奖了吗？"],
    eyes: ["眨眨眼~", "在看哪里呢？", "专注盯着你哦！"],
    cheek: ["脸颊软软的吧？", "唔，有点害羞……", "别一直戳啦~"],
    mouth: ["要聊点什么吗？", "今天心情怎么样？", "嗯哼~"],
    body: ["随时为你待命！", "一起高效工作吧~", "点我干嘛呀？"],
  };

  const state = {
    characters: [],
    currentId: "",
    detached: false,
    mode: "cursor", // 'cursor' | 'demo'
    physicsEnabled: true,
    expressionId: "default",
    controlPanel: "expr", // 'expr' | 'motion'
    playingMotionId: null,
    zoom: 1.44,
    panX: 0,
    panY: -0.28,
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
    loadedCharId: "",
    loadSeq: 0,
    unloadTimer: null,
    manifestCache: new Map(),
    isDragging: false,
    dragMoved: false,
    dragStartX: 0,
    dragStartY: 0,
    dragOriginPanX: 0,
    dragOriginPanY: 0,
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

  function isLive2DTabVisible() {
    if (state.detached || state.characters.length === 0) return false;
    const pane = document.getElementById("tab-live2d");
    const expanded = document.body.classList.contains("is-expanded");
    return Boolean(expanded && pane && !pane.classList.contains("hidden"));
  }

  function showSpeech(text) {
    const bubble = document.getElementById("live2d-speech");
    if (!bubble || !text) return;
    bubble.textContent = text;
    bubble.classList.add("visible");
    if (state.speechTimer) clearTimeout(state.speechTimer);
    state.speechTimer = setTimeout(() => {
      bubble.classList.remove("visible");
      state.speechTimer = null;
    }, 2600);
  }

  function pickLine(zone) {
    const char = getCurrentCharacter();
    const bank =
      (char && char.dialogues && Array.isArray(char.dialogues[zone]) && char.dialogues[zone].length
        ? char.dialogues[zone]
        : null) ||
      DEFAULT_DIALOGUES[zone] ||
      DEFAULT_DIALOGUES.body;
    return bank[Math.floor(Math.random() * bank.length)];
  }

  function applyExpression(exprId, temporaryMs = 0) {
    const engine = getEngine();
    if (!engine) return;
    const preset = engine.EXPRESSION_PRESETS.find((e) => e.id === exprId) || engine.EXPRESSION_PRESETS[0];
    if (!temporaryMs) {
      state.expressionId = preset.id;
      document.querySelectorAll(".live2d-expr-btn[data-expr-id]").forEach((btn) => {
        btn.classList.toggle("active", btn.dataset.exprId === preset.id);
      });
    }
    state.targetExprParams = { ...engine.createDefaultParams(), ...preset.params };

    if (state.tempExprTimer) {
      clearTimeout(state.tempExprTimer);
      state.tempExprTimer = null;
    }
    if (temporaryMs > 0) {
      state.tempExprTimer = setTimeout(() => {
        state.tempExprTimer = null;
        applyExpression(state.expressionId, 0);
      }, temporaryMs);
    }
  }

  function resetCamera() {
    const char = getCurrentCharacter();
    state.zoom = typeof char?.defaultZoom === "number" ? char.defaultZoom : 1.44;
    state.panX = 0;
    state.panY = typeof char?.defaultPanY === "number" ? char.defaultPanY : -0.28;
    state.pointerNormX = 0;
    state.pointerNormY = 0;
    state.lastInteractAt = performance.now();
  }

  function renderCharacterBar() {
    const bar = document.getElementById("live2d-char-bar");
    if (!bar) return;
    bar.innerHTML = "";
    for (const ch of state.characters) {
      const wrap = document.createElement("div");
      wrap.className = "live2d-char-chip-wrap";

      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = `pet-chip live2d-char-chip${ch.id === state.currentId ? " active" : ""}`;
      btn.dataset.charId = ch.id;
      btn.textContent = ch.name;
      btn.title = `${ch.name}（${ch.partsCount || "?"} 层 · ${ch.id}）`;
      btn.addEventListener("click", () => {
        selectCharacter(ch.id).catch((err) => console.error(err));
      });
      wrap.appendChild(btn);

      const del = document.createElement("button");
      del.type = "button";
      del.className = "live2d-char-del";
      del.title = `移除角色「${ch.name}」`;
      del.textContent = "×";
      del.addEventListener("click", async (e) => {
        e.stopPropagation();
        try {
          await invoke("delete_live2d_model", { id: ch.id });
          state.manifestCache.delete(ch.id);
          if (state.currentId === ch.id) {
            state.currentId = "";
            if (state.detached) {
              await invoke("close_live2d_window");
            }
          }
          await refreshModels();
          syncVisibility();
          showSpeech(`已移除「${ch.name}」`);
        } catch (err) {
          console.error(err);
          showSpeech(`删除失败：${String(err)}`);
        }
      });
      wrap.appendChild(del);

      bar.appendChild(wrap);
    }
  }

  function renderExpressionBar() {
    const bar = document.getElementById("live2d-expr-bar");
    const engine = getEngine();
    if (!bar || !engine) return;
    bar.innerHTML = "";
    for (const preset of engine.EXPRESSION_PRESETS) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = `live2d-expr-btn${preset.id === state.expressionId ? " active" : ""}`;
      btn.dataset.exprId = preset.id;
      btn.innerHTML = `<span class="live2d-expr-dot" style="background:${preset.accent}"></span><span>${preset.nameZh}</span>`;
      btn.addEventListener("click", () => {
        state.lastInteractAt = performance.now();
        applyExpression(preset.id, 0);
      });
      bar.appendChild(btn);
    }
  }

  function renderMotionBar() {
    const bar = document.getElementById("live2d-motion-bar");
    const engine = getEngine();
    if (!bar || !engine || !engine.MOTION_PRESETS) return;
    bar.innerHTML = "";
    for (const preset of engine.MOTION_PRESETS) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = `live2d-expr-btn${preset.id === state.playingMotionId ? " active" : ""}`;
      btn.dataset.motionId = preset.id;
      btn.innerHTML = `<span class="live2d-expr-dot" style="background:${preset.accent}"></span><span>${preset.nameZh}</span>`;
      btn.addEventListener("click", () => {
        playMotion(preset.id);
      });
      bar.appendChild(btn);
    }
  }

  function syncMotionButtons() {
    document.querySelectorAll(".live2d-expr-btn[data-motion-id]").forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.motionId === state.playingMotionId);
    });
  }

  function playMotion(motionId) {
    if (!state.motion) return;
    const preset = state.motion.play(motionId);
    state.playingMotionId = preset ? preset.id : null;
    state.lastInteractAt = performance.now();
    syncMotionButtons();
  }

  function switchControlPanel(panel) {
    state.controlPanel = panel === "motion" ? "motion" : "expr";
    document.querySelectorAll(".live2d-panel-tab[data-l2d-panel]").forEach((btn) => {
      btn.classList.toggle("active", btn.dataset.l2dPanel === state.controlPanel);
    });
    document.getElementById("live2d-expr-bar")?.classList.toggle("hidden", state.controlPanel !== "expr");
    document.getElementById("live2d-motion-bar")?.classList.toggle("hidden", state.controlPanel !== "motion");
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

  async function refreshModels() {
    try {
      const items = await invoke("list_live2d_models");
      state.characters = Array.isArray(items)
        ? items.map((it) => ({
            id: it.id,
            name: it.name || it.id,
            partsCount: it.partsCount,
            dir: it.dir,
            defaultZoom: typeof it.defaultZoom === "number" ? it.defaultZoom : 1.44,
            defaultPanY: typeof it.defaultPanY === "number" ? it.defaultPanY : -0.28,
            dialogues: it.dialogues || null,
          }))
        : [];
    } catch (err) {
      console.warn("list_live2d_models failed:", err);
      state.characters = [];
    }

    if (!state.characters.some((c) => c.id === state.currentId)) {
      state.currentId = state.characters[0]?.id || "";
    }
    renderCharacterBar();
  }

  function clearPendingUnload() {
    if (state.unloadTimer) {
      clearTimeout(state.unloadTimer);
      state.unloadTimer = null;
    }
  }

  function replaceCanvasElement() {
    const oldCanvas = document.getElementById("live2d-canvas");
    if (!oldCanvas || !oldCanvas.parentNode) return;
    const fresh = document.createElement("canvas");
    fresh.id = "live2d-canvas";
    fresh.className = oldCanvas.className;
    oldCanvas.parentNode.replaceChild(fresh, oldCanvas);
  }

  function unloadInlineLive2DImmediate() {
    clearPendingUnload();
    stopLoop();
    state.loadSeq += 1;
    document.getElementById("live2d-stage")?.classList.remove("is-loading");
    if (state.renderer) {
      state.renderer.dispose();
      state.renderer = null;
      replaceCanvasElement();
    }
    state.physics = null;
    state.motion = null;
    state.playingMotionId = null;
    syncMotionButtons();
    state.manifest = null;
    state.loadedCharId = "";
    state.currentParams = null;
    state.targetExprParams = null;
    state.manifestCache.clear();
  }

  function scheduleInlineUnload() {
    if ((!state.renderer && !state.loadedCharId) || state.unloadTimer) return;
    state.unloadTimer = setTimeout(() => {
      state.unloadTimer = null;
      if (!isLive2DTabVisible()) {
        unloadInlineLive2DImmediate();
      }
    }, 2500);
  }

  function ensureRenderer() {
    const engine = getEngine();
    const canvas = document.getElementById("live2d-canvas");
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

  async function ensureLoaded(force = false) {
    clearPendingUnload();
    const stage = document.getElementById("live2d-stage");
    const char = getCurrentCharacter();
    if (!char || !isLive2DTabVisible()) return;
    const renderer = ensureRenderer();
    if (!renderer) return;
    if (!force && state.loadedCharId === char.id && state.manifest) return;

    const seq = ++state.loadSeq;
    stage?.classList.add("is-loading");
    try {
      let manifest = !force ? state.manifestCache.get(char.id) : null;
      if (!manifest) {
        manifest = await invoke("load_live2d_model", { id: char.id });
        state.manifestCache.set(char.id, manifest);
      }

      if (seq !== state.loadSeq) return;
      await renderer.loadRig(manifest, "");
      if (seq !== state.loadSeq) return;

      state.manifest = manifest;
      state.loadedCharId = char.id;
      state.physics?.reset();
      resetCamera();
      applyExpression(state.expressionId, 0);
      stage?.classList.remove("is-loading");
    } catch (err) {
      if (seq === state.loadSeq) {
        stage?.classList.remove("is-loading");
        console.error("Live2D load failed:", err);
        showSpeech(`角色加载失败：${String(err)}`);
      }
    }
  }

  async function selectCharacter(charId) {
    const target = state.characters.find((c) => c.id === charId);
    if (!target) return;
    state.currentId = charId;
    renderCharacterBar();
    renderStageStateUi();
    if (state.detached) {
      await invoke("open_live2d_window", {
        charId: target.id,
        charName: target.name,
      });
      return;
    }
    await ensureLoaded(false);
    showSpeech(`已切换为「${target.name}」`);
  }

  function renderStageStateUi() {
    const canvas = document.getElementById("live2d-canvas");
    const hud = document.querySelector("#tab-live2d .live2d-stage-hud");
    const hint = document.querySelector("#tab-live2d .live2d-stage-hint");
    const controlDock = document.getElementById("live2d-control-dock");
    const detachedCard = document.getElementById("live2d-detached-card");
    const emptyCard = document.getElementById("live2d-empty-card");
    const detachBtn = document.getElementById("btn-live2d-detach");
    const descEl = document.getElementById("live2d-detached-desc");
    const ch = getCurrentCharacter();
    const hasModels = state.characters.length > 0;

    if (detachBtn) {
      detachBtn.disabled = !hasModels && !state.detached;
    }

    if (state.detached) {
      unloadInlineLive2DImmediate();
      canvas?.classList.add("hidden");
      hud?.classList.add("hidden");
      hint?.classList.add("hidden");
      controlDock?.classList.add("hidden");
      emptyCard?.classList.add("hidden");
      detachedCard?.classList.remove("hidden");
      if (detachBtn) {
        detachBtn.textContent = "收回面板";
        detachBtn.title = "关闭独立桌面立绘并收回到当前页面";
      }
      if (descEl && ch) {
        descEl.textContent = `「${ch.name}」已作为纯净透明立绘独立悬浮在桌面，拖动角色即可调整位置。`;
      }
    } else if (!hasModels) {
      unloadInlineLive2DImmediate();
      canvas?.classList.add("hidden");
      hud?.classList.add("hidden");
      hint?.classList.add("hidden");
      controlDock?.classList.add("hidden");
      detachedCard?.classList.add("hidden");
      emptyCard?.classList.remove("hidden");
      if (detachBtn) {
        detachBtn.textContent = "脱离为桌宠";
      }
    } else {
      detachedCard?.classList.add("hidden");
      emptyCard?.classList.add("hidden");
      canvas?.classList.remove("hidden");
      hud?.classList.remove("hidden");
      hint?.classList.remove("hidden");
      controlDock?.classList.remove("hidden");
      if (detachBtn) {
        detachBtn.textContent = "脱离为桌宠";
        detachBtn.title = "一键脱离主面板，作为纯净透明桌面立绘悬浮";
      }
    }
  }

  async function toggleDetach() {
    const ch = getCurrentCharacter();
    if (state.detached) {
      await invoke("close_live2d_window");
    } else if (ch) {
      await invoke("open_live2d_window", {
        charId: ch.id,
        charName: ch.name,
      });
    }
  }

  function handleStageClick(clientX, clientY) {
    const canvas = document.getElementById("live2d-canvas");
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
    if (u >= 0.28 && u <= 0.72) {
      if (v >= 0.03 && v < eyeY - 0.03) zone = "head";
      else if (v >= eyeY - 0.03 && v < eyeY + 0.025 && Math.abs(u - 0.5) < 0.12) zone = "eyes";
      else if (v >= eyeY + 0.01 && v < headY + 0.015 && Math.abs(u - 0.5) >= 0.05 && Math.abs(u - 0.5) <= 0.15) zone = "cheek";
      else if (v >= mouthY - 0.02 && v <= mouthY + 0.03 && Math.abs(u - 0.5) < 0.06) zone = "mouth";
    }

    state.lastInteractAt = performance.now();
    state.talkEndAt = performance.now() + 1350;

    if (zone === "head") {
      applyExpression("happy", 2200);
      playMotion(Math.random() < 0.5 ? "tilt" : "nod");
      state.physics?.triggerBlink();
    } else if (zone === "eyes") {
      applyExpression("surprised", 1900);
      playMotion("cheer");
      state.physics?.triggerBlink();
    } else if (zone === "cheek") {
      applyExpression("shy", 2300);
      playMotion("shy");
    } else if (zone === "mouth") {
      applyExpression("amused", 2100);
      playMotion("shake");
    } else {
      applyExpression("smug", 1900);
      playMotion("wave");
    }

    showSpeech(pickLine(zone));
  }

  function stepAnimation(now) {
    state.rafId = 0;
    if (!isLive2DTabVisible()) return;

    state.rafId = requestAnimationFrame(stepAnimation);

    const idleMs = now - state.lastInteractAt;
    const motionPlaying = Boolean(state.motion && state.motion.isPlaying());
    const targetFps = !state.windowFocused ? 18 : motionPlaying || state.pointerActive || idleMs < 2400 ? 60 : 30;
    const minInterval = 1000 / targetFps;
    if (state.lastFrameTs && now - state.lastFrameTs < minInterval - 1) return;

    const dt = state.lastFrameTs ? Math.min(0.05, (now - state.lastFrameTs) / 1000) : 0.016;
    state.lastFrameTs = now;

    if (!state.renderer || !state.manifest || !state.currentParams || !state.targetExprParams) return;

    const t = now / 1000;
    let targetAngleX = 0;
    let targetAngleY = 0;
    let targetAngleZ = 0;
    let targetBodyX = 0;
    let targetBodyZ = 0;
    let targetGazeX = 0;
    let targetGazeY = 0;

    if (state.mode === "demo") {
      targetAngleX = Math.sin(t * 0.9) * 16 + Math.sin(t * 0.37) * 6;
      targetAngleY = Math.sin(t * 0.65 + 0.7) * 10;
      targetAngleZ = Math.sin(t * 0.55) * 8;
      targetBodyX = targetAngleX * 0.28;
      targetBodyZ = targetAngleZ * 0.32;
      targetGazeX = Math.sin(t * 1.15) * 0.65;
      targetGazeY = Math.sin(t * 0.75 + 0.4) * 0.45;
    } else {
      const px = state.pointerNormX;
      const py = state.pointerNormY;
      const idleWaveX = Math.sin(t * 0.72) * 2.4;
      const idleWaveY = Math.sin(t * 0.52 + 1.1) * 1.6;
      const idleWaveZ = Math.sin(t * 0.45) * 1.4;
      targetAngleX = px * 24 + idleWaveX;
      targetAngleY = py * 18 + idleWaveY;
      targetAngleZ = -px * 9 + idleWaveZ;
      targetBodyX = px * 6.5 + idleWaveX * 0.25;
      targetBodyZ = -px * 3.8 + idleWaveZ * 0.35;
      targetGazeX = Math.max(-1, Math.min(1, px * 1.15));
      targetGazeY = Math.max(-1, Math.min(1, py * 1.05));
    }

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
      const activeMotion = state.motion.apply(dt, frameInput);
      if (activeMotion !== state.playingMotionId) {
        state.playingMotionId = activeMotion;
        syncMotionButtons();
      }
    }

    const finalParams = state.physics.update(
      dt,
      frameInput,
      {
        enabled: state.physicsEnabled,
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

  function syncVisibility() {
    renderStageStateUi();
    if (isLive2DTabVisible()) {
      clearPendingUnload();
      ensureLoaded(false)
        .then(() => {
          if (isLive2DTabVisible()) startLoop();
        })
        .catch((err) => console.error(err));
    } else {
      stopLoop();
      if (!state.detached) {
        scheduleInlineUnload();
      }
    }
  }

  function openImportModal() {
    const modal = document.getElementById("live2d-import-modal");
    const statusEl = document.getElementById("live2d-import-status");
    const pathInput = document.getElementById("live2d-import-path");
    const nameInput = document.getElementById("live2d-import-name");
    if (statusEl) statusEl.textContent = "";
    if (pathInput) pathInput.value = "";
    if (nameInput) nameInput.value = "";
    modal?.classList.remove("hidden");
  }

  function closeImportModal() {
    document.getElementById("live2d-import-modal")?.classList.add("hidden");
  }

  function readFileAsDataUrl(file) {
    return new Promise((resolve, reject) => {
      const reader = new FileReader();
      reader.onload = () => resolve(String(reader.result || ""));
      reader.onerror = () => reject(new Error(`读取文件失败: ${file.name}`));
      reader.readAsDataURL(file);
    });
  }

  async function handleFolderFilesImport(fileList) {
    const files = Array.from(fileList || []);
    const statusEl = document.getElementById("live2d-import-status");
    const nameInput = document.getElementById("live2d-import-name");
    if (!files.length) return;

    const rigFile = files.find((f) => f.name.toLowerCase() === "rig.json");
    if (!rigFile) {
      if (statusEl) statusEl.textContent = "所选文件夹中未找到 rig.json";
      return;
    }

    const pngFiles = files.filter((f) => /\.(png|webp|jpg|jpeg)$/i.test(f.name) && f.name.toLowerCase() !== "master_front.png");
    if (!pngFiles.length) {
      if (statusEl) statusEl.textContent = "未找到任何拆件图片（parts/*.png）";
      return;
    }

    if (statusEl) statusEl.textContent = `正在导入 ${pngFiles.length} 个拆件图层...`;
    try {
      const rigJson = await rigFile.text();
      const partFiles = [];
      for (const pf of pngFiles) {
        const base64 = await readFileAsDataUrl(pf);
        partFiles.push({ fileName: pf.name, base64 });
      }
      const customName = (nameInput?.value || "").trim();
      const summary = await invoke("import_live2d_model_files", {
        name: customName,
        rigJson,
        partFiles,
      });
      await refreshModels();
      closeImportModal();
      await selectCharacter(summary.id);
      syncVisibility();
      showSpeech(`已导入新角色「${summary.name}」`);
    } catch (err) {
      console.error(err);
      if (statusEl) statusEl.textContent = `导入失败：${String(err)}`;
    }
  }

  async function handlePathImport() {
    const pathInput = document.getElementById("live2d-import-path");
    const nameInput = document.getElementById("live2d-import-name");
    const statusEl = document.getElementById("live2d-import-status");
    const dirPath = (pathInput?.value || "").trim();
    if (!dirPath) {
      if (statusEl) statusEl.textContent = "请输入包含 rig.json 的本地目录路径";
      return;
    }
    if (statusEl) statusEl.textContent = "正在校验并导入角色资源...";
    try {
      const displayName = (nameInput?.value || "").trim() || null;
      const summary = await invoke("import_live2d_model_from_dir", {
        dirPath,
        displayName,
      });
      await refreshModels();
      closeImportModal();
      await selectCharacter(summary.id);
      syncVisibility();
      showSpeech(`已导入新角色「${summary.name}」`);
    } catch (err) {
      console.error(err);
      if (statusEl) statusEl.textContent = `导入失败：${String(err)}`;
    }
  }

  function bindStageInteractions() {
    const stage = document.getElementById("live2d-stage");
    if (!stage) return;

    stage.addEventListener("pointermove", (e) => {
      const rect = stage.getBoundingClientRect();
      if (rect.width <= 0 || rect.height <= 0) return;
      state.pointerActive = true;
      state.lastInteractAt = performance.now();

      if (state.isDragging) {
        const dx = e.clientX - state.dragStartX;
        const dy = e.clientY - state.dragStartY;
        if (Math.hypot(dx, dy) > 4) state.dragMoved = true;
        state.panX = Math.max(-1.2, Math.min(1.2, state.dragOriginPanX + (dx / rect.width) * 2));
        state.panY = Math.max(-1.4, Math.min(1.2, state.dragOriginPanY - (dy / rect.height) * 2));
        return;
      }

      const nx = ((e.clientX - rect.left) / rect.width) * 2 - 1;
      const ny = 1 - ((e.clientY - rect.top) / rect.height) * 2;
      state.pointerNormX = Math.max(-1, Math.min(1, nx));
      state.pointerNormY = Math.max(-1, Math.min(1, ny));
    });

    stage.addEventListener("pointerleave", () => {
      state.pointerActive = false;
      state.isDragging = false;
      state.pointerNormX = 0;
      state.pointerNormY = 0;
    });

    stage.addEventListener("pointerdown", (e) => {
      if (e.button !== 0 || e.target.closest(".live2d-stage-hud") || e.target.closest(".pet-detached-card")) return;
      state.isDragging = true;
      state.dragMoved = false;
      state.dragStartX = e.clientX;
      state.dragStartY = e.clientY;
      state.dragOriginPanX = state.panX;
      state.dragOriginPanY = state.panY;
      state.lastInteractAt = performance.now();
    });

    window.addEventListener("pointerup", (e) => {
      if (!state.isDragging) return;
      const wasMoved = state.dragMoved;
      state.isDragging = false;
      if (!wasMoved && e.target && e.target.id === "live2d-canvas") {
        handleStageClick(e.clientX, e.clientY);
      }
    });

    stage.addEventListener(
      "wheel",
      (e) => {
        if (!isLive2DTabVisible()) return;
        e.preventDefault();
        state.lastInteractAt = performance.now();
        const factor = e.deltaY < 0 ? 1.09 : 0.92;
        state.zoom = Math.max(0.75, Math.min(2.6, state.zoom * factor));
      },
      { passive: false }
    );

    stage.addEventListener("dblclick", (e) => {
      if (e.target.closest(".live2d-stage-hud") || e.target.closest(".pet-detached-card")) return;
      resetCamera();
      applyExpression("default", 0);
      showSpeech("视角已复位");
    });
  }

  function bindToolbarControls() {
    const modeBtn = document.getElementById("btn-live2d-mode");
    const physicsBtn = document.getElementById("btn-live2d-physics");
    const resetBtn = document.getElementById("btn-live2d-reset");
    const importBtn = document.getElementById("btn-live2d-import");
    const refreshBtn = document.getElementById("btn-live2d-refresh");

    modeBtn?.addEventListener("click", () => {
      state.mode = state.mode === "cursor" ? "demo" : "cursor";
      modeBtn.textContent = state.mode === "cursor" ? "跟随" : "演示";
      modeBtn.classList.toggle("active", state.mode === "demo");
      state.lastInteractAt = performance.now();
    });

    physicsBtn?.addEventListener("click", () => {
      state.physicsEnabled = !state.physicsEnabled;
      physicsBtn.classList.toggle("active", state.physicsEnabled);
      if (!state.physicsEnabled) state.physics?.reset();
      state.lastInteractAt = performance.now();
    });

    document.querySelectorAll(".live2d-panel-tab[data-l2d-panel]").forEach((btn) => {
      btn.addEventListener("click", () => {
        switchControlPanel(btn.dataset.l2dPanel);
      });
    });

    resetBtn?.addEventListener("click", () => {
      state.motion?.stop();
      state.playingMotionId = null;
      syncMotionButtons();
      resetCamera();
      applyExpression("default", 0);
      showSpeech("已重置视角与表情");
    });

    importBtn?.addEventListener("click", openImportModal);
    document.getElementById("btn-live2d-empty-import")?.addEventListener("click", openImportModal);
    document.getElementById("btn-live2d-empty-dir")?.addEventListener("click", () => {
      invoke("open_live2d_models_dir").catch((err) => console.error(err));
    });

    document.getElementById("btn-live2d-detach")?.addEventListener("click", () => {
      toggleDetach().catch((err) => console.error(err));
    });

    document.getElementById("btn-live2d-reattach")?.addEventListener("click", () => {
      invoke("close_live2d_window").catch((err) => console.error(err));
    });

    document.getElementById("btn-live2d-focus")?.addEventListener("click", () => {
      const ch = getCurrentCharacter();
      if (!ch) return;
      invoke("open_live2d_window", {
        charId: ch.id,
        charName: ch.name,
      }).catch((err) => console.error(err));
    });

    refreshBtn?.addEventListener("click", async () => {
      await refreshModels();
      await refreshMotionOverrides();
      state.manifestCache.clear();
      if (state.detached) {
        invoke("reload_live2d_window").catch(() => {});
      } else {
        renderStageStateUi();
        if (isLive2DTabVisible()) {
          await ensureLoaded(true);
          startLoop();
        }
      }
      showSpeech("外部角色与动作配置已热刷新");
    });

    document.getElementById("live2d-import-close")?.addEventListener("click", closeImportModal);
    document.getElementById("live2d-import-cancel")?.addEventListener("click", closeImportModal);
    document.getElementById("live2d-import-confirm")?.addEventListener("click", () => {
      handlePathImport().catch((err) => console.error(err));
    });
    document.getElementById("live2d-import-folder-btn")?.addEventListener("click", () => {
      const inp = document.getElementById("live2d-folder-input");
      if (inp) {
        inp.value = "";
        inp.click();
      }
    });
    document.getElementById("live2d-folder-input")?.addEventListener("change", (e) => {
      handleFolderFilesImport(e.target.files).catch((err) => console.error(err));
    });
    document.getElementById("live2d-open-dir-btn")?.addEventListener("click", async () => {
      try {
        const dir = await invoke("open_live2d_models_dir");
        const statusEl = document.getElementById("live2d-import-status");
        if (statusEl) statusEl.textContent = `已打开目录：${dir}`;
      } catch (err) {
        console.error(err);
      }
    });
  }

  async function init() {
    renderExpressionBar();
    renderMotionBar();
    switchControlPanel("expr");
    bindStageInteractions();
    bindToolbarControls();

    window.addEventListener("focus", () => {
      state.windowFocused = true;
    });
    window.addEventListener("blur", () => {
      state.windowFocused = false;
    });

    await refreshModels();
    await refreshMotionOverrides();

    await listen("live2d-state-changed", (event) => {
      const payload = event.payload || {};
      state.detached = Boolean(payload.detached);
      if (payload.charId && state.characters.some((c) => c.id === payload.charId)) {
        state.currentId = payload.charId;
      }
      renderCharacterBar();
      syncVisibility();
    });

    try {
      const info = await invoke("get_live2d_state");
      if (info) {
        state.detached = Boolean(info.detached);
        if (info.charId && state.characters.some((c) => c.id === info.charId)) {
          state.currentId = info.charId;
        }
      }
    } catch {
      // ignore
    }

    renderCharacterBar();
    syncVisibility();
  }

  window.DockLive2DTab = {
    sync: syncVisibility,
    selectCharacter,
    refreshModels,
  };

  window.addEventListener("DOMContentLoaded", () => {
    init().catch((err) => console.error(err));
  });
})();
