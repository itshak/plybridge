const invoke = window.__TAURI__.core.invoke;
const status = document.querySelector("#status");
const rows = document.querySelector("#rows");
const viewport = document.querySelector("#viewport");
const grid = document.querySelector("#grid");
const job = document.querySelector("#job");
const selection = document.querySelector("#selection");
let queue = Promise.resolve(), count = 0, selected = null, running = false, pollPending = false;
const height = 24, windowSize = 40;
let displayedStart = -1, displayedCount = -1, displayedSelection = null;
function spacer(n) {
  const tr = document.createElement("tr");
  tr.className = "spacer"; tr.setAttribute("aria-hidden", "true");
  const td = document.createElement("td"); td.colSpan = 4;
  td.style.height = (n * height) + "px"; tr.append(td); return tr;
}
async function render(force = false) {
  const start = Math.max(0, Math.min(count - windowSize, Math.floor(viewport.scrollTop / height) - 5));
  if (!force && start === displayedStart && count === displayedCount && selected === displayedSelection) return;
  const data = await invoke("visible_rows", {start, limit:windowSize});
  const oldFocus = document.activeElement?.dataset?.id;
  const elements = [spacer(start)];
  data.forEach(([id, cells], i) => {
    const tr = document.createElement("tr");
    tr.setAttribute("aria-rowindex", String(start + i + 2));
    tr.setAttribute("aria-selected", String(id === selected));
    cells.forEach((text, column) => {
      const td = document.createElement("td");
      if (column === 0) {
        const button = document.createElement("button");
        button.textContent = text; button.dataset.id = String(id);
        button.addEventListener("click", () => navigate("select:" + id));
        td.append(button);
      } else { td.textContent = text; }
      tr.append(td);
    });
    elements.push(tr);
  });
  elements.push(spacer(Math.max(0,count-start-data.length)));
  rows.replaceChildren(...elements);
  if (oldFocus) rows.querySelector('button[data-id="' + oldFocus + '"]')?.focus({preventScroll:true});
  displayedStart=start; displayedCount=count; displayedSelection=selected;
}
function navigate(action) {
  queue = queue.then(async () => {
    try {
      const [n, position, label, progress, active, id] = await invoke("navigate", {action});
      if (job.textContent !== progress) job.textContent = progress;
      if (selection.textContent !== label) selection.textContent = label;
      running = active;
      if (status.textContent !== n + " logical rows") status.textContent = n + " logical rows";
      count = n; selected = id;
      grid.setAttribute("aria-rowcount", String(n+1));
      if (["first","previous","next","last","sort","filter"].includes(action)) {
        // Populate spacers before jumping on the first render.
        await render(true); viewport.scrollTop = position * height;
        await render(true);
      } else if (action.startsWith("select:")) await render(true);
    } catch(e) { status.textContent = String(e); }
  });
  return queue;
}
let scrollPending=false;
viewport.addEventListener("scroll", () => {
  if (scrollPending) return;
  scrollPending=true;
  queue=queue.then(()=>render()).catch(e=>status.textContent=String(e)).finally(()=>scrollPending=false);
});
document.querySelectorAll("button[data-action]").forEach(button =>
  button.addEventListener("click", () => navigate(button.dataset.action)));
navigate("first");
setInterval(() => {
  if (running && !pollPending) {
    pollPending = true;
    navigate("refresh").finally(() => { pollPending = false; });
  }
}, 100);
