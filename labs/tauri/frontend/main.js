const invoke = window.__TAURI__.core.invoke;
const status = document.querySelector("#status");
const rows = document.querySelector("#rows");
let queue = Promise.resolve();
function navigate(action) {
  queue = queue.then(async () => {
    try {
      const [heading, values] = await invoke("navigate", {action});
      rows.replaceChildren(...values.map(value => {
        const li = document.createElement("li");
        li.textContent = value;
        return li;
      }));
      status.textContent = heading;
    } catch (e) { status.textContent = String(e); }
  });
}
document.querySelectorAll("button[data-action]").forEach(button =>
  button.addEventListener("click", () => navigate(button.dataset.action)));
navigate("first");
