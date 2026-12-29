import { $, dialog } from "./city.js";
import {
  acceptOrders,
  begin,
  build,
  cash,
  clock,
  currentFile,
  days,
  inspect,
  latest,
  morningVisit,
  resume,
  st,
  today,
  turns,
} from "./rules.js";
import { flash, paint, render, sound, wake } from "./game.js";
function closeBook() {
  if (dialog().open) dialog().close();
  if (st) {
    paint();
    wake();
  }
}
function turnResponse(old, message) {
  if (st.home.cash - old.home.cash >= 5000) sound("pay");
  const talks = st.home.pair[0].mind[8];
  const talkGoal = st.goal[1] && talks >= st.goal[1] && old.home.pair[0].mind[8] < st.goal[1];
  const cashGoal = st.goal[0] && st.home.cash >= st.goal[0] && old.home.cash < st.goal[0];
  if (talkGoal || cashGoal) {
    $("stash").classList.remove("reached");
    void $("stash").offsetWidth;
    $("stash").classList.add("reached");
    message = talkGoal
      ? talks + " talks together · goal reached"
      : cash(st.home.cash) + " · keep enough for Sunday";
  } else if (talks > old.home.pair[0].mind[8]) message = "A talk to remember · " + clock(today(st.home)[3]);
  else if (latest(st.orders)?.[4] === 2 && st.orders.length > old.orders.length)
    message = "The plan didn’t fit before departure.";
  return message;
}
function move(commands, message = "") {
  if (st.visit) {
    flash("Return home to make a move.");
    return;
  }
  if (turns.length >= 1600)
    throw new Error("This week has too many orders. Undo the last move or start a new one.");
  const old = st,
    view = document.activeElement instanceof HTMLElement && document.activeElement.dataset.do;
  acceptOrders(commands);
  render();
  flash(turnResponse(old, message));
  if (view && $("options").querySelector("button"))
    $("options").querySelector("button").focus({ preventScroll: true });
}
function undo() {
  if (!turns.length || st.visit) return;
  resume({ ...currentFile(), turns: turns.slice(0, -1) });
  sound("undo");
  render();
  flash("Back to " + days[st.day] + ", " + clock(st.time));
}
function visit(h, k = undefined) {
  inspect(h, k);
  flash("");
  render();
}
function returnTuesday() {
  if (!morningVisit()) return;
  // Leave the visit before allowing the clock to run. All three moves use
  // the usual public turn list, so saving or undoing works across the night.
  const start = currentFile(),
    history = [...turns, [[1, 84]], [[2, 0]]];
  const { model } = build(start.seed, start.town, start.home, history);
  if (model.time < 420) history.push([[1, (420 - model.time) / 15]]);
  resume({ ...start, turns: history });
  render();
  flash("Tuesday · back at home");
}
function handle(e) {
  if (dialog().open) {
    const m = document.createElement("p");
    m.className = "warn";
    m.setAttribute("role", "alert");
    m.textContent = e.message;
    $("sheet").prepend(m);
    $("sheet").scrollTop = 0;
  } else flash(e.message, 4500);
}

function fresh(town, seed, home) {
  closeBook();
  begin(town, seed, home);
  render();
  flash("Monday · a fresh start");
}

export { closeBook, fresh, handle, move, returnTuesday, undo, visit };
