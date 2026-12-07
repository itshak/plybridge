const invoke = window.__TAURI__.core.invoke;
const status = document.querySelector("#status");
const rows = document.querySelector("#rows");
const viewport = document.querySelector("#viewport");
const grid = document.querySelector("#grid");
const job = document.querySelector("#job");
const selection = document.querySelector("#selection");
let currentView = "games";
function statusText(node, value) {
  if (node.textContent !== value) {
    node.textContent = value;
    node.setAttribute("aria-label", value);
  }
}
let queue = Promise.resolve(), count = 0, selected = null, running = false, pollPending = false;
let height = 24; const windowSize = 40;
let displayedStart = -1, displayedCount = -1, displayedSelection = null;
function spacer(n) {
  const tr = document.createElement("tr");
  tr.className = "spacer"; tr.setAttribute("aria-hidden", "true");
  const td = document.createElement("td"); td.colSpan = 4;
  td.style.height = (n * height) + "px"; tr.append(td); return tr;
}
async function renderPreview(view) {
  for (const name of ["games","chart","board","settings"]) document.querySelector("#"+name+"-view").hidden = name!==view;
  if (view==="games" || view==="settings") return;
  const [description,squares,chart] = await invoke("preview");
  if (view==="chart") {
    document.querySelector("#chart").replaceChildren(...chart.map(([name,value])=>{
      const p=document.createElement("p"); p.textContent=name+": "+value+" units ";
      const meter=document.createElement("meter"); meter.min=0; meter.max=100; meter.value=value;
      meter.setAttribute("aria-label",name+": "+value+" units"); p.append(meter); return p;
    }));
  } else {
    statusText(document.querySelector("#board-description"),description);
    const board=document.querySelector("#board");
    const oldFocus=document.activeElement?.dataset?.square;
    board.replaceChildren(...squares.map(([display,label],i)=>{
      const b=document.createElement("button"); b.textContent=display; b.setAttribute("aria-label",label);
      b.className=(Math.floor(i/8)+i%8)%2===0?"light":"dark"; b.dataset.square=String(i); b.addEventListener("click",()=>navigate("square:"+i)); return b;
    }));
    if (oldFocus!==undefined) board.querySelector('button[data-square="'+oldFocus+'"]')?.focus({preventScroll:true});
  }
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
      if (["open-source","export-report"].includes(action)) {
        statusText(document.querySelector("#dialog-status"),await invoke("native_dialog",{action}));
        return;
      }
      const [n, position, label, progress, active, id, view, scale] = await invoke("navigate", {action});
      statusText(job,progress);
      statusText(selection,label);
      running = active;
      statusText(status,n+" logical rows");
      count = n; selected = id;
      if (action.startsWith("scale:")) {
        document.documentElement.style.fontSize=16*scale/100+"px";
        height=24*scale/100;
        document.documentElement.style.setProperty("--row-height",height+"px");
        displayedStart=-1;
        statusText(document.querySelector("#scale-status"),"Text scale "+scale+"%");
      }
      if (view!==currentView || ["flip","position","reset-board"].includes(action) || action.startsWith("square:")) {
        currentView=view; await renderPreview(view);
      }
      if (view!=="games") return;
      if (action==="games") await render(true);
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
