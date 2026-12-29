import {
  H,
  W,
  box,
  cached,
  clip,
  frame,
  freshAir,
  g,
  ink,
  ln,
  oval,
  pixelText,
  px,
  racks,
  rand,
  shade,
  shape,
  skyline,
  timber,
  trestle,
  warm,
} from "./city.js";
import { lamp } from "./rooms.js";
import { bicycle, person, thought } from "./people.js";
import { who } from "./rules.js";
// On the way to work and at the hiring door. Queue capacity and workers
// inside come from the receipt, including the jobs in other people's homes.
function bollard(x, y) {
  box(x - 3, y - 11, 7, 12, "#382836");
  box(x - 6, y - 13, 13, 4, "#211d31");
  box(x - 5, y - 13, 10, 1, "#93534d");
  box(x - 4, y - 8, 9, 3, "#ca733f");
  box(x - 7, y - 2, 15, 3, "#2a2030");
}
function crates(x, y, n = 1) {
  for (let i = 0; i < n; i++) {
    let yy = y - 18 - i * 17;
    box(x, yy, 28, 18, "#392836");
    box(x + 1, yy + 1, 26, 15, "#985035");
    for (let j = 0; j < 5; j++) box(x + j * 5 + 2, yy + 1, 4, 15, "#be713a");
    box(x + 2, yy + 2, 24, 2, "#e2934c");
    box(x + 2, yy + 12, 24, 2, "#df8a47");
    ln(x + 2, yy + 13, x + 21, yy + 2, "#eb9d51", 2);
    box(x + 16, yy + 6, 8, 5, "#ebca8a");
    box(x + 18, yy + 7, 5, 1, "#6d4334");
  }
}
function quay(town, night) {
  const r = rand(870);
  box(0, 160, W, 100, town ? "#766579" : "#4c3340");
  if (!town) {
    for (let i = 0; i < 8; i++) {
      const y = 159 + i * 14;
      box(0, y, 600, 12, ["#91513f", "#854437", "#794237", "#9c513c"][r(4)]);
      box(0, y, 600, 1, "#c98158");
      box(0, y + 1, 600, 1, "#be6c48");
      for (let k = 0; k < 110; k++)
        box(r(600), y + r(10) + 2, r(13) + 1, 1, k % 2 ? "#592e3873" : "#cb7a4a7d");
      for (let j = 0; j < 7; j++) {
        const x = j * 110 - (i % 3) * 41;
        box(x, y, 1, 13, "#573541");
        box(x + 5, y + 5, 2, 2, "#392b38");
        box(x - 5, y + 5, 2, 2, "#392b38");
      }
    }
    box(0, 154, 600, 6, "#342839");
    box(0, 154, 600, 2, "#ab6848");
    for (let i = 0; i < 7; i++) {
      const x = 70 + i * 81;
      bollard(x, 160);
      for (let j = 0; j < 81; j++) box(x + j, 151 + Math.sin(j / 25.8) * 6, 1, 2, "#5d3738");
    }
  } else {
    shade(0, 151, 600, 111, ["#f8e4d4", "#beaebb", "#847790"]);
    for (let i = 0; i < 380; i++) box(r(600), r(90) + 152, r(23) + 1, 1, i % 2 ? "#fff5ed6a" : "#614e7367");
    for (let j of [157, 165, 205, 213, 231]) {
      box(0, j, 600, 1, "#8c7488");
      box(0, j + 1, 600, 1, "#dfccd5");
    }
    for (let i = 0; i < 9; i++) {
      let x = i * 77;
      box(x, 144, 3, 17, "#643842");
      box(x, 141, 3, 7, "#dd6538");
      box(x, 145, 3, 2, warm);
      box(x, 150, 77, 2, "#5e4051");
      oval(x, 159, 22, 4, "#f5e7df");
    }
  }
  if (night) box(0, 145, W, 115, "#16133566");
  shade(0, 200, W, 60, ["#23203a00", "#17112845", "#17142a9e"]);
}
function post(x, y, town) {
  box(x - 2, y - 98, 4, 101, "#3c2f40");
  box(x - 1, y - 96, 1, 96, "#9b624c");
  box(x - 5, y - 9, 10, 9, "#36253a");
  ln(x, y - 72, x + 18, y - 94, "#352838", 2);
  box(x - 2, y - 94, 32, 3, "#5f4145");
  box(x + 24, y - 95, 2, 8, ink);
  lamp(x + 25, y - 82, true, 0.49);
  if (town) box(x - 2, y - 96, 32, 2, "#ffead2");
}
function landscape(t, town, u) {
  cached("coast" + town + "/" + Math.floor(t / 15), () => skyline(t, town));
  clip(0, 0, W, 156);
  freshAir(t, u, town);
  g.restore();
}
function passCompanion(other, a, back, u) {
  if (other.phase === a.phase) {
    const bike = other.cycling;
    const fraction = Math.max(0, 1 - (other.left * 15) / Math.max(1, back ? other.travel : other.trip[7]));
    const nx = px(back ? 367 - fraction * 212 : 232 + fraction * 212);
    oval(nx, 183, bike ? 33 : 21, 3, "#3e233873");
    if (bike) bicycle(nx, 183, u, true, "#db7349", 1.15, back ? -1 : 1);
    person(other.id, nx, 183 - (bike ? 8 : 0), back ? -1 : 1, bike ? "bike" : "walk", u + 149, 1.27);
  }
}
function street(st, h, t, u, k) {
  const a = h.pair[k],
    town = st.town,
    back = a.phase === 3;
  const ride = a.cycling;
  const span = Math.max(1, (back ? a.travel : a.trip[7]) / 15);
  const ratio = Math.max(0, Math.min(1, 1 - a.left / span));
  const x = px(back ? 407 - 212 * ratio : 193 + 212 * ratio);
  const night = t >= 1155;
  landscape(t, town, u);
  cached("road" + town + night, () => {
    quay(town, night);
    if (town) {
      trestle(90, 64, 100, 1);
      trestle(520, 94, 64);
      timber(12, 161, 52, 45, 1, night, true);
      timber(466, 157, 55, 41, 0, night, true);
    } else {
      racks(43, 158, 64, 36);
      racks(488, 155, 60, 34);
      crates(90, 164);
      crates(501, 166);
      crates(23, 181, 3);
      crates(52, 181, 1);
      crates(524, 184, 2);
    }
    post(122, 170, town);
    post(461, 170, town);
    for (let i = 0; i < 2; i++) {
      ln(0, 12 + i * 3, 122, 76 + i * 2, "#352e3b");
      ln(600, 32 + i * 3, 461, 76 + i * 2, "#352e3b");
    }
  });
  const other = h.pair[1 - k];
  passCompanion(other, a, back, u);
  const d = back ? -1 : 1;
  oval(x, 217, ride ? 54 : 25, 6, "#2518346b");
  if (ride) bicycle(x, 217, u, true, "#efa438", 1.87, d);
  person(a.id, x, 217 - (ride ? 14 : 0), d, ride ? "bike" : "walk", u, 2.06);
  // The progress marker is always at the last simulated quarter.
  box(209, 233, 182, 5, "#362435");
  box(212, 235, 176, 1, "#fff0c3");
  for (let j = 0; j <= span; j++) oval(212 + (176 * j) / span, 235, 2, 2, "#ffdb92");
  oval(212 + 176 * (back ? 1 - ratio : ratio), 235, 6, 6, ink);
  oval(212 + 176 * (back ? 1 - ratio : ratio), 235, 4, 4, "#ffbf51");
  pixelText(String(a.left * 15) + " min", 300, 254, 15, "#ffdf94", "center");
}
function depot(town, night) {
  const r = rand(296);
  quay(town, night);
  if (!town) {
    racks(14, 157, 86, 38);
    racks(464, 155, 81, 39);
    crates(55, 170);
    crates(520, 170);
  } else {
    timber(20, 153, 69, 46, 0, night, true);
    timber(498, 151, 88, 53, 1, night, true);
  }
  post(91, 177, town);
  // White-trimmed timber shed, with the two places sharing the same work rules.
  box(169, 84, 263, 92, "#362334");
  const wall = town ? "#386372" : "#a43833",
    line = town ? "#527987" : "#bf4737";
  box(174, 85, 254, 86, wall);
  for (let j = 174; j < 427; j += 6) {
    box(j, 83, 4, 85, line);
    box(j + 4, 84, 1, 85, "#351e3555");
  }
  shape("#352738", 154, 88, 197, 45, 405, 45, 447, 88);
  shape("#34304a", 159, 82, 196, 49, 404, 49, 440, 82);
  for (let j = 0; j < 11; j++) {
    box(195 - 3 * j, 49 + 3 * j, 210 + 6 * j, 1, j % 2 ? "#653c46" : "#4e3c4d");
  }
  box(154, 85, 293, 5, "#341d2d");
  box(154, 84, 293, 3, "#edbd83");
  box(170, 90, 261, 4, "#391c2e79");
  box(168, 89, 5, 80, "#ffe0a9");
  box(427, 89, 5, 80, "#ffe0a9");
  if (town) {
    box(194, 43, 215, 5, "#ffecde");
    box(155, 80, 291, 4, "#ffecde");
    ln(155, 79, 193, 43, "#f9e5cd", 4);
    ln(408, 44, 445, 79, "#f9e5cd", 4);
    for (let i = 0; i < 33; i++) box(r(285) + 158, 84, 1, r(8) + 3, "#fff8df");
  }
  for (let x of [182, 375]) {
    box(x, 101, 42, 40, ink);
    box(x + 1, 103, 40, 36, "#fcdfaa");
    for (let j = 0; j < 3; j++)
      for (let k = 0; k < 2; k++) {
        const left = x + 3 + j * 12,
          top = 105 + k * 16;
        shade(left, top, 11, 14, ["#9f5341", "#f8974b", "#ffe891"]);
        box(left + 7, top + 5, 2, 9, "#f0bc66");
        box(left + 1, top + 12, 4, 2, "#9e5438");
      }
    box(x - 2, 139, 46, 4, "#863637");
    box(x - 2, 138, 46, 2, "#ffc485");
  }
  box(236, 91, 128, 84, "#422630");
  box(239, 92, 122, 83, "#ffcf8d");
  box(243, 95, 114, 80, "#2d202b");
  shade(246, 98, 108, 73, ["#3a2537", "#824236", "#db7642"]);
  for (let x of [253, 290, 325]) {
    box(x, 102, 17, 49, "#4b3035");
    box(x + 3, 103, 3, 48, "#a2533b");
    box(x + 7, 106, 5, 5, "#ffce65");
    box(x + 8, 107, 3, 3, "#fff5ac");
  }
  lamp(268, 101, true, 0.63);
  lamp(332, 101, true, 0.63);
  crates(146, 191, 3);
  crates(176, 187);
  crates(409, 186, 2);
  crates(445, 193, 3);
  crates(469, 194);
  crates(128, 200);
  box(229, 160, 142, 16, "#402532");
  box(229, 160, 142, 4, "#bd7545");
  box(225, 176, 149, 3, "#301d2e");
  box(226, 175, 147, 2, "#efab66");
  box(252, 54, 96, 34, "#271f2b");
  box(254, 56, 92, 30, "#ffcc87");
  box(256, 58, 88, 26, "#264353");
  frame(257, 59, 86, 24, "#708374");
  if (night) box(0, 0, W, H, "#19122b50");
}
function onShift(job, t, p, u) {
  const workers = job.queue.filter(([id, q]) => q[3] === 2);
  workers.forEach(([id, q], i) => {
    if (t - p.trip[2] <= 15 && q[2] === p.trip[2]) return;
    person(id, 255 + i * 18, 154, i % 2 ? 1 : -1, "work", u + i * 489, 0.96);
  });
  for (let j = 0; j < job.capacity; j++) {
    const x = 250 + j * (100 / (job.capacity - 1));
    box(x - 6, 163, 12, 9, "#261e31");
    box(x - 4, 164, 8, 6, j < workers.length ? "#f6ae4c" : "#4e6765");
    if (j < workers.length) box(x - 3, 165, 6, 2, "#ffe591");
  }
  return workers;
}
function arriving(job, t, p, u, controlled) {
  const front = job.queue.filter(([id, q]) => q[2] && q[2] === p.trip[2]);
  const hired = p.trip[3] === 2 || p.trip[3] === 4;
  const hero = 300;
  const label = (id, x, y) => {
    const title = who(id),
      half = px(title.length * 3.1 + 5);
    box(x - half, y - 11, 2 * half, 14, "#191629ef");
    pixelText(title, x, y, 14, id === controlled.id ? "#ffcd74" : "#fff1cc", "center");
  };
  if (p.trip[3] !== 2 || t - p.trip[2] <= 15) {
    oval(hero, 220, 27, 4, "#26193370");
    person(p.id, hero, 219, hired ? 1 : -1, "stand", u, 1.85);
    label(p.id, hero, 220);
    thought(hero + 15, 132, hired ? "chat" : "late", u);
  }
  const line = front.filter(([id]) => id !== p.id);
  const sorted = line.sort((a, b) => ((a[0] + 500 - a[1][5]) % 500) - ((b[0] + 500 - b[1][5]) % 500));
  if (t - p.trip[2] <= 15)
    sorted.slice(0, 4).forEach(([id, q], i) => {
      const x = hero + (i % 2 === 0 ? 1 : -1) * (50 + Math.floor(i / 2) * 37);
      oval(x, 210, 19, 4, "#2d202eac");
      person(id, x, 210, q[3] === 3 ? -1 : 1, "stand", u + 299 * i, 1.45);
      label(id, x, 211);
    });
}
function gate(st, h, t, u, k) {
  const town = st.town,
    job = st.jobs[k],
    controlled = h.pair[k];
  // When our worker got in early, show the person turned away now. The
  // earlier arrival stays inside the shed, in their actual place on the crew.
  const loss = job.queue.find(([, q, b]) => q[2] === t && q[3] === 3 && (b[3] === 2 || b[3] === 4));
  const p = loss && controlled.trip[2] !== t ? { id: loss[0], trip: loss[1] } : controlled;
  landscape(t, town, u);
  cached("yard" + town + ":" + (t >= 1155), () => depot(town, t >= 1155));
  pixelText(
    (town ? "DEPOT " : "QUAY ") + String(job.id).padStart(2, "0"),
    300,
    79,
    25,
    "#ffe19a",
    "center",
  );
  const workers = onShift(job, t, p, u);
  arriving(job, t, p, u, controlled);
  box(231, 228, 138, 22, "#201b2de8");
  frame(231, 228, 138, 22, "#c18352");
  pixelText(workers.length + " / " + job.capacity + " on shift", 300, 244, 18, warm, "center");
}

export { gate, street };
