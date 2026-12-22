// Injected into WhatsApp call windows (popups opened by WhatsApp Web).
// - a thin drag strip replaces the missing title bar
// - optionally hides your own camera preview (heuristic, see README)
(() => {
  "use strict";
  // Settings button: asks the app to show its native menu.
  function gear() {
    if (document.getElementById("war-gear") || !document.body) return;
    const b = document.createElement("button");
    b.id = "war-gear";
    b.textContent = "\u2699";
    b.title = "Call settings";
    b.style.cssText = "position:fixed;top:2px;right:44px;width:26px;height:24px;z-index:2147483647;border:0;border-radius:6px;" +
      "background:rgba(0,0,0,.35);color:#fff;font-size:15px;line-height:24px;cursor:pointer;padding:0;opacity:.55;-webkit-app-region:no-drag;app-region:no-drag;";
    b.onmouseenter = () => { b.style.opacity = "1"; };
    b.onmouseleave = () => { b.style.opacity = ".55"; };
    b.onclick = () => post("menu");
    document.documentElement.append(b);
  }

  // Tell the app when the page closes itself so the empty window does not linger.
  const post = m => { try { window.ipc.postMessage(m); } catch (_) {} };
  window.close = () => post("close");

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
      return !!st && st.getVideoTracks && st.getVideoTracks().some(t => (window.__war_local || new Set()).has(t.id));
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
      const small = vids.length > 1 && areas[i] > 0 && areas[i] < max * 0.5;
      const isSelf = hasLocal(v) || isMirrored(v) || (small && (v.muted || vids.length === 2));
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
    gear();
    hideSelf();
  }

  const desc = el => el ? el.tagName.toLowerCase() + (el.id ? "#" + el.id : "") +
    (typeof el.className === "string" && el.className ? "." + el.className.trim().split(/\s+/).slice(0, 3).join(".") : "") : "";
  window.__war_diag = () => {
    const out = [];
    out.push("hooked=" + !!window.__war_hooked + " getUserMedia calls=" + (window.__war_gum || 0) + " blurred=" + (window.__war_blurred || 0));
    out.push("settings=" + JSON.stringify(window.__WAR_CALL || {}) + " viewport=" + innerWidth + "x" + innerHeight);
    document.querySelectorAll("video,canvas").forEach((v, i) => {
      const r = v.getBoundingClientRect();
      let tracks = "";
      try { tracks = (v.srcObject ? v.srcObject.getTracks().map(t => t.kind + ":" + t.label + ":" + ((window.__war_local || new Set()).has(t.id) ? "LOCAL" : "remote")).join(",") : "none"); } catch (_) {}
      const chain = [];
      for (let e = v, n = 0; e && n < 6; e = e.parentElement, n++) chain.push(desc(e));
      out.push("#" + i + " " + v.tagName + " " + Math.round(r.left) + "," + Math.round(r.top) + " " + Math.round(r.width) + "x" + Math.round(r.height) +
        " muted=" + v.muted + " mirrored=" + isMirrored(v) + " tracks=[" + tracks + "] self-hidden=" + !!(v.closest && v.closest("[data-war-self]")));
      out.push("   chain: " + chain.join(" < "));
    });
    try { window.ipc.postMessage("diag:" + out.join("\n")); } catch (_) {}
  };
  window.__war_call_set = o => { window.__WAR_CALL = o || {}; hideSelf(); };
  setInterval(ensure, 600);
  document.addEventListener("DOMContentLoaded", ensure);
  ensure();
})();
