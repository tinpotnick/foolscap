// The page plays nothing itself. It asks the media service (through the
// one `player` command) and shows what the service says.
const invoke = window.__TAURI__.core.invoke;
const $ = (id) => document.getElementById(id);
let last = null;
let dragging = false;

const clock = (ms) => {
  if (ms < 0) return "–";
  const s = Math.floor(ms / 1000);
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  return (h ? h + ":" : "") + String(m).padStart(h ? 2 : 1, "0") + ":" + String(s % 60).padStart(2, "0");
};

function show(s) {
  last = s;
  $("title").textContent = s.title || "";
  $("clock").textContent = clock(s.position ?? -1) + " / " + clock(s.duration ?? -1) +
    (s.stage === "loading" ? "  (loading)" : "");
  $("toggle").textContent = s.wantsToPlay ? "Pause" : "Play";
  if (!dragging && s.duration > 0) $("bar").value = Math.round((s.position / s.duration) * 1000);
  $("loop").textContent = s.loopB > s.loopA
    ? "Repeating " + clock(s.loopA) + " to " + clock(s.loopB)
    : (s.loopA > 0 ? "Repeat will start at " + clock(s.loopA) : "");
  $("status").textContent = s.error || "";
}

async function ask(command, args) {
  try {
    show(await invoke("player", { command, args }));
  } catch (e) {
    $("status").textContent = String(e);
  }
}

$("load").onclick = () => ask("load", { url: $("url").value.trim(), title: "Test episode", artist: "Foolscap spike" });
$("toggle").onclick = () => ask(last && last.wantsToPlay ? "pause" : "play");
$("back").onclick = () => ask("seek", { position: Math.max(0, (last?.position ?? 0) - 10000) });
$("fwd").onclick = () => ask("seek", { position: (last?.position ?? 0) + 30000 });
$("speed").onchange = () => ask("speed", { speed: Number($("speed").value) });
$("bar").oninput = () => { dragging = true; };
$("bar").onchange = () => {
  dragging = false;
  if (last && last.duration > 0) ask("seek", { position: Math.round(($("bar").value / 1000) * last.duration) });
};
let a = 0;
$("markA").onclick = () => { a = last?.position ?? 0; ask("loop", { a, b: -1 }); };
$("markB").onclick = () => ask("loop", { a, b: last?.position ?? 0 });
$("clear").onclick = () => { a = 0; ask("loop", { a: 0, b: -1 }); };

// Spike: ask twice a second. The real app should be told, not ask.
setInterval(() => { if (!document.hidden) ask("state"); }, 500);
ask("state");
