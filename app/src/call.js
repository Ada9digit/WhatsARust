// Injected into WhatsApp call windows (popups opened by WhatsApp Web).
// - a thin drag strip replaces the missing title bar
// - a gear button that opens the call settings menu (native, shown by the app)
// - helper for the diagnostics dump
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

  function isMirrored(v) {
    try {
      const t = getComputedStyle(v).transform;
      if (!t || t === "none") return false;
      const m = t.match(/matrix\(([^)]+)\)/);
      return !!m && parseFloat(m[1].split(",")[0]) < 0;
    } catch (_) { return false; }
  }

  function ensure() {
    const root = document.documentElement;
    if (!root) return;
    if (window.__WAR_NATIVE) return; // Linux/macOS: the window has its own title bar and the settings are in the app menu
    if (!document.getElementById("war-drag")) {
      const d = document.createElement("div");
      d.id = "war-drag";
      d.style.cssText = "position:fixed;top:0;left:0;right:0;height:28px;z-index:2147483646;-webkit-app-region:drag;app-region:drag;";
      root.append(d);
    }
    gear();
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
        " muted=" + v.muted + " mirrored=" + isMirrored(v) + " tracks=[" + tracks + "]");
      out.push("   chain: " + chain.join(" < "));
    });
    try { window.ipc.postMessage("diag:" + out.join("\n")); } catch (_) {}
  };
  window.__war_call_set = o => { window.__WAR_CALL = o || {}; };
  setInterval(ensure, 600);
  document.addEventListener("DOMContentLoaded", ensure);
  ensure();
})();
