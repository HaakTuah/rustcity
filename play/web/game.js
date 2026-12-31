import { portrait } from "./people.js";
import { $, H, W, dialog, px, worldCanvas } from "./city.js";
import {
  amount,
  anim,
  camera,
  canHurry,
  changed,
  clock,
  days,
  focusMember,
  frameDone,
  homeOf,
  latest,
  lens,
  morningVisit,
  nextStop,
  opening,
  opts,
  pad,
  readHome,
  reason,
  returnStory,
  site,
  special,
  st,
  storyline,
  today,
  towns,
  turns,
  who,
} from "./rules.js";
import { apartment, indoors } from "./rooms.js";
import { gate, street } from "./street.js";
let selectedView = "",
  alertTime,
  mixer;
const symbols = {
  book: "M3 4h5l4 2 4-2h5v15h-5l-4 2-4-2H3zm9 2v15M6 9h3m-3 4h3m6-4h3m-3 4h3",
  bag: "M5 8h14l2 12H3zm4 0V4h6v4M9 14h6",
  gear: "M4 5h8m4 0h4M4 12h3m4 0h9M4 19h8m4 0h4M12 3h4v4h-4zM7 10h4v4H7zm5 7h4v4h-4z",
  map: "M2 5l7-2 6 3 7-2v15l-7 2-6-3-7 2zM9 3v15m6-12v15",
  home: "M2 11l10-8 10 8M5 10v11h5v-7h4v7h5V10",
  sun: "M7 12a5 5 0 1 0 10 0 5 5 0 1 0-10 0M12 1v3m0 16v3M1 12h3m16 0h3M4 4l2 2m12 12 2 2M4 20l2-2M18 6l2-2",
  coffee: "M3 6h14v8l-3 4H6l-3-4zm14 2h4v5l-4 1M2 21h17M7 2v1m5-1v1",
  door: "M4 20V4h10v4m0 9v3H4M9 12h12m-4-4 4 4-4 4",
  clock: "M2 12a10 10 0 1 0 20 0 10 10 0 1 0-20 0M12 6v6l4 3",
  bike: "M1 16a4 4 0 1 0 8 0 4 4 0 1 0-8 0m14 0a4 4 0 1 0 8 0 4 4 0 1 0-8 0M5 16l4-7h7l-5 7H5m6 0L7 6H5m11-2h2m-2 0-1 2 4 10",
  coin: "M2 12a10 10 0 1 0 20 0 10 10 0 1 0-20 0M10 7h4v10h-4z",
  next: "M4 12h15m-6-7 7 7-7 7",
  fast: "M3 5l8 7-8 7m10-14 8 7-8 7",
  plan: "M6 12l2 2 3-4m-5 8h12M8 5H4v16h16V5h-4M8 3h8v4H8zm6 9h3",
  undo: "M9 4 3 10l6 6m-6-6h12a6 6 0 0 1 0 12h-3",
  close: "M5 5l14 14M19 5 5 19",
  moon: "M20 16A9 9 0 0 1 8 4a9 9 0 1 0 12 12Z",
  pin: "M5 10a7 7 0 1 1 14 0c0 4-7 11-7 11S5 14 5 10Zm5-1a2 2 0 1 0 4 0 2 2 0 1 0-4 0",
  heart: "M12 21 3 12V6l3-3h4l2 3 2-3h4l3 3v6z",
  wedge: "M9 6l6 6-6 6",
  cook: "M3 11h18l-3 7-3 2H9l-3-2zM7 7V4m5 3V2m5 5V4",
  shower: "M5 21V6a3 3 0 0 1 6 0v1M8 10l2-3h4l3 3zm1 4v1m4-1v1m4-1v1M11 19v1m4-1v1",
  work: "M3 21V9l6 4V9l6 4 1-10h3l2 18zM6 17h1m5 0h1m4 0h1",
  save: "M3 15v6h18v-6m-9 1V3M7 10l5 5 5-5",
  load: "M3 16v5h18v-5m-9 0V3M7 8l5-5 5 5",
  check: "M3 13l6 6L21 5",
  hint: "M7 8a5 5 0 1 1 8 4c-3 2-3 3-3 4m0 4v1",
  flag: "M5 22V3m0 1h13l-3 5 3 5H5",
  plus: "M3 12h18M12 3v18",
};
function icon(key) {
  if (!symbols[key]) return "";
  return (
    '<svg class="ico i-' +
    key +
    '" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="2" aria-hidden="true"><path d="' +
    symbols[key] +
    '"/></svg>'
  );
}
function btn(action, label, symbol = "", style = "", disabled = false, hint = "") {
  return (
    '<button type="button" class="' +
    style +
    '" data-do="' +
    action +
    '"' +
    (disabled ? " disabled" : "") +
    (hint ? ' title="' + hint + '" aria-label="' + hint + '"' : "") +
    ">" +
    icon(symbol) +
    (label ? "<span>" + label + "</span>" : "") +
    "</button>"
  );
}
function small(action, label, symbol, disabled = false) {
  return btn(action, "", symbol, "square", disabled, label);
}
function profile(id) {
  return (
    '<canvas width="26" height="25" class="face" aria-hidden="true" data-portrait="' + id + '"></canvas>'
  );
}
function faces(node) {
  node.querySelectorAll("canvas[data-portrait]").forEach((c) => portrait(c, +c.dataset.portrait));
}
function flash(s, duration = 2600) {
  clearTimeout(alertTime);
  $("flash").textContent = s;
  $("flash").hidden = !s;
  if (s) alertTime = setTimeout(() => ($("flash").hidden = true), duration);
}
function sound(type) {
  // Short non-musical button sounds. There is no ambient audio.
  if (!opts.sound || !window.AudioContext) return;
  try {
    const mix = mixer || (mixer = new AudioContext());
    if (mix.state === "suspended") mix.resume().catch(() => {});
    const s = mix.createOscillator(),
      a = mix.createGain(),
      t = mix.currentTime;
    s.type = "triangle";
    s.frequency.setValueAtTime(type === "pay" ? 870 : type === "undo" ? 360 : 515, t);
    s.frequency.exponentialRampToValueAtTime(type === "pay" ? 1240 : 168, t + 0.068);
    a.gain.setValueAtTime(0.0001, t);
    a.gain.exponentialRampToValueAtTime(0.071, t + 0.004);
    a.gain.exponentialRampToValueAtTime(0.0001, t + 0.083);
    s.connect(a);
    a.connect(mix.destination);
    s.start(t);
    s.stop(t + 0.09);
  } catch (e) {
    opts.sound = false;
  }
}
function paint(now = performance.now()) {
  const t = st.time,
    h = readHome();
  const pulse = opts.calm ? 900 : now;
  const [scene, k] = lens();
  let at = null;
  if (anim) {
    const pct = (now - anim.start) / anim.duration;
    if (pct >= 1 || opts.calm) frameDone();
    else {
      const a = Math.max(0, pct) * (anim.path.length - 1),
        idx = Math.min(anim.path.length - 2, Math.floor(a));
      at = {
        minds: anim.path[idx + 1],
        was: anim.path[idx],
        f: Math.min(1, (a - idx) * 1.4),
        absent: anim.absent,
      };
    }
  }
  if (anim && at) apartment(anim.prev, anim.prev.home, anim.prev.time, pulse, at);
  else if (scene === "street") street(st, h, t, pulse, k);
  else if (scene === "gate") gate(st, h, t, pulse, k);
  else apartment(st, h, t, pulse, null);
  setFocus(at ? ["home", k] : [scene, k], at);
}
let lastMoment = 0,
  frameId = 0;
function pump(time) {
  frameId = 0;
  if (!st || document.hidden || dialog().open || opts.calm) return;
  if (time - lastMoment >= (anim ? 30 : 74)) {
    paint(time);
    lastMoment = time;
  }
  frameId = requestAnimationFrame(pump);
}
function wake() {
  if (!frameId && st && !opts.calm && !dialog().open) frameId = requestAnimationFrame(pump);
}
let viewport = { w: 0, h: 0, x: 0, y: 0, scale: 1 };
function resizeWorld() {
  const zone = $("stage"),
    w = zone.clientWidth,
    h = zone.clientHeight;
  const scale = Math.max(w / W, h / H),
    width = W * scale,
    height = H * scale;
  viewport = { w, h, x: 0, y: (h - height) * 0.5, scale };
  worldCanvas.style.width = width + "px";
  worldCanvas.style.height = height + "px";
  worldCanvas.style.top = viewport.y + "px";
  selectedView = "";
  if (st) paint();
}
function subjectX(scene, k, h, at) {
  const q = h.pair[k];
  let x = 300;
  if (scene === "home" && st.time < 585) {
    const minds = at ? at.minds : h.pair.map((p) => p.mind);
    const i = h.pair.findIndex((p, a) => p.trip[3] === 0 && p.mind[0] !== 4 && p.wake <= st.time);
    const member = at ? k : i;
    if (member >= 0 && ![0, 4, 6].includes(minds[member][0]))
      x = indoors(minds[member], st.time, member)[0];
    if (!at && h.pair.every((p) => p.wake > st.time)) x = 229;
  } else if (scene === "street") {
    const back = q.phase === 3,
      ratio = 1 - (q.left * 15) / Math.max(15, back ? q.travel : q.trip[7]);
    x = back ? 407 - 212 * ratio : 193 + 212 * ratio;
  }
  return x;
}
function setFocus([scene, k], at) {
  // Pan the smaller window towards the person in the actual room.
  const h = readHome(),
    q = h.pair[k],
    v = viewport;
  const x = subjectX(scene, k, h, at);
  const offset = px(Math.min(0, Math.max(v.w - W * v.scale, v.w / 2 - x * v.scale)));
  if (offset !== v.x || selectedView === "") {
    worldCanvas.style.left = offset + "px";
    v.x = offset;
  }
  const view = scene + "." + k + "." + offset + "." + !!at + "." + st.tick + "." + h.id;
  if (selectedView === view) return;
  selectedView = view;
  const places = $("places");
  places.innerHTML = "";
  function hot(x, y, w, h, act, desc) {
    const left = x * v.scale + offset,
      top = y * v.scale + v.y;
    const width = Math.max(44, w * v.scale),
      height = Math.max(44, h * v.scale);
    if (left + width < 32 || left > v.w - 32 || top + height < 0 || top > v.h) return;
    const el = document.createElement("button");
    el.dataset.do = act;
    el.className = "hot";
    el.title = desc;
    el.setAttribute("aria-label", desc);
    el.style.cssText =
      "left:" + left + "px;top:" + top + "px;width:" + width + "px;height:" + height + "px";
    places.append(el);
  }
  if (scene === "home") {
    hot(20, 55, 70, 110, "task:7", "Shower · 12 minutes");
    hot(443, 85, 72, 95, "task:6", "Breakfast · 11 minutes");
    hot(534, 65, 59, 116, "task:4", "Plan a departure");
    hot(239, 98, 52, 109, "person:0", who(h.pair[0].id) + " · details and plans");
    hot(311, 98, 52, 109, "person:1", who(h.pair[1].id) + " · details and plans");
    hot(273, 100, 52, 50, "task:5", "Talk together at the table");
    hot(97, 79, 74, 94, "goal", "Your week");
  } else
    hot(198, 72, 205, 137, "jobs:" + st.day + ":" + h.id + ":" + k, "Inspect arrivals at " + site(q.job));
}
function residents(h) {
  return h.pair
    .map(
      (p, k) =>
        '<button class="resident ' +
        (camera === "follow" && focusMember === k ? "chosen" : "") +
        '" data-do="person:' +
        k +
        '">' +
        profile(p.id) +
        '<span class="identity"><b>' +
        who(p.id) +
        "</b><small>" +
        reason(p) +
        '</small></span><span class="worklabel">' +
        site(p.job) +
        "</span>" +
        icon("wedge") +
        "</button>",
    )
    .join("");
}
const primary = (a, s, i = "next") => btn(a, s, i, "primary");
const alt = (a, s, i = "") => btn(a, s, i, "alt");

function travelChoices(h, next) {
  const c = latest(changed());
  let one, two;
  const all = h.pair.every((p) => p.trip[3] > 0),
    paid = h.pair.some((p) => p.phase === 2 && st.time + p.left * 15 === next);
  let title = next === 1260 ? "Go to evening" : paid ? "Go to payday" : "Go to " + clock(next);
  if (h.pair.some((p) => p.mind[12] && !p.trip[1])) title = "Leave at " + clock(next);
  one = primary("next", title, paid ? "coin" : next === 1260 ? "moon" : "next");
  if (c) {
    const other = homeOf(c[2]) === h.id ? c[3] : c[2];
    two = alt("visit:" + homeOf(other), "Visit " + pad(homeOf(other)), "home");
  } else if (all) {
    const [, k] = lens();
    two = alt("jobs:" + st.day + ":" + h.id + ":" + k, "See the queue", "work");
  } else if (!h.bike) two = alt("bike", "Bikes · 45 kr", "bike");
  else two = alt("plan", "Morning plan", "plan");
  return [one, two];
}
function hurryChoices(h, hurry) {
  let one, two;
  const initial = special() && st.day === 0 && st.time === 420 && today(h)[3] && h.pair[0].mind[2] === 4;
  one = primary("next", initial ? "Cook breakfast" : "Follow routine", initial ? "cook" : "next");
  two = alt("hurry:" + hurry, initial ? "Keep 07:15" : who(h.pair[hurry].id) + " on time", "door");
  return [one, two];
}
function morningChoices(h, next) {
  const hurry = h.pair.findIndex(canHurry);
  let one, two;
  if (opening() || (returnStory() && st.day === 0 && st.time === 405 && h.pair[0].mind[0] === 4)) {
    one = primary("step", "Stay & talk", "coffee");
    two = alt("hurry:0", "Leave on time", "door");
  } else if (h.pair[0].mind[0] === 4) {
    one = primary("step", "Keep talking", "coffee");
    two =
      hurry >= 0
        ? alt("hurry:" + hurry, who(h.pair[hurry].id) + " on time", "door")
        : alt("plan", "See plans", "plan");
  } else if (st.coffee >= 0) {
    one = primary("together", "Make time to talk", "coffee");
    two = alt("next", "Follow routine", "next");
  } else if (hurry !== -1) {
    return hurryChoices(h, hurry);
  } else return travelChoices(h, next);
  return [one, two];
}
function bottomBar(h) {
  const leave = !!st.visit || st.done || st.night;
  const visit = !!st.visit;
  const job = "jobs:" + st.day + ":" + h.id + ":" + (visit ? focusMember : lens()[1]);
  $("bar").innerHTML =
    btn("undo", "Undo", "undo", "", !turns.length || visit) +
    btn(visit ? "map" : "plan", visit ? "Homes" : "Plan", visit ? "map" : "plan", "", st.done) +
    (!h.bike && !leave ? btn("bike", "Bikes <em>45 kr</em>", "bike", "bike") : btn(job, "Shifts", "work")) +
    btn("step", "+15 min", "clock", "", leave) +
    btn(leave ? "days" : "evening", leave ? "Week" : "Evening", leave ? "book" : "fast", "", visit);
}
function controls() {
  const h = readHome(),
    next = nextStop();
  let one, two;
  if (morningVisit()) {
    one = primary("returnTuesday", "Return Tuesday", "sun");
    two = alt("return", "Back now", "home");
  } else if (st.visit) {
    one = primary("return", "Back to " + pad(st.home.id), "home");
    two = alt("jobs:" + st.day + ":" + h.id + ":" + focusMember, "See shifts", "work");
  } else if (st.done) {
    one = primary("summary", "Read your week", "book");
    two = alt("new", "Play again", "undo");
  } else if (returnStory() && st.day === 0 && st.time === 420) {
    one = primary("visit:106", "Visit 106", "home");
    two = alt("next", "Stay in town", "next");
  } else if (st.night) {
    one = primary("sleep", st.day === 6 ? "End the week" : "Next morning", "moon");
    two = alt("day:" + st.day, "Day in full", "book");
  } else if (st.pending.length) {
    one = primary("next", "Go to " + clock(next));
    two = alt("cancel", "Cancel plan", "close");
  } else {
    [one, two] = morningChoices(h, next);
  }
  if (returnStory() && !st.visit && st.day === 1 && st.time >= 420 && !st.pending.length)
    two = alt("compare", "Two mornings", "book");
  $("options").innerHTML = one + two;
  bottomBar(h);
}
function render() {
  if (!st) return;
  const h = readHome(),
    at = st.time,
    [title, detail] = storyline();
  const meet = h.pair[0].mind[8];
  $("day").innerHTML = "<b>" + days[st.day].slice(0, 3) + "</b> <small>" + (st.day + 1) + "/7</small>";
  $("ticks").innerHTML = days
    .map((d, i) => '<i class="' + (i < st.day ? "past" : i === st.day ? "current" : "") + '"></i>')
    .join("");
  $("clock").textContent = clock(at);
  $("stash").innerHTML =
    "<span>" +
    icon("coin") +
    "<b>" +
    amount(st.home.cash) +
    "</b><em>" +
    (st.goal[0] ? " / " + st.goal[0] / 100 : "") +
    " kr</em></span><span>" +
    icon("heart") +
    "<b>" +
    meet +
    (st.goal[1] ? " / " + st.goal[1] : "") +
    "</b><em> talks</em></span>";
  if (st.visit)
    $("stash").innerHTML =
      "<span>" +
      icon("coin") +
      "<b>" +
      amount(h.cash) +
      "</b><em>kr · " +
      pad(h.id) +
      "</em></span><span>" +
      icon("heart") +
      "<b>" +
      meet +
      "</b></span>";
  $("stash").dataset.do = st.visit ? "day:" + st.day : "goal";
  $("stash").title = st.visit
    ? "Home " + pad(h.id) + " · daybook"
    : st.goal[0]
      ? "Sunday goal · " + st.goal[0] / 100 + " kr and " + st.goal[1] + " talks"
      : "Open week";
  $("stash").setAttribute("aria-label", $("stash").title);
  $("nav").innerHTML =
    small("map", "Town map", "map") +
    small("days", "Daybook", "book") +
    small("settings", "Options and saves", "gear");
  const [scene, k] = lens();
  const where =
    scene === "home"
      ? "Home " + pad(h.id)
      : scene === "gate"
        ? site(h.pair[k].job)
        : h.pair[k].phase === 3
          ? "Heading home"
          : "To " + site(h.pair[k].job);
  $("location").innerHTML =
    icon("pin") +
    towns[st.town] +
    (st.visit && scene !== "home" ? " · " + pad(h.id) : "") +
    " <span>·</span> " +
    where;
  $("world").setAttribute(
    "aria-label",
    towns[st.town] + ", " + where + ". " + h.pair.map((p) => who(p.id) + " — " + reason(p)).join(". "),
  );
  $("residents").innerHTML = residents(h);
  faces($("residents"));
  $("story").innerHTML = "<h1>" + title + "</h1><p>" + detail + "</p>";
  controls();
  selectedView = "";
  paint();
  wake();
}

export { btn, faces, flash, icon, paint, profile, render, resizeWorld, sound, wake };
