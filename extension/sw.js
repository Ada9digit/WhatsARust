const WINDOW_KEY = 'whatsappFloatingWindowId';
const NATIVE_HOST = 'com.ada9digit.whatsappfloat';
let nativePort = null;
let openingWindow = null;

function startNativeHost() {
  if (nativePort) return;
  try {
    const port = chrome.runtime.connectNative(NATIVE_HOST);
    nativePort = port;
    port.onMessage.addListener(message => {
      if (message?.type === 'ready') console.info('WhatsApp Float native helper connected.');
    });
    port.onDisconnect.addListener(() => {
      const error = chrome.runtime.lastError;
      nativePort = null;
      if (error) console.warn('WhatsApp Float native helper disconnected:', error.message);
    });
  } catch (error) {
    nativePort = null;
    console.error('Unable to connect to WhatsApp Float native helper:', error);
  }
}

async function openOrFocusWhatsApp() {
  if (openingWindow) return openingWindow;
  openingWindow = (async () => {
    const stored = await chrome.storage.local.get(WINDOW_KEY);
    const existingId = stored[WINDOW_KEY];
    if (existingId !== undefined) {
      try {
        await chrome.windows.update(existingId, {focused: true});
        startNativeHost();
        return;
      } catch {
        await chrome.storage.local.remove(WINDOW_KEY);
      }
    }
    const win = await chrome.windows.create({
      url: 'https://web.whatsapp.com/', type: 'popup', focused: true,
      width: 1100, height: 800
    });
    if (win.id !== undefined) await chrome.storage.local.set({[WINDOW_KEY]: win.id});
    startNativeHost();
  })();
  try { await openingWindow; }
  catch (error) { console.error('Unable to open WhatsApp floating window:', error); }
  finally { openingWindow = null; }
}

chrome.action.onClicked.addListener(() => void openOrFocusWhatsApp());
chrome.windows.onRemoved.addListener(async windowId => {
  const stored = await chrome.storage.local.get(WINDOW_KEY);
  if (stored[WINDOW_KEY] === windowId) await chrome.storage.local.remove(WINDOW_KEY);
});
