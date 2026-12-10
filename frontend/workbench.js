(function () {
  const { invoke } = window.__TAURI__.core;

  const wbState = {
    clipSubTab: "history", // "history" | "snippets" | "images"
    clipFilter: "",
    history: [],
    clipImages: [],
    editingSnippetId: null,
    actionFilter: "all",
    actionFilterText: "",
    actionStatuses: {},
    editingActionId: null,
    editingSubActions: [],
    activeTool: "json",
    notesSubTab: "todo", // "todo" | "pad"
    noteSaveTimer: null,
    mediaTimer: null,
    timeTickTimer: null,
  };

  function helpers() {
    return window.DockHelpers;
  }

  function syncIndicators() {
    if (!window.DockMotion) return;
    window.DockMotion.syncSlidingIndicator(
      document.querySelector("#tab-clipboard .subtab-group"),
      ".subtab-btn.active",
      "subtab-indicator",
      "x"
    );
    window.DockMotion.syncSlidingIndicator(
      document.getElementById("action-filter-group"),
      ".subtab-btn.active",
      "subtab-indicator",
      "x"
    );
    window.DockMotion.syncSlidingIndicator(
      document.querySelector("#tab-tools .subtab-group.full"),
      ".subtab-btn.active",
      "subtab-indicator",
      "x"
    );
    window.DockMotion.syncSlidingIndicator(
      document.getElementById("notes-subtab-group"),
      ".subtab-btn.active",
      "subtab-indicator",
      "x"
    );
  }

  function flashCardCopied(card) {
    if (!card) return;
    card.classList.remove("copied-flash");
    void card.offsetWidth;
    card.classList.add("copied-flash");
    clearTimeout(card._flashTimer);
    card._flashTimer = setTimeout(() => card.classList.remove("copied-flash"), 900);
  }

  function formatTs(sec) {
    if (!sec) return "";
    const d = new Date(sec * 1000);
    const hh = String(d.getHours()).padStart(2, "0");
    const mm = String(d.getMinutes()).padStart(2, "0");
    const ss = String(d.getSeconds()).padStart(2, "0");
    return `${hh}:${mm}:${ss}`;
  }

  function renderClipboardList() {
    const { state, showToast } = helpers();
    const list = document.getElementById("clip-list");
    const q = wbState.clipFilter.trim().toLowerCase();
    const imgBadge = document.getElementById("clip-img-badge");
    if (imgBadge) {
      imgBadge.textContent = String(wbState.clipImages.length);
      imgBadge.classList.toggle("hidden", wbState.clipImages.length === 0);
    }
    list.classList.toggle("clip-image-grid", wbState.clipSubTab === "images");

    // 内容未变则复用 DOM，避免轮询打断水波/悬浮/滚动
    const clipSig = [
      wbState.clipSubTab,
      q,
      wbState.history
        .map((h) => `${h.id}:${h.timestamp || ""}:${h.content.length}:${h.content.slice(0, 24)}`)
        .join("~"),
      wbState.clipImages
        .map((i) => `${i.id}:${i.width}x${i.height}:${(i.thumb_data_url || "").length}`)
        .join("~"),
      (state.config.snippets || [])
        .map((s) => `${s.id}:${s.title}:${s.content.length}:${s.tag || ""}:${s.content.slice(0, 16)}`)
        .join("~"),
    ].join("\u0005");
    if (list.dataset.clipSig === clipSig && list.firstElementChild) return;
    list.dataset.clipSig = clipSig;

    list.innerHTML = "";

    if (wbState.clipSubTab === "images") {
      if (wbState.clipImages.length === 0) {
        const empty = document.createElement("div");
        empty.className = "empty-state";
        empty.textContent = "暂无图片/截图记录（使用 Win+Shift+S 或复制图片后会自动收纳）";
        list.appendChild(empty);
        return;
      }
      wbState.clipImages.forEach((imgItem, idx) => {
        const card = document.createElement("div");
        card.className = "clip-img-card";
        card.style.setProperty("--stagger", String(Math.min(idx, 10)));
        card.title = `${imgItem.width}×${imgItem.height} · 点击复制到剪贴板`;

        const img = document.createElement("img");
        img.className = "clip-img-thumb";
        img.src = imgItem.thumb_data_url;
        img.alt = "";
        img.draggable = false;

        const foot = document.createElement("div");
        foot.className = "clip-img-foot";
        const meta = document.createElement("span");
        meta.textContent = `${imgItem.width}×${imgItem.height}`;

        const actions = document.createElement("div");
        actions.className = "clip-img-actions";

        const qrBtn = document.createElement("button");
        qrBtn.className = "mini-btn clip-img-qr-btn";
        qrBtn.title = "识别图中二维码";
        qrBtn.textContent = "扫码";
        qrBtn.addEventListener("click", async (e) => {
          e.stopPropagation();
          try {
            const res = await invoke("scan_qr_from_clipboard_image", { id: imgItem.id });
            const { state: st } = helpers();
            st.config = await invoke("set_active_tab", { tab: "tools" });
            if (window.DockHelpers && window.DockHelpers.applyShellClasses) {
              window.DockHelpers.applyShellClasses();
            }
            if (typeof wbState.switchToolFn === "function") {
              wbState.switchToolFn("qr");
            }
            if (typeof wbState.renderQrResultFn === "function") {
              wbState.renderQrResultFn(res);
            }
            showToast(
              res.items && res.items.length
                ? `识别到 ${res.items.length} 个二维码`
                : "未在该截图中识别到二维码"
            );
          } catch (err) {
            showToast(String(err));
          }
        });

        const delBtn = document.createElement("button");
        delBtn.className = "mini-btn danger";
        delBtn.title = "移除图片";
        delBtn.textContent = "✕";
        delBtn.addEventListener("click", async (e) => {
          e.stopPropagation();
          wbState.clipImages = await invoke("remove_clipboard_image", { id: imgItem.id });
          renderClipboardList();
        });

        actions.append(qrBtn, delBtn);
        foot.append(meta, actions);
        card.append(img, foot);
        card.addEventListener("click", async (e) => {
          if (window.DockMotion) window.DockMotion.spawnRipple(card, e);
          try {
            await invoke("copy_clipboard_image", { id: imgItem.id });
            flashCardCopied(card);
            showToast("已复制图片到剪贴板");
          } catch (err) {
            showToast(String(err));
          }
        });
        list.appendChild(card);
      });
      return;
    }

    if (wbState.clipSubTab === "history") {
      const filtered = wbState.history.filter(
        (item) => !q || item.content.toLowerCase().includes(q)
      );
      if (filtered.length === 0) {
        const empty = document.createElement("div");
        empty.className = "empty-state";
        empty.textContent = q
          ? "没有匹配的剪贴板记录"
          : "暂无剪贴板历史（复制任意文本后会自动记录）";
        list.appendChild(empty);
        return;
      }

      filtered.forEach((item, idx) => {
        const card = document.createElement("div");
        card.className = "wb-card";
        card.style.setProperty("--stagger", String(Math.min(idx, 10)));
        card.title = "点击复制到剪贴板";

        const body = document.createElement("div");
        body.className = "wb-card-body";
        const preview = document.createElement("div");
        preview.className = "wb-card-preview";
        preview.textContent = item.content;
        const sub = document.createElement("div");
        sub.className = "wb-card-sub";
        sub.textContent = `${formatTs(item.timestamp)} · ${item.content.length} 字符`;
        body.append(preview, sub);

        const actions = document.createElement("div");
        actions.className = "wb-card-actions";

        const pinBtn = document.createElement("button");
        pinBtn.className = "mini-btn";
        pinBtn.title = "存为常用片段";
        pinBtn.textContent = "☆";
        pinBtn.addEventListener("click", (e) => {
          e.stopPropagation();
          openSnippetModal(null, item.content.slice(0, 28).replace(/\s+/g, " "), item.content, "");
        });

        const delBtn = document.createElement("button");
        delBtn.className = "mini-btn danger";
        delBtn.title = "删除";
        delBtn.textContent = "✕";
        delBtn.addEventListener("click", async (e) => {
          e.stopPropagation();
          wbState.history = await invoke("remove_clipboard_item", { id: item.id });
          renderClipboardList();
        });

        actions.append(pinBtn, delBtn);
        card.append(body, actions);
        card.addEventListener("click", async (e) => {
          if (window.DockMotion) window.DockMotion.spawnRipple(card, e);
          await invoke("copy_to_clipboard", { text: item.content });
          flashCardCopied(card);
          showToast("已复制到剪贴板");
        });
        list.appendChild(card);
      });
      return;
    }

    const snippets = (state.config.snippets || []).filter(
      (s) =>
        !q ||
        s.title.toLowerCase().includes(q) ||
        s.content.toLowerCase().includes(q) ||
        (s.tag || "").toLowerCase().includes(q)
    );
    if (snippets.length === 0) {
      const empty = document.createElement("div");
      empty.className = "empty-state";
      empty.textContent = q
        ? "没有匹配的常用片段"
        : "暂无常用片段，点击右上角“＋ 片段”添加 SQL/Git/常用文本";
      list.appendChild(empty);
      return;
    }

    snippets.forEach((sn, idx) => {
      const card = document.createElement("div");
      card.className = "wb-card";
      card.style.setProperty("--stagger", String(Math.min(idx, 10)));
      card.title = sn.content;

      const body = document.createElement("div");
      body.className = "wb-card-body";
      const head = document.createElement("div");
      head.className = "wb-card-head";
      const title = document.createElement("div");
      title.className = "wb-card-title";
      title.textContent = sn.title;
      head.appendChild(title);
      if (sn.tag) {
        const tag = document.createElement("span");
        tag.className = "wb-tag";
        tag.textContent = sn.tag;
        head.appendChild(tag);
      }
      const preview = document.createElement("div");
      preview.className = "wb-card-preview";
      preview.textContent = sn.content;
      body.append(head, preview);

      const actions = document.createElement("div");
      actions.className = "wb-card-actions";
      const editBtn = document.createElement("button");
      editBtn.className = "mini-btn";
      editBtn.title = "编辑";
      editBtn.textContent = "✎";
      editBtn.addEventListener("click", (e) => {
        e.stopPropagation();
        openSnippetModal(sn.id, sn.title, sn.content, sn.tag || "");
      });

      const delBtn = document.createElement("button");
      delBtn.className = "mini-btn danger";
      delBtn.title = "删除";
      delBtn.textContent = "✕";
      delBtn.addEventListener("click", async (e) => {
        e.stopPropagation();
        state.config.snippets = await invoke("remove_snippet", { id: sn.id });
        renderClipboardList();
        showToast(`已删除片段 ${sn.title}`);
      });

      actions.append(editBtn, delBtn);
      card.append(body, actions);
      card.addEventListener("click", async (e) => {
        if (window.DockMotion) window.DockMotion.spawnRipple(card, e);
        await invoke("copy_to_clipboard", { text: sn.content });
        flashCardCopied(card);
        showToast(`已复制 ${sn.title}`);
      });
      list.appendChild(card);
    });
  }

  function openSnippetModal(id, title, content, tag) {
    wbState.editingSnippetId = id;
    document.getElementById("snippet-modal-title").textContent = id
      ? "编辑常用片段"
      : "新建常用片段";
    document.getElementById("snippet-title").value = title || "";
    document.getElementById("snippet-tag").value = tag || "";
    document.getElementById("snippet-content").value = content || "";
    document.getElementById("snippet-modal").classList.remove("hidden");
    document.getElementById("snippet-title").focus();
  }

  function closeSnippetModal() {
    wbState.editingSnippetId = null;
    document.getElementById("snippet-modal").classList.add("hidden");
  }

  async function refreshActionStatuses() {
    const { state } = helpers();
    const hasProbe = (state.config.quick_actions || []).some(
      (a) => a.status_url && a.status_url.trim() !== ""
    );
    if (!hasProbe) return;
    const list = document.getElementById("actions-list");
    if (list) list.classList.add("is-probing");
    try {
      const map = await invoke("check_quick_actions_status");
      wbState.actionStatuses = map || {};
      renderQuickActions();
    } catch {
      // ignore probe errors
    } finally {
      if (list) list.classList.remove("is-probing");
    }
  }

  async function executeQuickAction(act, sub) {
    const { showToast } = helpers();
    const isToggle = sub && sub.kind === "toggle";
    const isRunning = Boolean(wbState.actionStatuses[act.id]);
    const kind = isToggle ? "cmd" : sub ? sub.kind : act.kind;
    const subLabel = isToggle
      ? isRunning
        ? sub.stop_label || "停止"
        : sub.start_label || "启动"
      : sub
      ? sub.label
      : "";
    const label = sub ? `${act.name} · ${subLabel}` : act.name;
    try {
      if (kind === "cmd") {
        showToast(`正在执行 ${label}...`);
      }
      const out = await invoke("run_quick_action", {
        id: act.id,
        subId: sub ? sub.id : null,
      });
      if (kind === "cmd") {
        document.getElementById("cmd-output-title").textContent = `${label} 输出`;
        document.getElementById("cmd-output-pre").textContent = out || "(无输出)";
        document.getElementById("cmd-output-box").classList.remove("hidden");
        showToast(`执行完成：${label}`);
      } else {
        showToast(`已打开 ${label}`);
      }
    } catch (err) {
      if (kind === "cmd") {
        document.getElementById("cmd-output-title").textContent = `${label}（执行失败）`;
        document.getElementById("cmd-output-pre").textContent = String(err);
        document.getElementById("cmd-output-box").classList.remove("hidden");
      }
      showToast(String(err));
    } finally {
      if (act.status_url) {
        await refreshActionStatuses();
      }
    }
  }

  function renderQuickActions() {
    const { state, showToast } = helpers();
    const list = document.getElementById("actions-list");
    const q = wbState.actionFilterText.trim().toLowerCase();
    const kindFilter = wbState.actionFilter;

    const actionsSig = [
      kindFilter,
      q,
      JSON.stringify(state.config.quick_actions || []),
      JSON.stringify(wbState.actionStatuses || {}),
    ].join("\u0005");
    if (list.dataset.actionsSig === actionsSig && list.firstElementChild) return;
    list.dataset.actionsSig = actionsSig;

    list.innerHTML = "";

    const items = (state.config.quick_actions || []).filter((a) => {
      const subActions = Array.isArray(a.actions) ? a.actions : [];
      if (kindFilter === "tool") {
        if (a.kind !== "tool" && subActions.length === 0) return false;
      } else if (kindFilter !== "all") {
        const selfMatch = a.kind === kindFilter;
        const subMatch = subActions.some((s) => s.kind === kindFilter);
        if (!selfMatch && !subMatch) return false;
      }
      if (!q) return true;
      return (
        a.name.toLowerCase().includes(q) ||
        (a.target || "").toLowerCase().includes(q) ||
        (a.note || "").toLowerCase().includes(q) ||
        subActions.some(
          (s) =>
            s.label.toLowerCase().includes(q) ||
            (s.target || "").toLowerCase().includes(q)
        )
      );
    });

    if (items.length === 0) {
      const empty = document.createElement("div");
      empty.className = "empty-state";
      empty.textContent = q
        ? "没有匹配的快捷入口"
        : "暂无快捷入口，点击右上角“＋ 新建”添加常用网页、目录或脚本";
      list.appendChild(empty);
      return;
    }

    const kindBadgeMap = {
      url: "网页",
      folder: "目录",
      cmd: "脚本",
      tool: "工具",
    };

    items.forEach((act, idx) => {
      const subActions = Array.isArray(act.actions) ? act.actions : [];

      const createRowActions = () => {
        const actions = document.createElement("div");
        actions.className = "wb-card-actions";
        const addSubBtn = document.createElement("button");
        addSubBtn.className = "mini-btn";
        addSubBtn.title = "为此卡片新增子按钮";
        addSubBtn.textContent = "＋";
        addSubBtn.addEventListener("click", (e) => {
          e.stopPropagation();
          openActionModal(act, true);
        });

        const editBtn = document.createElement("button");
        editBtn.className = "mini-btn";
        editBtn.title = "编辑";
        editBtn.textContent = "✎";
        editBtn.addEventListener("click", (e) => {
          e.stopPropagation();
          openActionModal(act, false);
        });

        const delBtn = document.createElement("button");
        delBtn.className = "mini-btn danger";
        delBtn.title = "删除";
        delBtn.textContent = "✕";
        delBtn.addEventListener("click", async (e) => {
          e.stopPropagation();
          state.config.quick_actions = await invoke("remove_quick_action", { id: act.id });
          renderQuickActions();
          showToast(`已删除 ${act.name}`);
        });

        actions.append(addSubBtn, editBtn, delBtn);
        return actions;
      };

      if (subActions.length > 0) {
        const card = document.createElement("div");
        card.className = "wb-card tool-card";
        card.style.setProperty("--stagger", String(Math.min(idx, 10)));

        const top = document.createElement("div");
        top.className = "tool-card-top";

        const info = document.createElement("div");
        info.className = "tool-card-info";
        if (act.status_url) {
          const dot = document.createElement("span");
          const running = Boolean(wbState.actionStatuses[act.id]);
          dot.className = "status-dot" + (running ? " running" : "");
          dot.title = running ? "运行中" : "未运行";
          info.appendChild(dot);
        }
        const tag = document.createElement("span");
        tag.className = "wb-tag";
        tag.textContent = kindBadgeMap[act.kind] || "工具";
        const title = document.createElement("div");
        title.className = "wb-card-title";
        title.textContent = act.name;
        info.append(tag, title);
        if (act.note) {
          const noteEl = document.createElement("span");
          noteEl.className = "tool-card-note";
          noteEl.textContent = act.note;
          info.appendChild(noteEl);
        }

        top.append(info, createRowActions());

        const strip = document.createElement("div");
        strip.className = "tool-btn-strip";
        for (const sub of subActions) {
          const btn = document.createElement("button");
          if (sub.kind === "toggle") {
            const running = Boolean(wbState.actionStatuses[act.id]);
            btn.className = "tool-act-btn " + (running ? "danger" : "primary");
            btn.textContent = running
              ? sub.stop_label || "■ 停止"
              : sub.start_label || "▶ 启动";
            btn.title = running ? sub.stop_target || sub.target : sub.target;
          } else {
            btn.className = "tool-act-btn" + (sub.tone ? ` ${sub.tone}` : "");
            btn.textContent = sub.label;
            btn.title = sub.target;
          }
          btn.addEventListener("click", async (e) => {
            e.stopPropagation();
            if (window.DockMotion) window.DockMotion.spawnRipple(btn, e);
            btn.classList.add("busy");
            try {
              await executeQuickAction(act, sub);
            } finally {
              btn.classList.remove("busy");
            }
          });
          strip.appendChild(btn);
        }

        card.append(top, strip);
        list.appendChild(card);
        return;
      }

      const card = document.createElement("div");
      card.className = "wb-card";
      card.style.setProperty("--stagger", String(Math.min(idx, 10)));
      card.title = act.target;

      const body = document.createElement("div");
      body.className = "wb-card-body";
      const head = document.createElement("div");
      head.className = "wb-card-head";
      const tag = document.createElement("span");
      tag.className = "wb-tag";
      tag.textContent = kindBadgeMap[act.kind] || "网页";
      const title = document.createElement("div");
      title.className = "wb-card-title";
      title.textContent = act.name;
      head.append(tag, title);

      const sub = document.createElement("div");
      sub.className = "wb-card-sub";
      sub.textContent = act.note ? `${act.note} · ${act.target}` : act.target;
      body.append(head, sub);

      card.append(body, createRowActions());
      card.addEventListener("click", (e) => {
        if (window.DockMotion) window.DockMotion.spawnRipple(card, e);
        executeQuickAction(act, null);
      });

      list.appendChild(card);
    });
  }

  function updateActionTargetLabel() {
    const kind = document.getElementById("action-kind").value;
    document.getElementById("action-target-label").textContent =
      kind === "tool" ? "默认目标（工具集可留空）" : "目标地址 / 命令";
  }

  function createEmptySubAction() {
    const last = wbState.editingSubActions[wbState.editingSubActions.length - 1];
    const kind = last && last.kind && last.kind !== "toggle" ? last.kind : "folder";
    const tone = last && typeof last.tone === "string" ? last.tone : "primary";
    return {
      id: `sub_${Date.now().toString(36)}_${Math.random().toString(36).slice(2, 6)}`,
      label: "",
      kind,
      target: "",
      stop_target: "",
      start_label: "",
      stop_label: "",
      tone,
    };
  }

  function renderSubActionsEditor(focusLast = false) {
    const list = document.getElementById("action-sub-list");
    list.innerHTML = "";
    if (wbState.editingSubActions.length === 0) {
      const hint = document.createElement("div");
      hint.className = "sub-act-empty";
      hint.textContent = "暂无子按钮，点击右上角「＋ 添加子按钮」即可为该卡片添加多个快捷按钮";
      list.appendChild(hint);
      return;
    }

    let lastLabelInput = null;
    wbState.editingSubActions.forEach((sub, idx) => {
      const item = document.createElement("div");
      item.className = "sub-act-item";

      const top = document.createElement("div");
      top.className = "sub-act-row-top";

      const labelInput = document.createElement("input");
      labelInput.type = "text";
      labelInput.className = "sub-act-label";
      labelInput.placeholder = "按钮名称，如 ▶ 绝区零";
      labelInput.value = sub.label || "";
      labelInput.addEventListener("input", (e) => {
        sub.label = e.target.value;
      });
      lastLabelInput = labelInput;

      const kindSel = document.createElement("select");
      kindSel.className = "sub-act-select";
      const kindOptions = [
        ["folder", "程序/目录"],
        ["url", "网页"],
        ["cmd", "脚本"],
      ];
      if (sub.kind === "toggle") {
        kindOptions.push(["toggle", "启停切换"]);
      }
      for (const [val, txt] of kindOptions) {
        const opt = document.createElement("option");
        opt.value = val;
        opt.textContent = txt;
        kindSel.appendChild(opt);
      }
      kindSel.value = sub.kind || "folder";
      kindSel.addEventListener("change", (e) => {
        sub.kind = e.target.value;
      });

      const toneSel = document.createElement("select");
      toneSel.className = "sub-act-select tone";
      for (const [val, txt] of [
        ["", "默认"],
        ["primary", "绿"],
        ["danger", "红"],
      ]) {
        const opt = document.createElement("option");
        opt.value = val;
        opt.textContent = txt;
        toneSel.appendChild(opt);
      }
      toneSel.value = sub.tone || "";
      toneSel.addEventListener("change", (e) => {
        sub.tone = e.target.value;
      });

      const delBtn = document.createElement("button");
      delBtn.type = "button";
      delBtn.className = "mini-btn danger";
      delBtn.title = "删除该子按钮";
      delBtn.textContent = "✕";
      delBtn.addEventListener("click", () => {
        wbState.editingSubActions.splice(idx, 1);
        renderSubActionsEditor(false);
      });

      top.append(labelInput, kindSel, toneSel, delBtn);

      const targetInput = document.createElement("input");
      targetInput.type = "text";
      targetInput.className = "sub-act-target";
      targetInput.placeholder = "程序路径 / 目录 / 网址 / 命令";
      targetInput.value = sub.target || "";
      targetInput.addEventListener("input", (e) => {
        sub.target = e.target.value;
      });

      item.append(top, targetInput);
      list.appendChild(item);
    });

    if (focusLast && lastLabelInput) {
      lastLabelInput.focus();
      list.scrollTop = list.scrollHeight;
    }
  }

  function openActionModal(act, appendNewSub = false) {
    wbState.editingActionId = act ? act.id : null;
    wbState.editingSubActions =
      act && Array.isArray(act.actions) ? act.actions.map((s) => ({ ...s })) : [];
    if (appendNewSub) {
      wbState.editingSubActions.push(createEmptySubAction());
    }
    document.getElementById("action-modal-title").textContent = act
      ? "编辑快捷入口"
      : "新建快捷入口";
    document.getElementById("action-name").value = act ? act.name : "";
    document.getElementById("action-kind").value = act
      ? act.kind
      : appendNewSub
      ? "tool"
      : "url";
    document.getElementById("action-target").value = act ? act.target : "";
    document.getElementById("action-note").value = act ? act.note || "" : "";
    updateActionTargetLabel();
    document.getElementById("action-modal").classList.remove("hidden");
    renderSubActionsEditor(appendNewSub);
    if (!appendNewSub) {
      document.getElementById("action-name").focus();
    }
  }

  function closeActionModal() {
    wbState.editingActionId = null;
    wbState.editingSubActions = [];
    document.getElementById("action-modal").classList.add("hidden");
  }

  function formatDateLocal(d) {
    const pad = (n) => String(n).padStart(2, "0");
    return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())} ${pad(
      d.getHours()
    )}:${pad(d.getMinutes())}:${pad(d.getSeconds())}`;
  }

  function updateNowClock() {
    const now = new Date();
    const s = Math.floor(now.getTime() / 1000);
    const ms = now.getTime();
    document.getElementById("btn-copy-now-s").textContent = String(s);
    document.getElementById("btn-copy-now-ms").textContent = String(ms);
    document.getElementById("now-local-str").textContent = formatDateLocal(now);
  }

  function generateUuidV4() {
    if (crypto && typeof crypto.randomUUID === "function") {
      return crypto.randomUUID();
    }
    const bytes = new Uint8Array(16);
    crypto.getRandomValues(bytes);
    bytes[6] = (bytes[6] & 0x0f) | 0x40;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    const hex = Array.from(bytes, (b) => b.toString(16).padStart(2, "0")).join("");
    return `${hex.slice(0, 8)}-${hex.slice(8, 12)}-${hex.slice(12, 16)}-${hex.slice(
      16,
      20
    )}-${hex.slice(20)}`;
  }

  function generatePassword(len = 16) {
    const chars = "ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789!@#$%&*_-+=";
    const arr = new Uint32Array(len);
    crypto.getRandomValues(arr);
    return Array.from(arr, (v) => chars[v % chars.length]).join("");
  }

  function renderGeneratedLines(lines) {
    const { showToast } = helpers();
    const list = document.getElementById("gen-list");
    list.innerHTML = "";
    lines.forEach((val, idx) => {
      const card = document.createElement("div");
      card.className = "wb-card";
      card.style.setProperty("--stagger", String(Math.min(idx, 10)));
      card.title = "点击复制";
      const body = document.createElement("div");
      body.className = "wb-card-body";
      const txt = document.createElement("div");
      txt.className = "mono-text";
      txt.textContent = val;
      body.appendChild(txt);
      card.appendChild(body);
      card.addEventListener("click", async (e) => {
        if (window.DockMotion) window.DockMotion.spawnRipple(card, e);
        await invoke("copy_to_clipboard", { text: val });
        flashCardCopied(card);
        showToast("已复制到剪贴板");
      });
      list.appendChild(card);
    });
  }

  function updateNoteMeta(text) {
    const meta = document.getElementById("note-meta");
    if (!meta) return;
    const content = text || "";
    const lines = content ? content.split(/\r?\n/).length : 0;
    meta.textContent = `${content.length} 字 · ${lines} 行`;
  }

  function syncQuickNoteUI() {
    const { state } = helpers();
    const noteEl = document.getElementById("quick-note-input");
    if (!noteEl) return;
    const serverNote = state.config.quick_note || "";
    if (document.activeElement !== noteEl && wbState.noteSaveTimer === null) {
      if (noteEl.value !== serverNote) {
        noteEl.value = serverNote;
      }
      updateNoteMeta(serverNote);
    } else {
      updateNoteMeta(noteEl.value);
    }
  }

  function renderTodos() {
    const { state, showToast } = helpers();
    const list = document.getElementById("todo-list");
    const badge = document.getElementById("todo-pending-badge");
    const clearBtn = document.getElementById("btn-clear-done-todos");
    if (!list) return;

    const todos = Array.isArray(state.config.todos) ? state.config.todos : [];
    const pendingCount = todos.filter((t) => !t.done).length;
    const doneCount = todos.length - pendingCount;

    const todoSig = todos.map((t) => `${t.id}:${t.done ? 1 : 0}:${t.text}`).join("~");
    if (list.dataset.todoSig === todoSig && list.firstElementChild) return;
    list.dataset.todoSig = todoSig;

    const progWrap = document.getElementById("todo-progress-wrap");
    const progLabel = document.getElementById("todo-progress-label");
    const progPct = document.getElementById("todo-progress-pct");
    const progFill = document.getElementById("todo-progress-fill");
    if (progWrap && progFill) {
      progWrap.classList.toggle("hidden", todos.length === 0);
      if (todos.length > 0) {
        const pct = Math.round((doneCount * 100) / todos.length);
        progLabel.textContent = pct === 100 ? "全部完成" : `完成进度 · ${pct}%`;
        progPct.textContent = `${doneCount} / ${todos.length}`;
        progFill.style.width = `${pct}%`;
        progFill.classList.toggle("complete", pct === 100);
      }
    }

    if (badge) {
      badge.textContent = String(pendingCount);
      badge.classList.toggle("hidden", pendingCount === 0);
    }
    if (clearBtn) {
      clearBtn.disabled = doneCount === 0;
    }

    list.innerHTML = "";
    if (todos.length === 0) {
      const empty = document.createElement("div");
      empty.className = "empty-state";
      empty.textContent = "暂无待办事项，在上方输入一条开始规划吧";
      list.appendChild(empty);
      return;
    }

    const sorted = [
      ...todos.filter((t) => !t.done),
      ...todos.filter((t) => t.done),
    ];

    sorted.forEach((item, idx) => {
      const row = document.createElement("div");
      row.className = `todo-item${item.done ? " done" : ""}`;
      row.style.setProperty("--stagger", String(Math.min(idx, 10)));
      row.dataset.flip = item.id;

      const checkBtn = document.createElement("button");
      checkBtn.type = "button";
      checkBtn.className = "todo-check";
      checkBtn.title = item.done ? "标为未完成" : "标为已完成";
      checkBtn.innerHTML = `
        <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
          <rect class="todo-check-box" x="2.2" y="2.2" width="11.6" height="11.6" rx="3.4" />
          <path class="todo-check-mark" d="M4.8 8.3l2.2 2.2 4.3-4.6" />
        </svg>
      `;

      const textSpan = document.createElement("span");
      textSpan.className = "todo-text";
      textSpan.textContent = item.text;
      textSpan.title = item.text;

      const handleToggle = async (e) => {
        if (window.DockMotion) window.DockMotion.spawnRipple(row, e);
        const flip = window.DockMotion ? window.DockMotion.beginFlip(list) : null;
        try {
          state.config = await invoke("toggle_todo", { id: item.id });
          renderTodos();
          if (flip) window.DockMotion.endFlip(list, flip);
        } catch (err) {
          showToast(String(err));
        }
      };

      checkBtn.addEventListener("click", (e) => {
        e.stopPropagation();
        handleToggle(e);
      });
      textSpan.addEventListener("click", handleToggle);

      const delBtn = document.createElement("button");
      delBtn.type = "button";
      delBtn.className = "mini-btn danger todo-del";
      delBtn.title = "删除待办";
      delBtn.textContent = "✕";
      delBtn.addEventListener("click", async (e) => {
        e.stopPropagation();
        const flip = window.DockMotion ? window.DockMotion.beginFlip(list) : null;
        try {
          state.config = await invoke("remove_todo", { id: item.id });
          renderTodos();
          if (flip) window.DockMotion.endFlip(list, flip);
        } catch (err) {
          showToast(String(err));
        }
      });

      row.append(checkBtn, textSpan, delBtn);
      list.appendChild(row);
    });
  }

  function switchNotesSubTab(sub) {
    wbState.notesSubTab = sub === "pad" ? "pad" : "todo";
    const isTodo = wbState.notesSubTab === "todo";
    document.getElementById("notes-sub-todo").classList.toggle("active", isTodo);
    document.getElementById("notes-sub-pad").classList.toggle("active", !isTodo);
    document.getElementById("notes-view-todo").classList.toggle("hidden", !isTodo);
    document.getElementById("notes-view-pad").classList.toggle("hidden", isTodo);
    document.getElementById("btn-clear-done-todos").classList.toggle("hidden", !isTodo);
    document.getElementById("btn-copy-note").classList.toggle("hidden", isTodo);
    syncIndicators();
    if (isTodo) {
      if (window.DockMotion) window.DockMotion.triggerListEnter(document.getElementById("todo-list"));
      document.getElementById("todo-input").focus();
    } else {
      document.getElementById("quick-note-input").focus();
    }
  }

  async function refreshMediaInfoOnly() {
    try {
      const info = await invoke("get_media_info_cmd");
      const miniBar = document.getElementById("media-mini-bar");
      const miniTitle = document.getElementById("mini-media-title");
      const miniEq = document.getElementById("mini-eq-bars");
      const miniToggle = document.getElementById("mini-media-toggle");
      const toolTitle = document.getElementById("tool-media-title");
      const toolArtist = document.getElementById("tool-media-artist");
      const toolEq = document.getElementById("tool-eq-bars");
      const toolToggle = document.getElementById("btn-media-toggle");

      const has = Boolean(info && info.has_session);
      if (miniBar) {
        miniBar.classList.toggle("hidden", !has);
      }
      if (miniTitle) {
        miniTitle.textContent = has
          ? info.artist
            ? `${info.title} · ${info.artist}`
            : info.title || info.app_id
          : "";
      }
      if (miniEq) miniEq.classList.toggle("playing", Boolean(has && info.playing));
      if (toolEq) toolEq.classList.toggle("playing", Boolean(has && info.playing));
      if (miniToggle) miniToggle.textContent = info && info.playing ? "⏸" : "▶";
      if (toolToggle) toolToggle.textContent = info && info.playing ? "⏸ 暂停" : "▶ 播放";
      if (toolTitle) {
        toolTitle.textContent = has ? info.title || info.app_id : "未检测到正在播放的媒体";
      }
      if (toolArtist) {
        toolArtist.textContent = has
          ? info.artist || info.app_id || (info.playing ? "正在播放" : "已暂停")
          : "打开音乐或视频后自动同步";
      }
    } catch {
      // ignore SMTC errors
    }
  }

  async function refreshAudioSessions() {
    const { showToast } = helpers();
    const list = document.getElementById("audio-session-list");
    if (!list) return;
    try {
      const sessions = await invoke("list_audio_sessions_cmd");
      list.innerHTML = "";
      if (!sessions || sessions.length === 0) {
        const empty = document.createElement("div");
        empty.className = "empty-state";
        empty.textContent = "暂无活跃的应用音频会话（播放音乐、视频或游戏后显示）";
        list.appendChild(empty);
        return;
      }
      sessions.forEach((sess, idx) => {
        const row = document.createElement("div");
        row.className = `audio-row${sess.active ? " active" : ""}`;
        row.style.setProperty("--stagger", String(Math.min(idx, 10)));

        let iconNode;
        if (sess.icon_data_url) {
          iconNode = document.createElement("img");
          iconNode.className = "app-icon";
          iconNode.src = sess.icon_data_url;
          iconNode.alt = "";
        } else {
          iconNode = document.createElement("div");
          iconNode.className = "app-icon";
          iconNode.textContent = (sess.name || "A").slice(0, 1).toUpperCase();
        }

        const meta = document.createElement("div");
        meta.className = "audio-meta";
        const top = document.createElement("div");
        top.className = "audio-top";
        const nameEl = document.createElement("span");
        nameEl.className = "audio-name";
        nameEl.textContent = sess.name;
        const pctEl = document.createElement("span");
        pctEl.className = "audio-pct";
        pctEl.textContent = sess.muted ? "静音" : `${Math.round(sess.volume * 100)}%`;
        top.append(nameEl, pctEl);

        const slider = document.createElement("input");
        slider.type = "range";
        slider.min = "0";
        slider.max = "100";
        slider.value = String(Math.round(sess.volume * 100));
        slider.className = "audio-slider";
        slider.addEventListener("input", () => {
          const val = Number(slider.value);
          pctEl.textContent = `${val}%`;
          invoke("set_app_volume_cmd", { pid: sess.pid, volume: val / 100 }).catch(() => {});
        });
        meta.append(top, slider);

        const muteBtn = document.createElement("button");
        muteBtn.className = `mini-btn${sess.muted ? " danger" : ""}`;
        muteBtn.title = sess.muted ? "取消静音" : "静音";
        muteBtn.textContent = sess.muted ? "🔇" : "🔊";
        muteBtn.addEventListener("click", async () => {
          try {
            const nextMuted = !sess.muted;
            await invoke("set_app_mute_cmd", { pid: sess.pid, muted: nextMuted });
            sess.muted = nextMuted;
            muteBtn.textContent = nextMuted ? "🔇" : "🔊";
            muteBtn.classList.toggle("danger", nextMuted);
            pctEl.textContent = nextMuted ? "静音" : `${slider.value}%`;
          } catch (err) {
            showToast(String(err));
          }
        });

        row.append(iconNode, meta, muteBtn);
        list.appendChild(row);
      });
    } catch (err) {
      showToast(String(err));
    }
  }

  function renderLanStatus(status) {
    const btn = document.getElementById("btn-toggle-lan");
    const box = document.getElementById("lan-active-box");
    const qrBox = document.getElementById("lan-qr-box");
    const urlText = document.getElementById("lan-url-text");
    if (!btn || !box) return;
    const running = Boolean(status && status.running);
    btn.textContent = running ? "停止服务" : "开启服务";
    btn.classList.toggle("danger", running);
    btn.classList.toggle("accent", !running);
    box.classList.toggle("hidden", !running);
    if (running && status.url) {
      urlText.textContent = status.url;
      if (window.DockQR && qrBox) {
        qrBox.innerHTML = window.DockQR.toSvg(status.url);
      }
    }
  }

  async function refreshLanStatus() {
    try {
      const st = await invoke("get_lan_bridge_status");
      renderLanStatus(st);
    } catch {
      // ignore
    }
  }

  function setupTools() {
    const { showToast } = helpers();
    const switchTool = (toolName) => {
      wbState.activeTool = toolName;
      document.querySelectorAll("[data-tool]").forEach((b) =>
        b.classList.toggle("active", b.dataset.tool === toolName)
      );
      ["json", "time", "codec", "gen", "media", "lan", "qr"].forEach((t) => {
        document.getElementById(`tool-${t}`).classList.toggle("hidden", t !== toolName);
      });
      syncIndicators();
      if (toolName === "time") updateNowClock();
      if (toolName === "media") {
        refreshMediaInfoOnly();
        refreshAudioSessions();
      } else if (toolName === "lan") {
        refreshLanStatus();
      }
    };

    document.querySelectorAll("[data-tool]").forEach((btn) => {
      btn.addEventListener("click", () => {
        switchTool(btn.dataset.tool);
      });
    });

    const sendMedia = async (action) => {
      try {
        await invoke("media_control_cmd", { action });
        setTimeout(refreshMediaInfoOnly, 180);
      } catch (err) {
        showToast(String(err));
      }
    };
    ["btn-media-prev", "mini-media-prev"].forEach((id) =>
      document.getElementById(id)?.addEventListener("click", () => sendMedia("prev"))
    );
    ["btn-media-toggle", "mini-media-toggle"].forEach((id) =>
      document.getElementById(id)?.addEventListener("click", () => sendMedia("toggle"))
    );
    ["btn-media-next", "mini-media-next"].forEach((id) =>
      document.getElementById(id)?.addEventListener("click", () => sendMedia("next"))
    );
    document.getElementById("btn-refresh-audio")?.addEventListener("click", refreshAudioSessions);

    document.getElementById("mini-media-title")?.addEventListener("click", async () => {
      const { state } = helpers();
      state.config = await invoke("set_active_tab", { tab: "tools" });
      if (window.DockHelpers && window.DockHelpers.applyShellClasses) {
        window.DockHelpers.applyShellClasses();
      }
      switchTool("media");
    });

    document.getElementById("btn-toggle-lan")?.addEventListener("click", async () => {
      try {
        const cur = await invoke("get_lan_bridge_status");
        const next = cur && cur.running
          ? await invoke("stop_lan_bridge_cmd")
          : await invoke("start_lan_bridge_cmd");
        renderLanStatus(next);
        showToast(next.running ? "局域网互传服务已开启" : "局域网互传服务已关闭");
      } catch (err) {
        showToast(String(err));
      }
    });

    const copyLanBtn = document.getElementById("btn-copy-lan-url");
    copyLanBtn?.addEventListener("click", async () => {
      const url = document.getElementById("lan-url-text")?.textContent;
      if (!url) return;
      await invoke("copy_to_clipboard", { text: url });
      if (window.DockMotion) window.DockMotion.flashCopyState(copyLanBtn, "✓ 已复制");
      showToast("已复制互传地址");
    });

    const qrStatus = document.getElementById("qr-status");
    const qrResultList = document.getElementById("qr-result-list");
    const qrPreviewWrap = document.getElementById("qr-preview-wrap");
    const qrPreviewImg = document.getElementById("qr-preview-img");
    const qrPreviewMeta = document.getElementById("qr-preview-meta");
    const qrDropzone = document.getElementById("qr-dropzone");
    const qrFileInput = document.getElementById("qr-file-input");

    const setQrStatus = (msg, tone) => {
      if (!qrStatus) return;
      qrStatus.textContent = msg || "";
      qrStatus.className = tone ? `tool-status ${tone}` : "tool-status";
    };

    const renderQrResult = (res) => {
      if (!res) return;
      if (qrPreviewWrap && qrPreviewImg && qrPreviewMeta) {
        if (res.preview_data_url) {
          qrPreviewImg.src = res.preview_data_url;
          qrPreviewWrap.classList.remove("hidden");
        } else {
          qrPreviewWrap.classList.add("hidden");
        }
        qrPreviewMeta.textContent = `${res.source || "截图"} · ${res.width}×${res.height}`;
      }
      if (!qrResultList) return;
      qrResultList.innerHTML = "";
      const items = Array.isArray(res.items) ? res.items : [];
      if (items.length === 0) {
        setQrStatus("未在图片中检测到有效二维码", "error");
        return;
      }
      setQrStatus(`识别成功：共 ${items.length} 个二维码`, "ok");
      items.forEach((text) => {
        const card = document.createElement("div");
        card.className = "qr-result-item";

        const body = document.createElement("div");
        body.className = "qr-result-text";
        body.textContent = text;

        const row = document.createElement("div");
        row.className = "qr-result-actions";

        const copyBtn = document.createElement("button");
        copyBtn.className = "action-pill-btn accent";
        copyBtn.textContent = "复制";
        copyBtn.addEventListener("click", async () => {
          await invoke("copy_to_clipboard", { text });
          if (window.DockMotion) window.DockMotion.flashCopyState(copyBtn, "✓ 已复制");
          showToast("已复制二维码内容");
        });
        row.appendChild(copyBtn);

        if (/^https?:\/\//i.test(text.trim())) {
          const openBtn = document.createElement("button");
          openBtn.className = "action-pill-btn";
          openBtn.textContent = "打开链接";
          openBtn.addEventListener("click", async () => {
            try {
              await invoke("open_external_url", { url: text.trim() });
            } catch (err) {
              showToast(String(err));
            }
          });
          row.appendChild(openBtn);
        }

        card.append(body, row);
        qrResultList.appendChild(card);
      });
    };

    wbState.switchToolFn = switchTool;
    wbState.renderQrResultFn = renderQrResult;

    const scanImageFile = (file, sourceLabel) => {
      if (!file) return;
      const reader = new FileReader();
      reader.onload = () => {
        const img = new Image();
        img.onload = async () => {
          try {
            const maxDim = 2400;
            const ratio = Math.min(1, maxDim / Math.max(img.width || 1, img.height || 1));
            const w = Math.max(1, Math.round((img.width || 1) * ratio));
            const h = Math.max(1, Math.round((img.height || 1) * ratio));
            const canvas = document.createElement("canvas");
            canvas.width = w;
            canvas.height = h;
            const ctx = canvas.getContext("2d");
            if (!ctx) {
              setQrStatus("无法读取图像像素", "error");
              return;
            }
            ctx.drawImage(img, 0, 0, w, h);
            const pngBase64 = canvas.toDataURL("image/png");
            setQrStatus("正在识别二维码...", "ok");
            const res = await invoke("scan_qr_from_png_base64", {
              pngBase64,
              source: sourceLabel || file.name || "导入图片",
            });
            renderQrResult(res);
          } catch (err) {
            setQrStatus(String(err), "error");
          }
        };
        img.onerror = () => setQrStatus("不支持的图片格式", "error");
        img.src = String(reader.result || "");
      };
      reader.readAsDataURL(file);
    };

    document.getElementById("btn-qr-clip")?.addEventListener("click", async () => {
      try {
        setQrStatus("正在读取剪贴板截图...", "ok");
        const res = await invoke("scan_qr_from_clipboard");
        renderQrResult(res);
      } catch (err) {
        setQrStatus(String(err), "error");
      }
    });

    document.getElementById("btn-qr-screen")?.addEventListener("click", async () => {
      try {
        setQrStatus("请拖动鼠标框选二维码区域（右键或 Esc 取消）...", "ok");
        const res = await invoke("scan_qr_from_screen");
        if (!res) {
          setQrStatus("已取消框选截图", "");
          return;
        }
        renderQrResult(res);
      } catch (err) {
        setQrStatus(String(err), "error");
      }
    });

    document.getElementById("btn-qr-file")?.addEventListener("click", () => {
      qrFileInput?.click();
    });

    qrFileInput?.addEventListener("change", (e) => {
      const file = e.target && e.target.files && e.target.files[0];
      if (file) scanImageFile(file, file.name);
      e.target.value = "";
    });

    if (qrDropzone) {
      qrDropzone.addEventListener("dragover", (e) => {
        e.preventDefault();
        qrDropzone.classList.add("is-dragover");
      });
      qrDropzone.addEventListener("dragleave", () => {
        qrDropzone.classList.remove("is-dragover");
      });
      qrDropzone.addEventListener("drop", (e) => {
        e.preventDefault();
        qrDropzone.classList.remove("is-dragover");
        const file = e.dataTransfer && e.dataTransfer.files && e.dataTransfer.files[0];
        if (file && file.type.startsWith("image/")) {
          scanImageFile(file, file.name);
        } else if (file) {
          setQrStatus("请拖入图片文件", "error");
        }
      });
    }

    document.addEventListener("paste", (e) => {
      const toolsTab = document.getElementById("tab-tools");
      if (!toolsTab || toolsTab.classList.contains("hidden") || wbState.activeTool !== "qr") {
        return;
      }
      const items = e.clipboardData && e.clipboardData.items ? Array.from(e.clipboardData.items) : [];
      const imgEntry = items.find((it) => it.type && it.type.startsWith("image/"));
      if (!imgEntry) return;
      const file = imgEntry.getAsFile();
      if (file) {
        e.preventDefault();
        scanImageFile(file, "粘贴截图");
      }
    });

    clearInterval(wbState.mediaTimer);
    wbState.mediaTimer = setInterval(() => {
      if (helpers().state.expanded) refreshMediaInfoOnly();
    }, 2500);
    refreshMediaInfoOnly();

    const jsonInput = document.getElementById("json-input");
    const jsonStatus = document.getElementById("json-status");
    const setJsonStatus = (msg, ok) => {
      jsonStatus.textContent = msg;
      jsonStatus.className = `tool-status ${ok ? "ok" : "error"}`;
    };

    document.getElementById("btn-json-fmt").addEventListener("click", () => {
      try {
        const obj = JSON.parse(jsonInput.value);
        jsonInput.value = JSON.stringify(obj, null, 2);
        setJsonStatus("✓ JSON 格式有效，已美化", true);
      } catch (e) {
        setJsonStatus(`✗ ${e.message}`, false);
      }
    });

    document.getElementById("btn-json-min").addEventListener("click", () => {
      try {
        const obj = JSON.parse(jsonInput.value);
        jsonInput.value = JSON.stringify(obj);
        setJsonStatus("✓ JSON 已压缩", true);
      } catch (e) {
        setJsonStatus(`✗ ${e.message}`, false);
      }
    });

    document.getElementById("btn-json-esc").addEventListener("click", () => {
      jsonInput.value = JSON.stringify(jsonInput.value);
      setJsonStatus("✓ 已转义为 JSON 字符串", true);
    });

    document.getElementById("btn-json-unesc").addEventListener("click", () => {
      try {
        const parsed = JSON.parse(jsonInput.value);
        jsonInput.value = typeof parsed === "string" ? parsed : JSON.stringify(parsed, null, 2);
        setJsonStatus("✓ 已去除转义", true);
      } catch (e) {
        setJsonStatus(`✗ ${e.message}`, false);
      }
    });

    const copyJsonBtn = document.getElementById("btn-json-copy");
    copyJsonBtn.addEventListener("click", async () => {
      if (!jsonInput.value) return;
      await invoke("copy_to_clipboard", { text: jsonInput.value });
      if (window.DockMotion) window.DockMotion.flashCopyState(copyJsonBtn);
      showToast("已复制 JSON");
    });

    updateNowClock();
    wbState.timeTickTimer = setInterval(() => {
      if (wbState.activeTool === "time") updateNowClock();
    }, 1000);

    document.getElementById("btn-copy-now-s").addEventListener("click", async (e) => {
      await invoke("copy_to_clipboard", { text: e.target.textContent });
      if (window.DockMotion) window.DockMotion.flashCopyState(e.currentTarget, "✓ 已复制");
      showToast("已复制秒级时间戳");
    });
    document.getElementById("btn-copy-now-ms").addEventListener("click", async (e) => {
      await invoke("copy_to_clipboard", { text: e.target.textContent });
      if (window.DockMotion) window.DockMotion.flashCopyState(e.currentTarget, "✓ 已复制");
      showToast("已复制毫秒时间戳");
    });

    const convertTime = () => {
      const raw = document.getElementById("time-input").value.trim();
      const box = document.getElementById("time-result");
      if (!raw) {
        box.textContent = "请输入时间戳或日期时间";
        return;
      }
      let d = null;
      if (/^-?\d+(\.\d+)?$/.test(raw)) {
        const num = Number(raw);
        const ms = Math.abs(num) < 1e11 ? num * 1000 : num;
        d = new Date(ms);
      } else {
        d = new Date(raw.replace(" ", "T"));
      }
      if (!d || Number.isNaN(d.getTime())) {
        box.textContent = "无法识别的时间格式";
        return;
      }
      const sec = Math.floor(d.getTime() / 1000);
      box.innerHTML = `<div>本地：${formatDateLocal(d)}</div><div>UTC ：${d.toISOString()}</div><div>秒级：${sec}</div><div>毫秒：${d.getTime()}</div>`;
    };

    document.getElementById("btn-time-convert").addEventListener("click", convertTime);
    document.getElementById("btn-time-now").addEventListener("click", () => {
      document.getElementById("time-input").value = formatDateLocal(new Date());
      convertTime();
    });

    const codecIn = document.getElementById("codec-input");
    const codecOut = document.getElementById("codec-output");

    document.getElementById("btn-b64-enc").addEventListener("click", () => {
      const bytes = new TextEncoder().encode(codecIn.value);
      let bin = "";
      for (const b of bytes) bin += String.fromCharCode(b);
      codecOut.value = btoa(bin);
    });
    document.getElementById("btn-b64-dec").addEventListener("click", () => {
      try {
        const bin = atob(codecIn.value.trim());
        const bytes = Uint8Array.from(bin, (c) => c.charCodeAt(0));
        codecOut.value = new TextDecoder().decode(bytes);
      } catch {
        showToast("Base64 格式无效");
      }
    });
    document.getElementById("btn-url-enc").addEventListener("click", () => {
      codecOut.value = encodeURIComponent(codecIn.value);
    });
    document.getElementById("btn-url-dec").addEventListener("click", () => {
      try {
        codecOut.value = decodeURIComponent(codecIn.value);
      } catch {
        showToast("URL 编码格式无效");
      }
    });
    const codecCopyBtn = document.getElementById("btn-codec-copy");
    codecCopyBtn.addEventListener("click", async () => {
      if (!codecOut.value) return;
      await invoke("copy_to_clipboard", { text: codecOut.value });
      if (window.DockMotion) window.DockMotion.flashCopyState(codecCopyBtn);
      showToast("已复制转换结果");
    });
    document.getElementById("btn-codec-swap").addEventListener("click", () => {
      codecIn.value = codecOut.value;
    });

    document.getElementById("btn-gen-uuid1").addEventListener("click", () => {
      renderGeneratedLines([generateUuidV4()]);
    });
    document.getElementById("btn-gen-uuid5").addEventListener("click", () => {
      renderGeneratedLines(Array.from({ length: 5 }, () => generateUuidV4()));
    });
    document.getElementById("btn-gen-pwd").addEventListener("click", () => {
      renderGeneratedLines([generatePassword(16), generatePassword(16)]);
    });
    renderGeneratedLines([generateUuidV4()]);
  }

  function setupWorkbenchControls() {
    const { state, showToast } = helpers();

    const setClipTab = (sub) => {
      wbState.clipSubTab = sub;
      document.getElementById("clip-sub-history").classList.toggle("active", sub === "history");
      document.getElementById("clip-sub-snippets").classList.toggle("active", sub === "snippets");
      document.getElementById("clip-sub-images").classList.toggle("active", sub === "images");
      syncIndicators();
      renderClipboardList();
      if (window.DockMotion) window.DockMotion.triggerListEnter(document.getElementById("clip-list"));
    };
    document.getElementById("clip-sub-history").addEventListener("click", () => setClipTab("history"));
    document.getElementById("clip-sub-snippets").addEventListener("click", () => setClipTab("snippets"));
    document.getElementById("clip-sub-images").addEventListener("click", () => setClipTab("images"));
    document.getElementById("clip-search").addEventListener("input", (e) => {
      wbState.clipFilter = e.target.value;
      renderClipboardList();
    });
    const clearClipBtn = document.getElementById("btn-clear-clip");
    if (window.DockMotion) {
      window.DockMotion.bindHoldToConfirm(clearClipBtn, {
        duration: 750,
        onConfirm: async () => {
          if (wbState.clipSubTab === "images") {
            wbState.clipImages = await invoke("clear_clipboard_images");
            renderClipboardList();
            showToast("已清空剪贴板图片墙");
          } else {
            await invoke("clear_clipboard_history");
            wbState.history = [];
            renderClipboardList();
            showToast("已清空剪贴板历史");
          }
        },
      });
    } else {
      clearClipBtn.addEventListener("click", async () => {
        if (wbState.clipSubTab === "images") {
          wbState.clipImages = await invoke("clear_clipboard_images");
        } else {
          await invoke("clear_clipboard_history");
          wbState.history = [];
        }
        renderClipboardList();
      });
    }
    document.getElementById("btn-add-snippet").addEventListener("click", () => {
      openSnippetModal(null, "", "", "");
    });
    document.getElementById("snippet-cancel").addEventListener("click", closeSnippetModal);
    document.getElementById("snippet-save").addEventListener("click", async () => {
      const title = document.getElementById("snippet-title").value;
      const tag = document.getElementById("snippet-tag").value;
      const content = document.getElementById("snippet-content").value;
      try {
        if (wbState.editingSnippetId) {
          state.config.snippets = await invoke("update_snippet", {
            id: wbState.editingSnippetId,
            title,
            content,
            tag,
          });
        } else {
          state.config.snippets = await invoke("add_snippet", { title, content, tag });
        }
        closeSnippetModal();
        wbState.clipSubTab = "snippets";
        document.getElementById("clip-sub-snippets").classList.add("active");
        document.getElementById("clip-sub-history").classList.remove("active");
        renderClipboardList();
        showToast("已保存常用片段");
      } catch (err) {
        showToast(String(err));
      }
    });

    document.querySelectorAll("#action-filter-group [data-kind]").forEach((btn) => {
      btn.addEventListener("click", () => {
        wbState.actionFilter = btn.dataset.kind;
        document.querySelectorAll("#action-filter-group [data-kind]").forEach((b) =>
          b.classList.toggle("active", b === btn)
        );
        syncIndicators();
        renderQuickActions();
      });
    });
    document.getElementById("action-search").addEventListener("input", (e) => {
      wbState.actionFilterText = e.target.value;
      renderQuickActions();
    });
    document.getElementById("btn-add-action").addEventListener("click", () => openActionModal(null, false));
    document.getElementById("action-kind").addEventListener("change", updateActionTargetLabel);
    document.getElementById("btn-add-sub-action").addEventListener("click", () => {
      wbState.editingSubActions.push(createEmptySubAction());
      if (
        document.getElementById("action-target").value.trim() === "" &&
        document.getElementById("action-kind").value !== "tool"
      ) {
        document.getElementById("action-kind").value = "tool";
        updateActionTargetLabel();
      }
      renderSubActionsEditor(true);
    });
    document.getElementById("action-cancel").addEventListener("click", closeActionModal);
    document.getElementById("action-save").addEventListener("click", async () => {
      const name = document.getElementById("action-name").value;
      let kind = document.getElementById("action-kind").value;
      const target = document.getElementById("action-target").value;
      const note = document.getElementById("action-note").value;

      const cleanedSubs = [];
      for (const s of wbState.editingSubActions) {
        const label = (s.label || "").trim();
        const subTarget = (s.target || "").trim();
        if (!label && !subTarget) continue;
        if (!label || !subTarget) {
          showToast("请完整填写子按钮名称和目标路径");
          return;
        }
        cleanedSubs.push({
          id:
            s.id ||
            `sub_${Date.now().toString(36)}_${Math.random().toString(36).slice(2, 6)}`,
          label,
          kind: s.kind || "folder",
          target: subTarget,
          stop_target: s.stop_target || "",
          start_label: s.start_label || "",
          stop_label: s.stop_label || "",
          tone: s.tone || "",
        });
      }
      if (cleanedSubs.length > 0 && target.trim() === "") {
        kind = "tool";
      }

      try {
        if (wbState.editingActionId) {
          state.config.quick_actions = await invoke("update_quick_action", {
            id: wbState.editingActionId,
            name,
            kind,
            target,
            note,
            actions: cleanedSubs,
          });
        } else {
          state.config.quick_actions = await invoke("add_quick_action", {
            name,
            kind,
            target,
            note,
            actions: cleanedSubs,
          });
        }
        closeActionModal();
        renderQuickActions();
        showToast("已保存快捷入口");
      } catch (err) {
        showToast(String(err));
      }
    });

    const copyCmdOutBtn = document.getElementById("btn-copy-cmd-out");
    copyCmdOutBtn.addEventListener("click", async () => {
      const text = document.getElementById("cmd-output-pre").textContent;
      if (!text) return;
      await invoke("copy_to_clipboard", { text });
      if (window.DockMotion) window.DockMotion.flashCopyState(copyCmdOutBtn, "✓");
      showToast("已复制脚本输出");
    });
    document.getElementById("btn-close-cmd-out").addEventListener("click", () => {
      document.getElementById("cmd-output-box").classList.add("hidden");
    });

    // ---- 便签与待办 ----
    document.getElementById("notes-sub-todo").addEventListener("click", () => {
      switchNotesSubTab("todo");
    });
    document.getElementById("notes-sub-pad").addEventListener("click", () => {
      switchNotesSubTab("pad");
    });

    const submitTodo = async () => {
      const input = document.getElementById("todo-input");
      const text = input.value.trim();
      if (!text) return;
      const list = document.getElementById("todo-list");
      const flip = window.DockMotion ? window.DockMotion.beginFlip(list) : null;
      try {
        state.config = await invoke("add_todo", { text });
        input.value = "";
        renderTodos();
        if (flip) window.DockMotion.endFlip(list, flip);
      } catch (err) {
        showToast(String(err));
      }
    };
    document.getElementById("btn-add-todo").addEventListener("click", submitTodo);
    document.getElementById("todo-input").addEventListener("keydown", (e) => {
      if (e.key === "Enter") {
        e.preventDefault();
        submitTodo();
      }
    });

    const clearDoneBtn = document.getElementById("btn-clear-done-todos");
    if (window.DockMotion) {
      window.DockMotion.bindHoldToConfirm(clearDoneBtn, {
        duration: 750,
        onConfirm: async () => {
          state.config = await invoke("clear_completed_todos");
          renderTodos();
          showToast("已清理已完成待办");
        },
      });
    } else {
      clearDoneBtn.addEventListener("click", async () => {
        state.config = await invoke("clear_completed_todos");
        renderTodos();
        showToast("已清理已完成待办");
      });
    }

    const copyNoteBtn = document.getElementById("btn-copy-note");
    copyNoteBtn.addEventListener("click", async () => {
      const text = document.getElementById("quick-note-input").value;
      if (!text) return;
      await invoke("copy_to_clipboard", { text });
      if (window.DockMotion) window.DockMotion.flashCopyState(copyNoteBtn, "✓ 已复制");
      showToast("已复制便签全文");
    });

    const noteInput = document.getElementById("quick-note-input");
    const noteSaveState = document.getElementById("note-save-state");
    const flushQuickNote = async () => {
      if (wbState.noteSaveTimer) {
        clearTimeout(wbState.noteSaveTimer);
        wbState.noteSaveTimer = null;
      }
      const value = noteInput.value;
      if (value === (state.config.quick_note || "")) {
        noteSaveState.textContent = "已自动保存";
        return;
      }
      try {
        state.config = await invoke("save_quick_note", { note: value });
        noteSaveState.textContent = "已自动保存";
      } catch (err) {
        noteSaveState.textContent = "保存失败";
        showToast(String(err));
      }
    };
    noteInput.addEventListener("input", () => {
      updateNoteMeta(noteInput.value);
      noteSaveState.textContent = "保存中...";
      clearTimeout(wbState.noteSaveTimer);
      wbState.noteSaveTimer = setTimeout(() => {
        wbState.noteSaveTimer = null;
        flushQuickNote();
      }, 450);
    });
    noteInput.addEventListener("blur", () => {
      if (wbState.noteSaveTimer !== null) {
        flushQuickNote();
      }
    });

    setupTools();
  }

  window.DockWorkbench = {
    async init() {
      setupWorkbenchControls();
      try {
        wbState.history = await invoke("get_clipboard_history");
      } catch {
        wbState.history = [];
      }
      try {
        wbState.clipImages = await invoke("get_clipboard_images");
      } catch {
        wbState.clipImages = [];
      }
      renderClipboardList();
      renderQuickActions();
      renderTodos();
      syncQuickNoteUI();
      syncIndicators();
      if (helpers().state.config.active_tab === "actions") {
        refreshActionStatuses();
      }
    },
    refreshActionStatuses,
    syncIndicators,
    switchTool(toolName) {
      if (typeof wbState.switchToolFn === "function") {
        wbState.switchToolFn(toolName);
      }
    },
    onClipboardUpdated(list) {
      wbState.history = Array.isArray(list) ? list : [];
      renderClipboardList();
    },
    onClipboardImagesUpdated(list) {
      wbState.clipImages = Array.isArray(list) ? list : [];
      renderClipboardList();
    },
    renderAll() {
      renderClipboardList();
      renderQuickActions();
      renderTodos();
      syncQuickNoteUI();
      syncIndicators();
      if (helpers().state.config.active_tab === "actions") {
        refreshActionStatuses();
      }
    },
    refreshActionStatuses,
    closeModalsIfOpen() {
      if (!document.getElementById("snippet-modal").classList.contains("hidden")) {
        closeSnippetModal();
        return true;
      }
      if (!document.getElementById("action-modal").classList.contains("hidden")) {
        closeActionModal();
        return true;
      }
      return false;
    },
  };
})();
