const APP_KEY = "whatsarustAppWindowId";
const WA_KEY = "whatsarustWhatsAppWindowId";
const TOPMOST_KEY = "whatsarustTopmost";
const HOST = "com.ada9digit.whatsappfloat";
let port = null;
let opening = null;

function connectHost() {
  if (port) return true;
  try {
    port = chrome.runtime.connectNative(HOST);
    port.onMessage.addListener(message => {
      if (message?.type === "ready") {\n        chrome.runtime.sendMessage({ type: "native-status", connected: true }).catch(() => {});\n        chrome.storage.local.get(TOPMOST_KEY).then(saved => {\n          if (saved[TOPMOST_KEY] && port) port.postMessage({ action: "setTopmost", enabled: true });\n        });\n      }
    });
    port.onDisconnect.addListener(() => {
      port = null;
      chrome.runtime.sendMessage({ type: "native-status", connected: false }).catch(() => {});
    });
    return true;
  } catch (error) {
    console.warn("WhatsARusT native helper unavailable:", error);
    port = null;
    return false;
  }
}

chrome.runtime.onStartup.addListener(() => { connectHost(); });
chrome.runtime.onInstalled.addListener(() => { connectHost(); });
connectHost();

async function openApp() {
  if (opening) return opening;
  opening = (async () => {
    const saved = await chrome.storage.local.get(APP_KEY);
    if (Number.isInteger(saved[APP_KEY])) {
      try { await chrome.windows.update(saved[APP_KEY], { focused: true }); connectHost(); return; }
      catch { await chrome.storage.local.remove(APP_KEY); }
    }
    const win = await chrome.windows.create({
      url: chrome.runtime.getURL("app.html"), type: "popup", focused: true,
      width: 440, height: 760
    });
    if (Number.isInteger(win.id)) await chrome.storage.local.set({ [APP_KEY]: win.id });
    connectHost();
  })();
  try { await opening; } finally { opening = null; }
}

async function openWhatsApp() {
  const saved = await chrome.storage.local.get(WA_KEY);
  if (Number.isInteger(saved[WA_KEY])) {
    try { await chrome.windows.update(saved[WA_KEY], { focused: true }); return; }
    catch { await chrome.storage.local.remove(WA_KEY); }
  }
  const win = await chrome.windows.create({
    url: "https://web.whatsapp.com/", type: "popup", focused: true,
    width: 1180, height: 820
  });
  if (Number.isInteger(win.id)) await chrome.storage.local.set({ [WA_KEY]: win.id });
}

chrome.action.onClicked.addListener(() => void openApp());

chrome.runtime.onMessage.addListener((message, _sender, respond) => {
  if (message?.type === "open-whatsapp") {
    openWhatsApp().then(() => respond({ ok: true }))
      .catch(error => respond({ ok: false, error: error.message }));
    return true;
  }
  if (message?.type === "open-app") {
    openApp().then(() => respond({ ok: true }))
      .catch(error => respond({ ok: false, error: error.message }));
    return true;
  }
  if (message?.type === "native-topmost") {
    const enabled = Boolean(message.enabled);
    const connected = connectHost();
    if (!connected || !port) { respond({ connected: false }); return false; }
    chrome.storage.local.set({ [TOPMOST_KEY]: enabled }).catch(() => {});
    port.postMessage({ action: "setTopmost", enabled });
    respond({ connected: true });
    return false;
  }
  if (message?.type === "get-status") {
    respond({ nativeConnected: Boolean(port) });
    return false;
  }
  return false;
});

chrome.windows.onRemoved.addListener(async id => {
  const saved = await chrome.storage.local.get([APP_KEY, WA_KEY]);
  const changes = {};
  if (saved[APP_KEY] === id) changes[APP_KEY] = null;
  if (saved[WA_KEY] === id) changes[WA_KEY] = null;
  if (Object.keys(changes).length) await chrome.storage.local.set(changes);
});
