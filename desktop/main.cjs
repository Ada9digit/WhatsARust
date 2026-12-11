const { app, BrowserWindow, desktopCapturer, dialog, ipcMain, session, shell } = require('electron');
const path = require('node:path');

const WHATSAPP_URL = 'https://web.whatsapp.com/';
const ALLOWED_ORIGINS = new Set(['https://web.whatsapp.com', 'https://whatsapp.com']);

let mainWindow;

function isWhatsAppUrl(value) {
  try {
    const url = new URL(value);
    return url.protocol === 'https:' && (url.hostname === 'web.whatsapp.com' || url.hostname === 'whatsapp.com');
  } catch {
    return false;
  }
}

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
    if (isWhatsAppUrl(url)) {
      mainWindow.loadURL(url);
    } else {
      void shell.openExternal(url);
    }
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
    const origin = webContents.getURL();
    const allowed = isWhatsAppUrl(origin);
    callback(allowed && ['media', 'display-capture', 'notifications'].includes(permission));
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
