(function () {
  const CSS_CONTENT = __THEME_CSS__;
  const SETTINGS_KEY = "ytm_desktop_settings_v1";
  let lastPayload = "";

  const defaultHotkeys = {
    play_pause: "Ctrl+Alt+Space",
    next: "Ctrl+Alt+Right",
    prev: "Ctrl+Alt+Left",
    mute: "Ctrl+Alt+M",
    mini: "Ctrl+Alt+Y",
  };

  const I18N = {
    tr: {
      gearTitle: "YT Wave Music Ayarları (Ctrl + ,)",
      settingsTitle: "YT Wave Music Ayarları",
      settingsTitleSub: "Ayarlar",
      langLabel: "Dil / Language",
      minTray: "Küçültünce sistem tepsisine gizle",
      minTraySub: "Alta alındığında sağ alt bildirim alanına iner",
      closeTray: "Kapatınca arka planda çalmaya devam et",
      closeTraySub: "X tuşu uygulamayı kapatmak yerine tepsiye gizler",
      notify: "Şarkı değişince 3 sn bildirim göster",
      notifySub: "Arka plandayken sağ altta kısa önizleme açılır",
      eq: "Canlı ekolayzer",
      eqSub: "Oynatıcıda şarkı adının yanında gösterilir",
      accentTitle: "Vurgu Teması",
      accentWave: "Wave",
      accentGreen: "Yeşil",
      accentOrange: "Turuncu",
      hkTitle: "Global Kısayollar",
      hkSub: "Tıkla → Tuşa Bas → Kaydet",
      hkPlayPause: "Oynat / Duraklat",
      hkNext: "Sonraki Şarkı",
      hkPrev: "Önceki Şarkı",
      hkMute: "Sessiz",
      hkMini: "Mini Oynatıcı Aç/Kapat",
      hkUnbound: "Atanmadı",
      hkPressKey: "Tuşa basın…",
      hkSave: "Kısayolları Kaydet",
      hkReset: "Sıfırla",
      hkSaved: "Kaydedildi ✓ (Tepsideyken de çalışır)",
      hkResetDone: "Varsayılana sıfırlandı ✓",
      updateBadge: "Güncelleme mevcut",
      updateTitle: "Güncelleme Mevcut",
      updateConfirm: "Yeni sürüm ({v}) mevcut. Şimdi güncellemek istediğinizden emin misiniz?",
      updateYes: "Evet, Güncelle",
      updateCancel: "Vazgeç",
      updateDownloading: "İndiriliyor… Uygulama otomatik yeniden başlatılacak.",
      ambient: "Dinamik albüm kapağı rengi",
      ambientSub: "Arka plan ve mini oynatıcı kapak rengine uyar",
      autoConfirm: "\"Hâlâ dinliyor musunuz?\" otomatik geç",
      autoConfirmSub: "Uzun listelerde duraklatma uyarısını kapatır",
      startWin: "Windows açılışında başlat",
      startWinSub: "Bilgisayar açıldığında otomatik başlar",
      compressor: "Ses dengeleyici",
      compressorSub: "Çok yüksek ve kısık şarkıları dengeler",
      checkUpd: "Güncelleme Kontrol Et",
      updChecking: "Kontrol ediliyor…",
      updLatest: "Güncelsiniz ✓",
      updErr: "Kontrol edilemedi",
      discordRpc: "Discord Rich Presence",
      discordRpcSub: "Dinlediğin şarkıyı Discord profilinde göster",
      discordAppIdPh: "Discord Application ID (opsiyonel)",
      friendsBtnTitle: "Arkadaşlar (Canlı Dinleme)",
      frTitle: "Arkadaşlar",
      frNickLabel: "Benzersiz Kullanıcı Adın (@nick)",
      frNickSave: "Kaydet",
      frAddLabel: "Arkadaş Ekle (@nick)",
      frAddBtn: "İstek Gönder",
      frShare: "Dinlediğimi arkadaşlarla paylaş",
      frPending: "Bekleyen İstekler",
      frList: "Şimdi Dinleyenler",
      frServer: "Sunucu Ayarı (Supabase)",
      frAccept: "Kabul",
      frDecline: "Red",
      frSent: "Davet gönderildi",
      frCancel: "İptal",
      frWaiting: "Onay bekleniyor…",
      frNeedServer: "Devam etmek için bir @nick belirleyin.",
      frEmpty: "Henüz ekli arkadaş yok.",
      frOffline: "Çevrimdışı",
      frPaused: "Duraklatıldı",
    },
    en: {
      gearTitle: "YT Wave Music Settings (Ctrl + ,)",
      settingsTitle: "YT Wave Music Settings",
      settingsTitleSub: "Settings",
      langLabel: "Language / Dil",
      minTray: "Minimize to system tray",
      minTraySub: "Minimizing sends the app to the notification area",
      closeTray: "Keep playing in background on close",
      closeTraySub: "Clicking X hides to tray instead of quitting",
      notify: "Show 3s track-change notification",
      notifySub: "Brief preview appears in the bottom-right corner",
      eq: "Live equalizer",
      eqSub: "Shown next to the track title in the player bar",
      accentTitle: "Accent Theme",
      accentWave: "Wave",
      accentGreen: "Green",
      accentOrange: "Orange",
      hkTitle: "Global Hotkeys",
      hkSub: "Click → Press Key → Save",
      hkPlayPause: "Play / Pause",
      hkNext: "Next Track",
      hkPrev: "Previous Track",
      hkMute: "Mute",
      hkMini: "Toggle Mini-Player",
      hkUnbound: "Unbound",
      hkPressKey: "Press a key…",
      hkSave: "Save Hotkeys",
      hkReset: "Reset",
      hkSaved: "Saved ✓ (Works in tray too)",
      hkResetDone: "Reset to defaults ✓",
      updateBadge: "Update available",
      updateTitle: "Update Available",
      updateConfirm: "A new version ({v}) is available. Are you sure you want to update now?",
      updateYes: "Yes, Update",
      updateCancel: "Cancel",
      updateDownloading: "Downloading… The app will restart automatically.",
      ambient: "Dynamic album-art ambient color",
      ambientSub: "Subtly tints background & mini-player to match artwork",
      autoConfirm: "Auto-dismiss \"Still listening?\" prompt",
      autoConfirmSub: "Prevents playback from pausing during long sessions",
      startWin: "Start with Windows",
      startWinSub: "Launch automatically on system sign-in",
      compressor: "Audio compressor",
      compressorSub: "Smooths out loud peaks and quiet tracks",
      checkUpd: "Check for Updates",
      updChecking: "Checking…",
      updLatest: "Up to date ✓",
      updErr: "Check failed",
      discordRpc: "Discord Rich Presence",
      discordRpcSub: "Show your current track on your Discord profile",
      discordAppIdPh: "Discord Application ID",
      friendsBtnTitle: "Friends (Live Activity)",
      frTitle: "Friends",
      frNickLabel: "Your Unique Handle (@nick)",
      frNickSave: "Save",
      frAddLabel: "Add Friend (@nick)",
      frAddBtn: "Send Request",
      frShare: "Share what I'm listening to",
      frPending: "Pending Requests",
      frList: "Listening Now",
      frServer: "Server Config (Supabase)",
      frAccept: "Accept",
      frDecline: "Decline",
      frSent: "Invite sent",
      frCancel: "Cancel",
      frWaiting: "Waiting for approval…",
      frNeedServer: "Set a @nick above to get started.",
      frEmpty: "No friends added yet.",
      frOffline: "Offline",
      frPaused: "Paused",
    },
  };

  function getT(lang) {
    return I18N[lang === "en" ? "en" : "tr"];
  }

  const defaultSettings = {
    minimize_to_tray: true,
    close_to_tray: true,
    eq_enabled: true,
    track_notify: true,
    ambient_mode: true,
    auto_confirm: false,
    start_with_windows: false,
    audio_compressor: false,
    discord_rpc: false,
    share_activity: true,
    friend_nick: "",
    device_secret: "",
    supabase_url: "",
    supabase_anon_key: "",
    accent: "wave",
    lang: "tr",
    hotkeys: { ...defaultHotkeys },
  };

  function loadSettings() {
    try {
      const raw = localStorage.getItem(SETTINGS_KEY);
      if (raw) {
        const parsed = JSON.parse(raw);
        return {
          ...defaultSettings,
          ...parsed,
          hotkeys: { ...defaultHotkeys, ...(parsed.hotkeys || {}) },
        };
      }
    } catch (_) {}
    return { ...defaultSettings, hotkeys: { ...defaultHotkeys } };
  }

  function sendHotkeys(hk) {
    try {
      if (window.ipc && window.ipc.postMessage) {
        window.ipc.postMessage(
          JSON.stringify({
            type: "hotkeys",
            play_pause: hk.play_pause || "",
            next: hk.next || "",
            prev: hk.prev || "",
            mute: hk.mute || "",
            mini: hk.mini || "",
          })
        );
      }
    } catch (_) {}
  }

  function displayKeyCombo(combo, lang) {
    if (!combo) return getT(lang).hkUnbound;
    if (lang === "en") return combo;
    const trMap = {
      Space: "Boşluk",
      Right: "Sağ Ok",
      Left: "Sol Ok",
      Up: "Yukarı Ok",
      Down: "Aşağı Ok",
      Delete: "Sil",
      Backspace: "Geri Sil",
      Enter: "Giriş",
    };
    return combo
      .split("+")
      .map((part) => trMap[part] || part)
      .join("+");
  }

  function formatKeyEvent(e) {
    const ignored = ["Control", "Alt", "Shift", "Meta", "OS"];
    if (ignored.includes(e.key)) return null;
    const parts = [];
    if (e.ctrlKey) parts.push("Ctrl");
    if (e.altKey) parts.push("Alt");
    if (e.shiftKey) parts.push("Shift");
    if (e.metaKey) parts.push("Win");

    let keyName = e.key;
    if (e.code === "Space" || keyName === " ") keyName = "Space";
    else if (keyName.startsWith("Arrow")) keyName = keyName.replace("Arrow", "");
    else if (keyName.length === 1) keyName = keyName.toUpperCase();
    parts.push(keyName);
    return parts.join("+");
  }

  function saveSettings(s) {
    try {
      localStorage.setItem(SETTINGS_KEY, JSON.stringify(s));
    } catch (_) {}
    applySettings(s);
    sendSettings(s);
  }

  function applySettings(s) {
    document.documentElement.setAttribute("data-ytm-accent", s.accent || "wave");
    document.documentElement.setAttribute("data-ytm-eq", s.eq_enabled ? "on" : "off");
  }

  function sendSettings(s) {
    try {
      if (window.ipc && window.ipc.postMessage) {
        window.ipc.postMessage(
          JSON.stringify({
            type: "settings",
            minimize_to_tray: Boolean(s.minimize_to_tray),
            close_to_tray: Boolean(s.close_to_tray),
            track_notify: Boolean(s.track_notify),
            start_with_windows: Boolean(s.start_with_windows),
            discord_rpc: Boolean(s.discord_rpc),
            accent: s.accent || "wave",
            lang: s.lang === "en" ? "en" : "tr",
          })
        );
      }
    } catch (_) {}
  }

  function svgIcon(size, viewBox, paths) {
    const ns = "http://www.w3.org/2000/svg";
    const svg = document.createElementNS(ns, "svg");
    svg.setAttribute("width", String(size));
    svg.setAttribute("height", String(size));
    svg.setAttribute("viewBox", viewBox);
    svg.setAttribute("fill", "none");
    for (const attrs of paths) {
      const p = document.createElementNS(ns, attrs.tag || "path");
      for (const [k, v] of Object.entries(attrs)) {
        if (k !== "tag") p.setAttribute(k, v);
      }
      svg.appendChild(p);
    }
    return svg;
  }

  function injectStyle() {
    try {
      if (document.getElementById("ytm-wave-theme")) return;
      const style = document.createElement("style");
      style.id = "ytm-wave-theme";
      style.textContent = CSS_CONTENT;
      (document.head || document.documentElement).appendChild(style);
    } catch (_) {}
  }

  function el(tag, attrs, children) {
    const node = document.createElement(tag);
    if (attrs) {
      for (const [k, v] of Object.entries(attrs)) {
        if (k === "class") node.className = v;
        else if (k === "text") node.textContent = v;
        else if (k === "style") node.style.cssText = v;
        else node.setAttribute(k, v);
      }
    }
    if (children) {
      for (const c of children) {
        if (typeof c === "string") node.appendChild(document.createTextNode(c));
        else if (c) node.appendChild(c);
      }
    }
    return node;
  }

  function makeToggleRow(id, labelText, subText) {
    const input = el("input", { type: "checkbox", id });
    const sw = el("label", { class: "ytm-switch" }, [
      input,
      el("span", { class: "ytm-slider" }),
    ]);
    const row = el("div", { class: "ytm-setting-row" }, [
      el("div", { class: "ytm-setting-label" }, [
        el("span", { text: labelText }),
        el("span", { class: "ytm-setting-sub", text: subText }),
      ]),
      sw,
    ]);
    return { row, input };
  }

  function injectSettingsUI() {
    try {
      if (!document.body || document.getElementById("ytm-settings-overlay")) return;

      let btn = document.getElementById("ytm-settings-btn");
      const navRight = document.querySelector("ytmusic-nav-bar .right-content");
      if (!btn) {
        btn = el("button", {
          id: "ytm-settings-btn",
          title: "YT Music Ayarları (Ctrl + ,)",
        }, [
          svgIcon(18, "0 0 24 24", [
            {
              tag: "circle",
              cx: "12",
              cy: "12",
              r: "3",
              stroke: "currentColor",
              "stroke-width": "2",
            },
            {
              d: "M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9c.26.604.852.997 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z",
              stroke: "currentColor",
              "stroke-width": "1.8",
              "stroke-linecap": "round",
              "stroke-linejoin": "round",
            },
          ]),
        ]);
      }
      if (navRight && btn.parentElement !== navRight) {
        btn.classList.remove("ytm-floating-fallback");
        navRight.insertBefore(btn, navRight.firstChild);
      } else if (!btn.parentElement) {
        btn.classList.add("ytm-floating-fallback");
        document.body.appendChild(btn);
      }

      const closeBtn = el("button", {
        class: "ytm-modal-close",
        id: "ytm-modal-close",
      }, [
        svgIcon(13, "0 0 24 24", [
          {
            d: "M18 6L6 18M6 6l12 12",
            stroke: "currentColor",
            "stroke-width": "2.5",
            "stroke-linecap": "round",
          },
        ]),
      ]);

      const initialLang = loadSettings().lang || "tr";
      const t0 = getT(initialLang);

      const minTrayObj = makeToggleRow("ytm-opt-min-tray", t0.minTray, t0.minTraySub);
      const closeTrayObj = makeToggleRow("ytm-opt-close-tray", t0.closeTray, t0.closeTraySub);
      const notifyObj = makeToggleRow("ytm-opt-notify", t0.notify, t0.notifySub);
      const eqObj = makeToggleRow("ytm-opt-eq", t0.eq, t0.eqSub);
      const ambientObj = makeToggleRow("ytm-opt-ambient", t0.ambient, t0.ambientSub);
      const autoConfirmObj = makeToggleRow("ytm-opt-autoconfirm", t0.autoConfirm, t0.autoConfirmSub);
      const startWinObj = makeToggleRow("ytm-opt-startwin", t0.startWin, t0.startWinSub);
      const compObj = makeToggleRow("ytm-opt-comp", t0.compressor, t0.compressorSub);
      const discordObj = makeToggleRow("ytm-opt-discord", t0.discordRpc, t0.discordRpcSub);

      const verLabel = el("span", { text: "YT Wave Music v1.2.0" });
      const checkUpdBtn = el("button", { class: "ytm-check-upd-btn", text: t0.checkUpd });
      checkUpdBtn.addEventListener("click", () => {
        const t = getT(loadSettings().lang);
        checkUpdBtn.textContent = t.updChecking;
        if (window.ipc && window.ipc.postMessage) {
          window.ipc.postMessage(JSON.stringify({ type: "check_update" }));
        }
      });
      window.__ytmUpdateCheckStatus = (status, ver) => {
        const s = loadSettings();
        const t = getT(s.lang);
        if (status === "latest") checkUpdBtn.textContent = t.updLatest;
        else if (status === "available") checkUpdBtn.textContent = t.updateBadge + (ver ? " (" + ver + ")" : "");
        else if (status === "pro_required") checkUpdBtn.textContent = s.lang === "en" ? "PRO Feature 🔒" : "PRO Özellik 🔒";
        else checkUpdBtn.textContent = t.updErr;
        setTimeout(() => {
          checkUpdBtn.textContent = getT(loadSettings().lang).checkUpd;
        }, 3500);
      };

      const langTrBtn = el("button", { class: "ytm-accent-btn", "data-lang": "tr", text: "Türkçe" });
      const langEnBtn = el("button", { class: "ytm-accent-btn", "data-lang": "en", text: "English" });
      const langBtns = [langTrBtn, langEnBtn];

      const accentWave = el("button", { class: "ytm-accent-btn", "data-accent": "wave", text: t0.accentWave });
      const accentGreen = el("button", { class: "ytm-accent-btn", "data-accent": "green", text: t0.accentGreen });
      const accentOrange = el("button", { class: "ytm-accent-btn", "data-accent": "orange", text: t0.accentOrange });
      const accentBtns = [accentWave, accentGreen, accentOrange];

      const hkDefs = [
        { key: "play_pause", labelKey: "hkPlayPause" },
        { key: "next", labelKey: "hkNext" },
        { key: "prev", labelKey: "hkPrev" },
        { key: "mute", labelKey: "hkMute" },
        { key: "mini", labelKey: "hkMini" },
      ];
      const hkButtons = {};
      const hkLabelNodes = {};
      let draftHotkeys = { ...loadSettings().hotkeys };
      let recordingKey = null;

      const hkRows = hkDefs.map((d) => {
        const b = el("button", {
          class: "ytm-hk-btn",
          text: displayKeyCombo(draftHotkeys[d.key], initialLang),
        });
        b.addEventListener("click", () => {
          const lang = loadSettings().lang;
          const t = getT(lang);
          if (recordingKey && hkButtons[recordingKey]) {
            hkButtons[recordingKey].classList.remove("recording");
            hkButtons[recordingKey].textContent = displayKeyCombo(draftHotkeys[recordingKey], lang);
          }
          recordingKey = d.key;
          b.classList.add("recording");
          b.textContent = t.hkPressKey;
        });
        hkButtons[d.key] = b;
        const lbl = el("span", { text: t0[d.labelKey] });
        hkLabelNodes[d.key] = lbl;
        return el("div", { class: "ytm-hk-row" }, [lbl, b]);
      });

      const savedMsg = el("div", { class: "ytm-hk-saved" });
      window.__ytmHotkeyError = (msg) => {
        savedMsg.style.color = "#ff6b6b";
        savedMsg.textContent = msg;
      };
      const saveHkBtn = el("button", { class: "ytm-hk-save", text: t0.hkSave });
      const resetHkBtn = el("button", { class: "ytm-hk-reset", text: t0.hkReset });

      saveHkBtn.addEventListener("click", () => {
        const cur = loadSettings();
        cur.hotkeys = { ...draftHotkeys };
        saveSettings(cur);
        sendHotkeys(cur.hotkeys);
        savedMsg.style.color = "";
        const t = getT(cur.lang);
        savedMsg.textContent = t.hkSaved;
        setTimeout(() => {
          if (savedMsg.textContent === t.hkSaved) savedMsg.textContent = "";
        }, 2500);
      });

      resetHkBtn.addEventListener("click", () => {
        const cur = loadSettings();
        const t = getT(cur.lang);
        draftHotkeys = { ...defaultHotkeys };
        hkDefs.forEach((d) => {
          hkButtons[d.key].classList.remove("recording");
          hkButtons[d.key].textContent = displayKeyCombo(draftHotkeys[d.key], cur.lang);
        });
        recordingKey = null;
        cur.hotkeys = { ...draftHotkeys };
        saveSettings(cur);
        sendHotkeys(cur.hotkeys);
        savedMsg.style.color = "";
        savedMsg.textContent = t.hkResetDone;
        setTimeout(() => {
          savedMsg.textContent = "";
        }, 2000);
      });

      const hkTitleNode = el("div", { class: "ytm-hk-title", text: t0.hkTitle });
      const hkSubNode = el("div", { class: "ytm-hk-sub", text: t0.hkSub });
      const hkSection = el("div", { class: "ytm-hk-section" }, [
        el("div", { class: "ytm-hk-header" }, [hkTitleNode, hkSubNode]),
        ...hkRows,
        el("div", { class: "ytm-hk-actions" }, [saveHkBtn, resetHkBtn]),
        savedMsg,
      ]);

      window.addEventListener("keydown", (e) => {
        if (!recordingKey) {
          if (e.key === "Escape" && overlay.classList.contains("open")) {
            closeModal();
          }
          return;
        }
        e.preventDefault();
        e.stopPropagation();
        const lang = loadSettings().lang;
        if (e.key === "Escape") {
          hkButtons[recordingKey].classList.remove("recording");
          hkButtons[recordingKey].textContent = displayKeyCombo(draftHotkeys[recordingKey], lang);
          recordingKey = null;
          return;
        }
        const combo = formatKeyEvent(e);
        if (!combo) return;
        draftHotkeys[recordingKey] = combo;
        hkButtons[recordingKey].classList.remove("recording");
        hkButtons[recordingKey].textContent = displayKeyCombo(combo, lang);
        recordingKey = null;
      }, true);

      const modalTitleBrand = el("span", { class: "ytm-title-brand", text: "YT Wave Music" });
      const modalTitleAccent = el("span", { class: "ytm-title-bar" });
      const modalTitleSub = el("span", { class: "ytm-title-sub", text: t0.settingsTitleSub });
      const langTitleNode = el("div", { style: "font-size: 13px; font-weight: 600;", text: t0.langLabel });
      const accentTitleNode = el("div", { style: "font-size: 13px; font-weight: 600;", text: t0.accentTitle });

      const leftCol = el("div", { class: "ytm-col" }, [
        el("div", { style: "padding-bottom: 8px; border-bottom: 1px solid rgba(255,255,255,0.06);" }, [
          langTitleNode,
          el("div", { class: "ytm-accent-group" }, langBtns),
        ]),
        minTrayObj.row,
        closeTrayObj.row,
        notifyObj.row,
        eqObj.row,
        ambientObj.row,
        autoConfirmObj.row,
        compObj.row,
        startWinObj.row,
        discordObj.row,
      ]);

      const proTitle = el("span", { text: "YT Wave Pro" });
      const proBadge = el("span", { class: "ytm-pro-badge", text: "PRO" });
      const proStatusPill = el("span", { class: "ytm-pro-status-pill", text: "" });
      const proDesc = el("div", { class: "ytm-pro-desc", text: "" });
      const proKeyInput = el("input", { class: "ytm-input", placeholder: "YTW-XXXX-XXXX-XXXX" });
      const proActBtn = el("button", { class: "ytm-fr-btn", type: "button", text: "" });
      const proFormRow = el("div", { class: "ytm-pro-row" }, [proKeyInput, proActBtn]);
      const proBuyBtn = el("button", { class: "ytm-pro-buy-btn", type: "button", text: "" });
      const proMsg = el("div", { class: "ytm-pro-msg", text: "" });
      const proMasked = el("span", { class: "ytm-pro-masked", text: "" });
      const proRmBtn = el("button", { class: "ytm-pro-rm-btn", type: "button", text: "" });
      const proActiveRow = el("div", { class: "ytm-pro-active-row" }, [proMasked, proRmBtn]);
      const proCard = el("div", { class: "ytm-pro-card" }, [
        el("div", { class: "ytm-pro-head" }, [
          el("span", { class: "ytm-pro-title" }, [proTitle, proBadge]),
          proStatusPill,
        ]),
        proDesc,
        proFormRow,
        proBuyBtn,
        proActiveRow,
        proMsg,
      ]);

      const rightCol = el("div", { class: "ytm-col ytm-col-right" }, [
        el("div", {}, [
          accentTitleNode,
          el("div", { class: "ytm-accent-group" }, accentBtns),
        ]),
        hkSection,
        proCard,
        el("div", { class: "ytm-version-bar" }, [verLabel, checkUpdBtn]),
        el("div", { class: "ytm-credit" }, [
          "Designed & Coded by ",
          el("strong", { text: "Mert Karasu" }),
        ]),
      ]);

      const modal = el("div", { id: "ytm-settings-modal" }, [
        el("div", { class: "ytm-modal-header", style: "margin-bottom: 14px; padding-bottom: 12px; border-bottom: 1px solid rgba(255,255,255,0.07);" }, [
          el("div", { class: "ytm-modal-title" }, [modalTitleAccent, modalTitleBrand, modalTitleSub]),
          closeBtn,
        ]),
        el("div", { class: "ytm-modal-grid" }, [leftCol, rightCol]),
      ]);

      const overlay = el("div", { id: "ytm-settings-overlay" }, [modal]);
      document.body.appendChild(overlay);

      const closeModal = () => overlay.classList.remove("open");
      overlay.addEventListener("click", (e) => {
        if (e.target === overlay) closeModal();
      });
      closeBtn.addEventListener("click", closeModal);

      const applyModalLanguage = (lang) => {
        const t = getT(lang);
        btn.title = t.gearTitle;
        modalTitleSub.textContent = t.settingsTitleSub;
        langTitleNode.textContent = t.langLabel;
        accentTitleNode.textContent = t.accentTitle;
        accentWave.textContent = t.accentWave;
        accentGreen.textContent = t.accentGreen;
        accentOrange.textContent = t.accentOrange;
        minTrayObj.row.querySelector(".ytm-setting-label span:first-child").textContent = t.minTray;
        minTrayObj.row.querySelector(".ytm-setting-sub").textContent = t.minTraySub;
        closeTrayObj.row.querySelector(".ytm-setting-label span:first-child").textContent = t.closeTray;
        closeTrayObj.row.querySelector(".ytm-setting-sub").textContent = t.closeTraySub;
        notifyObj.row.querySelector(".ytm-setting-label span:first-child").textContent = t.notify;
        notifyObj.row.querySelector(".ytm-setting-sub").textContent = t.notifySub;
        eqObj.row.querySelector(".ytm-setting-label span:first-child").textContent = t.eq;
        eqObj.row.querySelector(".ytm-setting-sub").textContent = t.eqSub;
        ambientObj.row.querySelector(".ytm-setting-label span:first-child").textContent = t.ambient;
        ambientObj.row.querySelector(".ytm-setting-sub").textContent = t.ambientSub;
        autoConfirmObj.row.querySelector(".ytm-setting-label span:first-child").textContent = t.autoConfirm;
        autoConfirmObj.row.querySelector(".ytm-setting-sub").textContent = t.autoConfirmSub;
        compObj.row.querySelector(".ytm-setting-label span:first-child").textContent = t.compressor;
        compObj.row.querySelector(".ytm-setting-sub").textContent = t.compressorSub;
        startWinObj.row.querySelector(".ytm-setting-label span:first-child").textContent = t.startWin;
        startWinObj.row.querySelector(".ytm-setting-sub").textContent = t.startWinSub;
        discordObj.row.querySelector(".ytm-setting-label span:first-child").textContent = t.discordRpc;
        discordObj.row.querySelector(".ytm-setting-sub").textContent = t.discordRpcSub;
        checkUpdBtn.textContent = t.checkUpd;
        hkTitleNode.textContent = t.hkTitle;
        hkSubNode.textContent = t.hkSub;
        saveHkBtn.textContent = t.hkSave;
        resetHkBtn.textContent = t.hkReset;
        hkDefs.forEach((d) => {
          hkLabelNodes[d.key].textContent = t[d.labelKey];
          if (recordingKey !== d.key) {
            hkButtons[d.key].textContent = displayKeyCombo(draftHotkeys[d.key], lang);
          }
        });
      };

      const syncModalControls = () => {
        const s = loadSettings();
        minTrayObj.input.checked = Boolean(s.minimize_to_tray);
        closeTrayObj.input.checked = Boolean(s.close_to_tray);
        notifyObj.input.checked = Boolean(s.track_notify);
        eqObj.input.checked = Boolean(s.eq_enabled);
        ambientObj.input.checked = Boolean(s.ambient_mode);
        autoConfirmObj.input.checked = Boolean(s.auto_confirm);
        compObj.input.checked = Boolean(s.audio_compressor);
        startWinObj.input.checked = Boolean(s.start_with_windows);
        discordObj.input.checked = Boolean(s.discord_rpc);
        langBtns.forEach((b) =>
          b.classList.toggle("active", b.getAttribute("data-lang") === (s.lang || "tr"))
        );
        accentBtns.forEach((b) =>
          b.classList.toggle("active", b.getAttribute("data-accent") === s.accent)
        );
        draftHotkeys = { ...s.hotkeys };
        recordingKey = null;
        hkDefs.forEach((d) => hkButtons[d.key].classList.remove("recording"));
        applyModalLanguage(s.lang || "tr");
      };

      langBtns.forEach((b) => {
        b.addEventListener("click", () => {
          const cur = loadSettings();
          cur.lang = b.getAttribute("data-lang") || "tr";
          saveSettings(cur);
          syncModalControls();
        });
      });

      const commit = () => {
        const cur = loadSettings();
        cur.minimize_to_tray = minTrayObj.input.checked;
        cur.close_to_tray = closeTrayObj.input.checked;
        cur.track_notify = notifyObj.input.checked;
        cur.eq_enabled = eqObj.input.checked;
        cur.ambient_mode = ambientObj.input.checked;
        cur.auto_confirm = autoConfirmObj.input.checked;
        cur.audio_compressor = compObj.input.checked;
        cur.start_with_windows = startWinObj.input.checked;
        cur.discord_rpc = discordObj.input.checked;
        saveSettings(cur);
        applyAmbientColor(lastAmbientUrl, cur.ambient_mode);
        applyCompressor(cur.audio_compressor);
        syncModalControls();
      };

      minTrayObj.input.addEventListener("change", commit);
      closeTrayObj.input.addEventListener("change", commit);
      notifyObj.input.addEventListener("change", commit);
      eqObj.input.addEventListener("change", commit);
      ambientObj.input.addEventListener("change", commit);
      autoConfirmObj.input.addEventListener("change", commit);
      compObj.input.addEventListener("change", commit);
      startWinObj.input.addEventListener("change", commit);
      discordObj.input.addEventListener("change", commit);

      accentBtns.forEach((b) => {
        b.addEventListener("click", () => {
          const cur = loadSettings();
          cur.accent = b.getAttribute("data-accent") || "wave";
          saveSettings(cur);
          syncModalControls();
        });
      });

      window.__ytmOpenSettings = () => {
        syncModalControls();
        overlay.classList.add("open");
      };

      btn.addEventListener("click", () => window.__ytmOpenSettings());

      // In-app Update Badge (shown to the left of Settings gear when a newer release exists)
      let pendingVersion = "";
      function ensureUpdateUI() {
        if (!pendingVersion) return;
        const t = getT(loadSettings().lang);
        let ubtn = document.getElementById("ytm-update-btn");
        if (!ubtn) {
          ubtn = el("button", { id: "ytm-update-btn", text: t.updateBadge });
          ubtn.addEventListener("click", () => {
            const ov = document.getElementById("ytm-update-overlay");
            if (ov) {
              const tt = getT(loadSettings().lang);
              ov.querySelector(".ytm-modal-title").textContent = tt.updateTitle;
              ov.querySelector(".ytm-update-msg").textContent = tt.updateConfirm.replace("{v}", pendingVersion);
              ov.querySelector("#ytm-upd-yes").textContent = tt.updateYes;
              ov.querySelector("#ytm-upd-cancel").textContent = tt.updateCancel;
              ov.classList.add("open");
            }
          });
        } else {
          ubtn.textContent = t.updateBadge;
        }
        const nr = document.querySelector("ytmusic-nav-bar .right-content");
        const gb = document.getElementById("ytm-settings-btn");
        if (nr && gb && gb.parentElement === nr && ubtn.parentElement !== nr) {
          nr.insertBefore(ubtn, gb);
        }

        if (!document.getElementById("ytm-update-overlay")) {
          const yesBtn = el("button", { id: "ytm-upd-yes", class: "ytm-hk-save", text: t.updateYes });
          const cancelBtn = el("button", { id: "ytm-upd-cancel", class: "ytm-hk-reset", text: t.updateCancel });
          const msgEl = el("div", { class: "ytm-update-msg", text: t.updateConfirm.replace("{v}", pendingVersion) });
          const uOverlay = el("div", { id: "ytm-update-overlay" }, [
            el("div", { id: "ytm-update-modal" }, [
              el("div", { class: "ytm-modal-title", text: t.updateTitle }),
              msgEl,
              el("div", { class: "ytm-update-actions" }, [yesBtn, cancelBtn]),
            ]),
          ]);
          uOverlay.addEventListener("click", (e) => {
            if (e.target === uOverlay) uOverlay.classList.remove("open");
          });
          cancelBtn.addEventListener("click", () => uOverlay.classList.remove("open"));
          yesBtn.addEventListener("click", () => {
            const tt = getT(loadSettings().lang);
            msgEl.textContent = tt.updateDownloading;
            yesBtn.disabled = true;
            cancelBtn.disabled = true;
            if (window.ipc && window.ipc.postMessage) {
              window.ipc.postMessage(JSON.stringify({ type: "do_update" }));
            }
          });
          document.body.appendChild(uOverlay);
        }
      }

      window.__ytmShowUpdate = (version) => {
        pendingVersion = version || "";
        ensureUpdateUI();
      };
      window.__ytmHideUpdateBadge = () => {
        const b = document.getElementById("ytm-update-btn");
        if (b) b.remove();
      };
      window.__ytmRefreshUpdateUI = ensureUpdateUI;

      // Built-in YT Music Wave Friends Cloud (Supabase Publishable Key — zero user setup!)
      const BUILTIN_SB_URL = "https://aasdrawgxgextamfmrka.supabase.co";
      const BUILTIN_SB_KEY = "sb_publishable_VrYpK_og_2THszjvovxGiA_PNvt9h1o";

      // --- YT Wave Pro License Manager (Authoritative server-verified via Rust host) ---
      let proActiveMem = false;
      let proKeyMem = "";
      let activeProMsgEl = null;

      function getProKey() {
        return proKeyMem;
      }
      function isProActive() {
        return proActiveMem && !!proKeyMem;
      }
      function maskProKey(k) {
        if (!k || k.length < 4) return "YTW-••••-••••-••••";
        return "YTW-••••-••••-" + k.slice(-4);
      }

      const proListeners = [];
      function emitProChange() {
        for (const fn of proListeners) {
          try { fn(); } catch (_) {}
        }
      }

      function proText(lang) {
        return lang === "en"
          ? {
              free: "Free",
              active: "PRO Active ✓",
              desc: "One-time $2 — Unlocks Friends Activity, Bluetooth Battery & One-Click Auto-Update.",
              activate: "Activate",
              remove: "Remove",
              errEmpty: "Please enter a license key.",
              errNotFound: "Invalid license key.",
              errRevoked: "This license key has been revoked.",
              errMax: "Activation limit reached for this key.",
              errNet: "Connection error. Please try again.",
              ok: "Pro unlocked ✓",
              buyBtn: "Get Pro License Key (Shopier) ↗",
              buyNote: "One-time license key (optional independent features).",
            }
          : {
              free: "Ücretsiz",
              active: "PRO Aktif ✓",
              desc: "Tek seferlik $2 — Friends Aktivitesi, Bluetooth Şarj ve Otomatik Güncellemeyi açar.",
              activate: "Aktif Et",
              remove: "Kaldır",
              errEmpty: "Lütfen bir lisans anahtarı girin.",
              errNotFound: "Geçersiz lisans anahtarı.",
              errRevoked: "Bu lisans anahtarı iptal edilmiş.",
              errMax: "Bu anahtarın cihaz limiti dolmuş.",
              errNet: "Bağlantı hatası. Tekrar deneyin.",
              ok: "Pro aktif edildi ✓",
              buyBtn: "Pro Lisans Anahtarı Al (Shopier) ↗",
              buyNote: "Tek seferlik lisans anahtarı (bağımsız ek özellikler).",
            };
      }

      function activateProKey(rawKey, msgEl) {
        const pt = proText(loadSettings().lang);
        const key = (rawKey || "").trim().toUpperCase();
        activeProMsgEl = msgEl || proMsg;
        if (!key) {
          if (activeProMsgEl) { activeProMsgEl.className = "ytm-pro-msg err"; activeProMsgEl.textContent = pt.errEmpty; }
          return;
        }
        if (activeProMsgEl) {
          activeProMsgEl.className = "ytm-pro-msg";
          activeProMsgEl.textContent = loadSettings().lang === "en" ? "Verifying…" : "Doğrulanıyor…";
        }
        if (window.ipc && window.ipc.postMessage) {
          window.ipc.postMessage(JSON.stringify({ type: "pro_activate", key }));
        }
      }

      function removeProKey() {
        proMsg.textContent = "";
        proMsg.className = "ytm-pro-msg";
        const flm = document.querySelector("#ytm-friends-panel .ytm-pro-msg");
        if (flm) { flm.textContent = ""; flm.className = "ytm-pro-msg"; }
        if (window.ipc && window.ipc.postMessage) {
          window.ipc.postMessage(JSON.stringify({ type: "pro_remove" }));
        }
      }

      window.__ytmProState = (active, key, status) => {
        proActiveMem = !!active;
        proKeyMem = active ? (key || "") : "";
        const pt = proText(loadSettings().lang);
        if (status === "ok") {
          if (activeProMsgEl) { activeProMsgEl.className = "ytm-pro-msg ok"; activeProMsgEl.textContent = pt.ok; }
        } else if (status === "removed") {
          proMsg.textContent = "";
          proMsg.className = "ytm-pro-msg";
        } else if (status === "empty") {
          if (activeProMsgEl) { activeProMsgEl.className = "ytm-pro-msg err"; activeProMsgEl.textContent = pt.errEmpty; }
        } else if (status === "revoked") {
          if (activeProMsgEl) { activeProMsgEl.className = "ytm-pro-msg err"; activeProMsgEl.textContent = pt.errRevoked; }
        } else if (status === "max_activations_reached") {
          if (activeProMsgEl) { activeProMsgEl.className = "ytm-pro-msg err"; activeProMsgEl.textContent = pt.errMax; }
        } else if (status === "not_found") {
          if (activeProMsgEl) { activeProMsgEl.className = "ytm-pro-msg err"; activeProMsgEl.textContent = pt.errNotFound; }
        } else if (status === "net_error") {
          if (activeProMsgEl) { activeProMsgEl.className = "ytm-pro-msg err"; activeProMsgEl.textContent = pt.errNet; }
        }
        emitProChange();
      };

      function openShopier() {
        if (window.ipc && window.ipc.postMessage) {
          window.ipc.postMessage(JSON.stringify({ type: "open_buy_url" }));
        }
      }

      function renderProSettingsCard() {
        const pt = proText(loadSettings().lang);
        const active = isProActive();
        proDesc.textContent = pt.desc;
        proActBtn.textContent = pt.activate;
        proRmBtn.textContent = pt.remove;
        proBuyBtn.textContent = pt.buyBtn;
        proStatusPill.textContent = active ? pt.active : pt.free;
        proStatusPill.classList.toggle("active", active);
        proFormRow.style.display = active ? "none" : "flex";
        proBuyBtn.style.display = active ? "none" : "inline-flex";
        proActiveRow.style.display = active ? "flex" : "none";
        if (active) proMasked.textContent = maskProKey(getProKey());
      }
      proListeners.push(renderProSettingsCard);
      proActBtn.addEventListener("click", () => activateProKey(proKeyInput.value, proMsg));
      proBuyBtn.addEventListener("click", openShopier);
      proRmBtn.addEventListener("click", removeProKey);
      renderProSettingsCard();

      // Friends / Live Activity Panel (Pro Feature — Unlocked via License Key)
      if (!document.getElementById("ytm-friends-panel")) {
        const fBtn = el("button", { id: "ytm-friends-btn", title: t0.friendsBtnTitle }, [
          svgIcon(18, "0 0 24 24", [
            { tag: "path", d: "M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2", stroke: "currentColor", "stroke-width": "1.9", "stroke-linecap": "round" },
            { tag: "circle", cx: "9", cy: "7", r: "4", stroke: "currentColor", "stroke-width": "1.9" },
            { tag: "path", d: "M22 21v-2a4 4 0 0 0-3-3.87", stroke: "currentColor", "stroke-width": "1.9", "stroke-linecap": "round" },
            { tag: "path", d: "M16 3.13a4 4 0 0 1 0 7.75", stroke: "currentColor", "stroke-width": "1.9", "stroke-linecap": "round" },
          ]),
        ]);
        const nr = document.querySelector("ytmusic-nav-bar .right-content");
        const gb = document.getElementById("ytm-settings-btn");
        if (nr && gb && gb.parentElement === nr) nr.insertBefore(fBtn, gb);

        const fClose = el("button", { class: "ytm-modal-close" }, [
          svgIcon(12, "0 0 24 24", [
            { d: "M18 6L6 18M6 6l12 12", stroke: "currentColor", "stroke-width": "2.4", "stroke-linecap": "round" },
          ]),
        ]);
        const fTitle = el("span", { text: t0.frTitle });
        const nickLblNode = el("div", { class: "ytm-fr-label", text: t0.frNickLabel });
        const addLblNode = el("div", { class: "ytm-fr-label", text: t0.frAddLabel });
        const listLblNode = el("div", { class: "ytm-fr-label", text: t0.frList });
        const nickInput = el("input", { class: "ytm-input", placeholder: "mert" });
        const nickSave = el("button", { class: "ytm-fr-btn", text: t0.frNickSave });
        const addInput = el("input", { class: "ytm-input", placeholder: "@nick" });
        const addBtn = el("button", { class: "ytm-fr-btn", text: t0.frAddBtn });
        const statusEl = el("div", { class: "ytm-fr-status" });
        const listEl = el("div");
        const shareObj = makeToggleRow("ytm-opt-share", t0.frShare, "");

        const sInit = loadSettings();
        nickInput.value = sInit.friend_nick || "";
        shareObj.input.checked = sInit.share_activity !== false;

        const nickFormRow = el("div", { class: "ytm-fr-row" }, [nickInput, nickSave]);
        const nickBadge = el("div", {
          style: "display:none;margin-top:4px;font-size:14px;font-weight:700;color:#f4f4f6;align-items:center;gap:6px;",
        });
        function renderNickLock(nick) {
          if (nick) {
            nickFormRow.style.display = "none";
            nickBadge.textContent = "";
            nickBadge.appendChild(document.createTextNode("@" + nick));
            const chk = el("span", {
              text: "✓",
              style: "background:var(--accent-grad);-webkit-background-clip:text;background-clip:text;color:transparent;font-weight:800;",
            });
            nickBadge.appendChild(chk);
            nickBadge.style.display = "inline-flex";
          } else {
            nickFormRow.style.display = "flex";
            nickBadge.style.display = "none";
          }
        }
        renderNickLock(sInit.friend_nick || "");

        const frLockInput = el("input", { class: "ytm-input", placeholder: "YTW-XXXX-XXXX-XXXX" });
        const frLockBtn = el("button", { class: "ytm-fr-btn", type: "button", text: "Aktif Et" });
        const frLockBuyBtn = el("button", { class: "ytm-pro-buy-btn", type: "button", text: "" });
        const frLockDesc = el("div", { class: "ytm-pro-desc", text: "" });
        const frLockMsg = el("div", { class: "ytm-pro-msg", text: "" });
        const frLockCard = el("div", { class: "ytm-pro-card", style: "display:none;" }, [
          el("div", { class: "ytm-pro-head" }, [
            el("span", { class: "ytm-pro-title" }, [
              el("span", { text: "YT Wave Pro" }),
              el("span", { class: "ytm-pro-badge", text: "PRO" }),
            ]),
          ]),
          frLockDesc,
          el("div", { class: "ytm-pro-row" }, [frLockInput, frLockBtn]),
          frLockBuyBtn,
          frLockMsg,
        ]);
        const frNickCard = el("div", { class: "ytm-fr-card" }, [
          nickLblNode,
          nickFormRow,
          nickBadge,
        ]);
        const frAddCard = el("div", { class: "ytm-fr-card" }, [
          addLblNode,
          el("div", { class: "ytm-fr-row" }, [addInput, addBtn]),
          statusEl,
        ]);
        const frListCard = el("div", { class: "ytm-fr-card" }, [
          listLblNode,
          listEl,
        ]);

        const syncBannerText = el("span", { class: "ytm-fr-sync-text", text: "" });
        const syncLeaveBtn = el("button", { class: "ytm-fr-sync-leave", type: "button", text: "Ayrıl" });
        const syncBanner = el("div", { class: "ytm-fr-sync-banner" }, [
          el("div", { class: "ytm-fr-sync-info" }, [
            el("span", { class: "ytm-fr-sync-dot" }),
            syncBannerText,
          ]),
          syncLeaveBtn,
        ]);

        const fPanel = el("div", { id: "ytm-friends-panel" }, [
          el("div", { class: "ytm-fr-head" }, [fTitle, fClose]),
          frLockCard,
          syncBanner,
          frNickCard,
          frAddCard,
          shareObj.row,
          frListCard,
        ]);
        document.body.appendChild(fPanel);

        const LISTEN_ALONG_KEY = "ytm_wave_listen_along_nick";
        let liveFriendNodes = [];
        let lastSyncNavMs = 0;

        function fmtSec(sec) {
          const s = Math.max(0, Math.floor(sec || 0));
          const m = Math.floor(s / 60);
          const r = s % 60;
          return m + ":" + (r < 10 ? "0" : "") + r;
        }
        function getListenAlongNick() {
          try { return (localStorage.getItem(LISTEN_ALONG_KEY) || "").trim(); } catch (_) { return ""; }
        }
        function setListenAlongNick(nick) {
          try {
            if (nick) localStorage.setItem(LISTEN_ALONG_KEY, nick);
            else localStorage.removeItem(LISTEN_ALONG_KEY);
          } catch (_) {}
          fBtn.classList.toggle("co-listening", !!nick);
          updateSyncBannerUI(null);
        }
        function computeLivePos(p) {
          const dur = Math.max(0, Number(p.duration_sec) || 0);
          const base = Math.max(0, Number(p.position_sec) || 0);
          if (!p.is_playing) return dur > 0 ? Math.min(base, dur) : base;
          const updatedMs = p.updated_at ? Date.parse(p.updated_at) : 0;
          const elapsed = updatedMs ? Math.max(0, (Date.now() - updatedMs) / 1000) : 0;
          const pos = base + elapsed;
          return dur > 0 ? Math.min(pos, dur) : pos;
        }
        function updateSyncBannerUI(profile) {
          const nick = getListenAlongNick();
          const lang = loadSettings().lang;
          syncLeaveBtn.textContent = lang === "en" ? "Leave" : "Ayrıl";
          if (!nick || !isProActive()) {
            syncBanner.classList.remove("active");
            fBtn.classList.remove("co-listening");
            return;
          }
          fBtn.classList.add("co-listening");
          syncBanner.classList.add("active");
          const prefix = lang === "en" ? "Listening with " : "Eş dinleniyor: ";
          if (profile && profile.duration_sec > 0) {
            const pos = computeLivePos(profile);
            syncBannerText.textContent = `${prefix}${nick} · ${fmtSec(pos)} / ${fmtSec(profile.duration_sec)}`;
          } else {
            syncBannerText.textContent = `${prefix}${nick}`;
          }
        }
        syncLeaveBtn.addEventListener("click", () => {
          setListenAlongNick("");
          refreshFriends();
        });
        fBtn.classList.toggle("co-listening", !!getListenAlongNick());

        function renderFriendsProGate() {
          const active = isProActive();
          const pt = proText(loadSettings().lang);
          frLockDesc.textContent = pt.desc;
          frLockBtn.textContent = pt.activate;
          frLockBuyBtn.textContent = pt.buyBtn;
          frLockCard.style.display = active ? "none" : "flex";
          frNickCard.style.display = active ? "block" : "none";
          frAddCard.style.display = active ? "block" : "none";
          shareObj.row.style.display = active ? "flex" : "none";
          frListCard.style.display = active ? "block" : "none";
        }
        proListeners.push(renderFriendsProGate);
        frLockBtn.addEventListener("click", () => activateProKey(frLockInput.value, frLockMsg));
        frLockBuyBtn.addEventListener("click", openShopier);
        renderFriendsProGate();

        const sbHeaders = () => ({
          apikey: BUILTIN_SB_KEY,
          Authorization: "Bearer " + BUILTIN_SB_KEY,
          "Content-Type": "application/json",
        });

        async function refreshFriends() {
          const s = loadSettings();
          const t = getT(s.lang);
          fTitle.textContent = t.frTitle;
          fBtn.title = t.friendsBtnTitle;
          nickLblNode.textContent = t.frNickLabel;
          nickSave.textContent = t.frNickSave;
          addLblNode.textContent = t.frAddLabel;
          addBtn.textContent = t.frAddBtn;
          listLblNode.textContent = t.frList;
          shareObj.row.querySelector(".ytm-setting-label span:first-child").textContent = t.frShare;

          listEl.textContent = "";
          if (!s.friend_nick) {
            listEl.appendChild(el("div", { class: "ytm-fr-status", text: t.frNeedServer }));
            return;
          }
          try {
            const frRes = await fetch(
              `${BUILTIN_SB_URL}/rest/v1/friendships?or=(requester_nick.eq.${encodeURIComponent(s.friend_nick)},addressee_nick.eq.${encodeURIComponent(s.friend_nick)})&select=*`,
              { headers: sbHeaders() }
            );
            const rels = await frRes.json();
            if (!Array.isArray(rels) || rels.length === 0) {
              listEl.appendChild(el("div", { class: "ytm-fr-status", text: t.frEmpty }));
              return;
            }
            const accepted = [];
            let incomingCount = 0;
            for (const r of rels) {
              if (r.status === "accepted") {
                accepted.push(r.requester_nick === s.friend_nick ? r.addressee_nick : r.requester_nick);
              } else if (r.status === "pending" && r.addressee_nick === s.friend_nick) {
                incomingCount++;
                const acceptBtn = el("button", { class: "ytm-fr-btn", text: t.frAccept });
                const declineBtn = el("button", { class: "ytm-fr-btn ghost", text: t.frDecline });
                const row = el("div", { class: "ytm-fr-item" }, [
                  el("div", { class: "ytm-fr-meta" }, [
                    el("div", { class: "ytm-fr-nick", text: r.requester_nick }),
                    el("div", { class: "ytm-fr-track", text: t.frPending }),
                  ]),
                  acceptBtn,
                  declineBtn,
                ]);
                acceptBtn.addEventListener("click", async (e) => {
                  e.stopPropagation();
                  await fetch(`${BUILTIN_SB_URL}/rest/v1/rpc/respond_friend_request`, {
                    method: "POST",
                    headers: sbHeaders(),
                    body: JSON.stringify({ p_nick: s.friend_nick, p_secret: s.device_secret || "", p_id: r.id, p_accept: true }),
                  });
                  refreshFriends();
                });
                declineBtn.addEventListener("click", async (e) => {
                  e.stopPropagation();
                  await fetch(`${BUILTIN_SB_URL}/rest/v1/rpc/respond_friend_request`, {
                    method: "POST",
                    headers: sbHeaders(),
                    body: JSON.stringify({ p_nick: s.friend_nick, p_secret: s.device_secret || "", p_id: r.id, p_accept: false }),
                  });
                  refreshFriends();
                });
                listEl.appendChild(row);
              } else if (r.status === "pending" && r.requester_nick === s.friend_nick) {
                const cancelBtn = el("button", { class: "ytm-fr-btn ghost", text: t.frCancel });
                const row = el("div", { class: "ytm-fr-item" }, [
                  el("div", { class: "ytm-fr-meta" }, [
                    el("div", { class: "ytm-fr-nick", text: r.addressee_nick }),
                    el("div", { class: "ytm-fr-track", text: t.frWaiting }),
                  ]),
                  cancelBtn,
                ]);
                cancelBtn.addEventListener("click", async (e) => {
                  e.stopPropagation();
                  await fetch(`${BUILTIN_SB_URL}/rest/v1/rpc/delete_friendship`, {
                    method: "POST",
                    headers: sbHeaders(),
                    body: JSON.stringify({ p_nick: s.friend_nick, p_secret: s.device_secret || "", p_id: r.id }),
                  });
                  refreshFriends();
                });
                listEl.appendChild(row);
              }
            }
            fBtn.classList.toggle("has-invite", incomingCount > 0);
            if (accepted.length > 0) {
              liveFriendNodes = [];
              const activeSyncNick = getListenAlongNick();
              const inList = accepted.map((n) => encodeURIComponent(n)).join(",");
              const prRes = await fetch(
                `${BUILTIN_SB_URL}/rest/v1/profiles?nick=in.(${inList})&select=nick,current_title,current_artist,current_art,video_id,position_sec,duration_sec,is_playing,share_activity,updated_at`,
                { headers: sbHeaders() }
              );
              const profs = await prRes.json();
              if (Array.isArray(profs)) {
                const nowMs = Date.now();
                const isEn = loadSettings().lang === "en";
                for (const p of profs) {
                  const lastMs = p.updated_at ? Date.parse(p.updated_at) : 0;
                  const isStale = !lastMs || (nowMs - lastMs) > 90000;
                  const isOnline = !isStale && p.share_activity;
                  const isSyncing = activeSyncNick && activeSyncNick === p.nick;
                  const trackText = !isOnline
                    ? t.frOffline
                    : p.current_title
                      ? `${p.current_title}${p.current_artist ? " - " + p.current_artist : ""}${p.is_playing ? "" : " (" + t.frPaused + ")"}`
                      : t.frPaused;
                  const artNode = (isOnline && p.current_art)
                    ? el("img", { class: "ytm-fr-art", src: p.current_art })
                    : el("div", { class: "ytm-fr-avatar", text: (p.nick || "?")[0].toUpperCase() });

                  const metaChildren = [
                    el("div", { class: "ytm-fr-nick-row" }, [
                      el("div", { class: "ytm-fr-nick", text: p.nick }),
                      isOnline && p.current_title
                        ? el("span", {
                            class: "ytm-fr-sync-tag",
                            text: isSyncing
                              ? (isEn ? "Syncing" : "Eş Dinleniyor")
                              : (isEn ? "Listen Along" : "Eş Dinle"),
                          })
                        : null,
                    ].filter(Boolean)),
                    el("div", { class: "ytm-fr-track", text: trackText }),
                  ];

                  if (isOnline && p.current_title && p.duration_sec > 0) {
                    const livePos = computeLivePos(p);
                    const pct = Math.max(0, Math.min(100, (livePos / p.duration_sec) * 100));
                    const fillEl = el("div", { class: "ytm-fr-prog-fill", style: `width:${pct.toFixed(1)}%` });
                    const timeEl = el("span", {
                      class: "ytm-fr-time",
                      text: `${fmtSec(livePos)} / ${fmtSec(p.duration_sec)}`,
                    });
                    metaChildren.push(
                      el("div", { class: "ytm-fr-prog-wrap" }, [
                        el("div", { class: "ytm-fr-prog-bar" }, [fillEl]),
                        timeEl,
                      ])
                    );
                    liveFriendNodes.push({ p, fillEl, timeEl });
                  }

                  const item = el("div", {
                    class: "ytm-fr-item" + (isSyncing ? " syncing" : ""),
                    style: isOnline ? "" : "opacity: 0.62;",
                  }, [
                    artNode,
                    el("div", { class: "ytm-fr-meta" }, metaChildren),
                  ]);
                  if (isOnline && p.current_title) {
                    item.addEventListener("click", () => {
                      if (isSyncing) {
                        setListenAlongNick("");
                        refreshFriends();
                        return;
                      }
                      if (p.video_id) {
                        setListenAlongNick(p.nick);
                        const myState = getMediaState();
                        const targetPos = Math.floor(computeLivePos(p));
                        if (myState.videoId !== p.video_id) {
                          lastSyncNavMs = Date.now();
                          window.location.href = `https://music.youtube.com/watch?v=${encodeURIComponent(p.video_id)}&t=${targetPos}s`;
                        } else {
                          const v = document.querySelector("video");
                          if (v) {
                            if (Math.abs(v.currentTime - targetPos) > 2.5) v.currentTime = targetPos;
                            if (p.is_playing) v.play().catch(() => {});
                            else v.pause();
                          }
                        }
                        refreshFriends();
                      } else {
                        const q = encodeURIComponent(`${p.current_title} ${p.current_artist || ""}`);
                        window.location.href = `https://music.youtube.com/search?q=${q}`;
                      }
                    });
                  }
                  listEl.appendChild(item);
                }
              }
            }
          } catch (_) {
            listEl.appendChild(el("div", { class: "ytm-fr-status", text: "Connection error" }));
          }
        }

        let lastPresenceSend = 0;
        let presenceTimer = null;
        async function publishMyPresence(state, force) {
          const s = loadSettings();
          if (!s.friend_nick || !s.device_secret) return;
          const now = Date.now();
          clearTimeout(presenceTimer);
          const wait = 2000 - (now - lastPresenceSend);
          if (!force && wait > 0) {
            presenceTimer = setTimeout(() => publishMyPresence(getMediaState(), true), wait);
            return;
          }
          lastPresenceSend = now;
          try {
            await fetch(`${BUILTIN_SB_URL}/rest/v1/rpc/update_presence`, {
              method: "POST",
              headers: sbHeaders(),
              keepalive: true,
              body: JSON.stringify({
                p_nick: s.friend_nick,
                p_secret: s.device_secret,
                p_title: s.share_activity ? state.title : "",
                p_artist: s.share_activity ? state.artist : "",
                p_art: s.share_activity ? state.thumbnail : "",
                p_video_id: s.share_activity ? (state.videoId || "") : "",
                p_pos: s.share_activity ? Math.max(0, Math.floor(state.currentTime || 0)) : 0,
                p_dur: s.share_activity ? Math.max(0, Math.floor(state.duration || 0)) : 0,
                p_playing: s.share_activity ? state.isPlaying : false,
                p_share: Boolean(s.share_activity),
                p_offline: false,
              }),
            });
          } catch (_) {}
        }
        window.__ytmPublishPresence = publishMyPresence;

        // Send a lightweight heartbeat every 30s so friends know we're still online (Pro only)
        setInterval(() => {
          if (!isProActive()) return;
          publishMyPresence(getMediaState(), true);
        }, 30000);

        // Smooth 1s local tick for friend playback timestamps (zero extra network requests)
        setInterval(() => {
          if (!fPanel.classList.contains("open") || !isProActive()) return;
          for (const node of liveFriendNodes) {
            if (!node.p.is_playing || !node.p.duration_sec) continue;
            const pos = computeLivePos(node.p);
            const pct = Math.max(0, Math.min(100, (pos / node.p.duration_sec) * 100));
            node.fillEl.style.width = `${pct.toFixed(1)}%`;
            node.timeEl.textContent = `${fmtSec(pos)} / ${fmtSec(node.p.duration_sec)}`;
          }
        }, 1000);

        // Real-time Listen Along (Eş Dinleme) sync loop (every 4s while active)
        setInterval(async () => {
          const targetNick = getListenAlongNick();
          if (!targetNick || !isProActive()) {
            updateSyncBannerUI(null);
            return;
          }
          if (Date.now() - lastSyncNavMs < 5000) return;
          try {
            const resp = await fetch(
              `${BUILTIN_SB_URL}/rest/v1/profiles?nick=eq.${encodeURIComponent(targetNick)}&select=nick,video_id,position_sec,duration_sec,is_playing,share_activity,updated_at`,
              { headers: sbHeaders() }
            );
            const rows = await resp.json();
            const p = Array.isArray(rows) ? rows[0] : null;
            if (!p || !p.share_activity) {
              setListenAlongNick("");
              return;
            }
            const lastMs = p.updated_at ? Date.parse(p.updated_at) : 0;
            if (!lastMs || (Date.now() - lastMs) > 90000) {
              setListenAlongNick("");
              return;
            }
            updateSyncBannerUI(p);
            if (!p.video_id) return;
            const myState = getMediaState();
            const targetPos = computeLivePos(p);
            if (myState.videoId !== p.video_id) {
              lastSyncNavMs = Date.now();
              window.location.href = `https://music.youtube.com/watch?v=${encodeURIComponent(p.video_id)}&t=${Math.floor(targetPos)}s`;
              return;
            }
            const v = document.querySelector("video");
            if (v) {
              if (Math.abs(v.currentTime - targetPos) > 3.5) {
                v.currentTime = targetPos;
              }
              if (p.is_playing && v.paused) {
                v.play().catch(() => {});
              } else if (!p.is_playing && !v.paused) {
                v.pause();
              }
            }
          } catch (_) {}
        }, 4000);

        // Mark offline immediately if page unloads / app exits
        window.__ytmMarkOffline = () => {
          const s = loadSettings();
          if (!s.friend_nick || !s.device_secret) return;
          try {
            fetch(`${BUILTIN_SB_URL}/rest/v1/rpc/update_presence`, {
              method: "POST",
              headers: sbHeaders(),
              keepalive: true,
              body: JSON.stringify({
                p_nick: s.friend_nick,
                p_secret: s.device_secret,
                p_offline: true,
              }),
            });
          } catch (_) {}
        };
        window.addEventListener("beforeunload", () => window.__ytmMarkOffline());

        nickSave.addEventListener("click", async () => {
          const cur = loadSettings();
          if (cur.friend_nick) { renderNickLock(cur.friend_nick); return; }
          const clean = nickInput.value.trim().toLowerCase().replace(/^@/, "").replace(/[^a-z0-9_]/g, "");
          if (clean.length < 3) { statusEl.textContent = "Min 3 chars (a-z, 0-9, _)"; return; }
          if (!cur.device_secret) {
            cur.device_secret = (typeof crypto !== "undefined" && crypto.randomUUID)
              ? crypto.randomUUID()
              : (Date.now().toString(36) + "-" + Math.random().toString(36).slice(2) + "-" + Math.random().toString(36).slice(2));
          }
          const res = await fetch(`${BUILTIN_SB_URL}/rest/v1/rpc/create_profile`, {
            method: "POST",
            headers: sbHeaders(),
            body: JSON.stringify({ p_nick: clean, p_secret: cur.device_secret, p_share: Boolean(cur.share_activity) }),
          });
          const data = res.ok ? await res.json().catch(() => null) : null;
          if (!data || !data.ok) {
            statusEl.textContent = "@" + clean + " (taken / error)";
            return;
          }
          cur.friend_nick = clean;
          nickInput.value = clean;
          saveSettings(cur);
          renderNickLock(clean);
          statusEl.textContent = "@" + clean + " ✓";
          refreshFriends();
        });

        addBtn.addEventListener("click", async () => {
          const cur = loadSettings();
          const target = addInput.value.trim().toLowerCase().replace(/^@/, "");
          if (!target || !cur.friend_nick) return;
          const res = await fetch(`${BUILTIN_SB_URL}/rest/v1/rpc/send_friend_request`, {
            method: "POST",
            headers: sbHeaders(),
            body: JSON.stringify({ p_nick: cur.friend_nick, p_secret: cur.device_secret || "", p_target: target }),
          });
          const data = res.ok ? await res.json().catch(() => null) : null;
          if (!data || !data.ok) {
            statusEl.textContent = "@" + target + " (not found / already added)";
            return;
          }
          const t = getT(cur.lang);
          addInput.value = "";
          statusEl.textContent = `${t.frSent} → @${target} ✓`;
          refreshFriends();
        });

        shareObj.input.addEventListener("change", () => {
          const cur = loadSettings();
          cur.share_activity = shareObj.input.checked;
          saveSettings(cur);
        });

        fBtn.addEventListener("click", () => {
          fPanel.classList.toggle("open");
          if (fPanel.classList.contains("open")) refreshFriends();
        });
        fClose.addEventListener("click", () => fPanel.classList.remove("open"));
        window.__ytmRefreshFriendsBtn = () => {
          const nr2 = document.querySelector("ytmusic-nav-bar .right-content");
          const gb2 = document.getElementById("ytm-settings-btn");
          if (nr2 && gb2 && gb2.parentElement === nr2 && fBtn.parentElement !== nr2) {
            nr2.insertBefore(fBtn, gb2);
          }
        };
      }

      // Bluetooth Headset Battery Pill (auto-hidden when disconnected)
      if (!document.getElementById("ytm-battery-pill")) {
        const bDot = el("span", { class: "ytm-bat-dot" });
        const bPill = el("div", { id: "ytm-battery-pill" }, [
          bDot,
          el("span", { id: "ytm-battery-pct", text: "" }),
        ]);
        const nr = document.querySelector("ytmusic-nav-bar .right-content");
        const fb = document.getElementById("ytm-friends-btn");
        if (nr && fb && fb.parentElement === nr) nr.insertBefore(bPill, fb);

        let lastBatTooltip = "";
        let lastBatLabel = "";
        let lastBatPct = -1;
        function renderBattery() {
          if (lastBatPct < 0) {
            bPill.classList.remove("visible", "low", "mid", "high");
            return;
          }
          bPill.classList.remove("low", "mid", "high");
          bPill.classList.add("visible", lastBatPct <= 15 ? "low" : lastBatPct <= 35 ? "mid" : "high");
          const pctEl = bPill.querySelector("#ytm-battery-pct");
          if (pctEl) pctEl.textContent = lastBatLabel || (lastBatPct + "%");
          bPill.title = lastBatTooltip || (lastBatPct + "%");
          const nr2 = document.querySelector("ytmusic-nav-bar .right-content");
          const fb2 = document.getElementById("ytm-friends-btn");
          if (nr2 && fb2 && fb2.parentElement === nr2 && bPill.parentElement !== nr2) {
            nr2.insertBefore(bPill, fb2);
          }
        }
        window.__ytmSetBattery = (tooltip, label, pct) => {
          lastBatTooltip = tooltip || "";
          lastBatLabel = label || "";
          lastBatPct = Number(pct);
          renderBattery();
        };
      }

      // Spotify-style Audio Output Device Switcher (left of volume in player bar, shown when 2+ devices exist)
      if (!document.getElementById("ytm-audio-btn")) {
        const svgNS = "http://www.w3.org/2000/svg";
        const icon = document.createElementNS(svgNS, "svg");
        icon.setAttribute("width", "20");
        icon.setAttribute("height", "20");
        icon.setAttribute("viewBox", "0 0 24 24");
        icon.setAttribute("fill", "none");
        icon.setAttribute("stroke", "currentColor");
        icon.setAttribute("stroke-width", "1.75");
        icon.setAttribute("stroke-linecap", "round");
        icon.setAttribute("stroke-linejoin", "round");
        // Monitor + standalone speaker ("Connect to a device") icon
        const mon = document.createElementNS(svgNS, "path");
        mon.setAttribute("d", "M12 16H4a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v3");
        const stand = document.createElementNS(svgNS, "path");
        stand.setAttribute("d", "M7 20h5");
        const stem = document.createElementNS(svgNS, "path");
        stem.setAttribute("d", "M9.5 16v4");
        const spk = document.createElementNS(svgNS, "rect");
        spk.setAttribute("x", "15");
        spk.setAttribute("y", "11");
        spk.setAttribute("width", "7");
        spk.setAttribute("height", "10");
        spk.setAttribute("rx", "1.5");
        const w1 = document.createElementNS(svgNS, "circle");
        w1.setAttribute("cx", "18.5");
        w1.setAttribute("cy", "17.5");
        w1.setAttribute("r", "1.5");
        const w2 = document.createElementNS(svgNS, "circle");
        w2.setAttribute("cx", "18.5");
        w2.setAttribute("cy", "13.7");
        w2.setAttribute("r", "0.6");
        icon.appendChild(mon);
        icon.appendChild(stand);
        icon.appendChild(stem);
        icon.appendChild(spk);
        icon.appendChild(w1);
        icon.appendChild(w2);

        const aBtn = el("button", { id: "ytm-audio-btn", type: "button", title: "Ses Çıkışı / Audio Output" }, [icon]);
        const pop = el("div", { id: "ytm-audio-popover" });
        const popHdr = el("div", { class: "ytm-audio-hdr" });
        const popList = el("div", { id: "ytm-audio-list" });
        pop.appendChild(popHdr);
        pop.appendChild(popList);
        document.body.appendChild(pop);

        function mountAudioBtn() {
          const repeatBtn = document.querySelector("ytmusic-player-bar .right-controls-buttons .repeat");
          if (repeatBtn && repeatBtn.parentElement) {
            if (aBtn.nextElementSibling !== repeatBtn) {
              repeatBtn.parentElement.insertBefore(aBtn, repeatBtn);
            }
            return;
          }
          const rc = document.querySelector("ytmusic-player-bar .right-controls-buttons");
          if (rc && aBtn.parentElement !== rc) {
            rc.insertBefore(aBtn, rc.firstChild);
          }
        }
        mountAudioBtn();

        let audioDevices = [];
        let popOpen = false;

        function getLangSafe() {
          try {
            return (document.documentElement.lang || "tr").toLowerCase().startsWith("en") ? "en" : "tr";
          } catch (_) {
            return "tr";
          }
        }

        function closeAudioPop() {
          popOpen = false;
          pop.classList.remove("open");
          aBtn.classList.remove("open");
        }

        function positionAudioPop() {
          const rect = aBtn.getBoundingClientRect();
          if (rect.width > 0) {
            pop.style.top = "auto";
            pop.style.bottom = Math.max(76, Math.round(window.innerHeight - rect.top + 10)) + "px";
            pop.style.right = Math.max(14, Math.round(window.innerWidth - rect.right)) + "px";
          }
        }

        function renderAudioDevices() {
          mountAudioBtn();
          const lang = getLangSafe();
          const hasMulti = audioDevices.length >= 2;
          aBtn.classList.toggle("visible", hasMulti);
          aBtn.title = lang === "en" ? "Audio Output Device" : "Ses Çıkış Cihazı";

          const bPillEl = document.getElementById("ytm-battery-pill");
          if (bPillEl) bPillEl.classList.toggle("clickable", hasMulti);

          if (!hasMulti) {
            closeAudioPop();
            return;
          }

          popHdr.textContent = lang === "en" ? "Audio Output" : "Ses Çıkışı";
          while (popList.firstChild) popList.removeChild(popList.firstChild);

          for (const dev of audioDevices) {
            const row = el("button", {
              type: "button",
              class: "ytm-audio-item" + (dev.active ? " active" : ""),
            }, [
              el("span", { class: "ytm-audio-dot" }),
              el("span", { class: "ytm-audio-name", text: dev.name, title: dev.name }),
              dev.active ? el("span", { class: "ytm-audio-chk", text: "✓" }) : null,
            ].filter(Boolean));
            row.addEventListener("click", (e) => {
              e.stopPropagation();
              if (window.ipc && window.ipc.postMessage) {
                window.ipc.postMessage(JSON.stringify({ type: "audio_set", id: dev.id }));
              }
              closeAudioPop();
            });
            popList.appendChild(row);
          }
        }

        function toggleAudioPop(e) {
          if (e) e.stopPropagation();
          if (audioDevices.length < 2) return;
          if (popOpen) {
            closeAudioPop();
          } else {
            if (window.ipc && window.ipc.postMessage) {
              window.ipc.postMessage(JSON.stringify({ type: "audio_refresh" }));
            }
            mountAudioBtn();
            positionAudioPop();
            popOpen = true;
            pop.classList.add("open");
            aBtn.classList.add("open");
          }
        }

        aBtn.addEventListener("click", toggleAudioPop);
        const bPillClick = document.getElementById("ytm-battery-pill");
        if (bPillClick) bPillClick.addEventListener("click", toggleAudioPop);
        document.addEventListener("click", (e) => {
          if (popOpen && !pop.contains(e.target) && e.target !== aBtn && !aBtn.contains(e.target)) {
            closeAudioPop();
          }
        });

        window.__ytmSetAudioDevices = (list) => {
          audioDevices = Array.isArray(list) ? list : [];
          renderAudioDevices();
        };

        // Notify Rust host that navbar & player bar callbacks are mounted so initial BT/audio state is replayed
        if (!window.__ytmUiReadySent) {
          window.__ytmUiReadySent = true;
          if (window.ipc && window.ipc.postMessage) {
            window.ipc.postMessage(JSON.stringify({ type: "ui_ready" }));
          }
        }
      }
    } catch (_) {}
  }

  function injectInlineEq() {
    try {
      if (document.getElementById("ytm-inline-eq")) return;
      const titleEl = document.querySelector("ytmusic-player-bar yt-formatted-string.title");
      if (!titleEl || !titleEl.parentElement) return;
      const eq = el("span", { id: "ytm-inline-eq" }, [
        el("span"), el("span"), el("span"), el("span"),
      ]);
      titleEl.parentElement.style.display = "flex";
      titleEl.parentElement.style.alignItems = "center";
      titleEl.parentElement.appendChild(eq);
    } catch (_) {}
  }

  function getMediaState() {
    let title = "";
    let artist = "";
    let album = "";
    let thumbnail = "";

    try {
      if (navigator.mediaSession && navigator.mediaSession.metadata) {
        const md = navigator.mediaSession.metadata;
        title = (md.title || "").trim();
        artist = (md.artist || "").trim();
        album = (md.album || "").trim();
        if (md.artwork && md.artwork.length > 0) {
          const sorted = [...md.artwork].sort((a, b) => {
            const aw = parseInt((a.sizes || "0").split("x")[0], 10) || 0;
            const bw = parseInt((b.sizes || "0").split("x")[0], 10) || 0;
            return bw - aw;
          });
          thumbnail = sorted[0].src || "";
        }
      }
    } catch (_) {}

    if (!title) {
      const titleEl = document.querySelector("ytmusic-player-bar yt-formatted-string.title, ytmusic-player-bar .title");
      if (titleEl) title = titleEl.textContent.trim();
    }
    if (!artist) {
      const bylineEl = document.querySelector("ytmusic-player-bar yt-formatted-string.byline, ytmusic-player-bar .byline");
      if (bylineEl) {
        const parts = bylineEl.textContent.trim().split("•").map((s) => s.trim()).filter(Boolean);
        artist = parts[0] || "";
        if (!album) album = parts[1] || "";
      }
    }
    if (!thumbnail) {
      const thumbEl = document.querySelector("ytmusic-player-bar img.image");
      if (thumbEl) thumbnail = thumbEl.getAttribute("src") || "";
    }

    if (thumbnail.includes("=w") && thumbnail.includes("-h")) {
      thumbnail = thumbnail.replace(/=w\d+-h\d+[^"]*/, "=w512-h512-l90-rj");
    }

    const video = document.querySelector("video");
    const isPlaying = Boolean(video && !video.paused && !video.ended);
    const currentTime = video && isFinite(video.currentTime) ? Math.floor(video.currentTime) : 0;
    const duration = video && isFinite(video.duration) && video.duration > 0 ? Math.floor(video.duration) : 0;
    let videoId = "";
    try {
      videoId = new URLSearchParams(window.location.search).get("v") || "";
      if (!videoId) {
        const mp = document.querySelector("#movie_player");
        if (mp && typeof mp.getVideoData === "function") {
          videoId = (mp.getVideoData() && mp.getVideoData().video_id) || "";
        }
      }
    } catch (_) {}
    return { title, artist, album, thumbnail, isPlaying, currentTime, duration, videoId };
  }

  let lastAmbientUrl = "";
  let lastSentAmbient = "";
  function applyAmbientColor(thumbUrl, enabled) {
    try {
      const app = document.querySelector("ytmusic-app-layout > #content");
      if (!enabled || !thumbUrl) {
        if (app) app.style.backgroundImage = "";
        if (lastSentAmbient !== "") {
          lastSentAmbient = "";
          if (window.ipc && window.ipc.postMessage) {
            window.ipc.postMessage(JSON.stringify({ type: "ambient", color: "" }));
          }
        }
        return;
      }
      if (thumbUrl === lastAmbientUrl && lastSentAmbient) return;
      lastAmbientUrl = thumbUrl;
      const img = new Image();
      img.crossOrigin = "anonymous";
      img.onload = () => {
        try {
          const c = document.createElement("canvas");
          c.width = 16;
          c.height = 16;
          const ctx = c.getContext("2d");
          ctx.drawImage(img, 0, 0, 16, 16);
          const data = ctx.getImageData(0, 0, 16, 16).data;
          let r = 0, g = 0, b = 0, count = 0;
          for (let i = 0; i < data.length; i += 4) {
            const lum = (data[i] + data[i + 1] + data[i + 2]) / 3;
            if (lum > 28 && lum < 220) {
              r += data[i];
              g += data[i + 1];
              b += data[i + 2];
              count++;
            }
          }
          if (count > 0) {
            r = Math.round(r / count);
            g = Math.round(g / count);
            b = Math.round(b / count);
            const rgbaMain = `rgba(${r}, ${g}, ${b}, 0.18)`;
            const rgbaMini = `rgba(${r}, ${g}, ${b}, 0.34)`;
            if (app) {
              app.style.backgroundImage = `radial-gradient(circle at 20% 0%, ${rgbaMain}, transparent 55%)`;
            }
            if (rgbaMini !== lastSentAmbient) {
              lastSentAmbient = rgbaMini;
              if (window.ipc && window.ipc.postMessage) {
                window.ipc.postMessage(JSON.stringify({ type: "ambient", color: rgbaMini }));
              }
            }
          }
        } catch (_) {}
      };
      img.src = thumbUrl;
    } catch (_) {}
  }

  let audioCtx = null;
  let compNode = null;
  let mediaSrc = null;
  function applyCompressor(enabled) {
    try {
      const video = document.querySelector("video");
      if (!video) return;
      if (!enabled && !audioCtx) return;
      if (!audioCtx) {
        const AC = window.AudioContext || window.webkitAudioContext;
        if (!AC) return;
        audioCtx = new AC();
        mediaSrc = audioCtx.createMediaElementSource(video);
        compNode = audioCtx.createDynamicsCompressor();
        compNode.threshold.value = -24;
        compNode.knee.value = 30;
        compNode.ratio.value = 6;
        compNode.attack.value = 0.003;
        compNode.release.value = 0.25;
      }
      mediaSrc.disconnect();
      compNode.disconnect();
      if (enabled) {
        mediaSrc.connect(compNode);
        compNode.connect(audioCtx.destination);
      } else {
        mediaSrc.connect(audioCtx.destination);
      }
    } catch (_) {}
  }

  function maybeAutoConfirm(enabled) {
    if (!enabled) return;
    try {
      const dlg = document.querySelector("ytmusic-you-there-renderer");
      if (dlg) {
        const btn = dlg.querySelector("yt-button-renderer button, tp-yt-paper-button, button");
        if (btn) btn.click();
      }
    } catch (_) {}
  }

  function syncState() {
    try {
      injectStyle();
      injectInlineEq();
      injectSettingsUI();

      const curSettings = loadSettings();
      maybeAutoConfirm(curSettings.auto_confirm);

      // Re-dock settings button into top nav bar once rendered
      const navRight = document.querySelector("ytmusic-nav-bar .right-content");
      const gearBtn = document.getElementById("ytm-settings-btn");
      if (navRight && gearBtn && gearBtn.parentElement !== navRight) {
        gearBtn.classList.remove("ytm-floating-fallback");
        navRight.insertBefore(gearBtn, navRight.firstChild);
      }
      if (window.__ytmRefreshUpdateUI) window.__ytmRefreshUpdateUI();
      if (window.__ytmRefreshFriendsBtn) window.__ytmRefreshFriendsBtn();

      const state = getMediaState();
      if (state.thumbnail) applyAmbientColor(state.thumbnail, curSettings.ambient_mode);
      if (curSettings.audio_compressor && !audioCtx) applyCompressor(true);

      const eq = document.getElementById("ytm-inline-eq");
      if (eq) {
        eq.classList.toggle("playing", state.isPlaying);
      }

      const windowTitle = state.title
        ? state.artist
          ? `${state.title} - ${state.artist} · YT Wave Music`
          : `${state.title} · YT Wave Music`
        : "YT Wave Music";

      if (document.title !== windowTitle) {
        document.title = windowTitle;
      }

      const payload = JSON.stringify({
        type: "media",
        title: state.title,
        artist: state.artist,
        album: state.album,
        thumbnail: state.thumbnail,
        is_playing: state.isPlaying,
        current_time: state.currentTime,
        duration: state.duration,
        window_title: windowTitle,
      });

      if (payload !== lastPayload) {
        lastPayload = payload;
        if (window.ipc && window.ipc.postMessage) {
          window.ipc.postMessage(payload);
        }
        // Only write to Supabase on track change or play/pause change (cuts ~1800 req/hr -> ~120 req/hr)
        const presenceSig = `${state.videoId || ""}|${state.title}|${state.artist}|${state.isPlaying ? 1 : 0}`;
        if (presenceSig !== window.__ytmLastPresenceSig) {
          window.__ytmLastPresenceSig = presenceSig;
          if (window.__ytmPublishPresence) window.__ytmPublishPresence(state);
        }
      }
    } catch (_) {}
  }

  function clickButton(selector) {
    const btn = document.querySelector(selector);
    if (btn) btn.click();
  }

  window.addEventListener("keydown", (e) => {
    const tag = (e.target && e.target.tagName) || "";
    const isTyping =
      tag === "INPUT" ||
      tag === "TEXTAREA" ||
      (e.target && e.target.isContentEditable);

    if (e.ctrlKey && !e.altKey && !e.shiftKey) {
      switch (e.key) {
        case ",":
          e.preventDefault();
          if (window.__ytmOpenSettings) window.__ytmOpenSettings();
          break;
        case "ArrowRight":
          e.preventDefault();
          clickButton(".next-button");
          break;
        case "ArrowLeft":
          e.preventDefault();
          clickButton(".previous-button");
          break;
        case "m":
        case "M":
          e.preventDefault();
          clickButton(".volume");
          break;
      }
    } else if (!isTyping && e.code === "Space") {
      if (tag === "BODY" || tag === "HTML") {
        e.preventDefault();
        clickButton("#play-pause-button");
      }
    }
  });

  let attachedVideo = null;
  function attachVideoEvents() {
    const v = document.querySelector("video");
    if (v && v !== attachedVideo) {
      attachedVideo = v;
      ["play", "pause", "loadedmetadata", "ended"].forEach((ev) => {
        v.addEventListener(ev, syncState);
      });
      v.addEventListener("seeked", () => {
        syncState();
        if (window.__ytmPublishPresence) window.__ytmPublishPresence(getMediaState(), true);
      });
    }
  }

  function start() {
    const s = loadSettings();
    applySettings(s);
    sendSettings(s);
    sendHotkeys(s.hotkeys);
    syncState();
    attachVideoEvents();
    setInterval(() => {
      attachVideoEvents();
      syncState();
    }, 1000);
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", start);
  } else {
    start();
  }
})();
