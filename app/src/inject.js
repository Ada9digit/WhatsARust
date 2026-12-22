// Injected by WhatsAppRS into every page load (main frame). Only acts on WhatsApp Web.
// Settings come from the native menu (Rust): window.__war.set({...}) is called on each change.
(() => {
  "use strict";
  if (location.hostname !== "web.whatsapp.com") return;

  const CLS = {
    contactNames: "war-hide-contact-names",
    contactPhotos: "war-hide-contact-photos",
    media: "war-hide-media",
    messagePreview: "war-hide-message-preview",
    inChatMessages: "war-hide-inchat-messages"
  };
  let cur = window.__WAR_INIT || {};
  window.__war_cfg = cur;

  const css = `
    html.war-hide-contact-names #pane-side [data-testid="cell-frame-title"],
    html.war-hide-contact-names header [data-testid="conversation-info-header"] span[dir="auto"][title] { filter: blur(7px) !important; }
    html.war-hide-contact-photos #pane-side [data-testid="cell-frame-avatar"],
    html.war-hide-contact-photos #pane-side [data-testid="avatar"],
    html.war-hide-contact-photos #pane-side img:not([class*="emoji"]),
    html.war-hide-contact-photos #pane-side [data-icon^="default-"],
    html.war-hide-contact-photos #main header img:not([class*="emoji"]),
    html.war-hide-contact-photos #main header [data-icon^="default-"] { filter: blur(9px) !important; }
    html.war-hide-media [data-testid="msg-container"] img,
    html.war-hide-media [data-testid="msg-container"] video,
    html.war-hide-media [data-testid="media-viewer"],
    html.war-hide-media [data-testid="document-thumb"] { filter: blur(12px) !important; }
    html.war-hide-message-preview #pane-side [data-testid="cell-frame-secondary"] [dir="auto"],
    html.war-hide-message-preview #pane-side [data-testid="last-msg-status"] { filter: blur(7px) !important; }
    html.war-hide-inchat-messages [data-testid="msg-container"] .selectable-text { filter: blur(7px) !important; }
    html.war-hide-contact-names #pane-side [data-testid="cell-frame-title"]:hover,
    html.war-hide-contact-names header [data-testid="conversation-info-header"] span[dir="auto"][title]:hover,
    html.war-hide-contact-photos #pane-side [data-testid="cell-frame-avatar"]:hover,
    html.war-hide-contact-photos #pane-side [data-testid="avatar"]:hover,
    html.war-hide-contact-photos #pane-side img:not([class*="emoji"]):hover,
    html.war-hide-contact-photos #pane-side [data-icon^="default-"]:hover,
    html.war-hide-contact-photos #main header img:not([class*="emoji"]):hover,
    html.war-hide-contact-photos #main header [data-icon^="default-"]:hover,
    html.war-hide-media [data-testid="msg-container"] img:hover,
    html.war-hide-media [data-testid="msg-container"] video:hover,
    html.war-hide-media [data-testid="media-viewer"]:hover,
    html.war-hide-media [data-testid="document-thumb"]:hover,
    html.war-hide-message-preview #pane-side [data-testid="cell-frame-secondary"] [dir="auto"]:hover,
    html.war-hide-message-preview #pane-side [data-testid="last-msg-status"]:hover,
    html.war-hide-inchat-messages [data-testid="msg-container"] .selectable-text:hover { filter: none !important; }
  `;

  // A constructed stylesheet is not blocked by the page's Content-Security-Policy.
  function installCss() {
    try {
      const sheet = new CSSStyleSheet();
      sheet.replaceSync(css);
      document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet];
    } catch (_) {
      const style = document.createElement("style");
      style.textContent = css;
      (document.head || document.documentElement).append(style);
    }
  }

  function apply() {
    const root = document.documentElement;
    if (!root) return;
    for (const [key, cls] of Object.entries(CLS)) root.classList.toggle(cls, !!cur[key]);
  }

  // Notifications: WebView2 keeps a stored "denied" answer that the page cannot undo, so WhatsApp showed
  // "Allow notifications". Replace the Notification API with one that asks the app to show a toast.
  const shown = (t, o) => {
    if (cur.notify === false) return;
    const hideName = cur.contactNames, hideText = cur.messagePreview || cur.inChatMessages;
    const title = hideName ? "WhatsApp" : String((t == null ? "" : t)).slice(0, 100);
    const body = hideText ? "New message" : String((o && o.body) || "").slice(0, 300);
    try { window.ipc.postMessage("notify:" + title + "\u0001" + body); } catch (_) {}
  };
  try {
    const Shim = function (title, opts) {
      this.title = title; this.body = (opts && opts.body) || ""; this.onclick = null; this.onclose = null;
      shown(title, opts);
    };
    Shim.prototype.close = function () {};
    Shim.prototype.addEventListener = function () {};
    Shim.prototype.removeEventListener = function () {};
    Object.defineProperty(Shim, "permission", { get: () => "granted" });
    Shim.requestPermission = cb => { if (typeof cb === "function") cb("granted"); return Promise.resolve("granted"); };
    Shim.maxActions = 0;
    window.Notification = Shim;
    const perms = navigator.permissions;
    if (perms && perms.query) {
      const q = perms.query.bind(perms);
      perms.query = d => (d && d.name === "notifications"
        ? Promise.resolve({ state: "granted", onchange: null, addEventListener() {}, removeEventListener() {} })
        : q(d));
    }
    if (window.ServiceWorkerRegistration) {
      ServiceWorkerRegistration.prototype.showNotification = function (t, o) { shown(t, o); return Promise.resolve(); };
    }
  } catch (_) {}

  window.__war = { set(next) { cur = next || {}; window.__war_cfg = cur; apply(); } };

  installCss();
  apply();
  document.addEventListener("DOMContentLoaded", () => {
    apply();
    // WhatsApp rewrites the <html> class list; put ours back when that happens.
    new MutationObserver(apply).observe(document.documentElement, { attributes: true, attributeFilter: ["class"] });
  }, { once: true });
})();
