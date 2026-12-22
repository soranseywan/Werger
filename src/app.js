/* ═══════════════════════════════════════════════════════════════
   Werger — Frontend Controller
   • 4-language UI i18n (fa, en, ckb, ku) with live RTL/LTR flip
   • Searchable paginated picker for all 112+ languages (zero scrollbar)
   • Customizable per-language quick shortcuts (Alt+1, Alt+2, ...)
   • 3 switchable design styles (Apple HIG / Fluent 2 / Material 3)
   ═══════════════════════════════════════════════════════════════ */

(() => {
  const tauri = window.__TAURI__;
  const invoke = tauri?.core?.invoke
    ? (cmd, args) => tauri.core.invoke(cmd, args)
    : async () => { throw new Error("Tauri IPC unavailable"); };
  const listen = tauri?.event?.listen
    ? (event, cb) => tauri.event.listen(event, cb)
    : async () => () => {};

  const I18N = window.WERGER_I18N || {};
  const LOCALES = window.WERGER_LOCALES || [{ code: "fa", label: "فارسی", dir: "rtl" }];
  const PAGE_SIZE = 7;

  const DEFAULT_LANG_SHORTCUTS = [
    { code: "en", shortcut: "Alt+1" },
    { code: "fa", shortcut: "Alt+2" },
    { code: "ckb", shortcut: "Alt+3" },
    { code: "ku", shortcut: "Alt+4" },
  ];

  const state = {
    languages: [],
    config: null,
    activeTab: "translate",
    manualSource: "auto", // "auto" or ISO code
    manualTarget: null,   // null => smart dual-mode
    detectedSource: null,
    lastTranslation: "",
    lastMode: null,
    debounceTimer: null,
    requestSeq: 0,
    recordingField: null,       // "hotkey" | "replace_hotkey"
    recordingShortcutIdx: null, // index in draftLangShortcuts
    selectedProvider: "google_free",
    selectedStyle: "apple",
    uiLang: "fa",
    draftNativeLang: "fa",
    draftTargetLang: "en",
    draftLangShortcuts: [],
    // Searchable picker state
    pickerMode: null, // "source" | "target" | "cfg_native" | "cfg_target" | "add_shortcut"
    pickerPage: 0,
    pickerFocusIdx: 0,
    pickerMatches: [],
  };

  const el = {
    popover: document.getElementById("popover"),
    segmented: document.querySelector(".topbar .segmented"),
    tabTranslate: document.getElementById("tabTranslate"),
    tabSettings: document.getElementById("tabSettings"),
    viewTranslate: document.getElementById("viewTranslate"),
    viewSettings: document.getElementById("viewSettings"),
    btnClose: document.getElementById("btnClose"),

    sourceLangBtn: document.getElementById("sourceLangBtn"),
    sourceLangLabel: document.getElementById("sourceLangLabel"),
    btnSwap: document.getElementById("btnSwap"),
    targetLangBtn: document.getElementById("targetLangBtn"),
    targetLangLabel: document.getElementById("targetLangLabel"),
    quickLangChips: document.getElementById("quickLangChips"),

    sourceInput: document.getElementById("sourceInput"),
    btnClear: document.getElementById("btnClear"),
    modeTag: document.getElementById("modeTag"),
    outputSurface: document.getElementById("outputSurface"),
    outputText: document.getElementById("outputText"),
    metaCaption: document.getElementById("metaCaption"),
    errorCaption: document.getElementById("errorCaption"),

    btnReplace: document.getElementById("btnReplace"),
    btnCopy: document.getElementById("btnCopy"),
    copyLabel: document.getElementById("copyLabel"),

    // Settings
    styleSegments: document.getElementById("styleSegments"),
    cfgUiLang: document.getElementById("cfgUiLang"),
    cfgTheme: document.getElementById("cfgTheme"),
    cfgAutoHide: document.getElementById("cfgAutoHide"),
    cfgLaunchStartup: document.getElementById("cfgLaunchStartup"),
    cfgNativeLangBtn: document.getElementById("cfgNativeLangBtn"),
    cfgNativeLangLabel: document.getElementById("cfgNativeLangLabel"),
    cfgTargetLangBtn: document.getElementById("cfgTargetLangBtn"),
    cfgTargetLangLabel: document.getElementById("cfgTargetLangLabel"),
    btnAddLangShortcut: document.getElementById("btnAddLangShortcut"),
    langShortcutsList: document.getElementById("langShortcutsList"),
    cfgHotkey: document.getElementById("cfgHotkey"),
    cfgReplaceHotkey: document.getElementById("cfgReplaceHotkey"),
    clearReplaceHotkey: document.getElementById("clearReplaceHotkey"),
    cfgEnableReplace: document.getElementById("cfgEnableReplace"),
    cfgAutoReplace: document.getElementById("cfgAutoReplace"),
    cfgPreserveClipboard: document.getElementById("cfgPreserveClipboard"),
    providerSegments: document.getElementById("providerSegments"),
    googleInfo: document.getElementById("googleInfo"),
    geminiFields: document.getElementById("geminiFields"),
    openaiFields: document.getElementById("openaiFields"),
    toneRow: document.getElementById("toneRow"),
    cfgGeminiKey: document.getElementById("cfgGeminiKey"),
    cfgGeminiModel: document.getElementById("cfgGeminiModel"),
    cfgOpenaiUrl: document.getElementById("cfgOpenaiUrl"),
    cfgOpenaiKey: document.getElementById("cfgOpenaiKey"),
    cfgOpenaiModel: document.getElementById("cfgOpenaiModel"),
    cfgTone: document.getElementById("cfgTone"),
    btnClearCache: document.getElementById("btnClearCache"),
    btnSaveSettings: document.getElementById("btnSaveSettings"),
    saveStatus: document.getElementById("saveStatus"),

    // Searchable Language Picker Overlay
    langPickerOverlay: document.getElementById("langPickerOverlay"),
    langPickerTitle: document.getElementById("langPickerTitle"),
    closeLangPicker: document.getElementById("closeLangPicker"),
    langSearchInput: document.getElementById("langSearchInput"),
    langPickerList: document.getElementById("langPickerList"),
    langPickerPager: document.getElementById("langPickerPager"),
    pickerPrevBtn: document.getElementById("pickerPrevBtn"),
    pickerNextBtn: document.getElementById("pickerNextBtn"),
    pickerPageInfo: document.getElementById("pickerPageInfo"),
  };

  function tr(key) {
    return I18N[state.uiLang]?.[key] ?? I18N.fa?.[key] ?? key;
  }

  function langInfo(code) {
    return state.languages.find((l) => l.code === code) || null;
  }

  function langDisplayName(code) {
    if (!code || code === "auto") return tr("auto_detect");
    const info = langInfo(code);
    if (!info) return code.toUpperCase();
    const localized = I18N[state.uiLang]?.lang_names?.[code];
    if (localized) return localized;
    if (state.uiLang === "en" || state.uiLang === "ku") return info.name_en;
    if (state.uiLang === "ckb") return info.name_native || info.name_en;
    return info.name_fa || info.name_native;
  }

  function langChipLabel(code) {
    return I18N[state.uiLang]?.short_labels?.[code] || langDisplayName(code);
  }

  function populateUiLangSelect() {
    el.cfgUiLang.innerHTML = "";
    for (const loc of LOCALES) {
      if (!I18N[loc.code]) continue;
      const opt = document.createElement("option");
      opt.value = loc.code;
      opt.textContent = loc.label;
      el.cfgUiLang.appendChild(opt);
    }
  }

  function isRtlLang(code) {
    const info = langInfo(code);
    if (info) return info.rtl;
    return ["fa", "ckb", "ar", "ur", "ps", "he", "dv", "sd", "ug", "yi"].includes(code);
  }

  function applyTheme(theme) {
    document.documentElement.setAttribute("data-theme", theme || "system");
  }

  function applyStyle(style) {
    const normalized = ["apple", "fluent2", "material3"].includes(style) ? style : "apple";
    state.selectedStyle = normalized;
    document.documentElement.setAttribute("data-style", normalized);
    for (const btn of el.styleSegments.querySelectorAll(".style-opt")) {
      const active = btn.dataset.style === normalized;
      btn.classList.toggle("is-active", active);
      btn.setAttribute("aria-checked", String(active));
    }
  }

  function applyUiLang(uiLang) {
    const code = I18N[uiLang] ? uiLang : "fa";
    state.uiLang = code;
    const dict = I18N[code];
    document.documentElement.lang = code;
    document.documentElement.dir = dict.dir;

    for (const node of document.querySelectorAll("[data-i18n]")) {
      node.textContent = dict[node.dataset.i18n] ?? node.textContent;
    }
    for (const node of document.querySelectorAll("[data-i18n-placeholder]")) {
      node.placeholder = dict[node.dataset.i18nPlaceholder] ?? node.placeholder;
    }
    el.btnClose.setAttribute("aria-label", dict.close);
    el.btnClose.title = `${dict.close} (Esc)`;
    el.btnSwap.setAttribute("aria-label", dict.swap_title);
    el.btnSwap.title = dict.swap_title;
    el.segmented.setAttribute("aria-label", dict.nav_label);
    el.quickLangChips.setAttribute("aria-label", dict.quick_langs_label);
    el.styleSegments.setAttribute("aria-label", dict.style_group_label);
    el.providerSegments.setAttribute("aria-label", dict.grp_engine);
    el.pickerPrevBtn.setAttribute("aria-label", dict.prev_page);
    el.pickerNextBtn.setAttribute("aria-label", dict.next_page);
    el.copyLabel.textContent = dict.copy;
    el.langSearchInput.placeholder = dict.search_lang_placeholder;
    el.clearReplaceHotkey.setAttribute("aria-label", dict.clear);
    el.closeLangPicker.setAttribute("aria-label", dict.close);
    el.sourceInput.setAttribute("aria-label", dict.source_aria);
    document.title = dict.app_title;

    if (el.cfgHotkey && !state.config?.hotkey && !el.cfgHotkey.dataset.value) {
      el.cfgHotkey.textContent = dict.not_set;
    }
    if (el.cfgReplaceHotkey && !(el.cfgReplaceHotkey.dataset.value ?? state.config?.replace_hotkey)) {
      el.cfgReplaceHotkey.textContent = dict.not_set;
    }

    updateLangTriggerLabels();
    renderQuickChips();
    renderSettingsShortcuts();
    if (!state.lastTranslation) {
      el.modeTag.textContent = tr("mode_ready");
      el.outputText.innerHTML = `<span class="placeholder-text">${tr("output_placeholder")}</span>`;
    } else {
      updateModeTag();
    }
  }

  function updateModeTag() {
    if (!state.lastTranslation) {
      el.modeTag.textContent = tr("mode_ready");
      el.modeTag.className = "mode-tag";
      return;
    }
    const srcName = langDisplayName(state.detectedSource || state.manualSource);
    const dstCode = state.manualTarget || state.config?.target_lang || "en";
    const dstName = langDisplayName(state.lastTargetLang || dstCode);
    const arrow = I18N[state.uiLang]?.dir === "rtl" ? "←" : "→";
    if (state.lastMode === "to_native") {
      el.modeTag.textContent = `${tr("mode_read")} · ${srcName} ${arrow} ${dstName}`;
      el.modeTag.className = "mode-tag mode-to-native";
    } else if (state.lastMode === "from_native") {
      const autoHint = state.config?.auto_replace_when_native && state.config?.enable_replace_action
        ? ` · ${tr("auto_replace_badge")}`
        : "";
      el.modeTag.textContent = `${tr("mode_write")} · ${srcName} ${arrow} ${dstName}${autoHint}`;
      el.modeTag.className = "mode-tag mode-from-native";
    } else {
      el.modeTag.textContent = `${tr("mode_manual")} · ${srcName} ${arrow} ${dstName}`;
      el.modeTag.className = "mode-tag";
    }
  }

  function syncWindowHeight() {
    requestAnimationFrame(() => {
      const rect = el.popover.getBoundingClientRect();
      const total = Math.ceil(rect.height + 20);
      invoke("set_window_height", { height: total }).catch(() => {});
    });
  }

  function updateLangTriggerLabels() {
    if (state.manualSource && state.manualSource !== "auto") {
      el.sourceLangLabel.textContent = langDisplayName(state.manualSource);
    } else if (state.detectedSource && state.detectedSource !== "auto") {
      el.sourceLangLabel.textContent = langDisplayName(state.detectedSource);
    } else {
      el.sourceLangLabel.textContent = tr("auto_detect");
    }

    el.targetLangLabel.textContent = state.manualTarget
      ? langDisplayName(state.manualTarget)
      : tr("smart_auto");

    el.cfgNativeLangLabel.textContent = langDisplayName(state.draftNativeLang);
    el.cfgTargetLangLabel.textContent = langDisplayName(state.draftTargetLang);
  }

  function activeShortcuts() {
    if (state.activeTab === "settings") return state.draftLangShortcuts;
    return state.config?.lang_shortcuts?.length
      ? state.config.lang_shortcuts
      : DEFAULT_LANG_SHORTCUTS;
  }

  function renderQuickChips() {
    const list = state.config?.lang_shortcuts?.length
      ? state.config.lang_shortcuts
      : DEFAULT_LANG_SHORTCUTS;
    const activeTarget = state.manualTarget || "";
    el.quickLangChips.innerHTML = "";

    const autoChip = document.createElement("button");
    autoChip.type = "button";
    autoChip.className = `lang-chip${activeTarget === "" ? " is-active" : ""}`;
    autoChip.textContent = tr("smart_auto");
    autoChip.addEventListener("click", () => {
      state.manualTarget = null;
      updateLangTriggerLabels();
      renderQuickChips();
      triggerTranslate(true);
    });
    el.quickLangChips.appendChild(autoChip);

    for (const item of list) {
      const chip = document.createElement("button");
      chip.type = "button";
      chip.className = `lang-chip${activeTarget === item.code ? " is-active" : ""}`;
      chip.title = `${langDisplayName(item.code)}${item.shortcut ? ` (${item.shortcut})` : ""}`;

      const nameSpan = document.createElement("span");
      nameSpan.textContent = langChipLabel(item.code);
      chip.appendChild(nameSpan);

      if (item.shortcut) {
        const k = document.createElement("span");
        k.className = "chip-kbd";
        k.textContent = item.shortcut.replace("Alt+", "A").replace("Ctrl+", "C").replace("Shift+", "S");
        chip.appendChild(k);
      }

      chip.addEventListener("click", () => selectTargetLanguage(item.code));
      el.quickLangChips.appendChild(chip);
    }
  }

  function selectTargetLanguage(code) {
    state.manualTarget = code === "auto" ? null : code;
    updateLangTriggerLabels();
    renderQuickChips();
    triggerTranslate(true);
  }

  // ── Settings Language Shortcuts Manager ────────────────────────
  function renderSettingsShortcuts() {
    el.langShortcutsList.innerHTML = "";
    state.draftLangShortcuts.forEach((item, idx) => {
      const card = document.createElement("div");
      card.className = "shortcut-card";

      const name = document.createElement("span");
      name.className = "shortcut-lang-name";
      name.textContent = langChipLabel(item.code);
      name.title = langDisplayName(item.code);

      const pill = document.createElement("button");
      pill.type = "button";
      pill.className = `shortcut-key-pill${state.recordingShortcutIdx === idx ? " is-recording" : ""}`;
      pill.textContent = state.recordingShortcutIdx === idx
        ? tr("press_keys")
        : item.shortcut || tr("not_set");
      pill.title = tr("hotkey_hint");
      pill.setAttribute("aria-label", `${langDisplayName(item.code)} — ${tr("hotkey_hint")}`);
      pill.addEventListener("click", () => {
        stopRecording();
        state.recordingShortcutIdx = idx;
        renderSettingsShortcuts();
      });

      const del = document.createElement("button");
      del.type = "button";
      del.className = "shortcut-remove";
      del.textContent = "×";
      del.setAttribute("aria-label", `${tr("remove")} ${langDisplayName(item.code)}`);
      del.addEventListener("click", () => {
        state.draftLangShortcuts.splice(idx, 1);
        renderSettingsShortcuts();
        syncWindowHeight();
      });

      card.append(name, pill, del);
      el.langShortcutsList.appendChild(card);
    });
  }

  // ── Searchable Paginated Language Picker (Zero Scrollbar!) ─────
  function openLangPicker(mode, triggerEl = null) {
    state.pickerMode = mode;
    state.pickerReturnFocus = triggerEl || document.activeElement;
    state.pickerPage = 0;
    state.pickerFocusIdx = 0;
    el.langSearchInput.value = "";

    const titles = {
      source: tr("pick_source"),
      target: tr("pick_target"),
      cfg_native: tr("pick_native"),
      cfg_target: tr("pick_write_target"),
      add_shortcut: tr("pick_shortcut_lang"),
    };
    el.langPickerTitle.textContent = titles[mode] || "";
    el.langPickerOverlay.hidden = false;
    renderPickerList();
    setTimeout(() => el.langSearchInput.focus(), 10);
    syncWindowHeight();
  }

  function closeLangPicker() {
    el.langPickerOverlay.hidden = true;
    state.pickerMode = null;
    const ret = state.pickerReturnFocus;
    state.pickerReturnFocus = null;
    if (ret && typeof ret.focus === "function") {
      setTimeout(() => ret.focus(), 10);
    }
    syncWindowHeight();
  }

  function buildPickerCandidates() {
    const q = el.langSearchInput.value.trim().toLowerCase();
    const out = [];

    if (state.pickerMode === "source") {
      const autoLabel = tr("auto_detect");
      if (!q || autoLabel.toLowerCase().includes(q) || "auto".includes(q)) {
        out.push({ code: "auto", label: autoLabel, sub: "auto" });
      }
    } else if (state.pickerMode === "target") {
      const smartLabel = tr("smart_auto");
      if (!q || smartLabel.toLowerCase().includes(q) || "auto".includes(q) || "smart".includes(q)) {
        out.push({ code: "auto", label: smartLabel, sub: "auto" });
      }
    }

    for (const l of state.languages) {
      if (state.pickerMode === "add_shortcut" && state.draftLangShortcuts.some((s) => s.code === l.code)) {
        continue;
      }
      const hay = `${l.code} ${l.name_en} ${l.name_native} ${l.name_fa}`.toLowerCase();
      if (!q || hay.includes(q)) {
        out.push({
          code: l.code,
          label: `${langDisplayName(l.code)}${l.name_native !== langDisplayName(l.code) ? ` · ${l.name_native}` : ""}`,
          sub: l.code,
        });
      }
    }
    return out;
  }

  function currentPickerSelection() {
    if (state.pickerMode === "source") return state.manualSource || "auto";
    if (state.pickerMode === "target") return state.manualTarget || "auto";
    if (state.pickerMode === "cfg_native") return state.draftNativeLang;
    if (state.pickerMode === "cfg_target") return state.draftTargetLang;
    return "";
  }

  function applyPickerSelection(code) {
    if (state.pickerMode === "source") {
      state.manualSource = code;
      updateLangTriggerLabels();
      triggerTranslate(true);
    } else if (state.pickerMode === "target") {
      selectTargetLanguage(code);
    } else if (state.pickerMode === "cfg_native") {
      state.draftNativeLang = code;
      updateLangTriggerLabels();
    } else if (state.pickerMode === "cfg_target") {
      state.draftTargetLang = code;
      updateLangTriggerLabels();
    } else if (state.pickerMode === "add_shortcut") {
      const nextNum = state.draftLangShortcuts.length + 1;
      const defaultKey = nextNum <= 9 ? `Alt+${nextNum}` : "";
      state.draftLangShortcuts.push({ code, shortcut: defaultKey });
      renderSettingsShortcuts();
    }
    closeLangPicker();
  }

  function renderPickerList() {
    state.pickerMatches = buildPickerCandidates();
    const totalPages = Math.max(1, Math.ceil(state.pickerMatches.length / PAGE_SIZE));
    if (state.pickerPage >= totalPages) state.pickerPage = totalPages - 1;
    if (state.pickerPage < 0) state.pickerPage = 0;

    const start = state.pickerPage * PAGE_SIZE;
    const pageItems = state.pickerMatches.slice(start, start + PAGE_SIZE);
    if (state.pickerFocusIdx >= pageItems.length) state.pickerFocusIdx = Math.max(0, pageItems.length - 1);

    const selected = currentPickerSelection();
    el.langPickerList.innerHTML = "";

    if (pageItems.length === 0) {
      const empty = document.createElement("div");
      empty.className = "picker-empty";
      empty.textContent = tr("no_lang_found");
      el.langPickerList.appendChild(empty);
    } else {
      pageItems.forEach((item, idx) => {
        const btn = document.createElement("button");
        btn.type = "button";
        btn.setAttribute("role", "option");
        btn.setAttribute("aria-selected", String(item.code === selected));
        btn.className = `picker-item${item.code === selected ? " is-selected" : ""}${idx === state.pickerFocusIdx ? " is-focused" : ""}`;

        const lbl = document.createElement("span");
        lbl.textContent = item.label;
        const sub = document.createElement("span");
        sub.className = "picker-item-sub";
        sub.textContent = item.sub;

        btn.append(lbl, sub);
        btn.addEventListener("click", () => applyPickerSelection(item.code));
        el.langPickerList.appendChild(btn);
      });
    }

    el.pickerPageInfo.textContent = `${state.pickerPage + 1} / ${totalPages}`;
    el.pickerPrevBtn.disabled = state.pickerPage === 0;
    el.pickerNextBtn.disabled = state.pickerPage >= totalPages - 1;
  }

  // ── Tabs & Translation Core ────────────────────────────────────
  function switchTab(tab) {
    state.activeTab = tab;
    const isSettings = tab === "settings";
    el.tabTranslate.classList.toggle("is-active", !isSettings);
    el.tabSettings.classList.toggle("is-active", isSettings);
    el.tabTranslate.setAttribute("aria-selected", String(!isSettings));
    el.tabSettings.setAttribute("aria-selected", String(isSettings));
    el.segmented.classList.toggle("at-settings", isSettings);

    el.viewTranslate.hidden = isSettings;
    el.viewSettings.hidden = !isSettings;
    el.viewTranslate.classList.toggle("is-active", !isSettings);
    el.viewSettings.classList.toggle("is-active", isSettings);

    if (isSettings) {
      fillSettingsForm();
    } else {
      renderQuickChips();
      setTimeout(() => el.sourceInput.focus(), 20);
    }
    syncWindowHeight();
  }

  function updateReplaceButtonVisibility() {
    const enabled = Boolean(state.config?.enable_replace_action);
    el.btnReplace.hidden = !enabled;
    el.btnReplace.disabled = !state.lastTranslation;
  }

  function renderResult(res) {
    state.lastTranslation = res.translated_text;
    state.detectedSource = res.detected_source_lang;
    state.lastTargetLang = res.target_lang;
    state.lastMode = res.mode;

    el.outputSurface.classList.remove("is-loading");
    el.errorCaption.hidden = true;
    el.outputText.textContent = res.translated_text;
    el.outputText.setAttribute("dir", isRtlLang(res.target_lang) ? "rtl" : "ltr");

    updateLangTriggerLabels();
    el.sourceLangBtn.classList.toggle(
      "is-native",
      res.detected_source_lang === state.config?.native_lang
    );

    updateModeTag();

    const providerLabel =
      res.provider === "gemini" ? tr("provider_gemini")
        : res.provider === "openai_compatible" ? tr("provider_ai")
          : tr("provider_google");
    el.metaCaption.textContent = res.from_cache
      ? `${tr("err_cache")} · <1ms`
      : `${providerLabel} · ${res.latency_ms}ms`;

    el.btnCopy.disabled = false;
    updateReplaceButtonVisibility();
    syncWindowHeight();
  }

  function renderError(msg) {
    el.outputSurface.classList.remove("is-loading");
    el.errorCaption.textContent = msg;
    el.errorCaption.hidden = false;
    el.metaCaption.textContent = "";
    syncWindowHeight();
  }

  function resetOutput() {
    state.lastTranslation = "";
    state.detectedSource = null;
    state.lastMode = null;
    el.outputSurface.classList.remove("is-loading");
    el.outputText.innerHTML = `<span class="placeholder-text">${tr("output_placeholder")}</span>`;
    el.outputText.setAttribute("dir", "auto");
    el.sourceLangBtn.classList.remove("is-native");
    updateLangTriggerLabels();
    el.modeTag.textContent = tr("mode_ready");
    el.modeTag.className = "mode-tag";
    el.metaCaption.textContent = "";
    el.errorCaption.hidden = true;
    el.btnCopy.disabled = true;
    updateReplaceButtonVisibility();
  }

  async function triggerTranslate(immediate = false) {
    clearTimeout(state.debounceTimer);
    const text = el.sourceInput.value.trim();
    el.btnClear.hidden = text.length === 0;

    if (!text) {
      resetOutput();
      return;
    }

    const run = async () => {
      const seq = ++state.requestSeq;
      el.outputSurface.classList.add("is-loading");
      el.errorCaption.hidden = true;

      try {
        const res = await invoke("translate_text", {
          request: {
            text,
            source_lang: state.manualSource || "auto",
            target_lang: state.manualTarget || "auto",
            tone: null,
          },
        });
        if (seq !== state.requestSeq) return;
        renderResult(res);
      } catch (err) {
        if (seq !== state.requestSeq) return;
        renderError(typeof err === "string" ? err : String(err));
      }
    };

    if (immediate) {
      await run();
    } else {
      state.debounceTimer = setTimeout(run, 550);
    }
  }

  async function doCopy() {
    if (!state.lastTranslation) return;
    try {
      await invoke("copy_to_clipboard", { text: state.lastTranslation });
      el.btnCopy.classList.add("is-copied");
      el.copyLabel.textContent = tr("copied");
      setTimeout(() => {
        el.btnCopy.classList.remove("is-copied");
        el.copyLabel.textContent = tr("copy");
      }, 1100);
    } catch (_) {}
  }

  async function doReplace() {
    if (!state.lastTranslation || !state.config?.enable_replace_action) return;
    try {
      await invoke("replace_in_source_app", { text: state.lastTranslation });
    } catch (err) {
      renderError(typeof err === "string" ? err : String(err));
    }
  }

  // ── Settings Form ──────────────────────────────────────────────
  function updateProviderUI(provider) {
    state.selectedProvider = provider;
    for (const btn of el.providerSegments.querySelectorAll(".segmented-btn")) {
      const active = btn.dataset.provider === provider;
      btn.classList.toggle("is-active", active);
      btn.setAttribute("aria-checked", String(active));
    }
    el.googleInfo.hidden = provider !== "google_free";
    el.geminiFields.hidden = provider !== "gemini";
    el.openaiFields.hidden = provider !== "openai_compatible";
    el.toneRow.hidden = provider === "google_free";
    syncWindowHeight();
  }

  function fillSettingsForm() {
    const cfg = state.config;
    if (!cfg) return;
    state.draftNativeLang = cfg.native_lang || "fa";
    state.draftTargetLang = cfg.target_lang || "en";
    state.draftLangShortcuts = (cfg.lang_shortcuts?.length ? cfg.lang_shortcuts : DEFAULT_LANG_SHORTCUTS)
      .map((s) => ({ ...s }));

    el.cfgUiLang.value = cfg.ui_lang || "fa";
    el.cfgTheme.value = cfg.theme || "system";
    applyStyle(cfg.ui_style || "apple");
    el.cfgAutoHide.checked = Boolean(cfg.auto_hide_on_blur);
    el.cfgLaunchStartup.checked = Boolean(cfg.launch_at_startup);
    el.cfgHotkey.textContent = cfg.hotkey || tr("not_set");
    el.cfgReplaceHotkey.textContent = cfg.replace_hotkey || tr("not_set");
    el.cfgEnableReplace.checked = Boolean(cfg.enable_replace_action);
    el.cfgAutoReplace.checked = Boolean(cfg.auto_replace_when_native);
    el.cfgAutoReplace.disabled = !cfg.enable_replace_action;
    el.cfgPreserveClipboard.checked = Boolean(cfg.preserve_clipboard);
    el.cfgGeminiKey.value = cfg.gemini_api_key || "";
    el.cfgGeminiModel.value = cfg.gemini_model || "gemini-2.5-flash-lite";
    el.cfgOpenaiUrl.value = cfg.openai_base_url || "https://api.groq.com/openai/v1";
    el.cfgOpenaiKey.value = cfg.openai_api_key || "";
    el.cfgOpenaiModel.value = cfg.openai_model || "llama-3.3-70b-versatile";
    el.cfgTone.value = cfg.tone || "natural";
    el.saveStatus.textContent = "";
    el.saveStatus.classList.remove("is-error");
    updateLangTriggerLabels();
    renderSettingsShortcuts();
    updateProviderUI(cfg.provider || "google_free");
  }

  async function saveSettings() {
    const nextCfg = {
      ...state.config,
      native_lang: state.draftNativeLang,
      target_lang: state.draftTargetLang,
      lang_shortcuts: state.draftLangShortcuts.map((s) => ({ ...s })),
      pinned_langs: state.draftLangShortcuts.map((s) => s.code),
      hotkey: el.cfgHotkey.dataset.value ?? state.config.hotkey,
      replace_hotkey: el.cfgReplaceHotkey.dataset.value ?? state.config.replace_hotkey,
      enable_replace_action: el.cfgEnableReplace.checked,
      auto_replace_when_native: el.cfgEnableReplace.checked && el.cfgAutoReplace.checked,
      preserve_clipboard: el.cfgPreserveClipboard.checked,
      provider: state.selectedProvider,
      tone: el.cfgTone.value,
      gemini_api_key: el.cfgGeminiKey.value.trim(),
      gemini_model: el.cfgGeminiModel.value.trim() || "gemini-2.5-flash-lite",
      openai_base_url: el.cfgOpenaiUrl.value.trim() || "https://api.groq.com/openai/v1",
      openai_api_key: el.cfgOpenaiKey.value.trim(),
      openai_model: el.cfgOpenaiModel.value.trim() || "llama-3.3-70b-versatile",
      theme: el.cfgTheme.value,
      ui_style: state.selectedStyle || "apple",
      ui_lang: el.cfgUiLang.value || "fa",
      auto_hide_on_blur: el.cfgAutoHide.checked,
      launch_at_startup: Boolean(el.cfgLaunchStartup.checked),
    };

    try {
      const saved = await invoke("save_config", { newConfig: nextCfg });
      state.config = saved;
      applyTheme(saved.theme);
      applyStyle(saved.ui_style);
      applyUiLang(saved.ui_lang);
      updateReplaceButtonVisibility();
      renderQuickChips();
      el.saveStatus.classList.remove("is-error");
      el.saveStatus.textContent = tr("saved");
      setTimeout(() => {
        if (el.saveStatus.textContent === tr("saved")) el.saveStatus.textContent = "";
      }, 2200);
    } catch (err) {
      el.saveStatus.classList.add("is-error");
      el.saveStatus.textContent = typeof err === "string" ? err : String(err);
    }
  }

  // Hotkey Recorder Helpers
  function startRecording(btn) {
    stopRecording();
    state.recordingField = btn;
    btn.classList.add("is-recording");
    btn.textContent = tr("press_keys");
  }

  function stopRecording() {
    if (state.recordingField) {
      const btn = state.recordingField;
      btn.classList.remove("is-recording");
      const field = btn.dataset.field;
      const val = btn.dataset.value ?? state.config?.[field] ?? "";
      btn.textContent = val || tr("not_set");
      state.recordingField = null;
    }
    if (state.recordingShortcutIdx !== null) {
      state.recordingShortcutIdx = null;
      renderSettingsShortcuts();
    }
  }

  function formatKeyEvent(e, allowSingle = false) {
    const mods = [];
    if (e.ctrlKey) mods.push("Ctrl");
    if (e.altKey) mods.push("Alt");
    if (e.shiftKey) mods.push("Shift");
    if (e.metaKey) mods.push("Super");

    if (["Control", "Alt", "Shift", "Meta"].includes(e.key)) return null;

    let key = e.code || e.key;
    if (key.startsWith("Key")) key = key.slice(3);
    else if (key.startsWith("Digit")) key = key.slice(5);
    else if (key === "Space") key = "Space";
    else if (key.length === 1) key = key.toUpperCase();

    if (!allowSingle && mods.length === 0) return null;
    return [...mods, key].join("+");
  }

  // ── Event Binding ──────────────────────────────────────────────
  function bindEvents() {
    el.tabTranslate.addEventListener("click", () => switchTab("translate"));
    el.tabSettings.addEventListener("click", () => switchTab("settings"));
    el.btnClose.addEventListener("click", () => invoke("hide_window").catch(() => {}));

    el.segmented.addEventListener("keydown", (e) => {
      if (e.key === "ArrowLeft" || e.key === "ArrowRight") {
        e.preventDefault();
        const next = state.activeTab === "translate" ? "settings" : "translate";
        switchTab(next);
        (next === "settings" ? el.tabSettings : el.tabTranslate).focus();
      }
    });

    // Searchable pickers (passing invoker for focus return)
    el.sourceLangBtn.addEventListener("click", () => openLangPicker("source", el.sourceLangBtn));
    el.targetLangBtn.addEventListener("click", () => openLangPicker("target", el.targetLangBtn));
    el.cfgNativeLangBtn.addEventListener("click", () => openLangPicker("cfg_native", el.cfgNativeLangBtn));
    el.cfgTargetLangBtn.addEventListener("click", () => openLangPicker("cfg_target", el.cfgTargetLangBtn));
    el.btnAddLangShortcut.addEventListener("click", () => openLangPicker("add_shortcut", el.btnAddLangShortcut));
    el.closeLangPicker.addEventListener("click", closeLangPicker);
    el.langPickerOverlay.addEventListener("click", (e) => {
      if (e.target === el.langPickerOverlay) closeLangPicker();
    });
    el.langSearchInput.addEventListener("input", () => {
      state.pickerPage = 0;
      state.pickerFocusIdx = 0;
      renderPickerList();
    });
    el.pickerPrevBtn.addEventListener("click", () => {
      state.pickerPage--;
      state.pickerFocusIdx = 0;
      renderPickerList();
    });
    el.pickerNextBtn.addEventListener("click", () => {
      state.pickerPage++;
      state.pickerFocusIdx = 0;
      renderPickerList();
    });

    el.sourceInput.addEventListener("input", () => triggerTranslate(false));
    el.sourceInput.addEventListener("keydown", (e) => {
      if (e.key === "Enter" && !e.shiftKey && !e.ctrlKey && !e.metaKey) {
        e.preventDefault();
        triggerTranslate(true);
      }
    });
    el.btnClear.addEventListener("click", () => {
      el.sourceInput.value = "";
      el.btnClear.hidden = true;
      resetOutput();
      el.sourceInput.focus();
    });

    el.btnSwap.addEventListener("click", () => {
      if (!state.lastTranslation) return;
      const prevSource = state.manualSource !== "auto" ? state.manualSource : state.detectedSource;
      el.sourceInput.value = state.lastTranslation;
      state.manualSource = "auto";
      state.manualTarget = prevSource && prevSource !== "auto" ? prevSource : state.config?.native_lang;
      updateLangTriggerLabels();
      renderQuickChips();
      triggerTranslate(true);
    });

    el.btnCopy.addEventListener("click", doCopy);
    el.btnReplace.addEventListener("click", doReplace);

    // Settings live controls
    el.cfgEnableReplace.addEventListener("change", () => {
      el.cfgAutoReplace.disabled = !el.cfgEnableReplace.checked;
      if (!el.cfgEnableReplace.checked) el.cfgAutoReplace.checked = false;
    });
    el.cfgTheme.addEventListener("change", () => applyTheme(el.cfgTheme.value));
    el.cfgUiLang.addEventListener("change", () => {
      applyUiLang(el.cfgUiLang.value);
      syncWindowHeight();
    });

    const styleBtns = Array.from(el.styleSegments.querySelectorAll(".style-opt"));
    for (const btn of styleBtns) {
      btn.addEventListener("click", () => {
        applyStyle(btn.dataset.style);
        syncWindowHeight();
      });
    }
    el.styleSegments.addEventListener("keydown", (e) => {
      if (e.key !== "ArrowLeft" && e.key !== "ArrowRight") return;
      e.preventDefault();
      const idx = styleBtns.findIndex((b) => b.dataset.style === state.selectedStyle);
      const isRtl = I18N[state.uiLang]?.dir === "rtl";
      const step = (e.key === "ArrowLeft") === isRtl ? 1 : -1;
      const targetBtn = styleBtns[(idx + step + styleBtns.length) % styleBtns.length];
      applyStyle(targetBtn.dataset.style);
      targetBtn.focus();
      syncWindowHeight();
    });

    for (const btn of el.providerSegments.querySelectorAll(".segmented-btn")) {
      btn.addEventListener("click", () => updateProviderUI(btn.dataset.provider));
    }

    el.cfgHotkey.addEventListener("click", () => startRecording(el.cfgHotkey));
    el.cfgReplaceHotkey.addEventListener("click", () => startRecording(el.cfgReplaceHotkey));
    el.clearReplaceHotkey.addEventListener("click", () => {
      el.cfgReplaceHotkey.dataset.value = "";
      el.cfgReplaceHotkey.textContent = tr("not_set");
    });

    el.btnClearCache.addEventListener("click", async () => {
      await invoke("clear_cache").catch(() => {});
      el.saveStatus.classList.remove("is-error");
      el.saveStatus.textContent = tr("cache_cleared");
      setTimeout(() => (el.saveStatus.textContent = ""), 1600);
    });

    el.btnSaveSettings.addEventListener("click", saveSettings);

    // Keyboard controller (recording, picker nav, target-language shortcuts, global popup keys)
    document.addEventListener("keydown", (e) => {
      // 1. Recording global hotkey
      if (state.recordingField) {
        e.preventDefault();
        e.stopPropagation();
        if (e.key === "Escape") { stopRecording(); return; }
        const combo = formatKeyEvent(e, false);
        if (combo) {
          state.recordingField.dataset.value = combo;
          state.recordingField.textContent = combo;
          state.recordingField.classList.remove("is-recording");
          state.recordingField = null;
        }
        return;
      }

      // 2. Recording per-language target shortcut
      if (state.recordingShortcutIdx !== null) {
        e.preventDefault();
        e.stopPropagation();
        if (e.key === "Escape") { stopRecording(); return; }
        const combo = formatKeyEvent(e, false);
        if (combo) {
          state.draftLangShortcuts.forEach((s, i) => {
            if (i !== state.recordingShortcutIdx && s.shortcut.toLowerCase() === combo.toLowerCase()) {
              s.shortcut = "";
            }
          });
          state.draftLangShortcuts[state.recordingShortcutIdx].shortcut = combo;
          state.recordingShortcutIdx = null;
          renderSettingsShortcuts();
        }
        return;
      }

      // 3. Searchable picker keyboard nav + focus trap
      if (!el.langPickerOverlay.hidden) {
        if (e.key === "Tab") {
          const focusables = Array.from(
            el.langPickerOverlay.querySelectorAll("button:not(:disabled), input:not(:disabled)")
          ).filter((n) => n.offsetParent !== null);
          if (focusables.length > 0) {
            const first = focusables[0];
            const last = focusables[focusables.length - 1];
            if (e.shiftKey && document.activeElement === first) {
              e.preventDefault(); last.focus();
            } else if (!e.shiftKey && document.activeElement === last) {
              e.preventDefault(); first.focus();
            }
          }
          return;
        }
        if (e.key === "Escape") {
          e.preventDefault();
          closeLangPicker();
          return;
        }
        const totalPages = Math.max(1, Math.ceil(state.pickerMatches.length / PAGE_SIZE));
        const pageLen = Math.min(PAGE_SIZE, state.pickerMatches.length - state.pickerPage * PAGE_SIZE);
        if (e.key === "ArrowDown" && pageLen > 0) {
          e.preventDefault();
          state.pickerFocusIdx = (state.pickerFocusIdx + 1) % pageLen;
          renderPickerList();
        } else if (e.key === "ArrowUp" && pageLen > 0) {
          e.preventDefault();
          state.pickerFocusIdx = (state.pickerFocusIdx - 1 + pageLen) % pageLen;
          renderPickerList();
        } else if (e.key === "PageDown" && state.pickerPage < totalPages - 1) {
          e.preventDefault();
          state.pickerPage++; state.pickerFocusIdx = 0; renderPickerList();
        } else if (e.key === "PageUp" && state.pickerPage > 0) {
          e.preventDefault();
          state.pickerPage--; state.pickerFocusIdx = 0; renderPickerList();
        } else if (e.key === "Enter" && pageLen > 0) {
          e.preventDefault();
          const chosen = state.pickerMatches[state.pickerPage * PAGE_SIZE + state.pickerFocusIdx];
          if (chosen) applyPickerSelection(chosen.code);
        }
        return;
      }

      // 4. Target-language quick shortcuts inside Translate view (e.g. Alt+1, Alt+2, ...)
      if (state.activeTab === "translate") {
        const combo = formatKeyEvent(e, false);
        if (combo) {
          const hit = activeShortcuts().find(
            (s) => s.shortcut && s.shortcut.toLowerCase() === combo.toLowerCase()
          );
          if (hit) {
            e.preventDefault();
            selectTargetLanguage(hit.code);
            return;
          }
        }
      }

      if (e.key === "Escape") {
        invoke("hide_window").catch(() => {});
      } else if ((e.ctrlKey || e.metaKey) && e.key === "Enter" && state.activeTab === "translate") {
        e.preventDefault();
        if (state.config?.enable_replace_action && state.lastTranslation) doReplace();
        else doCopy();
      }
    });
  }

  async function init() {
    bindEvents();
    try {
      const [langs, cfg] = await Promise.all([
        invoke("get_languages"),
        invoke("get_config"),
      ]);
      state.languages = langs;
      state.config = cfg;
    } catch (_) {
      state.languages = [
        { code: "fa", name_en: "Persian", name_native: "فارسی", name_fa: "فارسی", rtl: true },
        { code: "en", name_en: "English", name_native: "English", name_fa: "انگلیسی", rtl: false },
        { code: "ckb", name_en: "Kurdish (Sorani)", name_native: "کوردی (سۆرانی)", name_fa: "کوردی (سورانی)", rtl: true },
        { code: "ku", name_en: "Kurdish (Kurmanji)", name_native: "Kurdî (Kurmancî)", name_fa: "کوردی (کورمانجی)", rtl: false },
      ];
      state.config = {
        native_lang: "fa",
        target_lang: "en",
        hotkey: "Alt+Shift+Q",
        replace_hotkey: "",
        enable_replace_action: true,
        auto_replace_when_native: false,
        preserve_clipboard: true,
        provider: "google_free",
        tone: "natural",
        theme: "system",
        ui_style: "apple",
        ui_lang: "fa",
        auto_hide_on_blur: true,
        launch_at_startup: false,
        lang_shortcuts: DEFAULT_LANG_SHORTCUTS,
      };
    }

    state.draftNativeLang = state.config.native_lang || "fa";
    state.draftTargetLang = state.config.target_lang || "en";
    state.draftLangShortcuts = (state.config.lang_shortcuts?.length
      ? state.config.lang_shortcuts
      : DEFAULT_LANG_SHORTCUTS).map((s) => ({ ...s }));

    populateUiLangSelect();
    applyTheme(state.config.theme);
    applyStyle(state.config.ui_style || "apple");
    applyUiLang(state.config.ui_lang || "fa");
    updateReplaceButtonVisibility();
    syncWindowHeight();

    await listen("open-view", (event) => {
      switchTab(event.payload === "settings" ? "settings" : "translate");
    });

    await listen("hotkey-triggered", (event) => {
      closeLangPicker();
      switchTab("translate");
      state.manualSource = "auto";
      state.manualTarget = null;
      updateLangTriggerLabels();
      renderQuickChips();
      const text = event.payload?.text || "";
      el.sourceInput.value = text;
      el.btnClear.hidden = !text;
      if (text) triggerTranslate(true);
      else {
        resetOutput();
        setTimeout(() => el.sourceInput.focus(), 20);
      }
      syncWindowHeight();
    });

    await listen("hotkey-result", (event) => {
      closeLangPicker();
      switchTab("translate");
      state.manualSource = "auto";
      state.manualTarget = null;
      updateLangTriggerLabels();
      renderQuickChips();
      el.sourceInput.value = event.payload?.text || "";
      el.btnClear.hidden = !el.sourceInput.value;
      if (event.payload?.result) renderResult(event.payload.result);
    });

    await listen("hotkey-error", (event) => {
      closeLangPicker();
      switchTab("translate");
      el.sourceInput.value = event.payload?.text || "";
      el.btnClear.hidden = !el.sourceInput.value;
      renderError(event.payload?.error || tr("err_generic"));
    });
  }

  init();
})();
