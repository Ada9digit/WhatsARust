const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('whatsAppFloat', {
  minimize: () => ipcRenderer.send('window:minimize'),
  toggleMaximize: () => ipcRenderer.send('window:toggle-maximize'),
  close: () => ipcRenderer.send('window:close'),
  privacy: {
    getState: () => ipcRenderer.invoke('privacy:get-state'),
    setBlur: enabled => ipcRenderer.invoke('privacy:set-blur', enabled),
    setPassword: password => ipcRenderer.invoke('privacy:set-password', password),
    verifyPassword: password => ipcRenderer.invoke('privacy:verify-password', password),
    changePassword: (currentPassword, newPassword) => ipcRenderer.invoke('privacy:change-password', currentPassword, newPassword),
    removePassword: password => ipcRenderer.invoke('privacy:remove-password', password)
  }
});

const STYLE_ID = 'whatsapp-float-desktop-style';
const BAR_ID = 'whatsapp-float-desktop-bar';
const MODAL_ID = 'whatsapp-float-privacy-modal';
const LOCAL_HIDDEN = 'whatsapp-float-hide-local';
const REMOTE_FULL = 'whatsapp-float-remote-full';
const PRIVACY_BLUR = 'whatsapp-float-privacy-blur';
let privacyState = { blurEnabled: false, hasPassword: false };
let locked = false;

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
    #${BAR_ID} button, #${MODAL_ID} button {
      -webkit-app-region: no-drag; border: 0; border-radius: 5px;
      padding: 6px 9px; color: inherit; background: #26343d;
      font: inherit; cursor: pointer;
    }
    #${BAR_ID} button:hover, #${MODAL_ID} button:hover { background: #3a4b56; }
    #${BAR_ID} button.wf-privacy { min-width: 104px; display: inline-flex; align-items: center; justify-content: space-between; gap: 8px; }
    #${BAR_ID} button.wf-privacy::after { content: ''; width: 25px; height: 14px; flex: 0 0 25px; border-radius: 999px; background: #65737c; box-shadow: inset 0 0 0 1px #8b979e; transition: background .15s ease; }
    #${BAR_ID} button.wf-privacy[aria-pressed="true"]::after { background: #16865b; box-shadow: inset 0 0 0 1px #42bd8c; }
    #${BAR_ID} button.wf-privacy::before { content: ''; position: absolute; width: 10px; height: 10px; margin-left: 76px; border-radius: 50%; background: #fff; transition: transform .15s ease; pointer-events: none; }
    #${BAR_ID} button.wf-privacy[aria-pressed="true"]::before { transform: translateX(11px); }
    #${BAR_ID} button:focus-visible, #${MODAL_ID} button:focus-visible { outline: 2px solid #62b6ff; outline-offset: 2px; }
    #${BAR_ID} button.wf-close:hover { background: #b42318; }
    body { padding-top: 38px !important; }
    body.${LOCAL_HIDDEN} video[data-wf-local="true"] { visibility: hidden !important; }
    body.${REMOTE_FULL} video[data-wf-remote="true"] {
      position: fixed !important; inset: 38px 0 0 0 !important;
      width: 100vw !important; height: calc(100vh - 38px) !important;
      max-width: none !important; max-height: none !important;
      object-fit: contain !important; z-index: 0 !important; background: #050505 !important;
    }
    body.${PRIVACY_BLUR} [data-testid="cell-frame-container"],
    body.${PRIVACY_BLUR} [data-testid="conversation-header"] [dir="auto"],
    body.${PRIVACY_BLUR} [data-testid="conversation-panel-messages"] img,
    body.${PRIVACY_BLUR} [data-testid="conversation-panel-messages"] video,
    body.${PRIVACY_BLUR} [data-testid="conversation-panel-messages"] [data-testid="media-url-provider"],
    body.${PRIVACY_BLUR} [data-testid="contact-info-drawer"] img {
      filter: blur(8px) !important; transition: filter .12s ease !important;
    }
    body.${PRIVACY_BLUR} [data-testid="cell-frame-container"]:hover,
    body.${PRIVACY_BLUR} [data-testid="conversation-header"]:hover [dir="auto"],
    body.${PRIVACY_BLUR} [data-testid="conversation-panel-messages"] img:hover,
    body.${PRIVACY_BLUR} [data-testid="conversation-panel-messages"] video:hover,
    body.${PRIVACY_BLUR} [data-testid="conversation-panel-messages"] [data-testid="media-url-provider"]:hover,
    body.${PRIVACY_BLUR} [data-testid="contact-info-drawer"] img:hover {
      filter: none !important;
    }
    #${MODAL_ID} {
      position: fixed; inset: 0; z-index: 2147483647;
      display: flex; align-items: center; justify-content: center;
      padding: 24px; box-sizing: border-box; color: #f5f7f8;
      background: rgba(5, 9, 12, .97); font: 14px/1.45 system-ui, sans-serif;
    }
    #${MODAL_ID} .wf-dialog {
      width: min(360px, 100%); display: grid; gap: 12px;
      padding: 22px; border: 1px solid #34434d; border-radius: 12px;
      background: #151e24; box-shadow: 0 18px 60px #0009;
    }
    #${MODAL_ID} h2 { margin: 0; font-size: 18px; }
    #${MODAL_ID} p { margin: 0; color: #b8c4cb; }
    #${MODAL_ID} input {
      box-sizing: border-box; width: 100%; padding: 10px 11px;
      color: #f5f7f8; background: #0e151a; border: 1px solid #40515d;
      border-radius: 6px; font: inherit;
    }
    #${MODAL_ID} .wf-actions { display: flex; gap: 8px; justify-content: flex-end; }
    #${MODAL_ID} .wf-error { min-height: 18px; color: #ff9d91; }
    #${MODAL_ID}[hidden] { display: none !important; }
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
    button('Blur OFF', 'Turn privacy blur ON or OFF for chats, names, photos and media', togglePrivacyBlur, 'wf-privacy'),
    button('Lock', 'Set a local password or lock WhatsApp Float', handleLock),
    button('−', 'Minimize window', () => window.whatsAppFloat.minimize()),
    button('□', 'Maximize or restore window', () => window.whatsAppFloat.toggleMaximize()),
    button('×', 'Close window', () => window.whatsAppFloat.close(), 'wf-close')
  );
  document.body.append(bar);
  addPrivacyModal();
  refreshVideoTargets();
  refreshPrivacyButton();
}

function addPrivacyModal() {
  if (!document.body || document.getElementById(MODAL_ID)) return;
  const modal = document.createElement('section');
  modal.id = MODAL_ID;
  modal.hidden = true;
  modal.setAttribute('role', 'dialog');
  modal.setAttribute('aria-modal', 'true');
  modal.innerHTML = `
    <form class="wf-dialog">
      <h2></h2>
      <p></p>
      <input type="password" autocomplete="current-password" maxlength="128" required>
      <input class="wf-confirm" type="password" autocomplete="new-password" maxlength="128" required hidden>
      <div class="wf-error" role="status" aria-live="polite"></div>
      <div class="wf-actions">
        <button type="button" class="wf-cancel">Cancel</button>
        <button type="submit" class="wf-submit">Continue</button>
      </div>
    </form>`;
  document.body.append(modal);
  modal.querySelector('.wf-cancel').addEventListener('click', () => {
    if (!locked) modal.hidden = true;
  });
  modal.querySelector('form').addEventListener('submit', submitPrivacyDialog);
}

let dialogMode = 'unlock';

function openPrivacyDialog(mode) {
  const modal = document.getElementById(MODAL_ID);
  if (!modal) return;
  dialogMode = mode;
  const title = modal.querySelector('h2');
  const description = modal.querySelector('p');
  const password = modal.querySelector('input:not(.wf-confirm)');
  const confirm = modal.querySelector('.wf-confirm');
  const cancel = modal.querySelector('.wf-cancel');
  const submit = modal.querySelector('.wf-submit');
  const error = modal.querySelector('.wf-error');
  title.textContent = mode === 'setup' ? 'Create privacy password' : mode === 'change' ? 'Change privacy password' : mode === 'remove' ? 'Disable password lock' : 'WhatsApp Float is locked';
  description.textContent = mode === 'setup'
    ? 'Create a local password with at least 8 characters. It is not sent to a server.'
    : mode === 'change' ? 'Enter your current password and a new password.'
    : mode === 'remove' ? 'Enter your current password to disable the lock.'
    : 'Enter your local password to reveal WhatsApp Web.';
  password.value = '';
  password.placeholder = mode === 'setup' ? 'New password (8+ characters)' : 'Current password';
  confirm.hidden = !['setup', 'change'].includes(mode);
  confirm.value = '';
  confirm.placeholder = 'Confirm new password';
  confirm.required = !confirm.hidden;
  cancel.hidden = locked;
  submit.textContent = mode === 'setup' ? 'Create and lock' : mode === 'change' ? 'Save password' : mode === 'remove' ? 'Disable lock' : 'Unlock';
  error.textContent = '';
  modal.hidden = false;
  password.focus();
}

async function submitPrivacyDialog(event) {
  event.preventDefault();
  const modal = document.getElementById(MODAL_ID);
  const password = modal.querySelector('input:not(.wf-confirm)').value;
  const confirm = modal.querySelector('.wf-confirm').value;
  const error = modal.querySelector('.wf-error');
  let success = false;

  if (['setup', 'change'].includes(dialogMode) && password.length < 8) {
    error.textContent = 'Password must contain at least 8 characters.';
    return;
  }
  if (['setup', 'change'].includes(dialogMode) && password !== confirm) {
    error.textContent = 'Passwords do not match.';
    return;
  }

  try {
    if (dialogMode === 'setup') success = await window.whatsAppFloat.privacy.setPassword(password);
    else if (dialogMode === 'change') success = await window.whatsAppFloat.privacy.changePassword(password, confirm);
    else if (dialogMode === 'remove') success = await window.whatsAppFloat.privacy.removePassword(password);
    else success = await window.whatsAppFloat.privacy.verifyPassword(password);
  } catch {
    success = false;
  }

  if (!success) {
    error.textContent = dialogMode === 'setup' ? 'Could not save password.' : 'Password is incorrect or the operation failed.';
    return;
  }

  if (dialogMode === 'setup') {
    privacyState.hasPassword = true;
    locked = true;
    modal.querySelector('input:not(.wf-confirm)').value = '';
    openPrivacyDialog('unlock');
    return;
  }

  if (dialogMode === 'unlock') {
    locked = false;
    modal.hidden = true;
    refreshLockButton();
    return;
  }

  if (dialogMode === 'remove') privacyState.hasPassword = false;
  if (dialogMode === 'change') privacyState.hasPassword = true;
  modal.hidden = true;
  refreshLockButton();
}

function handleLock() {
  if (!privacyState.hasPassword) {
    openPrivacyDialog('setup');
    return;
  }
  locked = true;
  openPrivacyDialog('unlock');
}

function refreshLockButton() {
  const control = document.querySelector('#' + BAR_ID + ' button[aria-label="Set a local password or lock WhatsApp Float"]');
  if (control) control.textContent = privacyState.hasPassword ? (locked ? 'Locked' : 'Lock') : 'Set password';
}

async function togglePrivacyBlur() {
  privacyState.blurEnabled = !privacyState.blurEnabled;
  try {
    privacyState.blurEnabled = await window.whatsAppFloat.privacy.setBlur(privacyState.blurEnabled);
  } catch {
    privacyState.blurEnabled = !privacyState.blurEnabled;
  }
  document.body.classList.toggle(PRIVACY_BLUR, privacyState.blurEnabled);
  refreshPrivacyButton();
}

function refreshPrivacyButton() {
  const control = document.querySelector('#' + BAR_ID + ' button[aria-label="Toggle privacy blur for chats, names, photos and media"]');
  if (control) {
    control.textContent = privacyState.blurEnabled ? 'Blur ON' : 'Blur OFF';
    control.setAttribute('aria-pressed', String(privacyState.blurEnabled));
  }
}

async function loadPrivacyState() {
  try {
    privacyState = await window.whatsAppFloat.privacy.getState();
  } catch {
    privacyState = { blurEnabled: false, hasPassword: false };
  }
  document.body.classList.toggle(PRIVACY_BLUR, privacyState.blurEnabled);
  refreshPrivacyButton();
  refreshLockButton();
  if (privacyState.hasPassword) {
    locked = true;
    openPrivacyDialog('unlock');
  }
}

function startWhatsAppScreenShare() {
  const candidates = [...document.querySelectorAll('button,[role="button"]')];
  const target = candidates.find(el => {
    if (el.closest('#' + BAR_ID)) return false;
    const label = [el.getAttribute('aria-label'), el.getAttribute('title'), el.getAttribute('data-icon'), el.innerText]
      .filter(Boolean).join(' ').toLowerCase();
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
  if (document.body.classList.contains(REMOTE_FULL) && !videos.some(video => video.dataset.wfRemote === 'true')) {
    document.body.classList.remove(REMOTE_FULL);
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
  if (!document.querySelector('video[data-wf-remote="true"]')) {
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
  void loadPrivacyState();
}

if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', initialize, { once: true });
else initialize();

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
