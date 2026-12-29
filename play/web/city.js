// A six-hundred pixel stage. Only appearance uses the animation clock.
// All structures, clouds, windows and scenery have stable integer coordinates.
const $ = (id) => document.getElementById(id);
const W = 600,
  H = 260;
function canvas(id) {
  const c = $(id);
  if (!(c instanceof HTMLCanvasElement)) throw new Error("Missing canvas.");
  return c;
}
function input(id) {
  const c = $(id);
  if (!(c instanceof HTMLInputElement)) throw new Error("Missing field.");
  return c;
}
function dialog() {
  const c = $("panel");
  if (!(c instanceof HTMLDialogElement)) throw new Error("Missing dialog.");
  return c;
}
function swapBrush(next) {
  const was = g;
  g = next;
  return was;
}
const worldCanvas = canvas("world"),
  ctx = worldCanvas.getContext("2d", { alpha: false });
let g = ctx;
const ink = "#211c2d",
  dark = "#191b2a",
  warm = "#fff1c4",
  gold = "#ffc66d";
const px = Math.round;
function box(x, y, w, h, color) {
  g.fillStyle = color;
  g.fillRect(px(x), px(y), px(w), px(h));
}
function ln(x, y, X, Y, c, w = 1) {
  x = px(x);
  y = px(y);
  X = px(X);
  Y = px(Y);
  const n = Math.max(Math.abs(X - x), Math.abs(Y - y)) || 1;
  for (let j = 0; j <= n; j++) box(x + ((X - x) * j) / n, y + ((Y - y) * j) / n, w, w, c);
}
function shape(color, ...pts) {
  let top = H,
    bottom = 0,
    xs = [];
  for (let i = 1; i < pts.length; i += 2) {
    top = Math.min(pts[i], top);
    bottom = Math.max(pts[i], bottom);
  }
  for (let y = Math.ceil(top); y < bottom; y++) {
    xs.length = 0;
    for (let i = 0, j = pts.length - 2; i < pts.length; j = i, i += 2) {
      const a = pts[i + 1],
        b = pts[j + 1];
      if (a > y !== b > y) xs.push(pts[i] + ((pts[j] - pts[i]) * (y - a)) / (b - a));
    }
    xs.sort((a, b) => a - b);
    for (let i = 0; i + 1 < xs.length; i += 2) box(xs[i], y, px(xs[i + 1]) - px(xs[i]), 1, color);
  }
}
function oval(x, y, rx, ry, c) {
  for (let j = -ry; j <= ry; j++) {
    const a = Math.round(rx * Math.sqrt(Math.max(0, 1 - (j * j) / ((ry + 0.26) * (ry + 0.26)))));
    box(x - a, y + j, a * 2 + 1, 1, c);
  }
}
function wheel(x, y, r, c, w = 1) {
  for (let k = 0; k < 360; k += 2) {
    const a = (k * Math.PI) / 180;
    box(x + Math.cos(a) * r, y + Math.sin(a) * r, w, w, c);
  }
}
function frame(x, y, w, h, c, t = 1) {
  box(x, y, w, t, c);
  box(x, y + h - t, w, t, c);
  box(x, y, t, h, c);
  box(x + w - t, y, t, h, c);
}
function clip(x, y, w, h) {
  g.save();
  g.beginPath();
  g.rect(x, y, w, h);
  g.clip();
}
function flip(x, y, scale = 1, facing = 1) {
  g.save();
  g.translate(px(x), px(y));
  g.scale(scale * facing, scale);
}
function rand(seed) {
  return (n = 1) => {
    seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
    return Math.floor((n * seed) / 4294967296);
  };
}
function shade(x, y, w, h, stops) {
  const grad = g.createLinearGradient(0, y, 0, y + h);
  stops.forEach((c, i) => grad.addColorStop(i / (stops.length - 1), c));
  box(x, y, w, h, grad);
}
function palette(t) {
  if (t >= 1200 || t < 340)
    return [
      "#243158",
      "#41406c",
      "#8d5977",
      "#ffad73",
      "#5c5276",
      "#43425d",
      "#282d46",
      "#222239",
      "#ffd777",
    ];
  if (t >= 1020)
    return [
      "#49466f",
      "#ad657f",
      "#fa8461",
      "#ffd387",
      "#a1556d",
      "#7c4561",
      "#523550",
      "#333050",
      "#ffdc80",
    ];
  if (t < 465)
    return [
      "#896c94",
      "#f59878",
      "#ffbd79",
      "#ffe4a1",
      "#dc8776",
      "#c36d64",
      "#904e55",
      "#694455",
      "#fee19b",
    ];
  return [
    "#508bb5",
    "#85c8ce",
    "#b7dfd0",
    "#ffe7b8",
    "#85a6ac",
    "#739699",
    "#506c84",
    "#344761",
    "#ffdd89",
  ];
}
function sun(x, y, t) {
  if (t >= 1200 || t < 340) {
    oval(x, y, 14, 14, "#ffe4ad18");
    oval(x, y, 9, 9, "#ffebbc");
    oval(x - 4, y - 3, 8, 8, "#343861");
    return;
  }
  for (const [r, c] of [
    [57, "#ffc75825"],
    [43, "#ffd86b39"],
    [34, "#ffdb705c"],
    [27, "#fcf19c96"],
    [21, "#fff5be"],
    [18, "#fffad2"],
  ])
    oval(x, y, r, r, c);
}
// Both maps are inventions. These are hand-composed views of two different
// kinds of settlement, independent of the generated coordinates and seed.
function timber(x, y, w, h, style, night, snow = false) {
  const [wall, shadow, trim] = [
    ["#bc4331", "#7e3439", "#f9d6ac"],
    ["#ecb355", "#af6934", "#ffe7bd"],
    ["#397284", "#2d485b", "#bfded6"],
    ["#f5d6af", "#ba8a75", "#fff2d9"],
    ["#bf6744", "#883f35", "#ffe4ba"],
    ["#58867d", "#354e5a", "#e4d5b5"],
  ][style % 6];
  const e = y - h,
    roof = Math.max(3, px(w * 0.31)),
    edge = x + px(w * 0.33);
  const c = night ? "#ffd064" : "#374353";
  box(x, e, w, h, wall);
  box(x + w * 0.66, e, w * 0.34, h, shadow);
  for (let j = x + 1; j < x + w - 1; j += 3) box(j, e, 1, h, "#2b1d311b");
  shape(wall, x - 1, e + 1, edge, e - roof, x + w * 0.66, e + 1);
  shape("#34354a", edge, e - roof, x + w * 0.72, e - roof, x + w + 2, e + 1, x + w * 0.65, e + 1);
  box(x + w * 0.7, e - roof - 2, px(w * 0.115), roof * 0.6, "#584756");
  box(x, e, 1, h, trim);
  box(x + w * 0.66, e, 1, h, trim);
  const peak = snow ? "#ffe7d1" : trim;
  ln(x - 1, e, edge, e - roof, peak, snow ? 2 : 1);
  ln(edge, e - roof, x + w * 0.66, e, peak, snow ? 2 : 1);
  ln(edge, e - roof, x + w * 0.72, e - roof, snow ? peak : "#61434a", snow ? 2 : 1);
  ln(x + w * 0.72, e - roof, x + w + 1, e, snow ? peak : "#61434a", snow ? 2 : 1);
  box(edge - 1, e - 1, 2, 2, c);
  const ww = w > 25 ? 4 : 3;
  for (let j of [0.13, 0.43, 0.78]) {
    box(x + w * j - 1, e + 2, ww + 1, ww + 2, trim);
    box(x + w * j, e + 3, ww - 1, ww, c);
    if (ww === 4) box(x + w * j + 1, e + 2, 1, ww + 2, trim);
  }
  box(x, y, w, 1, "#2c2b3a");
  for (let j = x + 2; j < x + w; j += 5) box(j, y, 1, snow ? 4 : 2, "#373340");
  if (night) box(x, e, w, h, "#231e473b");
}
function racks(x, y, w, h) {
  for (let i = 0; i < w; i += 7) {
    ln(x + i, y, x + i + 4, y - h, "#4f3540");
    ln(x + i + 4, y - h, x + i + 9, y, "#624443");
    ln(x + i + 4, y - h, x + i + 4, y - h - 2, "#482e37");
    for (let j = 0; j < 3; j++) {
      const a = x + i + 2 + j * 2;
      box(a, y - h + 1, 1, 3 + (j % 2), "#d4a362");
      box(a - 1, y - h + 4 + (j % 2), 2, 1, "#b77348");
    }
  }
  box(x + 2, y - h, w, 1, "#4d333a");
  box(x + 2, y - h + 1, w, 1, "#b77f4d");
}
function boat(x, y, u, s = 1, dir = 1) {
  flip(x, y + Math.sin(u * 0.003), s, dir);
  box(-19, 1, 39, 1, "#eff2d8");
  box(-21, 3, 30, 1, "#fbd2979d");
  shape("#553549", -18, -6, 19, -7, 12, 1, -13, 1);
  shape("#d84a32", -17, -5, 17, -6, 13, -2, -15, -2);
  box(-17, -7, 36, 2, "#ffeac1");
  box(-11, -15, 13, 9, "#efdfc0");
  box(-12, -16, 15, 2, "#384251");
  box(-10, -13, 4, 3, "#345364");
  box(-4, -13, 4, 3, "#345364");
  box(-6, -19, 3, 4, "#77454a");
  box(6, -23, 1, 17, "#634142");
  box(3, -21, 8, 1, "#553749");
  ln(6, -20, -4, -15, "#60404c");
  ln(6, -21, 15, -7, "#5f4047");
  box(6, -24, 2, 2, "#ffd184");
  frame(-16, -9, 5, 4, "#76393c");
  box(-8, 3, 22, 1, "#7339477a");
  box(-2, 5, 17, 1, "#ed615952");
  box(-17, 6, 12, 1, "#f6c57483");
  g.restore();
}
function seaStacks(day, night) {
  // The coast stays low. Only distant stacks rise out of the water.
  for (let k = 0; k < 2; k++) {
    const c = k ? (night ? "#363552" : day ? "#507588" : "#8c5d6a") : day ? "#91b2ba" : "#cd8577";
    const a = !k ? 19 : 0,
      b = !k ? -2 : 2;
    shape(
      c,
      200 + a,
      92,
      219 + a,
      90,
      236 + a,
      84 + b,
      241 + a,
      80 + b,
      248 + a,
      78 + b,
      254 + a,
      79 + b,
      258 + a,
      89,
      263 + a,
      91,
      263 + a,
      93,
    );
    shape(
      c,
      265 + a,
      93,
      272 + a,
      88,
      280 + a,
      84 + b,
      285 + a,
      79 + b,
      288 + a,
      78 + b,
      292 + a,
      89,
      298 + a,
      92,
    );
    shape(c, 306 + a, 92, 318 + a, 89, 321 + a, 83 + b, 324 + a, 83 + b, 327 + a, 92);
    box(207 + a, 92, 82, 2, c);
    box(294 + a, 91, 29, 2, c);
  }
}
function reflections(r, sx, night) {
  for (let k = 0; k < 26; k++) {
    const x = r(593),
      y = 93 + r(11),
      w = r(22) + 4;
    box(x, y, w, 1, night ? "#21283b" : "#655567");
    box(x + 2, y - 1, w * 0.7, 1, night ? "#42344f" : "#886057");
    box(x - 4, y + 1, w + 6, 1, night ? "#bf769a" : "#ffe6a7");
  }
  for (let k = 0; k < 480; k++) {
    const x = r(W),
      y = 94 + r(72),
      w = 1 + r(12);
    box(
      x,
      y,
      w,
      1,
      !night && Math.abs(x - sx) < (y - 84) * 0.48 + r(10) ? "#ffe993" : r(2) ? "#21445b5b" : "#ffdebe73",
    );
  }
}
function fishingVillage(night) {
  // Small timber settlements around a working harbour and a church tower.
  shape("#3f4245", 0, 103, 169, 106, 190, 102, 208, 109, 227, 112, 253, 116, 251, 119, 0, 121);
  shape("#525244", 365, 116, 386, 113, 398, 106, 420, 103, 447, 102, 600, 103, 600, 122, 380, 119);
  shape("#857442", 0, 107, 189, 106, 249, 115, 0, 116);
  shape("#93824b", 368, 115, 416, 105, 600, 104, 600, 117);
  for (let [x, y, w, c] of [
    [29, 106, 12, 3],
    [149, 109, 16, 0],
    [165, 108, 14, 3],
    [214, 110, 12, 1],
    [221, 112, 15, 0],
    [358, 113, 12, 3],
    [376, 112, 14, 0],
    [401, 108, 17, 2],
    [419, 104, 15, 1],
    [434, 109, 19, 0],
    [518, 104, 15, 1],
  ])
    timber(x, y, w, px(w * 0.48), c, night);
  box(190, 94, 18, 13, "#f7d6a6");
  shape("#663940", 187, 95, 192, 89, 205, 89, 210, 95);
  box(190, 85, 7, 18, "#ffe5b9");
  shape("#414151", 189, 86, 193, 72, 198, 86);
  box(193, 69, 1, 9, "#503948");
  box(191, 73, 5, 1, "#503948");
  box(193, 88, 2, 3, "#414252");
  for (let x = 198; x <= 206; x += 4) box(x, 97, 2, 5, "#3d4655");
  racks(390, 118, 31, 10);
  for (let x of [15, 112, 353, 492, 538]) racks(x, 111, 19, 7);
  box(160, 116, 90, 2, "#543440");
  box(375, 119, 97, 2, "#53353d");
  for (let i = 0; i < 14; i++) {
    const x = i * 7;
    box(156 + x, 118, 2, 4, "#523e46");
    box(375 + x, 120, 2, 6, "#513f4d");
    box(152 + x, 123 + (i % 4), 5, 1, "#f8c68c8a");
    box(376 + x, 127 + (i % 3), 5, 1, "#ffba7880");
  }
}
function sea(t, sx) {
  const r = rand(52),
    night = t >= 1200 || t < 340,
    day = t >= 465 && t < 1020;
  const p = night
    ? ["#866083", "#505783", "#293855"]
    : day
      ? ["#94c7c6", "#5496ae", "#286374"]
      : ["#e79576", "#748a9a", "#365b78"];
  shade(0, 91, W, 84, p);
  box(0, 90, W, 1, night ? "#bb85a2" : "#ffdb92");
  seaStacks(day, night);
  reflections(r, sx, night);
  fishingVillage(night);
  // Close shore framing the water.
  shape("#3e3746", 0, 119, 153, 124, 194, 139, 242, 141, 284, 157, 300, 172, 0, 190);
  shape("#583d46", 346, 161, 387, 141, 464, 132, 533, 110, 600, 108, 600, 200);
  timber(172, 145, 28, 15, 0, night);
  timber(205, 144, 24, 13, 3, night);
  timber(396, 146, 32, 18, 0, night);
  racks(430, 146, 36, 17);
  for (let x = 0; x < 145; x += 29) timber(x, 143, 24, 14, r(6), night);
  for (let x = 490; x < 605; x += 30) timber(x, 134, 28, 19, r(6), night);
  if (night) box(0, 90, W, 72, "#15123849");
}
function trestle(x, y, h, scale = 1) {
  const c = "#422f40",
    a = "#764844";
  flip(x, y, scale);
  for (let k of [-1, 1]) {
    ln(k * 5, 0, k * 10, h, c, 2);
    ln(k * 4, 0, k * 9, h, a);
    ln(k * 6, 7, -k * 8, h - 3, c);
    ln(k * 7, h * 0.5, -k * 6, 8, c);
  }
  box(-15, 0, 31, 3, c);
  box(-12, -2, 25, 2, a);
  box(-11, 5, 23, 2, c);
  for (let j of [-12, 12]) {
    box(j, -6, 2, 8, c);
    box(j - 2, -6, 6, 2, c);
  }
  g.restore();
}
function plateaus(r, { snow, bright, lilac, cliff, coal }) {
  shape(
    bright,
    0,
    135,
    0,
    31,
    193,
    64,
    252,
    78,
    278,
    61,
    303,
    59,
    320,
    77,
    340,
    72,
    372,
    83,
    412,
    53,
    600,
    34,
    600,
    135,
  );
  shape(lilac, 248, 100, 277, 61, 301, 59, 281, 67, 275, 80, 269, 79, 266, 88);
  shape(snow, 265, 73, 277, 60, 303, 58, 320, 77, 307, 73, 299, 65, 289, 69, 287, 64, 279, 67);
  shape(
    cliff,
    0,
    125,
    0,
    26,
    148,
    27,
    185,
    36,
    208,
    42,
    231,
    43,
    243,
    58,
    250,
    60,
    255,
    72,
    279,
    98,
    314,
    116,
    335,
    135,
  );
  shape(lilac, 0, 125, 120, 20, 208, 42, 186, 61, 192, 72, 213, 81, 234, 88, 270, 112);
  shape(bright, 132, 18, 213, 40, 230, 41, 242, 55, 218, 48, 204, 49, 197, 42, 155, 43);
  for (let i = 0; i < 15; i++) {
    const x = 129 + i * 8,
      y = 43 + px(Math.max(0, x - 230) * 1.24) + r(11);
    shape(i % 3 ? bright : snow, x, y, x + 5, y - 2, x + 17, y + 23, x + 31, y + 35, x + 11, y + 22);
    box(x, y, 8, 1, lilac);
  }
  shape(
    coal,
    352,
    116,
    375,
    87,
    397,
    74,
    411,
    52,
    430,
    37,
    458,
    33,
    493,
    31,
    517,
    35,
    542,
    54,
    565,
    56,
    600,
    38,
    600,
    150,
    306,
    150,
  );
  shape(lilac, 389, 85, 418, 46, 428, 48, 421, 64, 409, 83, 412, 87, 410, 93, 392, 107, 340, 127);
  shape(snow, 396, 77, 411, 50, 430, 36, 488, 30, 519, 35, 536, 49, 498, 39, 459, 38, 435, 43, 417, 53);
  for (let j = 0; j < 16; j++) {
    const x = 434 + j * 11,
      y = 38 + r(22),
      a = 22 + r(42);
    shape(
      j % 4 ? lilac : bright,
      x,
      y,
      x + 5,
      y - 2,
      x - 3,
      y + 16,
      x + 3,
      y + 23,
      x - a + 10,
      y + 58,
      x - 6,
      y + 28,
      x - 9,
      y + 23,
    );
    box(x, y + 6, r(16) + 8, 1, cliff);
  }
}
function valleyFloor(r, { snow, bright, lilac, cliff, coal }) {
  shape(
    bright,
    0,
    87,
    90,
    74,
    189,
    90,
    251,
    113,
    317,
    119,
    369,
    108,
    466,
    95,
    525,
    71,
    600,
    82,
    600,
    186,
    0,
    186,
  );
  shape(
    snow,
    0,
    89,
    168,
    90,
    210,
    104,
    247,
    108,
    301,
    129,
    348,
    121,
    377,
    115,
    461,
    96,
    600,
    95,
    600,
    166,
    0,
    166,
  );
  for (let j = 0; j < 190; j++) {
    const x = r(W),
      y = r(47) + 116;
    box(x, y, 4 + r(21), 1, j % 2 ? lilac : bright);
  }
}
function miningTown(r, night, coal, bright) {
  for (let j = 0; j < 23; j++) {
    const x = j * 28 - 16,
      y = px(111 + Math.sin(j * 2) * 4 + Math.max(0, 26 - Math.abs(x - 310) / 4));
    timber(x, y, 17, 11, [0, 1, 3, 2, 5, 4][j % 6], night, true);
    if (j % 2) timber(x - 13, y + 13, 22, 13, j, night, true);
  }
  for (let k = 0; k < 2; k++) {
    for (let x = 0; x < 600; x++) {
      const y = px(65 + x * 0.055 + 8 * Math.sin(((x - 188) * Math.PI) / 192) + k * 3);
      box(x, y, 1, 1, k ? "#54405191" : "#493748");
    }
  }
  trestle(189, 78, 42, 0.89);
  trestle(381, 87, 36, 0.87);
  for (let [x, y] of [
    [241, 86],
    [338, 92],
    [427, 97],
  ]) {
    box(x, y, 1, 7, coal);
    box(x - 3, y + 5, 8, 5, coal);
    box(x - 2, y + 5, 6, 1, bright);
  }
  for (let i = 0; i < 25; i++) {
    const x = i * 26 - 3;
    if (x > 243 && x < 352) continue;
    timber(x, 144 + r(7), 25, 16, 2 + i * 5, night, true);
  }
}
function valley(t) {
  const r = rand(365),
    night = t >= 1200 || t < 340,
    day = t >= 465 && t < 1020;
  const snow = night ? "#a69acc" : day ? "#fff4e0" : "#ffe6c8";
  const bright = night ? "#786fa1" : day ? "#c4e3ec" : "#edb3ab";
  const lilac = night ? "#504a77" : day ? "#8db2c9" : "#b78091";
  const cliff = night ? "#333153" : day ? "#64758a" : "#785670";
  const coal = night ? "#2c2d4a" : day ? "#46536a" : "#5e425c";
  plateaus(r, { snow, bright, lilac, cliff, coal });
  valleyFloor(r, { snow, bright, lilac, cliff, coal });
  miningTown(r, night, coal, bright);
}
function clouds(r, night, noon) {
  for (let i = 0; i < 42; i++) {
    let x = r(655) - 50,
      y = r(72) + 15,
      w = r(39) + 6;
    const c = night ? "#ffbf9d12" : noon ? "#fff7d74d" : "#ffd78b80";
    box(x, y, w, 1 + r(2), c);
    box(x + 5, y - 2, w >> 1, 2, c);
    box(x + 10, y - 3, w >> 2, 1, c);
    box(x - 5, y + 2, w + 7, 1, c);
    box(x + w + 8, y + 2, 8, 1, c);
  }
}
function skyline(time, town) {
  const p = palette(time),
    night = time >= 1200 || time < 340,
    noon = time >= 465 && time < 1020;
  const r = rand(77 + town);
  shade(0, 0, W, 97, p.slice(0, 4));
  if (night) {
    for (let i = 0; i < 86; i++) box(r(W), r(67), 1, 1, r(3) ? "#ffe4bd" : "#efac8b86");
    if (town)
      for (let x = 0; x < W; x++) {
        const y = 15 + Math.sin(x * 0.048) * 8 + Math.sin(x * 0.013) * 13;
        box(x, y, 1, 27 + r(17), "#50ffcb17");
        box(x, y + 25, 1, 5, "#6cffcb20");
      }
  }
  clouds(r, night, noon);
  const sy = night
    ? 53
    : noon
      ? Math.min(52, 12 + Math.abs(time - 740) / 10)
      : Math.min(93, 68 + (time >= 1020 ? time - 1050 : 400 - time) * 0.19);
  const sx = time > 950 ? 247 : 342;
  sun(sx, px(sy), time);
  if (!night) {
    for (let k = 0; k < 13; k++) box(sx - 42 + r(78), sy + 6 + r(20), 6 + r(18), 1, "#ffc0749c");
  }
  if (town) valley(time);
  else sea(time, sx);
}
function freshAir(time, u, town) {
  if (town) {
    for (let i = 0; i < 65; i++) {
      const x = (i * 73 + u / 184) % 600,
        y = (i * 47 + u / 83) % 146;
      box(x + Math.cos(i + u * 0.001) * 3, y, 1, 1, "#fff9e4a1");
    }
    return;
  }
  const tx = ((u / 291 + 271) % 720) - 25;
  boat(tx, 119, u, 0.77);
  boat(371, 132, u + 1408, 0.63, -1);
  for (let i = 0; i < 6; i++) {
    let x = (px(259 + u / 47 + 18 * i) % 780) - 40,
      y = 55 + Math.sin(u / 1300 + i * 0.64) * 7 + [0, -8, 3, 5, -4, -7][i];
    let wing = Math.sin(u / 147 + i * 1.3) > 0.1 ? -2 : 1;
    ln(x - 4, y + wing, x, y, "#543a52");
    ln(x + 4, y + wing, x, y, "#543a52");
    box(x - 1, y + 1, 2, 1, "#543a52");
    ln(x - 3, y + wing, x, y, "#ffefcf");
    ln(x + 3, y + wing, x, y, "#ffefd5");
  }
  for (let i = 0; i < 14; i++)
    box(320 + ((i * 11 + px(u / 330)) % 44), 99 + ((i * 7) % 37), 2 + (i % 5), 1, "#fff3cead");
}
function cacheLayer(paint) {
  const layer = document.createElement("canvas");
  layer.width = W;
  layer.height = H;
  const last = g;
  g = layer.getContext("2d");
  g.imageSmoothingEnabled = false;
  paint();
  g = last;
  return layer;
}
let painted = new Map();
function cached(key, paint) {
  if (!painted.has(key)) {
    if (painted.size >= 12) painted.delete(painted.keys().next().value);
    painted.set(key, cacheLayer(paint));
  }
  g.drawImage(painted.get(key), 0, 0);
}
function steam(x, y, u, shade = "#fff9e9a1") {
  for (let i = 0; i < 3; i++) {
    const j = (u / 138 + i * 6) % 18;
    box(x + Math.sin(i + u * 0.0027) * 2, y - j, 1, 3, shade);
    box(x + Math.sin(i + u * 0.0027) * 2 + 1, y - j - 2, 1, 2, shade);
  }
}
/** @param {CanvasTextAlign} [align] */
function pixelText(s, x, y, size, color, align = "left") {
  g.font = size + "px Jersey, monospace";
  g.textAlign = align;
  g.textBaseline = "alphabetic";
  g.fillStyle = color;
  g.fillText(s, x, y);
}

export {
  $,
  H,
  W,
  box,
  cacheLayer,
  cached,
  canvas,
  clip,
  dialog,
  flip,
  frame,
  freshAir,
  g,
  gold,
  ink,
  input,
  ln,
  oval,
  painted,
  pixelText,
  px,
  racks,
  rand,
  shade,
  shape,
  skyline,
  steam,
  swapBrush,
  timber,
  trestle,
  warm,
  wheel,
  worldCanvas,
};
