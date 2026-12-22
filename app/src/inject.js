// Injected by WhatsAppRS into every page load (main frame). Only acts on WhatsApp Web.
(() => {
  "use strict";
  if (location.hostname !== "web.whatsapp.com") return;

  const KEY = "whatsapprsSettings";
  const FILTERS = [
    ["contactNames", "Names", "war-hide-contact-names"],
    ["contactPhotos", "Photos", "war-hide-contact-photos"],
    ["media", "Media", "war-hide-media"],
    ["messagePreview", "Previews", "war-hide-message-preview"],
    ["inChatMessages", "Text", "war-hide-inchat-messages"]
  ];

  let st = {};
  try { st = JSON.parse(localStorage.getItem(KEY) || "{}"); } catch (_) {}
  const save = () => { try { localStorage.setItem(KEY, JSON.stringify(st)); } catch (_) {} };
  const ipc = msg => { try { window.ipc.postMessage(msg); } catch (_) {} };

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
    #war-panel { position: fixed; right: 10px; bottom: 10px; z-index: 2147483647; font: 600 13px system-ui, sans-serif; display: flex; flex-direction: column; align-items: flex-end; gap: 6px; }
    #war-panel .war-list { display: none; flex-direction: column; gap: 4px; background: #111b21ee; padding: 8px; border-radius: 10px; box-shadow: 0 6px 24px #0008; }
    #war-panel.open .war-list { display: flex; }
    #war-panel button { cursor: pointer; border: 1px solid #3b4a42; border-radius: 16px; padding: 5px 12px; background: #1f2c33; color: #cfe0d6; font: inherit; }
    #war-panel button.on { background: #25d366; color: #04230f; border-color: #25d366; }
    #war-panel .war-gear { opacity: .55; width: 34px; height: 34px; padding: 0; border-radius: 50%; font-size: 16px; }
    #war-panel .war-gear:hover, #war-panel.open .war-gear { opacity: 1; }
  `;

  function applyClasses() {
    const root = document.documentElement;
    if (!root) return;
    for (const [key, , cls] of FILTERS) root.classList.toggle(cls, !!st[key]);
  }

  function build() {
    const style = document.createElement("style");
    style.id = "whatsapprs-style";
    style.textContent = css;
    document.documentElement.append(style);

    const panel = document.createElement("div");
    panel.id = "war-panel";
    const list = document.createElement("div");
    list.className = "war-list";
    const buttons = [];
    const refresh = () => { for (const [b, key] of buttons) b.classList.toggle("on", !!st[key]); applyClasses(); };
    const add = (label, key, onToggle) => {
      const b = document.createElement("button");
      b.textContent = label;
      b.addEventListener("click", () => { st[key] = !st[key]; save(); refresh(); if (onToggle) onToggle(); });
      list.append(b);
      buttons.push([b, key]);
    };
    add("Always on top", "pin", () => ipc(st.pin ? "pin:1" : "pin:0"));
    for (const [key, label] of FILTERS) add("Blur " + label.toLowerCase(), key);
    const gear = document.createElement("button");
    gear.className = "war-gear";
    gear.title = "WhatsAppRS (Ctrl+Shift+P: always on top)";
    gear.textContent = "\u2699";
    gear.addEventListener("click", () => panel.classList.toggle("open"));
    panel.append(list, gear);
    document.documentElement.append(panel);
    refresh();
    ipc(st.pin ? "pin:1" : "pin:0");

    addEventListener("keydown", e => {
      if (e.ctrlKey && e.shiftKey && e.code === "KeyP") {
        e.preventDefault();
        st.pin = !st.pin; save(); refresh(); ipc(st.pin ? "pin:1" : "pin:0");
      }
    });
  }

  applyClasses();
  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", build, { once: true });
  else build();
})();
