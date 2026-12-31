import { box, flip, g, gold, ink, ln, oval, shape, swapBrush, warm, wheel } from "./city.js";
// Small, layered, hand-drawn characters. Faces, coats and paint stay with
// a resident between the apartment, the street, the gate and the daybook.
const coats = [
  ["#9c3944", "#d74f3d", "#f78942", "#ffb858"],
  ["#214059", "#225d6a", "#398884", "#80c3a0"],
  ["#28365a", "#3c5f8b", "#538aba", "#aed7cb"],
  ["#744339", "#b66534", "#dc9c37", "#ffda72"],
  ["#523451", "#81415c", "#ac5871", "#eb9f86"],
  ["#2d3440", "#435552", "#778054", "#cfc883"],
];
const skins = [
  ["#ab5240", "#f4975c", "#ffc37b", "#ffe39b"],
  ["#8d4439", "#c16c50", "#f49865", "#ffc483"],
  ["#633736", "#984c39", "#ca7351", "#eb9a65"],
  ["#874949", "#c87c5c", "#efa376", "#ffd698"],
];
const styles = [
  ["#271d31", "#503044", "#8a4341", "#c45a3c"],
  ["#241e2c", "#392939", "#5e3838", "#9d5543"],
  ["#492834", "#854237", "#b9643b", "#e9a24e"],
  ["#35283b", "#534056", "#82616a", "#c89683"],
];
function look(id) {
  const hero = id === 260,
    partner = id === 261;
  const f = hero ? 0 : partner ? 1 : (id * 13 + (id >> 1)) % 6;
  return {
    coat: coats[f],
    skin: skins[hero ? 0 : partner ? 2 : (id + (id >> 3)) % 4],
    hair: styles[hero ? 0 : partner ? 1 : (id + (id >> 4)) % 4],
    hat: partner || (!hero && id % 5 === 2),
    bun: hero || (!partner && id % 3 === 0),
    beard: partner || (!hero && id % 7 === 0),
    scarf: hero || id % 4 === 1,
  };
}
function head(p, blink, smile) {
  const [sd, mid, light, glow] = p.skin,
    [hair, base, shine, rim] = p.hair;
  // Hair behind the ear.
  if (p.bun) {
    box(-8, -16, 6, 6, hair);
    box(-9, -15, 8, 4, hair);
    box(-7, -17, 4, 1, shine);
    box(-8, -14, 2, 3, base);
    box(-7, -15, 3, 1, shine);
    box(-5, -13, 3, 2, "#d65537");
    box(-4, -13, 2, 1, "#fb9452");
    box(-7, -9, 4, 8, hair);
    box(-8, -7, 2, 5, hair);
    box(-6, -3, 5, 2, base);
  }
  box(-4, -13, 8, 12, hair);
  box(-6, -11, 12, 9, hair);
  box(-7, -10, 13, 6, hair);
  box(-4, -10, 10, 8, mid);
  box(0, -9, 6, 7, light);
  box(2, -8, 4, 6, light);
  box(5, -8, 1, 4, glow);
  box(6, -5, 1, 2, sd);
  box(6, -5, 1, 1, glow);
  box(-1, -3, 6, 2, mid);
  box(1, -3, 4, 2, light);
  box(0, -1, 4, 1, sd);
  box(-1, -1, 2, 2, mid);
  if (p.beard) {
    box(-1, -4, 1, 2, base);
    box(0, -3, 2, 2, base);
    box(1, -2, 5, 2, hair);
    box(2, 0, 3, 1, base);
    box(4, -3, 2, 1, hair);
    box(4, -2, 1, 1, mid);
  }
  box(-6, -10, 4, 5, base);
  box(-5, -12, 6, 3, base);
  box(-4, -13, 8, 2, base);
  box(-3, -14, 5, 1, hair);
  box(-3, -13, 6, 1, shine);
  box(1, -12, 4, 2, base);
  box(2, -12, 3, 1, rim);
  box(4, -11, 1, 1, shine);
  box(-5, -10, 5, 3, hair);
  box(-3, -8, 2, 4, hair);
  box(-1, -10, 4, 2, hair);
  box(0, -9, 1, 2, hair);
  box(3, -10, 3, 1, hair);
  box(5, -10, 1, 1, rim);
  box(-6, -7, 2, 3, hair);
  if (p.hat) {
    box(-7, -12, 13, 3, "#2b3241");
    box(-5, -14, 9, 2, "#273344");
    box(-3, -15, 5, 1, "#2e4852");
    box(-7, -11, 14, 2, "#1d313e");
    box(-6, -11, 12, 1, "#5c8283");
    box(-3, -14, 6, 1, "#46646b");
    for (let x = -4; x < 5; x += 3) box(x, -13, 1, 2, "#506d72");
    box(3, -11, 3, 2, "#efaa4e");
    box(4, -11, 2, 1, "#ffcf6d");
  }
  box(-3, -6, 2, 3, mid);
  box(-3, -6, 2, 1, light);
  box(-2, -5, 1, 1, sd);
  if (p.bun) box(-2, -3, 1, 2, "#ffcc68");
  box(3, -8, 2, 1, base);
  box(3, -6, blink ? 2 : 1, blink ? 1 : 2, hair);
  if (!blink) box(4, -6, 1, 1, glow);
  if (!p.beard) {
    box(0, -4, 2, 1, "#e78059");
    box(4, -3, smile ? 2 : 1, 1, sd);
    if (smile) box(3, -4, 1, 1, sd);
  }
}
function boots(x, y, step) {
  box(x, y + step, 4, 4, "#36263a");
  box(x + 1, y + step + 1, 5, 3, "#422d3a");
  box(x + 1, y + step + 1, 4, 1, "#995043");
  box(x - 1, y + step + 3, 8, 1, ink);
  box(x + 4, y + step + 2, 2, 1, "#b16e47");
}
function legs(seated, riding, walk, t, swing) {
  if (!seated) {
    for (let n of [1, -1]) {
      const step = walk && (n === 1 ? t === 3 : t === 1) ? -2 : 0,
        f = n * swing * 2;
      const x = n === 1 ? -4 : 0;
      ln(x, -11, x + f, -5 + step, "#212336", 4);
      ln(x + 1, -9, x + 1 + f, -4 + step, n === 1 ? "#3e4250" : "#2e3241", 2);
      boots(x + f, -4, step);
    }
    box(-5, -14, 10, 5, "#28283a");
  } else {
    for (let n of [1, -1]) {
      const dx = riding ? [3, 0, -3, 0][t] * n : n;
      box(-5, -12, 12 + dx, 4, "#272839");
      box(4 + dx, -11, 4, 9, "#222233");
      box(4 + dx, -10, 3, 5, "#484551");
      box(1, -11, 4 + dx, 1, "#555764");
      boots(4 + dx, -4, riding ? (t % 2 ? n * 2 : 0) : 0);
    }
  }
}
function jacket(p, bag, busy) {
  const [d, m, b, h] = p.coat;
  box(-5, -22, 9, 11, d);
  box(-6, -20, 11, 8, d);
  box(-3, -22, 7, 10, m);
  box(2, -21, 3, 9, b);
  box(4, -20, 1, 6, h);
  box(-5, -14, 10, 2, d);
  box(2, -14, 2, 1, h);
  if (bag) {
    box(-9, -21, 5, 10, ink);
    box(-10, -19, 5, 7, "#54343d");
    box(-9, -20, 4, 4, "#9b5341");
    box(-7, -18, 1, 2, gold);
    box(-6, -22, 6, 2, "#6d3e34");
    box(-2, -20, 1, 6, "#794031");
  }
  if (busy || p.scarf) {
    box(0, -18, 4, 5, "#513847");
    box(1, -18, 3, 4, "#624447");
    box(1, -20, 1, 4, "#ffc369");
    box(2, -16, 2, 1, "#f0a867");
  } else {
    box(1, -19, 1, 5, d);
    box(2, -18, 1, 1, gold);
    box(2, -15, 1, 1, gold);
    box(-3, -20, 4, 3, b);
    box(-2, -19, 2, 2, m);
  }
}
function sleeve(p, { riding, seated, busy, chat, phase, swing, bob }) {
  const [d, m, b] = p.coat;
  const reaching = riding || seated || busy;
  const handx = reaching ? 8 + (chat && phase % 3 === 0 ? 1 : 0) : -1 - swing * 2;
  const handy = riding
    ? -19
    : chat && phase % 3 === 0
      ? -20
      : busy
        ? -16 - bob * 2
        : seated
          ? -15
          : -11 + Math.abs(swing);
  ln(-5, -20, -6, -15, d, 5);
  ln(-5, -20, -6, -16, m, 4);
  box(-4, -20, 3, 1, b);
  ln(-6, -16, handx - 3, handy - 1, d, 4);
  ln(-5, -16, handx - 2, handy - 1, m, 3);
  ln(-4, -16, handx - 2, handy - 1, b);
  box(handx - 2, handy - 1, 2, 3, b);
  box(handx, handy - 1, 3, 3, p.skin[1]);
  box(handx, handy - 1, 2, 1, p.skin[3]);
}
function collar(p) {
  const [d, , b, h] = p.coat;
  box(-3, -25, 6, 4, p.skin[0]);
  if (p.scarf) {
    box(-5, -24, 10, 3, "#aa3438");
    box(-4, -24, 9, 2, "#eb4837");
    box(0, -24, 5, 1, "#ff884d");
    box(-5, -22, 4, 2, "#bd3b39");
    box(-6, -21, 2, 5, "#cc3937");
    box(-6, -18, 2, 1, "#ffa566");
  } else {
    box(-4, -23, 8, 2, d);
    box(-2, -22, 6, 1, b);
    box(1, -22, 3, 1, h);
  }
}
function person(id, x, y, dir = 1, pose = "stand", u = 0, s = 2) {
  const p = look(id),
    walk = pose === "walk",
    sit = pose === "sit",
    riding = pose === "bike";
  const chat = pose === "talk",
    busy = pose === "cook" || pose === "work",
    seated = chat || sit || riding;
  const t = Math.floor(u / (riding ? 112 : 149)) % 4;
  const phase = Math.floor(u / 430 + id * 0.34),
    bob = Number((walk ? t : phase) % 2 === 1);
  const blink = Math.floor(u / 143 + id * 7) % 29 === 0;
  const swing = walk ? [2, 0, -2, 0][t] : 0;
  flip(x, y, s, dir);
  legs(seated, riding, walk, t, swing);
  g.translate(riding ? 2 : 0, bob);
  jacket(p, walk || riding, busy);
  sleeve(p, { riding, seated, busy, chat, phase, swing, bob });
  collar(p);
  g.translate(0, -23 + (chat && phase % 5 === 0 ? 1 : 0));
  head(p, blink, chat || sit);
  g.restore();
}
function portrait(c, id) {
  const brush = c.getContext("2d"),
    old = swapBrush(brush);
  brush.imageSmoothingEnabled = false;
  const p = look(id);
  box(0, 0, 26, 25, p.coat[0]);
  oval(13, 14, 12, 12, p.coat[1]);
  oval(13, 13, 11, 11, p.coat[2]);
  person(id, 13, 42, id % 2 ? -1 : 1, "sit", 0, 1);
  swapBrush(old);
}
function heart(x, y, c = "#fa6653", s = 1) {
  flip(x, y, s);
  ["0110110", "1111111", "1111111", "0111110", "0011100", "0001000"].forEach((row, i) => {
    for (let j = 0; j < row.length; j++) if (row[j] === "1") box(j, i, 1, 1, c);
  });
  box(1, 1, 1, 1, "#ffc494");
  g.restore();
}
function thought(x, y, kind, u) {
  flip(x, y + Math.sin(u * 0.0024));
  box(-13, -10, 26, 17, ink);
  box(-15, -8, 30, 13, ink);
  box(-12, -9, 24, 15, warm);
  box(-14, -7, 28, 11, warm);
  shape(ink, -9, 6, 0, 6, -9, 13);
  shape(warm, -8, 5, -1, 5, -8, 11);
  if (kind === "heart") heart(-7, -7, "#e85b48", 2);
  else if (kind === "late") {
    box(-2, -7, 4, 7, "#c43e37");
    box(-2, 2, 4, 2, "#c43e37");
  } else
    for (let i = 0; i < 3; i++)
      box(i * 7 - 8, -3 - (Math.floor(u / 290) % 4 === i ? 2 : 0), 3, 3, "#764044");
  g.restore();
}
function bicycle(x, y, u, moving = false, paint = "#ef9950", s = 1, dir = 1) {
  flip(x, y, s, dir);
  for (const k of [-17, 17]) {
    for (let i = 0; i < 6; i++) {
      const a = (i * Math.PI) / 3 + (moving ? u / 110 : 0);
      ln(k, -11, k + Math.cos(a) * 10, -11 + Math.sin(a) * 10, "#f5bd8766");
    }
    wheel(k, -11, 10, "#a5877b");
    wheel(k, -11, 11, ink, 2);
    box(k - 1, -12, 3, 3, "#fbd491");
  }
  for (const [x1, y1, x2, y2] of [
    [-17, -11, -10, -21],
    [-17, -11, 0, -10],
    [-10, -25, 0, -10],
    [-9, -21, 12, -22],
    [12, -25, 17, -11],
    [12, -22, 0, -10],
  ]) {
    ln(x1, y1 + 1, x2, y2 + 1, ink, 2);
    ln(x1, y1, x2, y2, paint, 2);
  }
  box(-14, -26, 10, 3, ink);
  box(-13, -26, 8, 1, "#cb7850");
  box(11, -28, 6, 3, ink);
  box(11, -27, 1, 5, ink);
  box(10, -29, 7, 1, "#c69e81");
  wheel(0, -10, 3, ink);
  box(-2, -12, 5, 5, "#88726b");
  box(-1, -10, 3, 1, warm);
  g.restore();
}

export { bicycle, person, portrait, thought };
