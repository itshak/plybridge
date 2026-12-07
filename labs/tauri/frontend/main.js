const invoke = window.__TAURI__.core.invoke;
const status = document.querySelector("#status");
const rows = document.querySelector("#rows");
let queue = Promise.resolve();
let running = false;
let pollPending = false;
const job = document.querySelector("#job");
function navigate(action) {
  queue = queue.then(async () => {
    try {
      const [heading, values, progress, active] = await invoke("navigate", {action});
      if (job.textContent !== progress) job.textContent = progress;
      running = active;
      if (status.textContent === heading) return;
      rows.replaceChildren(...values.map(value => {
        const li = document.createElement("li");
        li.textContent = value;
        return li;
      }));
      status.textContent = heading;
    } catch (e) { status.textContent = String(e); }
  });
  return queue;
}
document.querySelectorAll("button[data-action]").forEach(button =>
  button.addEventListener("click", () => navigate(button.dataset.action)));
navigate("first");

setInterval(() => {
  if (running && !pollPending) {
    pollPending = true;
    navigate("refresh").finally(() => { pollPending = false; });
  }
}, 100);
