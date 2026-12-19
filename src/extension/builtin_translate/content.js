(() => {
  const DEFAULT_CFG = { target_lang: "zh-CN", auto_translate: false, shortcut: "Alt+T" };

  async function loadConfig() {
    try {
      const resp = await fetch(chrome.runtime.getURL("profile_override.json"));
      if (resp.ok) {
        const fileCfg = await resp.json();
        return Object.assign({}, DEFAULT_CFG, fileCfg);
      }
    } catch (_) {}
    return new Promise((resolve) => {
      chrome.storage.local.get(DEFAULT_CFG, (items) => resolve(items || DEFAULT_CFG));
    });
  }

  async function translateText(text, targetLang) {
    const q = encodeURIComponent(text.slice(0, 1500));
    const url = `https://translate.googleapis.com/translate_a/single?client=gtx&sl=auto&tl=${encodeURIComponent(targetLang)}&dt=t&q=${q}`;
    const res = await fetch(url);
    if (!res.ok) throw new Error("Translate HTTP " + res.status);
    const data = await res.json();
    return (data[0] || []).map((seg) => seg[0]).join("");
  }

  function showToast(translated) {
    let box = document.getElementById("__km_translate_toast");
    if (!box) {
      box = document.createElement("div");
      box.id = "__km_translate_toast";
      Object.assign(box.style, {
        position: "fixed",
        right: "18px",
        bottom: "18px",
        maxWidth: "380px",
        padding: "10px 14px",
        background: "#18181b",
        color: "#fafafa",
        fontSize: "13px",
        lineHeight: "1.5",
        borderRadius: "8px",
        boxShadow: "0 8px 24px rgba(0,0,0,0.35)",
        zIndex: "2147483647",
        cursor: "pointer"
      });
      box.onclick = () => box.remove();
      document.documentElement.appendChild(box);
    }
    box.textContent = translated;
  }

  chrome.runtime.onMessage.addListener((msg, _sender, sendResponse) => {
    if (msg && msg.type === "KM_TRANSLATE_SELECTION") {
      const text = (window.getSelection() || "").toString().trim();
      if (!text) {
        sendResponse({ ok: false, error: "no_selection" });
        return;
      }
      loadConfig().then(async (cfg) => {
        try {
          const out = await translateText(text, msg.targetLang || cfg.target_lang);
          showToast(out);
          sendResponse({ ok: true, translated: out });
        } catch (err) {
          sendResponse({ ok: false, error: String(err) });
        }
      });
      return true;
    }
  });

  document.addEventListener("keydown", async (e) => {
    if (e.altKey && (e.key === "t" || e.key === "T")) {
      const text = (window.getSelection() || "").toString().trim();
      if (!text) return;
      const cfg = await loadConfig();
      try {
        const out = await translateText(text, cfg.target_lang);
        showToast(out);
      } catch (_) {}
    }
  });
})();
