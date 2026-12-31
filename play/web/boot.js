import { closeBook, fresh, handle, move, returnTuesday, undo, visit } from "./moves.js";
import { flash, icon, render, resizeWorld, sound, wake } from "./game.js";
import {
  activeFile,
  clock,
  days,
  haveSave,
  initialiseTown,
  nextStop,
  readOptions,
  restoreLocal,
  setCamera,
  st,
  who,
} from "./rules.js";
import { importWeek, openBook, summary } from "./book.js";
import { $, dialog, input, painted } from "./city.js";
function takeTurn(a, x, y) {
  switch (a) {
    case "step":
      closeBook();
      move([[1, 1]]);
      return true;
    case "stay":
      closeBook();
      move([
        [8, 0],
        [1, 1],
      ]);
      return true;
    case "next":
      closeBook();
      move([[1, (nextStop() - st.time) / 15]]);
      return true;
    case "hurry":
      closeBook();
      move(
        [
          [4, x],
          [1, 1],
        ],
        who(st.home.pair[x].id) + " will leave on time",
      );
      return true;
    case "together":
      closeBook();
      move([
        [5, 0],
        [1, Math.max(1, Math.ceil((st.coffee + 7 - st.time) / 15))],
      ]);
      return true;
    case "order":
      closeBook();
      move([[x, y]], "Morning plan saved");
      return true;
    case "cancel":
      closeBook();
      move([[8, 0]], "Plan cancelled");
      return true;
    case "sleep":
      closeBook();
      move([[2, 0]]);
      if (st.done) summary();
      return true;
    case "buy":
      closeBook();
      move([[3, 0]], "Two bikes · −45 kr");
      return true;

    default:
      return false;
  }
}
function act(action) {
  const [a, ...values] = action.split(":"),
    [x, y, z] = values.map(Number);
  if (a === "close") return closeBook();
  if (a !== "undo") sound("tap");
  if (takeTurn(a, x, y)) return;
  switch (a) {
    case "visit":
      closeBook();
      visit(x, y);
      break;
    case "return":
      closeBook();
      visit(st.home.id);
      break;
    case "returnTuesday":
      closeBook();
      returnTuesday();
      break;
    case "undo":
      closeBook();
      undo();
      break;
    case "follow":
      closeBook();
      setCamera("follow", x);
      render();
      break;
    case "home":
      closeBook();
      setCamera("home");
      render();
      break;
    case "reset":
      fresh(x, y, z);
      break;
    default:
      openBook(a, x, y, z, values);
      break;
  }
}
function fault(e) {
  console.error(e);
  $("fault").hidden = false;
  $("fault").textContent =
    "RustCity couldn’t open. Use the complete HTML file in a browser with WebAssembly. " + e.message;
}
function boot() {
  readOptions();
  initialiseTown($("town-binary").textContent);
  const continuing = restoreLocal();
  $("close").innerHTML = icon("close");
  resizeWorld();
  render();
  if (continuing) flash("Continued · " + days[st.day] + " " + clock(st.time));
  if (!activeFile) flash("Storage is off · save a file in Options", 5000);
  if (!haveSave) flash("Old save unreadable · use Options to start a fresh week", 6500);
  new ResizeObserver(resizeWorld).observe($("stage"));
  document.addEventListener("click", (ev) => {
    if (!(ev.target instanceof Element)) return;
    const b = ev.target.closest("button[data-do]");
    if (!(b instanceof HTMLButtonElement) || b.disabled) return;
    try {
      act(b.dataset.do);
    } catch (e) {
      handle(e);
    }
  });
  dialog().addEventListener("close", () => wake());
  dialog().addEventListener("click", (e) => {
    if (e.target !== dialog()) return;
    const r = dialog().getBoundingClientRect();
    if (e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom) closeBook();
  });
  document.addEventListener("keydown", (e) => {
    if (
      !(e.target instanceof Element) ||
      e.defaultPrevented ||
      e.repeat ||
      e.ctrlKey ||
      e.metaKey ||
      e.altKey ||
      dialog().open
    )
      return;
    if (["INPUT", "SELECT", "TEXTAREA"].includes(e.target.tagName)) return;
    const key = e.key.toLowerCase();
    if (key === " " && e.target.tagName === "BUTTON") return;
    const target = {
      1: "#options button:first-child",
      2: "#options button:last-child",
      " ": "#options button:first-child",
      b: "#bar [data-do=bike]",
      p: "#bar [data-do=plan]",
      z: "#bar [data-do=undo]",
      m: "#nav [data-do=map]",
      j: "#nav [data-do=days]",
      s: "#nav [data-do=settings]",
      arrowright: "#bar [data-do=step]",
    }[key];
    if (target) {
      e.preventDefault();
      const button = document.querySelector(target);
      if (button instanceof HTMLButtonElement) button.click();
    }
  });
  document.addEventListener("visibilitychange", wake);
  input("loader").addEventListener("change", () => importWeek(input("loader")));
  document.fonts.ready.then(() => {
    painted.clear();
    render();
  });
}
try {
  boot();
} catch (e) {
  fault(e);
}
