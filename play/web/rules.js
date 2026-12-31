// The only writer of town state is the Rust module. A turn is a short list
// of accepted inputs. Restore in a fresh instance before replacing a live game.
const defaultSeed = 20261205,
  defaultHome = 130;
const slotKey = "rustcity.week.1",
  optionsKey = "rustcity.preferences.1";
const days = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
const towns = ["Røst", "Longyearbyen"];
const tasks = ["Free", "Packing", "Shower", "Breakfast", "Talking", "At the door", "Ready"];
const tripNames = ["At home", "On the way", "On shift", "Turned away", "Paid", "Missed departure"];
const firstNames = [
  "Siri",
  "Arne",
  "Rina",
  "Tor",
  "Hedda",
  "Lars",
  "Alva",
  "Knut",
  "Sigrid",
  "Otto",
  "Juni",
  "Ola",
  "Elin",
  "Kari",
  "Erik",
  "Odin",
  "Pia",
  "Kaja",
  "Per",
  "Grete",
  "Aron",
  "Mina",
  "Selma",
  "Jonas",
  "Eira",
  "Einar",
  "Olav",
  "Ane",
  "Aslak",
  "Gro",
  "Sofie",
];
const familiar = {
  260: "Liv",
  261: "Iver",
  160: "Eli",
  161: "Rune",
  310: "Jan",
  311: "Ada",
  378: "Astrid",
  379: "Leif",
};
const who = (id) => familiar[id] || firstNames[(id * 7 + Math.floor(id / 2) * 3) % firstNames.length];
const pad = (id) => String(id).padStart(3, "0");
const homeOf = (id) => Math.floor(id / 2);
const clock = (m) => [Math.floor(m / 60), m % 60].map((n) => String(n).padStart(2, "0")).join(":");
const amount = (v) => (v / 100).toFixed(2);
const cash = (v) => amount(v) + " kr";
const plus = (v) => (v > 0 ? "+" : "") + cash(v);
const settled = (t) => t[3] >= 2;
const hired = (t) => t[3] === 2 || t[3] === 4;
const rotation = (id, t) => (id + 500 - t[5]) % 500;
const lineUp = (j, field = 1) =>
  j.queue.slice().sort((a, b) => {
    const x = a[field],
      y = b[field];
    return (x[2] || 1600) - (y[2] || 1600) || rotation(a[0], x) - rotation(b[0], y);
  });
function tie(job, time, field = 1) {
  if (!time) return [];
  return lineUp(job, field).filter((row) => row[field][2] === time);
}
function site(job) {
  return (st.town ? "Depot " : "Quay ") + String(job).padStart(2, "0");
}
let moduleData,
  engine,
  st,
  turns = [],
  activeFile = true,
  haveSave = false;
let focusMember = 0,
  camera = "auto",
  sequence = 0,
  anim = null;
const decoder = new TextDecoder();
const opts = {
  calm: matchMedia("(prefers-reduced-motion: reduce)").matches,
  sound: false,
  large: false,
  quick: false,
};
function saved(key) {
  try {
    return localStorage.getItem(key);
  } catch (e) {
    activeFile = false;
    return null;
  }
}
function keep(key, obj) {
  try {
    localStorage.setItem(key, JSON.stringify(obj));
    activeFile = true;
    return true;
  } catch (e) {
    activeFile = false;
    return false;
  }
}
function readOptions() {
  try {
    const data = JSON.parse(saved(optionsKey) || "{}");
    for (let name in opts) if (typeof data[name] === "boolean") opts[name] = data[name];
  } catch (e) {
    /* Ignore a preferences file from an incompatible version. */
  }
  document.body.classList.toggle("large", opts.large);
  document.body.classList.toggle("calm", opts.calm);
}
function command(e, op, a = 0, b = 0, c = 0) {
  const ptr = e.rc_command(op, a, b, c);
  const result = JSON.parse(decoder.decode(new Uint8Array(e.memory.buffer, ptr, e.rc_len())));
  if (result && result.error) throw new Error(result.error);
  return result;
}
function ask(...args) {
  return command(engine, ...args);
}
function validateOrder(pair, size) {
  if (!Array.isArray(pair) || pair.length !== 2) throw new Error("Unreadable order.");
  const [op, n] = pair;
  if (op === 2 && size !== 1) throw new Error("Each night must end its own turn.");
  if (
    !Number.isInteger(op) ||
    op < 1 ||
    op > 8 ||
    !Number.isInteger(n) ||
    n < (op === 1 ? 1 : 0) ||
    n > 84 ||
    (op !== 1 && n > 1) ||
    ([2, 3, 8].includes(op) && n !== 0)
  )
    throw new Error("Unknown move in this week.");
  return [op, n];
}
function build(seed, town, home, history) {
  if (
    !Number.isInteger(seed) ||
    seed < 0 ||
    seed > 4294967295 ||
    ![0, 1].includes(town) ||
    !Number.isInteger(home) ||
    home < 0 ||
    home >= 250
  )
    throw new Error("Check the town, home and number for this week.");
  if (!Array.isArray(history) || history.length > 1600) throw new Error("This week has too many turns.");
  const e = new WebAssembly.Instance(moduleData, {}).exports;
  let model = command(e, 0, town, seed, home);
  for (const turn of history) {
    if (!Array.isArray(turn) || turn.length > 3 || !turn.length)
      throw new Error("That turn is unreadable.");
    for (const pair of turn) {
      const [op, n] = validateOrder(pair, turn.length);
      model = command(e, op, n);
    }
  }
  return { model, e };
}
function currentFile() {
  return { version: 1, seed: st.seed, town: st.town, home: st.home.id, turns };
}
function storeGame() {
  if (haveSave) keep(slotKey, currentFile());
}
function resume(data, save = true) {
  if (!data || data.version !== 1) throw new Error("Choose a RustCity week saved by this version.");
  const { model, e } = build(data.seed, data.town, data.home, data.turns);
  st = model;
  engine = e;
  turns = data.turns;
  focusMember = 0;
  camera = "auto";
  haveSave = true;
  anim = null;
  sequence++;
  if (save) storeGame();
}
function begin(town = 0, seed = defaultSeed, home = defaultHome, save = true) {
  resume({ version: 1, seed, town, home, turns: [] }, save);
}
function restoreLocal() {
  const found = saved(slotKey);
  if (found) {
    try {
      resume(JSON.parse(found), false);
      return true;
    } catch (e) {
      begin(0, defaultSeed, defaultHome, false);
      haveSave = false;
      return false;
    }
  }
  begin(0, defaultSeed, defaultHome, false);
  return false;
}
function readHome() {
  return st.visit || st.home;
}
function special() {
  return st.seed === defaultSeed && st.home.id === defaultHome;
}
function returnStory() {
  return st.town === 0 && st.seed === 20261227 && st.home.id === 189;
}
function morningVisit() {
  return returnStory() && st.day === 0 && st.time === 420 && st.visit?.id === 106;
}
function opening() {
  return (
    !st.visit &&
    special() &&
    st.day === 0 &&
    st.time === 405 &&
    st.home.pair[0].mind[0] === 4 &&
    !st.pending.length
  );
}
function latest(list) {
  return list[list.length - 1];
}
function changed(h = readHome().id, day = st.day) {
  return st.changes.filter((c) => c[0] === day && (homeOf(c[2]) === h || homeOf(c[3]) === h));
}
function today(h = readHome()) {
  return h.days[st.day];
}
function canHurry(p) {
  return !st.done && st.time < p.trip[0] && p.phase === 0 && !p.mind[3];
}
function underway(p) {
  return p.phase === 1 || p.phase === 3;
}
function headCount(h) {
  return h.pair.reduce((s, p) => s + p.shifts, 0);
}
function reason(p) {
  if (p.trip[3] === 5) return "Missed departure";
  if (p.phase === 1) return "Arrives " + clock(st.time + p.left * 15);
  if (p.phase === 2) return "Paid at " + clock(st.time + p.left * 15);
  if (p.phase === 3)
    return (hired(p.trip) ? "Paid" : "No shift") + " · home " + clock(st.time + p.left * 15);
  if (p.trip[3] === 3) return "Home · no shift";
  if (p.trip[3] === 4) return "Home · +63 kr";
  if (st.time < p.wake) return "Wakes " + clock(p.wake);
  const m = p.mind;
  if (m[12]) return "Late · leaves " + clock(p.trip[0] + 15);
  if (m[3]) return "Leave by " + clock(p.trip[0]);
  if (m[0] === 5) return "Ready · " + clock(p.trip[0]);
  return (m[0] === 0 ? "Up" : tasks[m[0]]) + " · due " + clock(p.trip[0]);
}
function morningAction(p) {
  if (p.mind[0] === 4) return "Talking";
  if (p.phase === 0 && !p.trip[3]) return p.mind[3] ? "Getting ready" : tasks[p.mind[0]];
  return tripNames[p.trip[3]];
}
/** @returns {[string,number] | undefined} */
function transferView(pair) {
  const transfer = changed()[0];
  if (
    transfer &&
    st.time <= Math.max(...st.jobs.flatMap((j) => j.queue.map((r) => Math.max(r[1][2], r[2][2]))))
  ) {
    const k = pair.findIndex((p) => p.job === transfer[1]);
    if (k !== -1 && pair[k].trip[2] && (pair[k].phase === 2 || pair[k].phase === 3)) return ["gate", k];
  }
}
/** @returns {[string,number]} */
function lens() {
  const h = readHome(),
    pair = h.pair;
  if (camera === "home" || st.done || st.night) return ["home", focusMember];
  const fav = pair[focusMember];
  /** @returns {[string,number]} */
  const follow = (i) => {
    const p = pair[i];
    if (
      p.trip[2] &&
      (st.time === p.trip[2] || p.phase === 2 || (p.trip[3] === 3 && st.time <= p.trip[2] + 15))
    )
      return ["gate", i];
    return [underway(p) ? "street" : "home", i];
  };
  if (camera === "follow") return follow(focusMember);
  if (pair.some((p) => p.trip[3] === 0)) return ["home", focusMember];
  const atGate = transferView(pair);
  if (atGate) return atGate;
  if (fav.trip[2] === st.time) return ["gate", focusMember];
  const arrived = pair.findIndex((p) => p.trip[2] === st.time);
  if (arrived >= 0) return ["gate", arrived];
  if (fav.phase === 1) return follow(focusMember);
  const out = pair.findIndex((p) => p.phase === 1);
  if (out !== -1) return follow(out);
  if (underway(fav)) return follow(focusMember);
  const moving = pair.findIndex(underway);
  if (moving !== -1) return follow(moving);
  return follow(
    fav.phase === 2 ? focusMember : pair[1 - focusMember].phase === 2 ? 1 - focusMember : focusMember,
  );
}
function nextStop() {
  const h = st.home,
    now = st.time;
  if (st.done || st.night) return now;
  const times = [1260];
  for (const p of h.pair) {
    if (p.trip[3] === 0) times.push(p.trip[0] + 15 * p.mind[12]);
    if (p.phase === 1 || p.phase === 2 || p.phase === 3) times.push(now + p.left * 15);
    if (p.plain[3] === 1) times.push(p.plain[1] + p.plain[7]);
    if (p.plain[3] === 0) times.push(p.plain[0]);
  }
  // These scenes have a time to look out for even when both workers are in.
  // No throwaway future is simulated to guess what will happen.
  if (special() && st.day === 0) times.push(420, 435, 450, 525);
  if (returnStory() && st.day === 1) times.push(420, 435, 450, 465);
  if (st.coffee >= 0) times.push(Math.floor(st.coffee / 15) * 15);
  if (st.pending.length) times.push(Math.ceil((st.pending[2] + 7) / 15) * 15);
  return Math.min(...times.filter((x) => x > now));
}
function movement(prev, next) {
  if (opts.calm || next.visit || prev.visit || next.time !== prev.time + 15 || !next.frames.length)
    return null;
  const h = prev.home;
  if (h.pair.every((p) => p.trip[3] > 0)) return null;
  const rows = next.frames;
  const steps = [h.pair.map((p) => p.mind), ...rows.map((r) => [r[2], r[3]])];
  const path = [steps[0]];
  for (let j = 1; j < steps.length; j++) {
    const m = steps[j];
    // A just-finished action spends a single record in Free. Keep that frame
    // over the old station, instead of rushing the sprite past the bed.
    const pair = m.map((a, k) => (a[0] === 0 && steps[j - 1][k][0] !== 0 ? path[path.length - 1][k] : a));
    if (pair.some((a, k) => a[0] !== latest(path)[k][0] || a[1] !== latest(path)[k][1])) path.push(pair);
  }
  if (path.length <= 1) return null;
  return {
    start: performance.now(),
    path,
    prev,
    absent: h.pair.map((p) => p.phase !== 0),
    duration: opts.quick ? 200 : Math.min(1250, path.length * 320),
  };
}
function labelOf(id) {
  return who(id) + " · " + pad(homeOf(id));
}
function switchLine(c, full = false) {
  const [, job, lost, gain] = c;
  const people = full ? labelOf : who;
  return (
    people(gain) +
    " gained the shift " +
    people(lost) +
    " would have worked. " +
    (full ? site(job) + " pays 63 kr after eight hours." : "")
  );
}
function arrivalLine(p, j) {
  const t = p.trip,
    crew = tie(j, t[2]),
    places = t[6];
  if (t[3] === 5)
    return [
      "Missed the door",
      "The departure passed before " +
        who(p.id) +
        " could leave. Open their portrait for this morning’s routine.",
    ];
  if (crew.length > places && places > 0) {
    const winners = crew
      .slice(0, places)
      .map((r) => who(r[0]))
      .join(" & ");
    return [
      hired(t) ? who(p.id) + " got a place" : who(p.id) + " missed a shift",
      winners +
        " took " +
        (places === 1 ? "the last place" : "the last " + places + " places") +
        ". " +
        crew.length +
        " arrived at " +
        clock(t[2]) +
        ". See the tie order.",
    ];
  }
  return hired(t)
    ? [
        who(p.id) + " got a shift",
        site(p.job) +
          " had " +
          places +
          " " +
          (places === 1 ? "place" : "places") +
          " left at " +
          clock(t[2]) +
          ". Eight hours on the clock earns 63 kr.",
      ]
    : [
        site(p.job) + " is full",
        who(p.id) +
          " arrived at " +
          clock(t[2]) +
          ". All " +
          j.capacity +
          " places had already gone. The trip home is unpaid.",
      ];
}
function evening(h) {
  const [open, now, meals, talk, a, b] = today(h);
  const n = Number(a === 4) + Number(b === 4);
  const total = cash(now);
  return [
    n === 2
      ? "Both shifts paid"
      : n === 1
        ? who(h.pair[a === 4 ? 0 : 1].id) + " brought home 63 kr"
        : "Home without a wage",
    plus(now - open) +
      " today after " +
      meals +
      " meals. " +
      (talk ? "You talked at " + clock(talk) + ". " : "") +
      (st.day === 6 ? "The reserve is counted at midnight." : "Meals can still come out overnight."),
  ];
}
function finishLine() {
  const h = st.home,
    meet = h.pair[0].mind[8],
    done = st.won || !st.goal[0],
    short = [];
  if (h.cash < st.goal[0]) short.push(cash(st.goal[0] - h.cash));
  if (meet < st.goal[1])
    short.push(st.goal[1] - meet + " more " + (st.goal[1] - meet === 1 ? "talk" : "talks"));
  return [
    st.won ? "You made time for both" : !st.goal[0] ? "A week to remember" : "One more try?",
    headCount(h) +
      " paid shifts, " +
      meet +
      (meet === 1 ? " talk" : " talks") +
      " and " +
      cash(h.cash) +
      ". " +
      (done
        ? st.changes.length
          ? st.changes.length +
            (st.changes.length === 1 ? " shift changed hands." : " shifts changed hands.")
          : "Nobody else lost a place."
        : "You needed " + short.join(" and ") + "."),
  ];
}
function visitingLine(h, day, c) {
  const [a, b] = h.pair;
  if (morningVisit())
    return [
      "A day away",
      "You’re visiting " +
        who(a.id) +
        " and " +
        who(b.id) +
        ". What will be different at your table tomorrow? Return now or skip to Tuesday at 07:00.",
    ];
  const amountChange = day[1] - day[6];
  if (c)
    return [
      "Visiting " + pad(h.id),
      switchLine(c) +
        (amountChange
          ? " " + plus(amountChange) + " here so far against an untouched week."
          : " Pay is due after the shift."),
    ];
  return [
    who(a.id) + " & " + who(b.id) + " · " + pad(h.id),
    cash(h.cash) +
      " at home. " +
      who(a.id) +
      " — " +
      reason(a).toLowerCase() +
      ". " +
      who(b.id) +
      " — " +
      reason(b).toLowerCase() +
      ". Time waits while you visit.",
  ];
}

function rememberedLine(h, day, n) {
  if (!returnStory() || st.day > 1 || st.pending.length) return;
  const [a, b] = h.pair;
  const yesterday = h.days[0][3];
  if (st.day === 1) return tuesdayLine(a, b, day, n, yesterday);
  if (n === 405 && a.mind[0] === 4)
    return [
      "Two mornings",
      "Astrid and Leif leave at 07:00. They have six minutes of talk left. What will they carry into tomorrow?",
    ];
  if (n === 420)
    return [
      yesterday ? "A good goodbye" : "A talk left unfinished",
      (yesterday ? "The talk ended at " + clock(yesterday) + ". " : "The morning ended without a talk. ") +
        "Visit 106 for the day, then come back to your table.",
    ];
}
function tuesdayLine(a, b, day, n, yesterday) {
  if (n === 420 && a.mind[0] === 4 && a.untouched[0] !== 4 && a.mind[5] > a.untouched[5])
    return [
      "They came back to the table",
      "After missing yesterday’s talk they need company. Leif would be cooking now. They have " +
        a.mind[2] +
        " minutes left to talk.",
    ];
  if (n === 420 && yesterday && b.mind[0] === 3 && a.mind[0] === 0)
    return [
      "A quieter morning",
      "Yesterday they finished their talk. Today Astrid has time to spare while Leif cooks. Try a different Monday to see what changes.",
    ];
  return laterOnTuesday(a, b, day, n);
}
function laterOnTuesday(a, b, day, n) {
  if (n === 435 && day[3] === 425 && b.mind[0] === 3)
    return [
      "Breakfast can wait",
      "They talked until 07:05. Leif still has " +
        b.mind[2] +
        " minutes at the stove. A shower could cost him the 07:30 departure.",
    ];
  if (n === 450 && b.mind[12] && b.plain[1] === 450)
    return [
      "Leif is still home",
      "He would be on his way now. The talk moved breakfast and the shower later. He’ll leave at 07:45.",
    ];
  if (n >= 540 && [a, b].every((p) => hired(p.trip) && hired(p.plain)) && b.trip[1] > b.plain[1])
    return [
      "Late, with room to spare",
      "Leif left " +
        (b.trip[1] - b.plain[1]) +
        " minutes later. Both " +
        (b.trip[4] ? "earned" : "got") +
        " their shifts either way. " +
        (st.night ? "The week is yours to finish." : "The talk changed their morning."),
    ];
}
function pendingLine(h, n) {
  const [type, k, at] = st.pending;
  if (at < n)
    return [
      "Waiting since " + clock(at),
      type === 4 && h.pair[k].hunger < 20
        ? who(h.pair[k].id) + " needs hunger 20 to cook. Hunger is " + h.pair[k].hunger + "."
        : "The room is busy. They’ll try again while there’s time before departure.",
    ];
  return [
    ["", "", "", "A date at the table", "Breakfast first", "First in the shower"][type],
    (type === 3 ? "Both will try to talk" : who(h.pair[k].id) + " will try to start") +
      " at " +
      clock(at) +
      ". " +
      (type === 3 ? "They need six full minutes together." : "They’ll wait if it’s occupied."),
  ];
}

function openingLine(h, a) {
  return [
    "Six minutes together",
    h.bike
      ? "Bikes are ready. Liv needs " +
        a.ride +
        " minutes to ride. Iver leaves at 07:00. Finish the conversation?"
      : "Iver leaves at 07:00. Liv wants a shower and breakfast by 07:15. Risk a 63 kr shift to finish talking?",
  ];
}
function lateLine(h, n, affected) {
  const left = affected.mind[2];
  const activity = tasks[affected.mind[0]].toLowerCase();
  return [
    left === 1 ? "One minute too late" : "Missed the " + clock(n),
    (left
      ? who(affected.id) + " has " + left + " min of " + activity + " left. "
      : "The door was out of reach. ") +
      "Next departure " +
      clock(n + 15) +
      ". " +
      (h.bike ? "Ride" : "Walk") +
      " in by " +
      clock(n + 15 + affected.travel) +
      ".",
  ];
}
function breakfastLine(a, b, day, n) {
  if (special() && st.day === 0 && n === 420 && day[3] && a.mind[0] === 2 && a.mind[2] === 4) {
    return [
      "Breakfast or the door?",
      "You talked until 06:51. After the shower, cooking can start at 07:05. It needs 11 minutes. Liv has 10.",
    ];
  }
  if (special() && st.day === 0 && n === 420 && a.mind[3]) {
    return [
      "The table goes quiet",
      "You cut the talk short. Liv is aiming for 07:15. Iver " +
        (b.trip[1] ? "is already on the way." : "is getting ready."),
    ];
  }
}
function transferLine(h, c) {
  const [, job, lost, gain] = c;
  const owner = h.pair.find((p) => p.job === job);
  const changedAt = st.jobs[owner.id % 2].queue.find((r) => r[0] === lost);
  const when = changedAt[2][2];
  const tieGroup = tie(st.jobs[owner.id % 2], when);
  const still = tieGroup.find((r) => hired(r[1]) && hired(r[2]));
  const g = st.jobs[owner.id % 2].queue.find((r) => r[0] === gain);
  return [
    who(gain) + " gained " + who(lost) + "’s shift",
    who(gain) +
      " got in at " +
      clock(g[1][2]) +
      ". " +
      (still ? who(still[0]) + " got in either way. " : "") +
      who(lost) +
      " in " +
      pad(homeOf(lost)) +
      " misses 63 kr.",
  ];
}
function departureLine(h, day, n, departed) {
  const t = departed.trip;
  const k = h.pair.find((p) => p.trip[1] === n && p.trip[0] !== n && p.id === 260);
  if (
    k &&
    special() &&
    st.day === 0 &&
    day[3] &&
    k.mind[10] &&
    ask(15, 0).some((r) => r[0] === 435 && r[1] === 3 && r[2] === 1)
  ) {
    const trip = k.trip;
    return [
      "The " + clock(trip[1]) + " departure",
      "Breakfast ended at 07:16. Liv " +
        (k.cycling ? "rides" : "walks") +
        " " +
        trip[7] +
        " minutes to " +
        site(k.job) +
        ". Arrival at " +
        clock(trip[1] + trip[7]) +
        ".",
    ];
  }
  return [
    who(departed.id) + " sets off",
    clock(n + t[7]) +
      " at " +
      site(departed.job) +
      ". " +
      (departed.cycling ? "By bike" : "On foot") +
      ", " +
      t[7] +
      " minutes. Every place goes to an arrival.",
  ];
}
function gettingReady(h, day) {
  const [a, b] = h.pair;
  if (a.mind[0] === 4)
    return [
      "A moment at the table",
      "They need " + a.mind[2] + " more minutes to finish. Leaving on time now ends the talk.",
    ];
  if (st.coffee >= 0) {
    const end = Math.min(a.trip[0], b.trip[0]);
    return [
      days[st.day] + " at the table",
      "Both awake by " +
        clock(st.coffee) +
        ". " +
        (end - st.coffee) +
        " minutes before the first departure. Save six for each other?",
    ];
  }
  const untied = h.pair.find(canHurry),
    next = untied || h.pair.find((p) => !p.trip[3]);
  if (day[3])
    return [
      "A talk to remember",
      "They finished at " +
        clock(day[3]) +
        ". " +
        who(next.id) +
        " is due out at " +
        clock(next.trip[0]) +
        ". " +
        next.travel +
        " minutes to " +
        site(next.job) +
        ".",
    ];
  if (Math.max(a.wake, b.wake) >= Math.min(a.trip[0], b.trip[0]))
    return [
      "Different mornings",
      "One leaves before the other wakes. " +
        who(next.id) +
        " has " +
        next.travel +
        " minutes to travel. Protect their departure?",
    ];
  return [
    "Getting ready",
    who(next.id) +
      " needs to leave at " +
      clock(next.trip[0]) +
      ". A shower takes 12 minutes, breakfast 11 and packing 5.",
  ];
}
function commuteLine(h, day, n) {
  const [, k] = lens(),
    p = h.pair[k];
  if (p.phase === 1)
    return [
      "On the way to " + site(p.job),
      who(p.id) +
        " has " +
        p.left * 15 +
        " minutes to go. " +
        st.jobs[k].queue.filter((row) => row[1][3] === 2).length +
        " of " +
        st.jobs[k].capacity +
        " places are already taken.",
    ];
  if (p.phase === 2)
    return [
      "On shift at " + site(p.job),
      who(p.id) +
        " is due 63 kr at " +
        clock(n + p.left * 15) +
        ". " +
        who(h.pair[1 - k].id) +
        " — " +
        reason(h.pair[1 - k]).toLowerCase() +
        ".",
    ];
  if (p.phase === 3)
    return [
      who(p.id) + " heads home",
      p.left * 15 +
        " minutes left. " +
        (hired(p.trip) ? "The pay is already in the tin." : "A full workplace means an unpaid trip back."),
    ];
  return [
    "Back at home",
    cash(h.cash) +
      " in the tin. " +
      (day[3] ? "They have this morning’s conversation to remember." : "There was no time to talk today."),
  ];
}
function travelLine(h, day, n, c) {
  const arrival = h.pair.find(
    (p) => p.trip[2] === n || (p.trip[3] === 5 && p.trip[0] + p.mind[12] * 15 === n),
  );
  if (arrival) return arrivalLine(arrival, st.jobs[arrival.id % 2]);
  const departed = h.pair.find((p) => p.trip[1] === n);
  if (departed && h.pair.every((p) => p.trip[3] > 0)) {
    return departureLine(h, day, n, departed);
  }
  const paid = h.pair.filter((p) => p.trip[4] === n);
  if (paid.length)
    return [
      "+" + paid.length * 63 + " kr in the tin",
      paid.map((p) => who(p.id)).join(" and ") +
        " finished work. " +
        (c ? switchLine(c) : "Food costs 3.25 kr a meal. The rest stays at home."),
    ];
  if (n < 540 && h.pair.some((p) => p.trip[3] === 0)) {
    return gettingReady(h, day);
  }
  return commuteLine(h, day, n);
}
function storyline() {
  const h = readHome(),
    [a, b] = h.pair,
    day = today(h),
    c = latest(changed());
  const n = st.time;
  if (st.visit) return visitingLine(h, day, c);
  if (st.done) return finishLine();
  const remembered = rememberedLine(h, day, n);
  if (remembered) return remembered;
  if (st.night) return evening(h);
  if (st.pending.length) return pendingLine(h, n);
  if (opening()) return openingLine(h, a);
  const affected = h.pair.find((p) => p.trip[0] === n && p.trip[1] === 0 && p.mind[12]);
  if (affected) {
    return lateLine(h, n, affected);
  }
  const breakfast = breakfastLine(a, b, day, n);
  if (breakfast) return breakfast;
  if (c && n < 850) {
    return transferLine(h, c);
  }
  return travelLine(h, day, n, c);
}

function initialiseTown(payload) {
  moduleData = new WebAssembly.Module(Uint8Array.from(atob(payload), (x) => x.charCodeAt(0)));
}
function frameDone() {
  anim = null;
}
function setCamera(mode, index = 0) {
  camera = mode;
  focusMember = index;
  frameDone();
}
function acceptOrders(commands) {
  const old = st;
  anim = null;
  try {
    for (const [op, n] of commands) st = ask(op, n);
  } catch (e) {
    const safe = build(old.seed, old.town, old.home.id, turns);
    engine = safe.e;
    st = safe.model;
    throw e;
  }
  sequence++;
  turns.push(commands);
  focusMember = 0;
  camera = "auto";
  anim = movement(old, st);
  if (st.day !== old.day || st.done) anim = null;

  storeGame();
}
function inspect(h, k) {
  if (!Number.isInteger(h) || h < 0 || h >= 250) throw new Error("Pick a home from 000 to 249.");
  st = ask(9, h);
  anim = null;
  const c = latest(changed());
  focusMember = k ?? (c ? (homeOf(c[2]) === h ? c[2] : c[3]) % 2 : 0);
  camera = "auto";
  sequence++;
}

export {
  acceptOrders,
  activeFile,
  amount,
  anim,
  ask,
  begin,
  build,
  camera,
  canHurry,
  cash,
  changed,
  clock,
  currentFile,
  days,
  defaultSeed,
  finishLine,
  focusMember,
  frameDone,
  haveSave,
  headCount,
  hired,
  homeOf,
  initialiseTown,
  inspect,
  keep,
  labelOf,
  latest,
  lens,
  lineUp,
  morningVisit,
  nextStop,
  opening,
  optionsKey,
  opts,
  pad,
  plus,
  readHome,
  readOptions,
  reason,
  restoreLocal,
  resume,
  returnStory,
  sequence,
  setCamera,
  site,
  special,
  st,
  storyline,
  tasks,
  tie,
  today,
  towns,
  tripNames,
  turns,
  who,
};
