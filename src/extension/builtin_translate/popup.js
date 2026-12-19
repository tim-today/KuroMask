const langEl = document.getElementById("lang");
const statusEl = document.getElementById("status");

chrome.storage.local.get({ target_lang: "zh-CN" }, (res) => {
  langEl.value = res.target_lang || "zh-CN";
});

langEl.addEventListener("change", () => {
  chrome.storage.local.set({ target_lang: langEl.value });
  statusEl.textContent = "Saved: " + langEl.value;
});

document.getElementById("btn").addEventListener("click", async () => {
  const [tab] = await chrome.tabs.query({ active: true, currentWindow: true });
  if (!tab || !tab.id) return;
  chrome.tabs.sendMessage(tab.id, { type: "KM_TRANSLATE_SELECTION", targetLang: langEl.value }, (resp) => {
    if (chrome.runtime.lastError) {
      statusEl.textContent = "Page does not allow script injection";
      return;
    }
    statusEl.textContent = resp && resp.ok ? "Translated" : "Select text on the page first";
  });
});
