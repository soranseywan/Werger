/* ═══════════════════════════════════════════════════════════════
   Werger — Frontend Controller
   • 4-language UI i18n (fa, en, ckb, ku) with live RTL/LTR flip
   • Searchable language picker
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
  const DEFAULT_UI_LANG = "en";
  const LOCALES = window.WERGER_LOCALES || [{ code: "en", label: "English", dir: "ltr" }];

  const DEFAULT_LANG_SHORTCUTS = [
    { code: "en", shortcut: "Alt+1" },
    { code: "fa", shortcut: "Alt+2" },
    { code: "ckb", shortcut: "Alt+3" },
    { code: "ku", shortcut: "Alt+4" },
  ];

  const state = {
    languages: [],
    langMap: new Map(),
    config: null,
    update: { phase: "idle" },
    activeTab: "translate",
    quickSettings: false,
    manualSource: "auto", // "auto" or ISO code
    manualTarget: null,   // null => smart dual-mode
    detectedSource: null,
    lastTranslation: "",
    lastMode: null,
    debounceTimer: null,
    heightRaf: null,
    lastWindowHeight: 0,
    requestSeq: 0,
    recordingField: null,       // "hotkey" | "replace_hotkey"
    recordingShortcutIdx: null, // index in draftLangShortcuts
    selectedProvider: "google_free",
    selectedStyle: "apple",
    uiLang: DEFAULT_UI_LANG,
    draftNativeLang: "fa",
    draftLangShortcuts: [],
    // Searchable picker state
    pickerMode: null, // "source" | "target" | "cfg_native" | "add_shortcut"
    pickerFocusIdx: 0,
    pickerMatches: [],
  };

  const el = {
    popover: document.getElementById("popover"),
    viewTranslate: document.getElementById("viewTranslate"),
    viewSettings: document.getElementById("viewSettings"),
    settingsTabs: document.getElementById("settingsTabs"),
    settingsTitle: document.getElementById("settingsTitle"),
    hotkeyStatus: document.getElementById("hotkeyStatus"),
    btnClose: document.getElementById("btnClose"),
    btnQuickSettings: document.getElementById("btnQuickSettings"),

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
    cfgAutoInstallUpdates: document.getElementById("cfgAutoInstallUpdates"),
    cfgUpdateEndpoint: document.getElementById("cfgUpdateEndpoint"),
    updateInstalled: document.getElementById("updateInstalled"),
    updateStatus: document.getElementById("updateStatus"),
    updateDetails: document.getElementById("updateDetails"),
    updateNotes: document.getElementById("updateNotes"),
    btnCheckUpdates: document.getElementById("btnCheckUpdates"),
    btnInstallUpdate: document.getElementById("btnInstallUpdate"),
    btnUpdateLater: document.getElementById("btnUpdateLater"),
    cfgLaunchStartup: document.getElementById("cfgLaunchStartup"),
    cfgNativeLangBtn: document.getElementById("cfgNativeLangBtn"),
    cfgNativeLangLabel: document.getElementById("cfgNativeLangLabel"),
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
    openrouterFields: document.getElementById("openrouterFields"),
    cfgOpenrouterKey: document.getElementById("cfgOpenrouterKey"),
    cfgOpenrouterModel: document.getElementById("cfgOpenrouterModel"),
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
  };

  function tr(key) {
    return I18N[state.uiLang]?.[key] ?? I18N.fa?.[key] ?? key;
  }

  function indexLanguages(langs) {
    state.languages = langs;
    state.langMap = new Map();
    for (const l of langs) {
      l._hay = `${l.code} ${l.name_en} ${l.name_native} ${l.name_fa}`.toLowerCase();
      state.langMap.set(l.code, l);
    }
  }

  function langInfo(code) {
    return state.langMap.get(code) || null;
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
      btn.tabIndex = active ? 0 : -1;
    }
  }

  function applyUiLang(uiLang) {
    const code = I18N[uiLang] ? uiLang : DEFAULT_UI_LANG;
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
    el.btnQuickSettings.setAttribute("aria-label", dict.quick_settings);
    el.btnQuickSettings.title = dict.quick_settings;
    el.btnSwap.setAttribute("aria-label", dict.swap_title);
    el.btnSwap.title = dict.swap_title;
    el.quickLangChips.setAttribute("aria-label", dict.quick_langs_label);
    el.styleSegments.setAttribute("aria-label", dict.style_group_label);
    el.providerSegments.setAttribute("aria-label", dict.grp_engine);
    el.copyLabel.textContent = dict.copy;
    el.langSearchInput.placeholder = dict.search_lang_placeholder;
    el.langSearchInput.setAttribute("aria-label", dict.search_lang_placeholder);
    el.clearReplaceHotkey.setAttribute("aria-label", dict.clear);
    el.closeLangPicker.setAttribute("aria-label", dict.close);
    el.sourceInput.setAttribute("aria-label", dict.source_aria);
    document.title = dict.app_title;
    renderUpdateStatus();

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
      el.modeTag.textContent = `${srcName} ${arrow} ${dstName}`;
      el.modeTag.className = "mode-tag mode-to-native";
    } else if (state.lastMode === "from_native") {
      const autoHint = state.config?.auto_replace_when_native && state.config?.enable_replace_action
        ? ` · ${tr("auto_replace_badge")}`
        : "";
      el.modeTag.textContent = `${srcName} ${arrow} ${dstName}${autoHint}`;
      el.modeTag.className = "mode-tag mode-from-native";
    } else {
      el.modeTag.textContent = `${tr("mode_manual")} · ${srcName} ${arrow} ${dstName}`;
      el.modeTag.className = "mode-tag";
    }
  }

  function syncWindowHeight() {
    if (state.heightRaf !== null) cancelAnimationFrame(state.heightRaf);
    state.heightRaf = requestAnimationFrame(() => {
      state.heightRaf = null;
      const total = Math.round(el.popover.offsetHeight + 20);
      if (Math.abs(total - state.lastWindowHeight) < 2) return;
      state.lastWindowHeight = total;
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
    const scrollTop = el.langShortcutsList.scrollTop;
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
    el.langShortcutsList.scrollTop = scrollTop;
  }

  // ── Searchable Language Picker ────────────────────────────────
  function openLangPicker(mode, triggerEl = null) {
    state.pickerMode = mode;
    state.pickerReturnFocus = triggerEl || document.activeElement;
    state.pickerFocusIdx = 0;
    el.langSearchInput.value = "";

    const titles = {
      source: tr("pick_source"),
      target: tr("pick_target"),
      cfg_native: tr("pick_native"),
      add_shortcut: tr("pick_shortcut_lang"),
    };
    el.langPickerTitle.textContent = titles[mode] || "";
    el.langPickerOverlay.hidden = false;
    renderPickerList();
    setTimeout(() => el.langSearchInput.focus(), 10);
    syncWindowHeight();
  }

  function closeLangPicker() {
    if (!state.pickerMode && el.langPickerOverlay.hidden) return;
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
      if (!q || (l._hay || "").includes(q)) {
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
    } else if (state.pickerMode === "add_shortcut") {
      const nextNum = state.draftLangShortcuts.length + 1;
      const defaultKey = nextNum <= 9 ? `Alt+${nextNum}` : "";
      state.draftLangShortcuts.push({ code, shortcut: defaultKey });
      renderSettingsShortcuts();
      el.langShortcutsList.scrollTop = el.langShortcutsList.scrollHeight;
    }
    closeLangPicker();
  }

  function renderPickerList() {
    state.pickerMatches = buildPickerCandidates();
    const selected = currentPickerSelection();
    el.langPickerList.innerHTML = "";
    el.langPickerList.scrollTop = 0;
    el.langSearchInput.removeAttribute("aria-activedescendant");

    if (state.pickerMatches.length === 0) {
      const empty = document.createElement("div");
      empty.className = "picker-empty";
      empty.textContent = tr("no_lang_found");
      el.langPickerList.appendChild(empty);
    } else {
      const frag = document.createDocumentFragment();
      state.pickerMatches.forEach((item, idx) => {
        const btn = document.createElement("button");
        btn.type = "button";
        btn.tabIndex = -1;
        btn.id = `language-option-${idx}`;
        btn.dataset.code = item.code;
        btn.setAttribute("role", "option");
        btn.setAttribute("aria-selected", String(item.code === selected));
        btn.className = `picker-item${item.code === selected ? " is-selected" : ""}`;

        const lbl = document.createElement("span");
        lbl.textContent = item.label;
        const sub = document.createElement("span");
        sub.className = "picker-item-sub";
        sub.textContent = item.sub;

        btn.append(lbl, sub);
        frag.appendChild(btn);
      });
      el.langPickerList.appendChild(frag);
      focusPickerOption(0);
    }
  }

  function focusPickerOption(index) {
    const option = el.langPickerList.children[index];
    el.langPickerList.querySelector(".is-focused")?.classList.remove("is-focused");
    state.pickerFocusIdx = index;
    option.classList.add("is-focused");
    el.langSearchInput.setAttribute("aria-activedescendant", option.id);
    option.scrollIntoView({ block: "nearest" });
  }

  // ── Tabs & Translation Core ────────────────────────────────────
  function selectSettingsTab(selected) {
    stopRecording();
    for (const tab of el.settingsTabs.querySelectorAll('[role="tab"]')) {
      const active = tab === selected;
      tab.classList.toggle("is-active", active);
      tab.setAttribute("aria-selected", String(active));
      tab.tabIndex = active ? 0 : -1;
      document.getElementById(tab.getAttribute("aria-controls")).hidden = !active;
    }
    document.body.scrollTop = 0;
    selected.focus();
    syncWindowHeight();
  }

  function switchTab(tab) {
    if (state.pickerMode) closeLangPicker();
    stopRecording();
    const isSettings = tab !== "translate";
    state.activeTab = isSettings ? "settings" : "translate";
    state.quickSettings = tab === "quick";
    el.btnQuickSettings.hidden = isSettings && !state.quickSettings;
    el.btnQuickSettings.setAttribute("aria-expanded", String(state.quickSettings));

    el.viewTranslate.hidden = isSettings;
    el.viewSettings.hidden = !isSettings;
    el.viewTranslate.classList.toggle("is-active", !isSettings);
    el.viewSettings.classList.toggle("is-active", isSettings);
    document.body.scrollTop = 0;

    if (isSettings) {
      fillSettingsForm();
      const titleKey = state.quickSettings ? "quick_settings" : "tab_settings";
      el.settingsTitle.dataset.i18n = titleKey;
      el.settingsTitle.textContent = tr(titleKey);
      for (const button of el.settingsTabs.querySelectorAll('[role="tab"]')) {
        button.hidden = state.quickSettings && !button.hasAttribute("data-quick");
      }
      selectSettingsTab(tab === "updates"
        ? document.getElementById("settingsUpdatesTab")
        : el.settingsTabs.querySelector('[role="tab"]:not([hidden])'));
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
    el.outputText.setAttribute("dir", isRtlLang(res.target_lang) ? "rtl" : "ltr");
    el.outputText.textContent = res.translated_text;
    el.outputText.scrollTop = 0;

    updateLangTriggerLabels();
    el.sourceLangBtn.classList.toggle(
      "is-native",
      res.detected_source_lang === state.config?.native_lang
    );

    updateModeTag();

    const providerLabel =
      res.provider === "gemini" ? tr("provider_gemini")
        : res.provider === "openai_compatible" ? tr("provider_ai")
          : res.provider === "google_free" ? tr("provider_google")
            : res.provider === "openrouter" ? "OpenRouter" : "";
    el.metaCaption.textContent = res.from_cache
      ? `${tr("err_cache")} · <1ms`
      : providerLabel ? `${providerLabel} · ${res.latency_ms}ms` : "";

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
      state.debounceTimer = setTimeout(run, 360);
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
      btn.tabIndex = active ? 0 : -1;
    }
    el.googleInfo.hidden = provider !== "google_free";
    el.geminiFields.hidden = provider !== "gemini";
    el.openaiFields.hidden = provider !== "openai_compatible";
    el.openrouterFields.hidden = provider !== "openrouter";
    el.toneRow.hidden = provider === "google_free";
    syncWindowHeight();
  }

  function fillSettingsForm() {
    const cfg = state.config;
    if (!cfg) return;
    state.draftNativeLang = cfg.native_lang || "fa";
    state.draftLangShortcuts = (cfg.lang_shortcuts?.length ? cfg.lang_shortcuts : DEFAULT_LANG_SHORTCUTS)
      .map((s) => ({ ...s }));

    el.cfgUiLang.value = cfg.ui_lang || DEFAULT_UI_LANG;
    el.cfgTheme.value = cfg.theme || "system";
    applyStyle(cfg.ui_style || "apple");
    el.cfgAutoHide.checked = Boolean(cfg.auto_hide_on_blur);
    el.cfgLaunchStartup.checked = Boolean(cfg.launch_at_startup);
    el.cfgAutoInstallUpdates.checked = Boolean(cfg.auto_install_updates);
    el.cfgUpdateEndpoint.value = cfg.update_endpoint || "";
    el.cfgHotkey.textContent = cfg.hotkey || tr("not_set");
    el.cfgReplaceHotkey.textContent = cfg.replace_hotkey || tr("not_set");
    delete el.cfgHotkey.dataset.value;
    delete el.cfgReplaceHotkey.dataset.value;
    el.cfgEnableReplace.checked = Boolean(cfg.enable_replace_action);
    el.cfgAutoReplace.checked = Boolean(cfg.auto_replace_when_native);
    el.cfgAutoReplace.disabled = !cfg.enable_replace_action;
    el.cfgPreserveClipboard.checked = Boolean(cfg.preserve_clipboard);
    el.cfgGeminiKey.value = cfg.gemini_api_key || "";
    el.cfgGeminiModel.value = cfg.gemini_model || "gemini-2.5-flash-lite";
    el.cfgOpenaiUrl.value = cfg.openai_base_url || "https://api.groq.com/openai/v1";
    el.cfgOpenaiKey.value = cfg.openai_api_key || "";
    el.cfgOpenaiModel.value = cfg.openai_model || "llama-3.3-70b-versatile";
    el.cfgOpenrouterKey.value = cfg.openrouter_api_key || "";
    el.cfgOpenrouterModel.value = cfg.openrouter_model || "openrouter/auto";
    el.cfgTone.value = cfg.tone || "natural";
    el.saveStatus.textContent = "";
    el.saveStatus.classList.remove("is-error");
    updateLangTriggerLabels();
    renderSettingsShortcuts();
    updateProviderUI(cfg.provider || "google_free");
    invoke("get_hotkey_error").then((error) => {
      el.hotkeyStatus.hidden = !error;
      el.hotkeyStatus.textContent = error ? `${tr("grp_hotkeys")} · ${error}` : "";
      syncWindowHeight();
    }).catch(() => {});
  }

  async function saveSettings() {
    const nextCfg = {
      ...state.config,
      native_lang: state.draftNativeLang,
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
      openrouter_api_key: el.cfgOpenrouterKey.value.trim(),
      openrouter_model: el.cfgOpenrouterModel.value.trim() || "openrouter/auto",
      theme: el.cfgTheme.value,
      ui_style: state.selectedStyle || "apple",
      ui_lang: el.cfgUiLang.value || DEFAULT_UI_LANG,
      auto_hide_on_blur: el.cfgAutoHide.checked,
      launch_at_startup: Boolean(el.cfgLaunchStartup.checked),
      auto_install_updates: el.cfgAutoInstallUpdates.checked,
      update_endpoint: el.cfgUpdateEndpoint.value.trim(),
    };

    try {
      const saved = await invoke("save_config", { newConfig: nextCfg });
      state.config = saved;
      el.hotkeyStatus.hidden = true;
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
      el.saveStatus.textContent = err === "update_invalid_url" ? tr(err) : String(err);
    }
  }


  function renderUpdateStatus() {
    const { phase, version, notes, progress } = state.update;
    const busy = ["checking", "downloading", "installing"].includes(phase);
    const canInstall = Boolean(version && ["available", "error"].includes(phase));
    const label = tr("update_" + phase).replace("{version}", version || "");
    const percent = progress == null ? "" : " " + new Intl.NumberFormat(state.uiLang, { style: "percent" }).format(progress / 100);
    el.updateStatus.textContent = label + percent;
    el.updateNotes.textContent = notes || "";
    el.updateDetails.hidden = !notes;
    el.btnCheckUpdates.hidden = canInstall;
    el.btnCheckUpdates.disabled = busy;
    el.btnInstallUpdate.hidden = !canInstall;
    el.btnUpdateLater.hidden = !canInstall;
    if (!el.viewSettings.hidden && !document.getElementById("settingsUpdates").hidden) syncWindowHeight();
  }

  async function refreshUpdateStatus() {
    const [version, status] = await invoke("get_update_status");
    el.updateInstalled.textContent = version;
    state.update = status;
    renderUpdateStatus();
  }

  async function runUpdateAction(command, phase) {
    if (el.cfgUpdateEndpoint.value.trim() !== (state.config.update_endpoint || "")) {
      state.update = { ...state.update, phase: "save_source" };
      renderUpdateStatus();
      return;
    }
    state.update = { ...state.update, phase };
    renderUpdateStatus();
    try {
      await invoke(command);
      await refreshUpdateStatus();
    } catch (_) {
      state.update = { ...state.update, phase: "error" };
      renderUpdateStatus();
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
    el.btnClose.addEventListener("click", () => invoke("hide_window").catch(() => {}));
    el.btnQuickSettings.addEventListener("click", () => {
      switchTab(state.quickSettings ? "translate" : "quick");
    });

    const settingsTabs = Array.from(el.settingsTabs.querySelectorAll('[role="tab"]'));
    for (const tab of settingsTabs) {
      tab.addEventListener("click", () => selectSettingsTab(tab));
    }
    el.settingsTabs.addEventListener("keydown", (event) => {
      const visibleTabs = settingsTabs.filter((tab) => !tab.hidden);
      const index = visibleTabs.indexOf(event.target);
      if (index < 0) return;
      const previous = document.dir === "rtl" ? "ArrowRight" : "ArrowLeft";
      const next = document.dir === "rtl" ? "ArrowLeft" : "ArrowRight";
      const offsets = { [previous]: -1, [next]: 1, Home: -index, End: visibleTabs.length - 1 - index };
      if (!Object.hasOwn(offsets, event.key)) return;
      event.preventDefault();
      const target = (index + offsets[event.key] + visibleTabs.length) % visibleTabs.length;
      selectSettingsTab(visibleTabs[target]);
    });

    // Searchable pickers (passing invoker for focus return)
    el.sourceLangBtn.addEventListener("click", () => openLangPicker("source", el.sourceLangBtn));
    el.targetLangBtn.addEventListener("click", () => openLangPicker("target", el.targetLangBtn));
    el.cfgNativeLangBtn.addEventListener("click", () => openLangPicker("cfg_native", el.cfgNativeLangBtn));
    el.btnAddLangShortcut.addEventListener("click", () => openLangPicker("add_shortcut", el.btnAddLangShortcut));
    el.closeLangPicker.addEventListener("click", closeLangPicker);
    el.langPickerOverlay.addEventListener("click", (e) => {
      if (e.target === el.langPickerOverlay) closeLangPicker();
    });
    el.langSearchInput.addEventListener("input", renderPickerList);
    el.langPickerList.addEventListener("click", (e) => {
      const btn = e.target.closest(".picker-item");
      if (btn && btn.dataset.code) applyPickerSelection(btn.dataset.code);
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
    el.providerSegments.addEventListener("keydown", (event) => {
      if (!["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"].includes(event.key)) return;
      event.preventDefault();
      const buttons = Array.from(el.providerSegments.querySelectorAll("button"));
      const index = buttons.indexOf(document.activeElement);
      const forward = event.key === "ArrowDown" ||
        event.key === (document.dir === "rtl" ? "ArrowLeft" : "ArrowRight");
      const next = buttons[(index + (forward ? 1 : -1) + buttons.length) % buttons.length];
      updateProviderUI(next.dataset.provider);
      next.focus();
    });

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
    el.btnCheckUpdates.addEventListener("click", () => runUpdateAction("check_updates", "checking"));
    el.btnInstallUpdate.addEventListener("click", () => runUpdateAction("install_update", "downloading"));
    el.btnUpdateLater.addEventListener("click", () => invoke("hide_window").catch(() => {}));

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
            el.langPickerOverlay.querySelectorAll("button:not(:disabled):not([tabindex='-1']), input:not(:disabled)")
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
        const count = state.pickerMatches.length;
        if (e.target !== el.langSearchInput || !count) return;
        if (e.key === "ArrowDown" || e.key === "ArrowUp") {
          e.preventDefault();
          const step = e.key === "ArrowDown" ? 1 : -1;
          focusPickerOption(Math.max(0, Math.min(state.pickerFocusIdx + step, count - 1)));
        } else if (e.key === "Enter") {
          e.preventDefault();
          applyPickerSelection(state.pickerMatches[state.pickerFocusIdx].code);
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
        if (e.target instanceof HTMLSelectElement) return;
        if (state.quickSettings) switchTab("translate");
        else invoke("hide_window").catch(() => {});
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
      indexLanguages(langs);
      state.config = cfg;
    } catch (_) {
      indexLanguages([
        { code: "fa", name_en: "Persian", name_native: "فارسی", name_fa: "فارسی", rtl: true },
        { code: "en", name_en: "English", name_native: "English", name_fa: "انگلیسی", rtl: false },
        { code: "ckb", name_en: "Kurdish (Sorani)", name_native: "کوردی (سۆرانی)", name_fa: "کوردی (سورانی)", rtl: true },
        { code: "ku", name_en: "Kurdish (Kurmanji)", name_native: "Kurdî (Kurmancî)", name_fa: "کوردی (کورمانجی)", rtl: false },
      ]);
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
        ui_lang: DEFAULT_UI_LANG,
        auto_hide_on_blur: true,
        launch_at_startup: false,
        lang_shortcuts: DEFAULT_LANG_SHORTCUTS,
      };
    }

    state.draftNativeLang = state.config.native_lang || "fa";
    state.draftLangShortcuts = (state.config.lang_shortcuts?.length
      ? state.config.lang_shortcuts
      : DEFAULT_LANG_SHORTCUTS).map((s) => ({ ...s }));

    populateUiLangSelect();
    applyTheme(state.config.theme);
    applyStyle(state.config.ui_style || "apple");
    applyUiLang(state.config.ui_lang || DEFAULT_UI_LANG);
    el.popover.hidden = false;
    updateReplaceButtonVisibility();
    syncWindowHeight();

    await Promise.all([
      listen("open-view", (event) => {
        switchTab(["settings", "updates"].includes(event.payload) ? event.payload : "translate");
      }),
      listen("update-status", (event) => {
        state.update = event.payload;
        renderUpdateStatus();
      }),
      listen("hotkey-triggered", (event) => {
        closeLangPicker();
        state.manualSource = "auto";
        state.manualTarget = null;
        if (state.activeTab !== "translate") switchTab("translate");
        else renderQuickChips();
        updateLangTriggerLabels();
        const text = event.payload?.text || "";
        el.sourceInput.value = text;
        el.btnClear.hidden = !text;
        if (text) triggerTranslate(true);
        else {
          resetOutput();
          setTimeout(() => el.sourceInput.focus(), 16);
        }
        syncWindowHeight();
      }),
      listen("hotkey-result", (event) => {
        closeLangPicker();
        state.manualSource = "auto";
        state.manualTarget = null;
        if (state.activeTab !== "translate") switchTab("translate");
        else renderQuickChips();
        updateLangTriggerLabels();
        el.sourceInput.value = event.payload?.text || "";
        el.btnClear.hidden = !el.sourceInput.value;
        if (event.payload?.result) renderResult(event.payload.result);
      }),
      listen("hotkey-error", (event) => {
        closeLangPicker();
        if (state.activeTab !== "translate") switchTab("translate");
        el.sourceInput.value = event.payload?.text || "";
        el.btnClear.hidden = !el.sourceInput.value;
        renderError(event.payload?.error || tr("err_generic"));
      }),
    ]);

    if (tauri) {
      await invoke("frontend_ready");
      refreshUpdateStatus().catch(() => {});
    }
  }

  init();
})();
