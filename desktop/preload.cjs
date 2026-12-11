const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('whatsAppFloat', {
  minimize: () => ipcRenderer.send('window:minimize'),
  toggleMaximize: () => ipcRenderer.send('window:toggle-maximize'),
  close: () => ipcRenderer.send('window:close')
});

const STYLE_ID = 'whatsapp-float-desktop-style';
const BAR_ID = 'whatsapp-float-desktop-bar';
const LOCAL_HIDDEN = 'whatsapp-float-hide-local';
const REMOTE_FULL = 'whatsapp-float-remote-full';

function addStyle() {
  if (document.getElementById(STYLE_ID)) return;
  const style = document.createElement('style');
  style.id = STYLE_ID;
  style.textContent = `
    #${BAR_ID} {
      position: fixed; z-index: 2147483647; inset: 0 0 auto 0; height: 38px;
      display: flex; align-items: center; gap: 6px; padding: 0 9px 0 12px;
      color: #f5f7f8; background: rgba(17, 24, 29, .96);
      border-bottom: 1px solid rgba(255,255,255,.1);
      box-sizing: border-box; font: 12px/1.2 system-ui, sans-serif;
      -webkit-app-region: drag; user-select: none;
    }
    #${BAR_ID} .wf-brand { font-weight: 650; letter-spacing: .2px; margin-right: auto; }
    #${BAR_ID} button {
      -webkit-app-region: no-drag; border: 0; border-radius: 5px;
      padding: 6px 9px; color: inherit; background: #26343d;
      font: inherit; cursor: pointer;
    }
    #${BAR_ID} button:hover { background: #3a4b56; }
    #${BAR_ID} button:focus-visible { outline: 2px solid #62b6ff; outline-offset: 2px; }
    #${BAR_ID} button.wf-close:hover { background: #b42318; }
    body { padding-top: 38px !important; }
    body.${LOCAL_HIDDEN} video[data-wf-local="true"] { visibility: hidden !important; }
    body.${REMOTE_FULL} video[data-wf-remote="true"] {
      position: fixed !important; inset: 38px 0 0 0 !important;
      width: 100vw !important; height: calc(100vh - 38px) !important;
      max-width: none !important; max-height: none !important;
      object-fit: contain !important; z-index: 0 !important;
      background: #050505 !important;
    }
  `;
  document.documentElement.append(style);
}

function button(label, title, action, extraClass = '') {
  const el = document.createElement('button');
  el.type = 'button';
  el.textContent = label;
  el.title = title;
  el.setAttribute('aria-label', title);
  if (extraClass) el.className = extraClass;
  el.addEventListener('click', action);
  return el;
}

function addToolbar() {
  if (!document.body || document.getElementById(BAR_ID)) return;
  const bar = document.createElement('div');
  bar.id = BAR_ID;
  bar.setAttribute('role', 'toolbar');
  bar.setAttribute('aria-label', 'WhatsApp Float window and call controls');

  const brand = document.createElement('span');
  brand.className = 'wf-brand';
  brand.textContent = 'WhatsApp Float';
  bar.append(brand);

  bar.append(
    button('Share screen', 'Start WhatsApp screen sharing', startWhatsAppScreenShare),
    button('Hide preview', 'Hide or show your local camera preview', toggleLocalPreview),
    button('Full view', 'Expand the remote participant video', toggleRemoteFullView),
    button('−', 'Minimize window', () => window.whatsAppFloat.minimize()),
    button('□', 'Maximize or restore window', () => window.whatsAppFloat.toggleMaximize()),
    button('×', 'Close window', () => window.whatsAppFloat.close(), 'wf-close')
  );
  document.body.append(bar);
  refreshVideoTargets();
}

function startWhatsAppScreenShare() {
  const candidates = [...document.querySelectorAll('button,[role="button"]')];
  const target = candidates.find(el => {
    if (el.closest('#' + BAR_ID)) return false;
    const label = [
      el.getAttribute('aria-label'), el.getAttribute('title'),
      el.getAttribute('data-icon'), el.innerText
    ].filter(Boolean).join(' ').toLowerCase();
    return /(share.?screen|screen.?share|share your screen|bagikan layar|berbagi layar|compartilhar tela|compartir pantalla)/i.test(label);
  });
  if (target) target.click();
  else window.alert('WhatsApp screen-sharing control was not found. Start sharing from the WhatsApp call controls.');
}

function refreshVideoTargets() {
  const videos = [...document.querySelectorAll('video')].filter(video =>
    video.isConnected && video.getBoundingClientRect().width > 0 && video.getBoundingClientRect().height > 0
  );

  for (const video of videos) {
    const local = video.muted || video.volume === 0;
    video.dataset.wfLocal = local ? 'true' : 'false';
    video.dataset.wfRemote = local ? 'false' : 'true';
  }
  if (document.body.classList.contains(REMOTE_FULL)) {
    const remote = videos.find(video => video.dataset.wfRemote === 'true');
    if (!remote) document.body.classList.remove(REMOTE_FULL);
  }
}

function toggleLocalPreview() {
  refreshVideoTargets();
  const hidden = document.body.classList.toggle(LOCAL_HIDDEN);
  const control = document.querySelector('#' + BAR_ID + ' button[aria-label="Hide or show your local camera preview"]');
  if (control) {
    control.textContent = hidden ? 'Show preview' : 'Hide preview';
    control.setAttribute('aria-pressed', String(hidden));
  }
}

function toggleRemoteFullView() {
  refreshVideoTargets();
  const remote = document.querySelector('video[data-wf-remote="true"]');
  if (!remote) {
    window.alert('Remote video is not active yet. Join a video call first.');
    return;
  }
  const full = document.body.classList.toggle(REMOTE_FULL);
  const control = document.querySelector('#' + BAR_ID + ' button[aria-label="Expand the remote participant video"]');
  if (control) {
    control.textContent = full ? 'Exit full view' : 'Full view';
    control.setAttribute('aria-pressed', String(full));
  }
}

function initialize() {
  addStyle();
  addToolbar();
  refreshVideoTargets();
}

if (document.readyState === 'loading') {
  document.addEventListener('DOMContentLoaded', initialize, { once: true });
} else {
  initialize();
}

let refreshPending = false;
const observer = new MutationObserver(() => {
  if (!document.getElementById(STYLE_ID)) addStyle();
  if (!document.getElementById(BAR_ID)) addToolbar();
  if (refreshPending) return;
  refreshPending = true;
  setTimeout(() => {
    refreshPending = false;
    refreshVideoTargets();
  }, 150);
});
observer.observe(document.documentElement, { childList: true, subtree: true });
