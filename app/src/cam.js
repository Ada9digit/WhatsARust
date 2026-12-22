// Camera hook shared by the main window and call windows: remembers our own camera tracks and
// optionally blurs the picture. Runs before the page scripts.
(() => {
  "use strict";
  // Remember our own camera tracks (getUserMedia / peer-connection senders) so the self preview can be told apart reliably.
  const localTracks = (window.__war_local = new Set());
  const blurOn = () => {
    const c = window.__WAR_CALL;
    if (c) return !!c.blurBg;
    return !!(window.__war_cfg && window.__war_cfg.blurBg);
  };
  try {
    const md = navigator.mediaDevices;
    const gum = md && md.getUserMedia && md.getUserMedia.bind(md);
    if (gum) {
      md.getUserMedia = async (...a) => {
        window.__war_gum = (window.__war_gum || 0) + 1;
        let st = await gum(...a);
        try { if (st.getVideoTracks().length && blurOn()) { st = blurStream(st); window.__war_blurred = (window.__war_blurred || 0) + 1; }; } catch (_) {}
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

  // Background blur: not person segmentation. The picture is blurred except a soft oval in the middle,
  // which is where a face usually is. Wraps the camera at getUserMedia time; the flag is read per frame.
  function blurStream(src) {
    const vt = src.getVideoTracks()[0];
    const set = vt.getSettings();
    const w = set.width || 640, h = set.height || 480;
    const vid = document.createElement("video");
    vid.muted = true; vid.playsInline = true;
    vid.srcObject = new MediaStream([vt]);
    vid.play().catch(() => {});
    const cv = document.createElement("canvas"); cv.width = w; cv.height = h;
    const ctx = cv.getContext("2d");
    const mask = document.createElement("canvas"); mask.width = w; mask.height = h;
    const mx = mask.getContext("2d");
    let running = true;
    const draw = () => {
      if (!running) return;
      if (vid.readyState >= 2) {
        if (blurOn()) {
          ctx.filter = "blur(10px)";
          ctx.drawImage(vid, 0, 0, w, h);
          ctx.filter = "none";
          mx.globalCompositeOperation = "source-over";
          mx.clearRect(0, 0, w, h);
          mx.drawImage(vid, 0, 0, w, h);
          mx.globalCompositeOperation = "destination-in";
          mx.save();
          mx.translate(w / 2, h * 0.5);
          mx.scale(w * 0.34, h * 0.52);
          const g = mx.createRadialGradient(0, 0, 0.6, 0, 0, 1);
          g.addColorStop(0, "rgba(0,0,0,1)");
          g.addColorStop(1, "rgba(0,0,0,0)");
          mx.fillStyle = g;
          mx.fillRect(-1, -1, 2, 2);
          mx.restore();
          ctx.drawImage(mask, 0, 0);
        } else {
          ctx.drawImage(vid, 0, 0, w, h);
        }
      }
      if (vid.requestVideoFrameCallback) vid.requestVideoFrameCallback(draw); else setTimeout(draw, 33);
    };
    draw();
    const out = new MediaStream([...cv.captureStream(30).getVideoTracks(), ...src.getAudioTracks()]);
    const ot = out.getVideoTracks()[0];
    const stop = ot.stop.bind(ot);
    ot.stop = () => { running = false; vt.stop(); stop(); };
    vt.addEventListener("ended", () => { running = false; });
    return out;
  }
  window.__war_hooked = true;
})();
