(() => {
  "use strict";

  if (location.hostname !== "web.whatsapp.com" || window.__whatsappFloatInstalled) return;
  window.__whatsappFloatInstalled = true;

  const STORAGE = {
    blur: "wf.blur",
    local: "wf.hideLocal",
    full: "wf.remoteFull"
  };

  const state = {
    blur: localStorage.getItem(STORAGE.blur) === "1",
    hideLocal: localStorage.getItem(STORAGE.local) === "1",
    remoteFull: localStorage.getItem(STORAGE.full) === "1"
  };

  const style = document.createElement("style");
  style.id = "whatsapp-float-style";
  style.textContent = `
    #whatsapp-float-toolbar {
      position: fixed; z-index: 2147483647; top: 8px; right: 12px;
      display: flex; gap: 5px; align-items: center; padding: 6px;
      border: 1px solid rgba(255,255,255,.18); border-radius: 10px;
      background: rgba(18,18,18,.94); color: #fff; font: 12px/1.2 system-ui,sans-serif;
      box-shadow: 0 3px 18px rgba(0,0,0,.35); user-select: none;
    }
    #whatsapp-float-toolbar button {
      border: 0; border-radius: 6px; padding: 7px 9px; color: #fff;
      background: #343434; cursor: pointer; font: inherit; white-space: nowrap;
    }
    #whatsapp-float-toolbar button:hover { background: #505050; }
    #whatsapp-float-toolbar button[aria-pressed="true"] { background: #176b45; }
    #whatsapp-float-toolbar .wf-window { background: #222; }
    body.wf-blur [data-testid="chat-list"],
    body.wf-blur [aria-label="Chat list"],
    body.wf-blur [data-testid="conversation-info-header"],
    body.wf-blur [data-testid="cell-frame-title"],
    body.wf-blur [data-testid="msg-container"] img,
    body.wf-blur [data-testid="msg-container"] video,
    body.wf-blur [data-testid="avatar"],
    body.wf-blur [data-testid="default-user"] {
      filter: blur(9px) !important;
      transition: filter .12s ease;
    }
    body.wf-blur [data-testid="chat-list"]:hover,
    body.wf-blur [aria-label="Chat list"]:hover,
    body.wf-blur [data-testid="conversation-info-header"]:hover,
    body.wf-blur [data-testid="cell-frame-title"]:hover,
    body.wf-blur [data-testid="msg-container"] img:hover,
    body.wf-blur [data-testid="msg-container"] video:hover {
      filter: none !important;
    }
    video[data-wf-local-hidden="1"] { display: none !important; pointer-events: none !important; }
    body.wf-remote-full video[data-wf-remote="1"] {
      position: fixed !important; inset: 0 !important; z-index: 2147483000 !important;
      width: 100vw !important; height: 100vh !important; max-width: none !important;
      max-height: none !important; object-fit: contain !important; background: #000 !important;
    }
    body.wf-remote-full #whatsapp-float-toolbar { opacity: .35; }
    body.wf-remote-full #whatsapp-float-toolbar:hover { opacity: 1; }
  `;
  (document.head || document.documentElement).appendChild(style);

  const toolbar = document.createElement("div");
  toolbar.id = "whatsapp-float-toolbar";
  toolbar.innerHTML = `
    <button data-action="share" title="Share screen">Share</button>
    <button data-action="local" title="Hide or show your local preview">Hide self</button>
    <button data-action="full" title="Show remote participant full view">Remote full</button>
    <button data-action="blur" title="Toggle privacy blur">Blur OFF</button>
    <button class="wf-window" data-action="topmost" title="Toggle always on top">Top</button>
    <button class="wf-window" data-action="minimize" title="Minimize window">−</button>
    <button class="wf-window" data-action="close" title="Close window">×</button>
  `;

  function save() {
    localStorage.setItem(STORAGE.blur, state.blur ? "1" : "0");
    localStorage.setItem(STORAGE.local, state.hideLocal ? "1" : "0");
    localStorage.setItem(STORAGE.full, state.remoteFull ? "1" : "0");
    document.body.classList.toggle("wf-blur", state.blur);
    document.body.classList.toggle("wf-remote-full", state.remoteFull);
    toolbar.querySelector('[data-action="blur"]').textContent = state.blur ? "Blur ON" : "Blur OFF";
    toolbar.querySelector('[data-action="blur"]').setAttribute("aria-pressed", String(state.blur));
    toolbar.querySelector('[data-action="local"]').textContent = state.hideLocal ? "Show self" : "Hide self";
    toolbar.querySelector('[data-action="local"]').setAttribute("aria-pressed", String(state.hideLocal));
    toolbar.querySelector('[data-action="full"]').setAttribute("aria-pressed", String(state.remoteFull));
  }

  function visible(el) {
    const r = el.getBoundingClientRect();
    const s = getComputedStyle(el);
    return r.width > 20 && r.height > 20 && s.display !== "none" && s.visibility !== "hidden";
  }

  function isLocalVideo(video) {
    if (!video.srcObject || !video.muted) return false;
    const tracks = video.srcObject.getVideoTracks?.() || [];
    return tracks.some(track => {
      try { return track.readyState === "live" && !!track.getSettings?.().deviceId; }
      catch (_) { return false; }
    });
  }

  function updateVideos() {
    const videos = [...document.querySelectorAll("video")].filter(visible);
    const remote = videos.filter(v => !isLocalVideo(v)).sort((a, b) => {
      const ra = a.getBoundingClientRect(), rb = b.getBoundingClientRect();
      return (rb.width * rb.height) - (ra.width * ra.height);
    });
    for (const video of videos) {
      const local = isLocalVideo(video);
      video.dataset.wfLocalHidden = local && state.hideLocal ? "1" : "0";
      video.dataset.wfRemote = remote.length && remote[0] === video ? "1" : "0";
      if (!state.remoteFull) video.style.removeProperty("position");
    }
  }

  function clickScreenShare() {
    const candidates = [...document.querySelectorAll("button,[role=button]")].filter(visible);
    const target = candidates.find(el => {
      const label = [el.getAttribute("aria-label"), el.getAttribute("title"),
        el.getAttribute("data-testid"), el.innerText].filter(Boolean).join(" ").toLowerCase();
      return /share screen|share your screen|screen share|share-screen|bagikan layar|berbagi layar/.test(label);
    });
    if (target) target.click();
    else alert("Kontrol screen share WhatsApp tidak ditemukan. Mulai panggilan terlebih dahulu atau periksa dukungan getDisplayMedia pada build Servo ini.");
  }

  async function nativeAction(action) {
    try {
      await fetch("http://127.0.0.1:17381/" + action, {
        method: "POST", mode: "no-cors", body: "whatsapp-float"
      });
    } catch (_) {}
  }

  toolbar.addEventListener("pointerdown", event => {
    if (event.target === toolbar) nativeAction("drag");
  });

  toolbar.addEventListener("click", event => {
    const button = event.target.closest("button[data-action]");
    if (!button) return;
    switch (button.dataset.action) {
      case "share": clickScreenShare(); break;
      case "local": state.hideLocal = !state.hideLocal; save(); updateVideos(); break;
      case "full": state.remoteFull = !state.remoteFull; save(); updateVideos(); break;
      case "blur": state.blur = !state.blur; save(); break;
      case "topmost": nativeAction("topmost"); break;
      case "minimize": nativeAction("minimize"); break;
      case "close": nativeAction("close"); break;
    }
  });

  function install() {
    if (!document.body) return;
    if (!toolbar.isConnected) document.body.appendChild(toolbar);
    save();
    updateVideos();
  }

  const observer = new MutationObserver(() => {
    install();
    updateVideos();
  });
  observer.observe(document.documentElement, { childList: true, subtree: true });
  window.addEventListener("resize", updateVideos);
  install();
  setInterval(updateVideos, 1500);
})();
