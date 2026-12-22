// Injected into WhatsApp call windows (popups opened by WhatsApp Web).
// - a thin drag strip replaces the missing title bar
// - optionally hides your own camera preview (heuristic, see README)
(() => {
  "use strict";
  // Remember our own camera tracks (getUserMedia / peer-connection senders) so the self preview can be told apart reliably.
  const localTracks = new Set();
  try {
    const md = navigator.mediaDevices;
    const gum = md && md.getUserMedia && md.getUserMedia.bind(md);
    if (gum) {
      md.getUserMedia = async (...a) => {
        const st = await gum(...a);
        try { st.getVideoTracks().forEach(t => localTracks.add(t.id)); } catch (_) {}
        return st;
      };
    }
    const RPC = window.RTCPeerConnection;
    if (RPC && RPC.prototype.addTrack) {
      const add = RPC.prototype.addTrack;
      RPC.prototype.addTrack = function (t, ...r) {
        try { if (t && t.kind === "video") localTracks.add(t.id); } catch (_) {}
        return add.call(this, t, ...r);
      };
    }
  } catch (_) {}

  // Tell the app when the page closes itself so the empty window does not linger.
  const post = m => { try { window.ipc.postMessage(m); } catch (_) {} };
  window.close = () => post("close");
  addEventListener("pagehide", () => post("close"));

  const hideSelfOn = () => !!(window.__WAR_CALL && window.__WAR_CALL.hideSelf);

  function isMirrored(v) {
    try {
      const t = getComputedStyle(v).transform;
      if (!t || t === "none") return false;
      const m = t.match(/matrix\(([^)]+)\)/);
      return !!m && parseFloat(m[1].split(",")[0]) < 0;
    } catch (_) { return false; }
  }

  // Climb to the outermost wrapper that is about the same size as the video (the preview "card").
  function tileOf(v) {
    let el = v;
    const r = v.getBoundingClientRect();
    while (el.parentElement && el.parentElement !== document.body && el.parentElement !== document.documentElement) {
      const p = el.parentElement.getBoundingClientRect();
      if (p.width > r.width * 1.15 + 8 || p.height > r.height * 1.15 + 8) break;
      el = el.parentElement;
    }
    return el;
  }

  function hasLocal(v) {
    try {
      const st = v.srcObject;
      return !!st && st.getVideoTracks && st.getVideoTracks().some(t => localTracks.has(t.id));
    } catch (_) { return false; }
  }

  // Largest ancestor that is clearly a small preview card (not the whole call area) and holds only this video.
  function cardOf(v) {
    const vw = innerWidth * innerHeight;
    let el = v;
    while (el.parentElement && el.parentElement !== document.body) {
      const p = el.parentElement;
      const r = p.getBoundingClientRect();
      if (r.width * r.height > vw * 0.4 || p.querySelectorAll("video").length > 1) break;
      el = p;
    }
    return el;
  }

  function hideSelf() {
    const on = hideSelfOn();
    const vids = [...document.querySelectorAll("video")];
    const areas = vids.map(v => { const r = v.getBoundingClientRect(); return r.width * r.height; });
    const max = Math.max(0, ...areas);
    vids.forEach((v, i) => {
      const small = vids.length > 1 && areas[i] < max * 0.5;
      const isSelf = hasLocal(v) || isMirrored(v) || (small && v.muted);
      const tile = cardOf(v);
      if (isSelf && on) {
        tile.setAttribute("data-war-self", "1");
        tile.style.visibility = "hidden";
      } else if (tile.getAttribute("data-war-self")) {
        tile.removeAttribute("data-war-self");
        tile.style.visibility = "";
      }
    });
  }

  function ensure() {
    const root = document.documentElement;
    if (!root) return;
    if (!document.getElementById("war-drag")) {
      const d = document.createElement("div");
      d.id = "war-drag";
      d.style.cssText = "position:fixed;top:0;left:0;right:0;height:28px;z-index:2147483646;-webkit-app-region:drag;app-region:drag;";
      root.append(d);
    }
    hideSelf();
  }

  window.__war_call_set = o => { window.__WAR_CALL = o || {}; hideSelf(); };
  setInterval(ensure, 600);
  document.addEventListener("DOMContentLoaded", ensure);
  ensure();
})();
