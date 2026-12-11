const { app, BrowserWindow, desktopCapturer, dialog, ipcMain, session, shell } = require('electron');
const path = require('node:path');
const fs = require('node:fs');
const crypto = require('node:crypto');

const WHATSAPP_URL = 'https://web.whatsapp.com/';
const PRIVACY_FILE = () => path.join(app.getPath('userData'), 'privacy-settings.json');
let mainWindow;

function isWhatsAppUrl(value) {
  try {
    const url = new URL(value);
    return url.protocol === 'https:' && (url.hostname === 'web.whatsapp.com' || url.hostname === 'whatsapp.com');
  } catch {
    return false;
  }
}

function readPrivacySettings() {
  try {
    const data = JSON.parse(fs.readFileSync(PRIVACY_FILE(), 'utf8'));
    return {
      blurEnabled: data.blurEnabled === true,
      password: data.password && typeof data.password.salt === 'string' && typeof data.password.hash === 'string'
        ? data.password : null
    };
  } catch {
    return { blurEnabled: false, password: null };
  }
}

function writePrivacySettings(settings) {
  const file = PRIVACY_FILE();
  fs.mkdirSync(path.dirname(file), { recursive: true });
  const temporary = file + '.tmp';
  fs.writeFileSync(temporary, JSON.stringify(settings, null, 2), { mode: 0o600 });
  fs.renameSync(temporary, file);
}

function senderIsWhatsApp(event) {
  return isWhatsAppUrl(event.senderFrame?.url || event.sender?.getURL?.() || '');
}

function hashPassword(password, salt = crypto.randomBytes(16).toString('hex')) {
  const hash = crypto.scryptSync(password, salt, 64).toString('hex');
  return { salt, hash };
}

function verifyPassword(password, record) {
  if (typeof password !== 'string' || !record) return false;
  const actual = crypto.scryptSync(password, record.salt, 64);
  const expected = Buffer.from(record.hash, 'hex');
  return expected.length === actual.length && crypto.timingSafeEqual(actual, expected);
}

ipcMain.handle('privacy:get-state', event => {
  if (!senderIsWhatsApp(event)) return { blurEnabled: false, hasPassword: false };
  const settings = readPrivacySettings();
  return { blurEnabled: settings.blurEnabled, hasPassword: Boolean(settings.password) };
});

ipcMain.handle('privacy:set-blur', (event, enabled) => {
  if (!senderIsWhatsApp(event)) return false;
  const settings = readPrivacySettings();
  settings.blurEnabled = enabled === true;
  writePrivacySettings(settings);
  return settings.blurEnabled;
});

ipcMain.handle('privacy:set-password', (event, password) => {
  if (!senderIsWhatsApp(event) || typeof password !== 'string' || password.length < 8 || password.length > 128) return false;
  const settings = readPrivacySettings();
  if (settings.password) return false;
  settings.password = hashPassword(password);
  writePrivacySettings(settings);
  return true;
});

ipcMain.handle('privacy:verify-password', (event, password) => {
  if (!senderIsWhatsApp(event)) return false;
  return verifyPassword(password, readPrivacySettings().password);
});

ipcMain.handle('privacy:change-password', (event, currentPassword, newPassword) => {
  if (!senderIsWhatsApp(event) || typeof newPassword !== 'string' || newPassword.length < 8 || newPassword.length > 128) return false;
  const settings = readPrivacySettings();
  if (!verifyPassword(currentPassword, settings.password)) return false;
  settings.password = hashPassword(newPassword);
  writePrivacySettings(settings);
  return true;
});

ipcMain.handle('privacy:remove-password', (event, password) => {
  if (!senderIsWhatsApp(event)) return false;
  const settings = readPrivacySettings();
  if (!verifyPassword(password, settings.password)) return false;
  settings.password = null;
  writePrivacySettings(settings);
  return true;
});

function createWindow() {
  mainWindow = new BrowserWindow({
    width: 1280,
    height: 820,
    minWidth: 760,
    minHeight: 520,
    show: false,
    frame: false,
    autoHideMenuBar: true,
    backgroundColor: '#101418',
    title: 'WhatsApp Float',
    webPreferences: {
      preload: path.join(__dirname, 'preload.cjs'),
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: true,
      webSecurity: true
    }
  });

  mainWindow.once('ready-to-show', () => mainWindow.show());
  mainWindow.on('closed', () => { mainWindow = null; });

  mainWindow.webContents.setWindowOpenHandler(({ url }) => {
    if (isWhatsAppUrl(url)) mainWindow.loadURL(url);
    else void shell.openExternal(url);
    return { action: 'deny' };
  });

  mainWindow.webContents.on('will-navigate', (event, url) => {
    if (!isWhatsAppUrl(url)) {
      event.preventDefault();
      void shell.openExternal(url);
    }
  });

  void mainWindow.loadURL(WHATSAPP_URL);
}

ipcMain.on('window:minimize', () => mainWindow?.minimize());
ipcMain.on('window:toggle-maximize', () => {
  if (!mainWindow) return;
  if (mainWindow.isMaximized()) mainWindow.unmaximize();
  else mainWindow.maximize();
});
ipcMain.on('window:close', () => mainWindow?.close());

async function chooseDisplaySource(request, callback) {
  if (!request.videoRequested || !mainWindow || mainWindow.isDestroyed()) {
    callback(null);
    return;
  }

  try {
    const sources = await desktopCapturer.getSources({
      types: ['screen', 'window'],
      thumbnailSize: { width: 0, height: 0 },
      fetchWindowIcons: false
    });

    if (!sources.length) {
      callback(null);
      return;
    }

    const buttons = sources.map(source => source.name.slice(0, 70));
    buttons.push('Cancel');
    const { response } = await dialog.showMessageBox(mainWindow, {
      type: 'question',
      title: 'Share your screen',
      message: 'Choose a screen or application window to share with the WhatsApp call.',
      buttons,
      cancelId: buttons.length - 1,
      defaultId: 0,
      noLink: true
    });

    if (response < 0 || response >= sources.length) {
      callback(null);
      return;
    }

    const selected = sources[response];
    callback({
      video: selected,
      ...(request.audioRequested ? { audio: 'loopback' } : {})
    });
  } catch (error) {
    console.error('Screen source selection failed:', error);
    callback(null);
  }
}

app.whenReady().then(() => {
  session.defaultSession.setPermissionRequestHandler((webContents, permission, callback) => {
    callback(isWhatsAppUrl(webContents.getURL()) && ['media', 'display-capture'].includes(permission));
  });

  session.defaultSession.setDisplayMediaRequestHandler(chooseDisplaySource);
  createWindow();

  app.on('activate', () => {
    if (BrowserWindow.getAllWindows().length === 0) createWindow();
  });
});

app.on('window-all-closed', () => {
  if (process.platform !== 'darwin') app.quit();
});
