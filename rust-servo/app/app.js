const connectionLabel = document.querySelector("#connection-label");

async function request(path, method = "GET") {
  const response = await fetch(path, { method, cache: "no-store" });
  if (!response.ok && response.status !== 204) {
    throw new Error(`Local host returned HTTP ${response.status}`);
  }
  return response;
}

async function refreshStatus() {
  try {
    const response = await request("/api/status");
    const status = await response.json();
    connectionLabel.textContent = status.protocol === "not_configured"
      ? "Native core online · protocol pending"
      : "Native core online";
  } catch {
    connectionLabel.textContent = "Native core unavailable";
  }
}

document.querySelector("#drag-region").addEventListener("mousedown", (event) => {
  if (event.button === 0) request("/api/window/drag", "POST");
});

document.querySelector("#minimize").addEventListener("click", () => request("/api/window/minimize", "POST"));
document.querySelector("#close").addEventListener("click", () => request("/api/window/close", "POST"));
document.querySelector("#topmost").addEventListener("click", async (event) => {
  await request("/api/window/topmost", "POST");
  event.currentTarget.classList.toggle("active");
});

refreshStatus();
