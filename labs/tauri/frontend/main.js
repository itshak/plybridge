const invoke = window.__TAURI__.core.invoke;
const status = document.querySelector("#status");
invoke("fixture_rows").then(n => document.querySelector("#heading").textContent = "PlyBridge lab: " + n + " logical rows").catch(e => status.textContent = String(e));
document.querySelector("#probe").addEventListener("click", async () => {
 try { status.textContent = await invoke("read_row"); } catch(e) { status.textContent = String(e); }
});
