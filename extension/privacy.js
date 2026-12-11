(() => {
  "use strict";
  if (location.hostname !== "web.whatsapp.com") return;

  const KEY = "whatsarustPrivacySettings";
  const CLASS_BY_SETTING = {
    contactNames: "war-hide-contact-names",
    contactPhotos: "war-hide-contact-photos",
    media: "war-hide-media",
    messagePreview: "war-hide-message-preview",
    inChatMessages: "war-hide-inchat-messages"
  };
  const DEFAULTS = Object.fromEntries(Object.keys(CLASS_BY_SETTING).map(key => [key, false]));

  function apply(settings) {
    const root = document.documentElement;
    if (!root) return;
    for (const [key, className] of Object.entries(CLASS_BY_SETTING)) {
      root.classList.toggle(className, Boolean(settings[key]));
    }
  }

  chrome.storage.local.get(KEY).then(saved => apply({ ...DEFAULTS, ...(saved[KEY] || {}) }));
  chrome.storage.onChanged.addListener((changes, area) => {
    if (area === "local" && changes[KEY]) apply({ ...DEFAULTS, ...(changes[KEY].newValue || {}) });
  });

  const style = document.createElement("style");
  style.id = "whatsarust-privacy-style";
  style.textContent = `
    html.war-hide-contact-names [data-testid="cell-frame-title"],
    html.war-hide-contact-names [data-testid="conversation-info-header"] [dir="auto"] {
      filter: blur(7px) !important;
    }
    html.war-hide-contact-photos [data-testid="avatar"],
    html.war-hide-contact-photos [data-testid="default-user"],
    html.war-hide-contact-photos [data-testid="cell-frame-avatar"] img,
    html.war-hide-contact-photos [data-testid="conversation-info-header"] img {
      filter: blur(9px) !important;
    }
    html.war-hide-media [data-testid="msg-container"] img,
    html.war-hide-media [data-testid="msg-container"] video,
    html.war-hide-media [data-testid="media-viewer"],
    html.war-hide-media [data-testid="media-url-provider"],
    html.war-hide-media [data-testid="document-thumb"] {
      filter: blur(12px) !important;
    }
    html.war-hide-message-preview [data-testid="cell-frame-secondary"],
    html.war-hide-message-preview [data-testid="last-msg-status"] {
      filter: blur(7px) !important;
    }
    html.war-hide-inchat-messages [data-testid="msg-container"] .selectable-text,
    html.war-hide-inchat-messages [data-testid="msg-container"] [dir="auto"] {
      filter: blur(7px) !important;
    }
  `;
  (document.head || document.documentElement).append(style);
})();
