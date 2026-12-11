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
    /* Only blur the chat-list title and the explicit conversation title. */
    html.war-hide-contact-names #pane-side [data-testid="cell-frame-title"],
    html.war-hide-contact-names header [data-testid="conversation-info-header"] [title] {
      filter: blur(7px) !important;
    }

    /* Restrict photo filtering to avatar containers in the chat list/header. */
    html.war-hide-contact-photos #pane-side [data-testid="cell-frame-avatar"],
    html.war-hide-contact-photos #pane-side [data-testid="avatar"],
    html.war-hide-contact-photos header [data-testid="conversation-info-header"] [data-testid="avatar"] {
      filter: blur(9px) !important;
    }

    html.war-hide-media [data-testid="msg-container"] img,
    html.war-hide-media [data-testid="msg-container"] video,
    html.war-hide-media [data-testid="media-viewer"],
    html.war-hide-media [data-testid="media-url-provider"],
    html.war-hide-media [data-testid="document-thumb"] {
      filter: blur(12px) !important;
    }

    html.war-hide-message-preview #pane-side [data-testid="cell-frame-secondary"] [dir="auto"],
    html.war-hide-message-preview #pane-side [data-testid="last-msg-status"] {
      filter: blur(7px) !important;
    }

    html.war-hide-inchat-messages [data-testid="msg-container"] .selectable-text {
      filter: blur(7px) !important;
    }

    /* Hover over blurred content to reveal it temporarily. */
    html.war-hide-contact-names #pane-side [data-testid="cell-frame-title"]:hover,
    html.war-hide-contact-names header [data-testid="conversation-info-header"] [title]:hover,
    html.war-hide-contact-photos #pane-side [data-testid="cell-frame-avatar"]:hover,
    html.war-hide-contact-photos #pane-side [data-testid="avatar"]:hover,
    html.war-hide-contact-photos header [data-testid="conversation-info-header"] [data-testid="avatar"]:hover,
    html.war-hide-media [data-testid="msg-container"] img:hover,
    html.war-hide-media [data-testid="msg-container"] video:hover,
    html.war-hide-media [data-testid="media-viewer"]:hover,
    html.war-hide-media [data-testid="media-url-provider"]:hover,
    html.war-hide-media [data-testid="document-thumb"]:hover,
    html.war-hide-message-preview #pane-side [data-testid="cell-frame-secondary"] [dir="auto"]:hover,
    html.war-hide-message-preview #pane-side [data-testid="last-msg-status"]:hover,
    html.war-hide-inchat-messages [data-testid="msg-container"] .selectable-text:hover {
      filter: none !important;
    }

    html.war-hide-contact-names #pane-side [data-testid="cell-frame-title"],
    html.war-hide-contact-names header [data-testid="conversation-info-header"] [title],
    html.war-hide-contact-photos #pane-side [data-testid="cell-frame-avatar"],
    html.war-hide-contact-photos #pane-side [data-testid="avatar"],
    html.war-hide-contact-photos header [data-testid="conversation-info-header"] [data-testid="avatar"],
    html.war-hide-media [data-testid="msg-container"] img,
    html.war-hide-media [data-testid="msg-container"] video,
    html.war-hide-media [data-testid="media-viewer"],
    html.war-hide-media [data-testid="media-url-provider"],
    html.war-hide-media [data-testid="document-thumb"],
    html.war-hide-message-preview #pane-side [data-testid="cell-frame-secondary"] [dir="auto"],
    html.war-hide-message-preview #pane-side [data-testid="last-msg-status"],
    html.war-hide-inchat-messages [data-testid="msg-container"] .selectable-text {
      transition: filter 120ms ease;
    }

    @media (prefers-reduced-motion: reduce) {
      html.war-hide-contact-names *,
      html.war-hide-contact-photos *,
      html.war-hide-media *,
      html.war-hide-message-preview *,
      html.war-hide-inchat-messages * {
        transition: none !important;
      }
    }
  `;
  (document.head || document.documentElement).append(style);
})();
