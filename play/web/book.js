import {
  activeFile,
  ask,
  build,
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
  keep,
  labelOf,
  latest,
  lineUp,
  optionsKey,
  opts,
  pad,
  plus,
  readHome,
  reason,
  resume,
  returnStory,
  sequence,
  site,
  st,
  tasks,
  tie,
  today,
  towns,
  tripNames,
  turns,
  who,
} from "./rules.js";
import { btn, faces, flash, icon, profile, render, sound } from "./game.js";
import {
  $,
  box,
  cacheLayer,
  canvas,
  dialog,
  freshAir,
  gold,
  ink,
  input,
  rand,
  shape,
  skyline,
  swapBrush,
} from "./city.js";
import { closeBook, fresh, handle, move, visit } from "./moves.js";
const heading = (s) => "<h3>" + s + "</h3>";
const line = (s, style = "") => '<p class="' + style + '">' + s + "</p>";
function sheet(title, body, footer = "") {
  frameDone();
  flash("");
  $("heading").textContent = title;
  $("sheet").innerHTML = body;
  $("foot").innerHTML = footer;
  $("foot").hidden = !footer;
  if (!dialog().open) dialog().showModal();
  faces($("sheet"));
  $("sheet").scrollTop = 0;
  $("heading").focus({ preventScroll: true });
}
function bike() {
  const h = st.home;
  sheet(
    "Bikes for two",
    line(
      "45 kr once. Both can ride for the rest of the week. A journey in progress keeps its original time.",
    ) +
      h.pair
        .map((p) => line(who(p.id) + " · " + p.walk + " min on foot → " + p.ride + " min by bike"))
        .join("") +
      line(cash(h.cash) + " → " + cash(h.cash - 4500), "note"),
    btn("buy", "Buy for 45 kr", "bike", "primary", h.bike || h.cash < 4500 || st.done || !!st.visit) +
      btn("close", "Keep walking"),
  );
}
function openBook(a, x, y, z, values) {
  if (Object.hasOwn(pages, a)) pages[a](x, y, z, values);
}
function note(text) {
  return line(text, "note");
}
function strong(text) {
  return "<strong>" + text + "</strong>";
}
function row(name, value, style = "") {
  return '<div class="item ' + style + '"><span>' + name + "</span><b>" + value + "</b></div>";
}
function group(text) {
  return '<div class="actions">' + text + "</div>";
}
function block(text) {
  return '<div class="card">' + text + "</div>";
}
function pairOf(h) {
  return [2 * h, 2 * h + 1];
}
function explainGoals() {
  const [reserve, talks] = st.goal;
  if (returnStory())
    return line(
      "A two-morning story. Decide how to spend the last minutes together. Visit home 106, come back on Tuesday and look for what changed. You can carry on through Sunday.",
    );
  return reserve
    ? line(
        "Finish Sunday with at least " +
          strong(reserve / 100 + " kr") +
          " in the tin and " +
          strong(talks + " morning talks") +
          ". Meals keep coming out up to midnight.",
      )
    : line("This is an open week. Get to know your two workers and see how their choices affect the town.");
}
function goal() {
  const h = st.home,
    m = h.pair[0].mind[8];
  sheet(
    "A week at home",
    explainGoals() +
      block(
        row("Home " + pad(h.id), cash(h.cash)) +
          row("Conversations", m + (st.goal[1] ? " / " + st.goal[1] : "")) +
          row("Shifts paid", headCount(h)) +
          row("Shifts that changed hands", st.changes.length),
      ) +
      heading("Before leaving") +
      line(
        "Use Plan or a portrait to change the morning. A shower takes 12 minutes. Breakfast needs 11 and costs 3.25 kr when it’s ready. Getting there takes time too.",
      ) +
      line(
        "Talking takes six full minutes at the table after both wake. Choose an on-time departure to cut the conversation short. A missed slot costs 15 minutes.",
      ) +
      heading("At work") +
      line(
        "A full shift is eight hours and pays 63 kr. Places go to the first arrivals. Tap a workplace to see how ties are settled. A bike plan costs 45 kr once and covers both people.",
      ) +
      heading("The town waits for you") +
      line(
        "Take a turn with either choice. +15 min follows the current routine for one quarter hour. Evening skips to 21:00. Undo lets you try again.",
      ) +
      line(
        "Tap the map to visit other homes without changing their lives. Your choices replay locally from the same starting week.",
      ),
    btn("close", "Back to play", "next", "primary") + btn("days", "Daybook", "book"),
  );
}
function faceLine(p) {
  return (
    '<div class="who">' +
    profile(p.id) +
    "<span><b>" +
    who(p.id) +
    "</b> · " +
    pad(p.id) +
    "<small>" +
    reason(p) +
    "</small></span></div>"
  );
}
function planActions(k, only = 0) {
  const p = st.home.pair[k];
  if (st.done || st.visit) return "";
  let html = "";
  const pending = st.pending.length > 0;
  if (!only || only === 4) {
    html += btn(
      "order:4:" + k,
      (p.mind[3] ? "On time" : "Leave by") + " " + clock(p.trip[0]),
      "door",
      "",
      !canHurry(p),
    );
  }
  for (const { i, name, iconName } of [
    { i: 6, name: "Breakfast", iconName: "cook" },
    { i: 7, name: "Shower", iconName: "shower" },
  ]) {
    if (only && only !== i) continue;
    const next = p.tools[i - 5],
      chosen = st.pending[0] === i - 2 && st.pending[1] === k;
    html += btn(
      "order:" + i + ":" + k,
      chosen ? "Planned" : name + (only && next >= 0 ? " · " + clock(next) : ""),
      iconName,
      "",
      next < 0 || chosen,
    );
  }
  return group(html);
}
function talkPlan(h) {
  const [a, b] = h.pair,
    active = a.mind[0] === 4;
  let content = "";
  const available = st.coffee >= 0,
    done = today(h)[3] > 0;
  content += heading("Together");
  if (active)
    content +=
      line(a.mind[2] + " minutes left in your talk.") +
      group(
        st.pending.length
          ? btn("stay", "Cancel plan & keep talking", "coffee", "primary")
          : btn("step", "Stay & talk", "coffee", "primary"),
      );
  else if (done) content += note("You talked at " + clock(today(h)[3]) + ". Both will remember it.");
  else if (available)
    content += group(
      btn("order:5:0", "Talk from " + clock(st.coffee), "coffee", "primary", st.pending[0] === 3),
    );
  else
    content += line(
      a.mind[3] || b.mind[3]
        ? "An on-time promise has priority."
        : "No six-minute window together before the first departure.",
    );
  return content;
}
function plan(only = 0) {
  const h = readHome();
  if (st.visit || st.done || st.night) {
    sheet(
      "Time at home",
      line(
        st.visit
          ? "You can visit this home and inspect both routines. Orders stay with " + pad(st.home.id) + "."
          : "Morning plans open at the start of a new day.",
      ) +
        h.pair
          .map((p, k) => faceLine(p) + group(btn("person:" + k, "Look in on " + who(p.id), "wedge")))
          .join(""),
      st.visit
        ? btn("return", "Go home", "home", "primary")
        : btn(st.done ? "summary" : "day:" + st.day, "Daybook", "book", "primary"),
    );
    return;
  }
  const label = only
    ? ["", "", "", "", "The front door", "At the table", "The stove", "The shower"][only]
    : "Morning plan";
  const intro = {
    0: "Choose the next task. It can interrupt what’s happening now. An on-time promise lasts until departure.",
    4: "A promise to leave on time ends the conversation. It takes priority over new requests for the rest of the morning.",
    5: "Both people need six minutes together at the table. On-time promises rule out a talk.",
    6: "One person can use the stove. After they arrive, cooking takes 11 minutes. A finished meal costs 3.25 kr. They will only cook if hungry.",
    7: "One person can shower at a time. Allow 12 minutes after they get there.",
  };
  let content = line(intro[only]);
  if (st.pending.length)
    content +=
      note("One task is waiting. A new request replaces it.") +
      group(btn("cancel", "Cancel waiting task", "close"));
  if (!only || only === 5) {
    content += talkPlan(h);
  }
  if (only !== 5)
    for (let k = 0; k < 2; k++) {
      const p = h.pair[k];
      content += block(
        faceLine(p) +
          row("Wake · departure", clock(p.wake) + " · " + clock(p.trip[0])) +
          planActions(k, only),
      );
    }
  if (!only)
    content += line(
      "The plan starts when they’re awake and the room is free. They can still run out of time. Inactive options are already under way, completed or unavailable.",
    );
  if (!only && !h.bike) content += group(btn("bike", "Two bikes · 45 kr", "bike"));
  sheet(label, content, btn("close", "Back to play", "next", "primary") + btn("step", "+15 min", "clock"));
}
function personSheet(k) {
  const h = readHome(),
    p = h.pair[k],
    m = p.mind;
  let summary =
    faceLine(p) +
    block(
      row(site(p.job), "Home " + pad(h.id)) +
        row("Wake · departure", clock(p.wake) + " · " + clock(p.trip[0])) +
        row("Walk · bike", p.walk + " min · " + p.ride + " min") +
        row("Paid shifts · turned away", p.shifts + " · " + p.lost),
    );
  if (!st.visit && !st.done && st.time < p.trip[0]) summary += heading("This morning") + planActions(k);
  summary +=
    heading("How " + who(p.id) + " feels") +
    line(
      "Higher needs call for more attention. A finished talk lowers the need for company and builds warmth and trust.",
    ) +
    block(
      row("Hunger", p.hunger + " / 100") +
        row("Tiredness", p.tired + " / 100") +
        row("Need a shower", m[4] + " / 100") +
        row("Need company", m[5] + " / 100"),
    ) +
    heading("Memories of " + who(h.pair[1 - k].id)) +
    block(
      row("Conversations", m[8]) +
        row("Warmth · trust", m[6] + " · " + m[7]) +
        row("Showers · breakfasts", m[9] + " · " + m[10]) +
        row("Late departures", m[11]),
    ) +
    group(btn("jobs:" + st.day + ":" + h.id + ":" + k, "See " + site(p.job), "work")) +
    group(btn("home", "Look at the apartment", "home"));
  sheet(
    who(p.id) + " · " + pad(p.id),
    summary,
    btn("follow:" + k, "Follow " + who(p.id), "next", "primary") + btn("close", "Close"),
  );
}
function turnSummary(entry) {
  const [, time, task, k, event] = entry;
  const p = st.home.pair[k];
  const order = [
    "",
    "Bike plan",
    "On time",
    "Talk together",
    "Cook breakfast",
    "Take a shower",
    "Cancel plan",
  ][task];
  const target = [2, 4, 5].includes(task) ? who(p.id) + " · " : "";
  return row(clock(time), target + order + ["", " started", " ran out of time"][event]);
}
function dueLine(r, t, left, d) {
  let list = "";
  if (r[0] === t[0] && t[0] < t[1] && left) list += row(clock(r[0]), left + " min left · late", "loss");
  if (r[0] === t[0] && !t[1] && left && st.day === d) list += row(clock(r[0]), left + " min left", "loss");
  return list;
}
function taskList(rows, t, d, k) {
  let list = "",
    last = -1,
    cur = 1 + 2 * k;
  for (const r of rows) {
    if (r[cur] !== last && ![0, 6].includes(r[cur])) {
      const what = tasks[r[cur]];
      list += row(clock(r[0]), what + (r[cur + 1] ? " · " + r[cur + 1] + " min" : ""));
    }
    list += dueLine(r, t, r[cur + 1], d);
    if (r[5] !== rows[0][5] && r[0] === st.home.days[d][3])
      list += row(clock(r[0]), "Talk finished", "good");
    if (r[8 + k] > rows[0][8 + k] && r[8 + k] !== lastBreakfast(rows, r[0], k))
      list += row(clock(r[0]), "Breakfast · −3.25 kr");
    if (r[10]) list += row(clock(r[0]), tasks[r[10]] + " wanted by both");
    last = r[cur];
  }
  return list;
}
function morning(d) {
  const rows = ask(15, d),
    ids = pairOf(st.home.id);
  const work = ask(12, d, st.home.id);
  const actions = st.orders.filter((o) => o[0] === d);
  let text = actions.length
    ? heading("Your choices") + block(actions.map(turnSummary).join(""))
    : line("They followed their own routine.");
  for (let k = 0; k < 2; k++) {
    const t = work[k].queue.find((r) => r[0] === ids[k])[1];
    let list = taskList(rows, t, d, k);
    if (t[1]) list += row(clock(t[1]), "Left for " + site(work[k].id));
    if (t[2]) list += row(clock(t[2]), hired(t) ? "Got a place" : "Turned away");
    if (t[4]) list += row(clock(t[4]), "Paid 63 kr", "good");
    text +=
      heading(who(ids[k]) + " · due " + clock(t[0])) +
      (list ? block(list) : line("Waiting for the morning to begin."));
  }
  sheet(days[d] + " minute by minute", text, btn("day:" + d, "Back to the day", "book", "primary"));
}
function lastBreakfast(rows, t, k) {
  const r = rows.find((a) => a[0] === t - 1);
  return r ? r[8 + k] : 0;
}
function challengeChanges(d, h, job) {
  return changed(h, d)
    .filter((c) => job === undefined || c[1] === job)
    .map((c) => {
      const [day, j, lost, gain] = c;
      const jobs = ask(12, d, h);
      const roster = jobs.find((x) => x.id === j);
      const winner = roster.queue.find((x) => x[0] === gain),
        loser = roster.queue.find((x) => x[0] === lost);
      const before = loser[2],
        after = winner[1];
      const other = homeOf(gain) === h ? lost : gain;
      const same = tie(roster, before[2]).filter((x) => hired(x[1]) && hired(x[2]));
      const text =
        clock(after[2]) +
        " · " +
        who(gain) +
        " arrived. " +
        who(lost) +
        " had a place at " +
        clock(before[2]) +
        " in the untouched week. " +
        (same.length ? same.map((r) => who(r[0])).join(" and ") + " got in either way. " : "") +
        "The " +
        (after[4] ? "63 kr went" : "63 kr will go") +
        " to home " +
        pad(homeOf(gain)) +
        " after the shift.";
      return (
        heading(site(j) + " · " + days[day]) +
        note(strong(labelOf(gain)) + " gained the shift " + strong(labelOf(lost)) + " would have worked.") +
        line(text) +
        group(
          (d < st.day || st.done
            ? btn(
                "look:" + d + ":" + homeOf(other) + ":" + (other % 2),
                days[d] + " · " + pad(homeOf(other)),
                "book",
              )
            : "") +
            btn(
              "visit:" + homeOf(other) + ":" + (other % 2),
              "Visit " + pad(homeOf(other)) + " now",
              "home",
            ),
        )
      );
    })
    .join("");
}
function explainTie(job, rows, mate, c) {
  let body = "";
  // A tie keeps its own starting resident and number of free places.
  const times = Array.from(new Set(rows.map((r) => r[1][2]))).filter((t) => tie(job, t).length > 1);
  const pivotal = times.filter((t) => {
    const line = tie(job, t);
    return line[0][1][6] > 0 && line[0][1][6] < line.length;
  });
  const show = pivotal.length ? pivotal : times.filter((t) => t === mate[1][2]);
  if (show.length) {
    for (const t of show) {
      const crew = tie(job, t),
        slots = crew[0][1][6],
        start = crew[0][1][5];
      body +=
        heading(clock(t) + " · " + slots + (slots === 1 ? " place" : " places") + " left") +
        line(
          "The seed and quarter-hour start the order at resident " +
            strong(pad(start)) +
            ". Count up to 499, then continue at 000. Only arrivals here at " +
            clock(t) +
            " compete.",
        ) +
        block(
          crew
            .map(([id, trip], i) =>
              row(
                i + 1 + ". " + pad(id) + " " + who(id),
                hired(trip) ? "In" : "No place",
                hired(trip) ? "good" : "loss",
              ),
            )
            .join(""),
        );
    }
    if (c) {
      const before = tie(job, rows.find((r) => r[0] === c[2])[2][2], 2);
      if (before.length > 1)
        body += line(
          "Untouched order · " +
            before.map(([id, b, t]) => pad(id) + (hired(t) ? " in" : " out")).join(" → ") +
            ".",
        );
    }
  } else
    body += line(
      "Earlier arrivals go first. A tie uses a starting resident determined by this week and the quarter hour. Taking a different route can change who ties.",
    );
  return body;
}
function queueRows(rows, activeId) {
  let body = "";
  body +=
    heading("Arrivals in order") +
    line(
      "Each row links to a home. The two results compare your week with the same town left alone. A dash means the result is still open.",
    );
  body +=
    '<div class="queue legend"><span>Resident</span><span>Here</span><span>Played</span><span>Alone</span></div>';
  const status = (t) => (hired(t) ? "In" : t[3] === 3 ? "Out" : t[3] === 5 ? "Miss" : "–");
  body += rows
    .map(
      ([id, t, b]) =>
        '<button class="queue ' +
        (id === activeId ? "me" : "") +
        '" data-do="visit:' +
        homeOf(id) +
        ":" +
        (id % 2) +
        '" aria-label="Visit home ' +
        pad(homeOf(id)) +
        " of " +
        who(id) +
        ' now"><span>' +
        pad(id) +
        " " +
        who(id) +
        "</span><span>" +
        (t[2] ? clock(t[2]) : "–") +
        '</span><span class="' +
        (hired(t) ? "good" : t[3] === 3 ? "loss" : "") +
        '">' +
        status(t) +
        "</span><span>" +
        status(b) +
        "</span></button>",
    )
    .join("");
  body += line(
    "The start is set by the 500-person town. Count steps from the starting number to a resident, wrapping at 500. The fewest steps wins among people arriving together.",
  );
  return body;
}
function jobSheet(d, h, k) {
  const jobs = ask(12, d, h),
    job = jobs[k],
    activeId = 2 * h + k;
  const rows = lineUp(job),
    mate = rows.find((r) => r[0] === activeId),
    c = changed(h, d).find((x) => x[1] === job.id);
  let body = group(
    jobs
      .map((j, i) =>
        btn("jobs:" + d + ":" + h + ":" + i, who(2 * h + i) + " · " + site(j.id), "", i === k ? "on" : ""),
      )
      .join(""),
  );
  const inside = rows.filter((r) => hired(r[1])).length;
  body += row(days[d] + " · " + pad(h), inside + " / " + job.capacity + " places taken");
  body += challengeChanges(d, h, job.id);
  body += explainTie(job, rows, mate, c);
  body += queueRows(rows, activeId);
  sheet(
    site(job.id) + " · shifts",
    body,
    btn("day:" + d, "Daybook", "book") + btn("close", "Back to play", "next", "primary"),
  );
}
function daybook() {
  const h = readHome();
  let body = explainGoals() + heading("Home " + pad(h.id) + " · " + towns[st.town]);
  body += days
    .map((name, d) => {
      const entry = h.days[d];
      if (!entry) return '<div class="emptyDay">' + name + "</div>";
      const [open, close, meals, talk, a, b] = entry;
      const paid = Number(a === 4) + Number(b === 4);
      const moved = changed(h.id, d).length;
      return (
        '<button class="day" data-do="day:' +
        d +
        '"><span>' +
        name +
        "<small>" +
        paid +
        " paid" +
        (talk ? " · talked" : "") +
        (moved ? " · shift changed" : "") +
        "</small></span><span>" +
        cash(close) +
        icon("wedge") +
        "</span></button>"
      );
    })
    .join("");
  body += line("Past days show the midnight balance. Today’s balance changes as you play.");
  if (st.done) body += group(btn("summary", "Your week", "flag"));
  sheet(
    "Daybook",
    body,
    btn("goal", "How to play", "hint") + btn("close", "Back to play", "next", "primary"),
  );
}
function dailyShifts(d, id) {
  let body = "";
  const jobs = ask(12, d, id);
  for (const k of [0, 1]) {
    const j = jobs[k],
      resident = 2 * id + k,
      t = j.queue.find((r) => r[0] === resident)[1];
    body +=
      heading(who(resident) + " · " + site(j.id)) +
      block(
        row("Departure plan", clock(t[0])) +
          (t[1] ? row("Left", clock(t[1]) + " · " + t[7] + " min") : "") +
          (t[2] ? row("Arrived", clock(t[2])) : "") +
          row(tripNames[t[3]], t[4] ? clock(t[4]) + " · 63 kr" : hired(t) ? "63 kr pending" : "—"),
      ) +
      group(btn("jobs:" + d + ":" + id + ":" + k, "See the queue", "work"));
  }
  return body;
}
function daily(d) {
  const h = readHome(),
    id = h.id;
  const [open, close, meals, talk, a, b, base, already, evening] = h.days[d];
  const completed = st.done || d < st.day;
  const paid = Number(a === 4) + Number(b === 4);
  const bike = (d < st.day ? h.days[d + 1][7] : h.bike) && !already;
  let body =
    heading("Home " + pad(id) + " · " + (completed ? "midnight" : clock(st.time))) +
    block(
      row("Start", cash(open)) +
        row("Wages · " + paid + " paid", plus(paid * 6300), "good") +
        row("Meals · " + meals, plus(-325 * meals)) +
        (bike ? row("Bikes", "−45.00 kr") : "") +
        row("In the tin", cash(close)) +
        row("Left alone", cash(base)),
    );
  if (completed && evening !== close)
    body += line(
      "After 21:00 the balance changed by " +
        plus(close - evening) +
        ". The final total includes late meals and pay.",
    );
  if (talk) body += note("They finished a conversation at " + clock(talk) + ".");
  body += dailyShifts(d, id);
  body += challengeChanges(d, id);
  if (!st.visit) body += group(btn("morning:" + d, "Revisit the morning", "clock"));
  if (!st.visit && d > 0) body += group(btn("compare:" + d, "Compare mornings", "book"));
  if (!st.visit && turns.length) body += group(btn("rewind:" + d, "Replay from " + days[d], "undo"));
  sheet(
    days[d] + " · " + pad(id),
    body,
    st.visit
      ? btn("return", "Back to " + pad(st.home.id), "home", "primary") +
          btn("jobs:" + d + ":" + id + ":" + focusMember, "See shifts", "work")
      : btn("days", "All days", "book") + btn("close", "Back to play", "next", "primary"),
  );
}
function summary() {
  const h = st.home,
    best = h.pair.map((p) => p.shifts);
  const dy = latest(h.days),
    meets = h.pair[0].mind[8];
  let body =
    heading("Your home · " + pad(h.id)) +
    explainGoals() +
    note(finishLine()[1]) +
    block(
      row("Sunday midnight", cash(h.cash)) +
        row("Change since Monday", plus(h.cash - h.days[0][0])) +
        row("Talks together", meets) +
        row("Money if left alone", cash(dy[6])) +
        row("Difference", plus(h.cash - dy[6]), h.cash >= dy[6] ? "good" : "loss"),
    );
  for (const k of [0, 1]) {
    const p = h.pair[k];
    body +=
      heading(who(p.id)) +
      block(
        row("Shifts · earnings", best[k] + " · " + cash(best[k] * 6300)) +
          row("Turned away", p.lost) +
          row("Warmth · trust", p.mind[6] + " · " + p.mind[7]),
      );
  }
  body += heading("Who gained a shift?");
  if (!st.changes.length) body += line("The same people earned the wages as in the untouched week.");
  for (const d of Array.from(new Set(st.changes.map((c) => c[0])))) body += challengeChanges(d, st.home.id);
  body += group(btn("days", "Open daybook", "book") + btn("export", "Save this week", "save"));
  sheet(
    st.won ? "A week well spent" : "Sunday night",
    body,
    btn("new", "Another week", "sun", "primary") + btn("close", "Stay here"),
  );
}
function rewind(d, confirmed = false) {
  if (!confirmed) {
    sheet(
      "Back to " + days[d] + "?",
      line(
        "This takes the clock back to the start of " +
          days[d] +
          " and replaces everything you did after that. Save a copy to keep this ending.",
      ),
      btn("restart:" + d, "Replay morning", "undo", "primary") + btn("export", "Save copy", "save"),
    );
    return;
  }
  let i = 0,
    n = 0;
  while (i < turns.length && n < d) {
    if (turns[i].some(([op]) => op === 2)) n++;
    i++;
  }
  resume({ ...currentFile(), turns: turns.slice(0, i) });
  closeBook();
  render();
  flash("A new chance · " + days[d]);
}
function districtMap(h) {
  const map = ask(11),
    c = canvas("district"),
    p = c.getContext("2d");
  const width = c.width,
    height = c.height,
    town = st.town;
  const X = (n) => 14 + Math.round((n * (width - 28)) / (town ? 3500 : 1800));
  const Y = (n) => 12 + Math.round((n * (height - 24)) / (town ? 500 : 1800));
  const r = rand(219);
  p.fillStyle = town ? "#655879" : "#3c6472";
  p.fillRect(0, 0, width, height);
  for (let i = 0; i < 145; i++) {
    p.fillStyle = i % 2 ? "#f7d0a01f" : "#17122a20";
    p.fillRect(r(width), r(height), r(13) + 3, 1);
  }
  p.fillStyle = "#2023394d";
  p.fillRect(6, 4, width - 12, height - 8);
  for (let j = 0; j < 10; j++) {
    p.fillStyle = "#dbddc21a";
    p.fillRect(X(0) + (j * (width - 28)) / 9, Y(0), 1, height - 23);
    p.fillRect(X(0), Y(0) + (j * (height - 24)) / 9, width - 27, 1);
  }
  const selected = map.homes[h];
  for (const id of pairOf(h)) {
    const prop = map.jobs[id % map.jobs.length];
    p.strokeStyle = id % 2 ? "#94e6c6" : "#ffc570";
    p.lineWidth = 1.4;
    p.setLineDash([4, 3]);
    p.beginPath();
    p.moveTo(X(selected[0]), Y(selected[1]));
    p.lineTo(X(prop[0]), Y(prop[1]));
    p.stroke();
  }
  for (const [x, y] of map.homes) {
    p.fillStyle = "#f0d8b4";
    p.fillRect(X(x) - 1, Y(y) - 1, 3, 3);
  }
  for (let j = 0; j < map.jobs.length; j++) {
    const [x, y] = map.jobs[j];
    const belongs = pairOf(h).some((id) => id % map.jobs.length === j);
    p.fillStyle = "#282738";
    p.fillRect(X(x) - 3, Y(y) - 3, 7, 7);
    p.fillStyle = belongs ? "#ffaf49" : "#d56857";
    p.fillRect(X(x) - 2, Y(y) - 2, 5, 5);
  }
  for (const id of new Set([st.home.id, h])) {
    const [x, y] = map.homes[id];
    const old = swapBrush(p);
    box(X(x) - 6, Y(y) - 4, 13, 10, ink);
    box(X(x) - 5, Y(y) - 4, 11, 9, id === st.home.id ? gold : "#94eec6");
    box(X(x) - 2, Y(y), 4, 5, ink);
    shape(id === st.home.id ? gold : "#94eec6", X(x) - 8, Y(y) - 4, X(x), Y(y) - 10, X(x) + 9, Y(y) - 4);
    swapBrush(old);
  }
  c.onclick = (e) => {
    const rect = c.getBoundingClientRect(),
      mx = ((e.clientX - rect.left) * width) / rect.width,
      my = ((e.clientY - rect.top) * height) / rect.height;
    let best = 0,
      dist = Infinity;
    map.homes.forEach(([x, y], i) => {
      const ds = (X(x) - mx) ** 2 + (Y(y) - my) ** 2;
      if (ds < dist) {
        best = i;
        dist = ds;
      }
    });
    mapSelect(best);
  };
  const [, , money, bike, a, b] = selected;
  const phases = ["at home", "on the way", "working", "coming home"];
  $("pickHome").innerHTML =
    "<b>Home " +
    pad(h) +
    " · " +
    cash(money) +
    "</b><small>" +
    who(2 * h) +
    " " +
    phases[a] +
    " · " +
    who(2 * h + 1) +
    " " +
    phases[b] +
    "</small>";
  input("address").value = pad(h);
  $("goVisit").textContent = h === st.home.id ? "Return home" : "Visit " + pad(h);
}
function mapSelect(id) {
  if (!Number.isInteger(id) || id < 0 || id > 249) return;
  districtMap(id);
}
function addressValue() {
  const n = input("address").value.trim();
  if (!/^\d{1,3}$/.test(n) || Number(n) > 249) throw new Error("Enter a home number from 000 to 249.");
  return Number(n);
}
function mapBook() {
  const h = readHome();
  const [working, travelling, paid] = st.townStats;
  const labels = new Set([
    st.home.id,
    80,
    130,
    155,
    ...st.changes.slice(-4).flatMap((c) => c.slice(2).map(homeOf)),
  ]);
  const body =
    line("Visit any of the 250 homes. Time stands still while you look around.") +
    '<canvas id="district" width="420" height="' +
    (st.town ? 150 : 278) +
    '" role="img" aria-label="Generated home and workplace coordinates. Enter any number below to visit."></canvas>' +
    '<div class="key"><span>▪ Homes</span><span>■ Work</span><span>◆ Your home</span></div>' +
    '<div class="address"><label for="address">Home</label>' +
    btn("neighbour:0", "−") +
    '<input id="address" type="text" maxlength="3" inputmode="numeric" value="' +
    pad(h.id) +
    '">' +
    btn("neighbour:1", "+") +
    "</div>" +
    '<div id="pickHome" role="status"></div>' +
    group([...labels].map((id) => btn("address:" + id, pad(id))).join("")) +
    heading("Town clock · " + clock(st.time)) +
    line(working + " at work · " + travelling + " travelling · " + paid + " shifts paid this week.") +
    line(
      "The dots are invented homes and workplaces. Dotted lines link this pair to work. The diagram is scaled to fit the page.",
    );
  sheet(
    towns[st.town],
    body,
    '<button id="goVisit" class="primary" data-do="goVisit">Visit</button>' +
      btn("return", "Your home", "home"),
  );
  input("address").addEventListener("input", () => {
    const value = input("address").value;
    if (/^\d{1,3}$/.test(value) && Number(value) < 250) {
      districtMap(+value);
      input("address").value = value;
    }
  });
  input("address").addEventListener("focus", () => input("address").select());
  input("address").addEventListener("keydown", (e) => {
    if (e.key === "Enter") $("goVisit").click();
  });
  districtMap(h.id);
}
function settings() {
  const options = [
    ["calm", "Reduce motion"],
    ["quick", "Faster turns"],
    ["sound", "Button sounds"],
    ["large", "Larger text"],
  ];
  const list = options
    .map(
      ([key, title]) =>
        '<button class="toggle" data-do="toggle:' +
        key +
        '" aria-pressed="' +
        opts[key] +
        '">' +
        title +
        "<b>" +
        (opts[key] ? "On" : "Off") +
        "</b></button>",
    )
    .join("");
  sheet(
    "Options",
    heading("This week") +
      line(towns[st.town] + " · Home " + pad(st.home.id) + " · Seed " + st.seed) +
      group(btn("new", "New week", "sun") + btn("goal", "How to play", "hint")) +
      heading("Game saves") +
      line(
        haveSave && activeFile
          ? "This browser can keep your place on this device. Save a copy to move it elsewhere."
          : "Local saving is off. Save a copy before closing the game.",
      ) +
      group(btn("export", "Save file", "save") + btn("import", "Open file", "load")) +
      heading("Play settings") +
      list +
      heading("Keys") +
      line(
        "1 and 2 choose the two actions. Right arrow advances 15 minutes. B for bikes, P for plan, Z to undo, M for map, J for journal, S for settings. Tab to move, Enter to choose, Esc to close.",
      ) +
      group(btn("credits", "About & credits", "book")),
    btn("close", "Back to play", "next", "primary"),
  );
}
function credits() {
  sheet(
    "About RustCity",
    line("A week at home · Playtest 1") +
      line(
        "Two fictional towns inspired by Røst and Longyearbyen. Homes, jobs, names, wages and trips are inventions. The scenery is an illustration. The maps are generated from your week number.",
      ) +
      line(
        "The town advances in Rust, one quarter hour at a time. Households make decisions by the minute during the morning. The drawing shows the places they use. It never decides where they go or how long it takes.",
      ) +
      line(
        "No account or network connection is needed. A week file stores only your starting numbers and actions. It contains no personal details.",
      ) +
      heading("Lettering") +
      line(
        "Jersey 10 by the Soft Type Jersey project. DM Sans by the DM Sans project. Both are provided under the SIL Open Font License 1.1.",
      ) +
      '<details><summary>Read font licences</summary><pre id="ofl"></pre></details>',
    btn("settings", "Options", "gear"),
  );
  const template = $("licences");
  if (template instanceof HTMLTemplateElement) $("ofl").textContent = template.content.textContent;
}
function exportWeek() {
  const data = JSON.stringify(currentFile());
  const url = URL.createObjectURL(new Blob([data], { type: "application/json" }));
  const a = document.createElement("a");
  a.href = url;
  a.download = "RustCity-" + pad(st.home.id) + "-" + st.seed + "-" + days[st.day] + ".json";
  document.body.append(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(url), 60000);
}
let coming = null;
async function importWeek(input) {
  try {
    const file = input.files[0];
    input.value = "";
    if (!file) return;
    if (file.size > 100000) throw new Error("Choose a smaller RustCity week file.");
    const rev = sequence;
    const data = JSON.parse(await file.text());
    if (sequence !== rev || !dialog().open) return;
    if (!data || data.version !== 1) throw new Error("Use a week saved by this version of RustCity.");
    const { model } = build(data.seed, data.town, data.home, data.turns);
    coming = { version: 1, seed: model.seed, town: model.town, home: model.home.id, turns: data.turns };
    sheet(
      "Open this week?",
      line(
        towns[model.town] +
          " · " +
          days[model.day] +
          " at " +
          clock(model.time) +
          " · Home " +
          pad(model.home.id),
      ) + line("Opening replaces your current week on this device. Save a file first to keep both."),
      btn("replace", "Open week", "load", "primary") + btn("export", "Save current", "save"),
    );
  } catch (e) {
    handle(new Error("Couldn’t read this week. Your current game is unchanged."));
  }
}
function townSelect() {
  const field = $("newTown");
  if (!(field instanceof HTMLSelectElement)) throw new Error("Missing town.");
  return field;
}
function newBook() {
  sheet(
    "Start a week",
    line("Choose a place to live. Starting replaces the current week. Save a copy first to keep it.") +
      heading("A week with Liv & Iver") +
      '<button class="postcard" data-do="reset:0:' +
      defaultSeed +
      ':130"><canvas id="isle" width="300" height="85"></canvas><span>Røst<small>375 kr · 2 talks</small></span></button>' +
      '<button class="postcard" data-do="reset:1:' +
      defaultSeed +
      ':130"><canvas id="north" width="300" height="85"></canvas><span>Longyearbyen<small>625 kr · 3 talks</small></span></button>' +
      heading("Short story") +
      line(
        "Finish a conversation or hurry out. Visit the neighbours and look in on the same table the following day.",
      ) +
      group(btn("reset:0:20261227:189", "Two mornings · Home 189", "coffee")) +
      heading("Try another front door") +
      line(
        "Any home, any week. Changing the seed changes the town. There is no fixed goal outside the two starting challenges.",
      ) +
      '<label class="inputLine">Town<select id="newTown"><option value="0">Røst</option><option value="1">Longyearbyen</option></select></label>' +
      '<label class="inputLine">Home 000–249<input id="newHome" inputmode="numeric" maxlength="3" value="080"></label>' +
      '<label class="inputLine">Seed<input id="newSeed" inputmode="numeric" maxlength="10" value="' +
      st.seed +
      '"></label>' +
      group(btn("random", "New seed", "sun") + btn("custom", "Start here", "next", "primary")),
    btn("export", "Save current", "save") + btn("close", "Cancel"),
  );
  townSelect().value = String(st.town);
  ["isle", "north"].forEach((id, i) => {
    const ar = cacheLayer(() => {
      skyline(i ? 465 : 405, i);
      freshAir(i ? 465 : 405, 1900, i);
    });
    const ctx = canvas(id).getContext("2d");
    ctx.imageSmoothingEnabled = false;
    ctx.drawImage(ar, 136, 37, 344, 109, 0, 0, 300, 85);
  });
}
function fastForward() {
  if (st.visit || st.night || st.done) return;
  if (st.time >= 570) {
    closeBook();
    move([[1, 84]]);
    return;
  }
  sheet(
    "Follow the whole day?",
    line(
      "Both people follow their current plans until 21:00. You can inspect the morning in your daybook or undo the skip.",
    ),
    btn("finish", "Go to evening", "fast", "primary") + btn("close", "Stay here"),
  );
}
function pickAddress() {
  const h = input("newHome").value.trim(),
    s = input("newSeed").value.trim();
  if (!/^\d{1,3}$/.test(h) || +h > 249 || !/^\d{1,10}$/.test(s) || Number(s) > 4294967295)
    throw new Error("Choose home 000 to 249 and a seed from 0 to 4294967295.");
  fresh(+townSelect().value, +s, +h);
}
function preference(key) {
  if (!Object.hasOwn(opts, key)) return;
  const scroll = $("sheet").scrollTop;
  opts[key] = !opts[key];
  keep(optionsKey, opts);
  document.body.classList.toggle("large", opts.large);
  document.body.classList.toggle("calm", opts.calm);
  if (key === "sound" && opts.sound) sound("tap");
  render();
  settings();
  $("sheet").scrollTop = scroll;
  const toggle = $("sheet").querySelector('[data-do="toggle:' + key + '"]');
  if (toggle instanceof HTMLButtonElement) toggle.focus({ preventScroll: true });
}
function restoreImport() {
  if (coming) {
    resume(coming);
    coming = null;
    closeBook();
    render();
    flash("Week restored");
  }
}
const pages = {
  goal,
  plan: () => plan(0),
  task: plan,
  person: personSheet,
  jobs: jobSheet,
  days: daybook,
  day: daily,
  look: (d, h, k) => {
    visit(h, k);
    daily(d);
  },
  morning,
  compare: (d) => compareMornings(Number.isInteger(d) ? d : st.day),
  summary,
  rewind: (d) => rewind(d),
  restart: (d) => rewind(d, true),
  evening: fastForward,
  finish: () => {
    closeBook();
    move([[1, 84]]);
  },
  map: mapBook,
  goVisit: () => {
    visit(addressValue());
    closeBook();
  },
  address: mapSelect,
  neighbour: (x) => mapSelect((addressValue() + (x ? 1 : 249)) % 250),
  settings,
  new: newBook,
  credits,
  custom: pickAddress,
  random: () => {
    input("newSeed").value = String(Math.floor(Math.random() * 4294967296));
  },
  toggle: (_x, _y, _z, values) => preference(values[0]),
  export: exportWeek,
  import: () => input("loader").click(),
  replace: restoreImport,
  bike,
};
function entry(label, val, base) {
  return (
    '<div class="comparison' +
    (val !== base ? " different" : "") +
    '"><span>' +
    label +
    "</span><b>" +
    val +
    "</b><span>" +
    base +
    "</span></div>"
  );
}
function compareResident(h, k, d, jobs) {
  let inside = "";
  const p = h.pair[k],
    [id, trip, plain] = jobs[k].queue.find((r) => r[0] === p.id);
  inside += entry(
    who(id) + " left",
    trip[1] ? clock(trip[1]) : "At home",
    plain[1] ? clock(plain[1]) : "At home",
  );
  if (trip[4] || plain[4])
    inside += entry(who(id) + " paid", trip[4] ? clock(trip[4]) : "—", plain[4] ? clock(plain[4]) : "—");
  if (d === st.day && st.time <= 540) {
    inside += entry(
      who(id) + " · now",
      trip[3] === 0 ? tasks[p.mind[0]] : tripNames[trip[3]],
      plain[3] === 0 ? tasks[p.untouched[0]] : tripNames[plain[3]],
    );
    inside += entry("Need company", p.mind[5] + "/100", p.untouched[5] + "/100");
  }
  return inside;
}
function compareMornings(day) {
  if (day < 1 || day > st.day || st.visit) return;
  const h = st.home,
    [a, b] = h.pair,
    talk = (t) => (t ? clock(t) : "No talk");
  let text = line(
    "Follow the same two people in your week and in the same town with no orders. Both clocks stop at the same time.",
  );
  for (let d = day - 1; d <= day; d++) {
    const jobs = ask(12, d, h.id);
    let inside =
      '<div class="comparison"><span></span><strong>You</strong><strong>Left alone</strong></div>';
    inside += entry("Talk finished", talk(h.days[d][3]), talk(h.days[d][9]));
    for (let k = 0; k < 2; k++) {
      inside += compareResident(h, k, d, jobs);
    }
    text += heading(days[d]) + block(inside);
  }
  const difference = h.days[day - 1][3] !== h.days[day - 1][9];
  text += note(
    difference
      ? "A talk satisfies the need for company. If it ends early, that need carries into tomorrow. Each person decides again when they wake."
      : "An on-time promise ends each night. They remember the talks they finish. Tomorrow, their needs can change what they choose.",
  );
  if ([a, b].every((p) => p.trip[4] && p.plain[4]) && day === st.day)
    text += line("They both earned 63 kr in both weeks.");
  sheet(
    "Two mornings",
    text,
    btn("close", "Back to play", "next", "primary") +
      btn("rewind:" + (day - 1), "Try " + days[day - 1] + " again", "undo"),
  );
}

export { importWeek, openBook, summary };
