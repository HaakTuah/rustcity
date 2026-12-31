import {
  H,
  W,
  box,
  cached,
  clip,
  flip,
  frame,
  freshAir,
  g,
  gold,
  ink,
  ln,
  oval,
  pixelText,
  rand,
  shade,
  shape,
  skyline,
  steam,
  warm,
} from "./city.js";
import { bicycle, person, thought } from "./people.js";
// The home is a cutaway. The real floor cells select the stations people use.
// A drawn journey between stations has no effect on travel time.
function plant(x, y, s = 1, color = "#cf5f3d", seed = 12) {
  const r = rand(seed);
  flip(x, y, s);
  for (let i = 0; i < 9; i++) {
    const h = 6 + r(21),
      dx = r(25) - 12,
      a = r(3);
    ln(0, -5, dx, -h - 6, "#3b4a39");
    const c = ["#1c4845", "#327058", "#658044"][a];
    oval(dx, -h - 6, r(2) + 2, 4 + r(3), c);
    box(dx + 1, -h - 9, 2, 3, a === 2 ? "#c4ac51" : "#8d9a49");
    ln(dx, -h - 10, dx, -h - 4, "#396345");
  }
  shape("#522f36", -7, -11, 7, -11, 5, 0, -5, 0);
  shape(color, -5, -10, 7, -10, 5, -1, -3, -1);
  box(1, -8, 3, 6, "#ffc0686b");
  box(-7, -11, 15, 3, color);
  box(-5, -11, 13, 1, "#ffba71");
  g.restore();
}
function wallClock(x, y, time) {
  oval(x + 2, y + 3, 15, 15, "#21172766");
  oval(x, y, 15, 15, "#492f38");
  oval(x, y, 13, 13, "#e59e5e");
  oval(x, y, 12, 12, "#553c40");
  oval(x, y, 11, 11, "#ffdc93");
  for (let n = 0; n < 12; n++) {
    let a = (n * Math.PI) / 6;
    box(x + Math.sin(a) * 9, y - Math.cos(a) * 9, 1, 1, "#654242");
  }
  const m = (time * Math.PI) / 30,
    h = (time * Math.PI) / 360;
  ln(x, y, x + Math.sin(m) * 9, y - Math.cos(m) * 9, "#402e34");
  ln(x, y, x + Math.sin(h) * 6, y - Math.cos(h) * 6, "#402e34", 2);
  box(x - 1, y - 1, 3, 3, "#c65038");
  box(x, y, 1, 1, warm);
}
function lamp(x, y, on = true, scale = 1) {
  flip(x, y, scale);
  if (on) {
    oval(0, 8, 33, 28, "#ffe34f0e");
    oval(0, 8, 22, 20, "#ffcd540e");
    oval(0, 8, 14, 14, "#ffda5b19");
    oval(0, 9, 8, 8, "#fff0ac5e");
  }
  box(-1, -75, 2, 71, "#342133");
  box(-3, -7, 6, 8, "#512c33");
  box(-2, -5, 3, 4, "#eb8d42");
  oval(0, 8, 5, 5, on ? "#ffed9c" : "#eeb480");
  oval(0, 7, 3, 4, on ? "#fffad0" : "#ffcc87");
  shape("#492332", -16, 6, -4, -3, 4, -3, 16, 6, 16, 9, -16, 9);
  shape("#9c4031", -13, 6, -3, -2, 4, -2, 14, 6);
  shape("#e16c34", -9, 5, -2, -1, 3, -1, 9, 5);
  box(-15, 6, 30, 2, "#ffab4e");
  box(-13, 8, 26, 1, on ? "#fff3a3" : "#be6543");
  g.restore();
}
function plankFloor(sunset) {
  const r = rand(961);
  box(0, 172, W, 88, "#492d35");
  for (let y = 173; y < 265; y += 11) {
    let x = -r(94);
    while (x < 610) {
      let w = 61 + r(72);
      box(x, y, w - 1, 10, ["#934c39", "#995337", "#854438", "#a35b3e"][r(4)]);
      box(x, y, w - 1, 1, "#c8764a");
      for (let i = 0; i < 14; i++)
        box(x + r(w - 15), y + 1 + r(8), 2 + r(13), 1, r(2) ? "#ffbe5b33" : "#4125364f");
      box(x + 3, y + 3, 1, 1, "#452f3c");
      box(x + w - 5, y + 7, 1, 1, "#452f3c");
      x += w;
    }
  }
  shade(0, 176, W, 84, ["#240e2199", "#451d3520", "#1a132770"]);
  const sun = sunset ? "#ffb75a24" : "#ffbb634c";
  for (let i = 0; i < 3; i++) {
    shape(sun, 156 + i * 92, 177, 239 + i * 92, 177, 264 + i * 94, 260, 134 + i * 92, 260);
  }
  shape("#3e1c2b4a", 0, 170, 89, 170, 167, 260, 0, 260);
  shape("#2e1c306f", 476, 171, 600, 171, 600, 260, 551, 260);
  // Woven runner.
  shape("#452336a6", 187, 182, 413, 182, 465, 245, 132, 245);
  shape("#863a37", 190, 183, 410, 183, 460, 242, 138, 242);
  for (let k of [0, 3, 6]) {
    const c = k === 3 ? "#c75e40" : "#ed9657";
    ln(191 + k, 184 + k, 409 - k, 184 + k, c);
    ln(140 + 2 * k, 241 - k, 457 - 2 * k, 241 - k, c);
    ln(191 + k, 184 + k, 140 + 2 * k, 241 - k, c);
    ln(409 - k, 184 + k, 457 - 2 * k, 241 - k, c);
  }
  for (let i = 0; i < 20; i++) {
    let x = 153 + 15 * i;
    box(x, 243, 6, 2, "#d5804a");
    box(x + 2, 245, 2, 2, "#834237");
  }
  for (let i = 0; i < 14; i++) {
    const x = 164 + i * 20;
    for (let j = 0; j < 2; j++) {
      const y = 227 + j * 5;
      ln(x, y + 3, x + 5, y, "#cf7146");
      ln(x + 5, y, x + 10, y + 3, "#cf7146");
    }
    box(x + 1, 230, 7, 1, "#f49a51");
  }
  for (let i = 0; i < 4; i++) {
    const x = 201 + 65 * i;
    shape("#aa4638", x, 207, x + 31, 194, x + 62, 207, x + 31, 221);
    shape("#7e3335", x + 6, 207, x + 31, 197, x + 56, 207, x + 31, 218);
  }
}
function windowFrame(night) {
  // Deep reveal with individual panes and glazed transoms.
  frame(122, 8, 356, 155, "#271f2c", 8);
  frame(130, 14, 340, 142, "#7e4035", 4);
  frame(134, 18, 332, 134, "#d77641", 2);
  for (let x of [135, 222, 370, 460]) {
    box(x, 15, 7, 139, "#4a2830");
    box(x + 1, 16, 4, 137, "#954437");
    box(x + 5, 18, 1, 134, "#ffb257");
    box(x, 38, 7, 3, "#411f2d");
    box(x, 122, 7, 2, "#5f3331");
    box(x + 4, 117, 2, 5, gold);
  }
  box(133, 32, 334, 5, "#70352f");
  box(136, 36, 330, 1, "#ffc56b");
  box(134, 31, 330, 1, "#301d2a");
  box(136, 34, 326, 1, "#b15e3f");
  for (const [x, w] of [
    [142, 80],
    [229, 141],
    [377, 83],
  ]) {
    box(x, 37, w, 3, "#4f173f30");
    shape("#fff2c31a", x + w - 35, 37, x + w - 23, 37, x + 7, 132, x, 132, x, 116);
    shape("#fff4c215", x + w - 18, 37, x + w - 11, 37, x + 13, 141, x + 7, 141);
  }
  box(116, 154, 368, 9, "#291d2a");
  box(121, 151, 359, 8, "#794235");
  box(119, 149, 363, 5, "#b25e3b");
  box(120, 148, 361, 2, night ? "#df854f" : "#ffcc72");
  box(123, 155, 354, 2, "#4f2733");
  // A pair of gathered curtains.
  for (let k of [0, 1]) {
    flip(k ? 474 : 126, 0, 1, k ? -1 : 1);
    shape("#321f2e", 0, 11, 48, 11, 41, 51, 24, 89, 26, 117, 32, 151, 0, 148);
    for (let i = 0; i < 4; i++) {
      const x = 8 * i;
      shape(
        ["#632737", "#9b3733", "#b84935", "#dc6134"][i],
        x,
        15,
        x + 14,
        15,
        10 + i * 3,
        93,
        x + 7,
        146,
        x,
        147,
        4 + i * 3,
        94,
      );
      ln(x + 13, 16, 11 + i * 3, 89, "#f988426b", 2);
    }
    box(1, 89, 22, 7, "#5a3036");
    box(3, 91, 20, 3, "#d88442");
    box(18, 90, 5, 3, "#ffbd59");
    box(21, 94, 2, 15, "#b96a35");
    box(20, 108, 5, 7, "#ffc366");
    g.restore();
  }
  for (let x of [179, 184, 190, 193, 196, 201]) {
    let h = 8 + ((x * 23) % 8);
    box(x, 148 - h, 4, h, ["#534050", "#aa4e38", "#436c60"][x % 3]);
    box(x, 151 - h, 3, 1, "#ffb763");
  }
  plant(173, 148, 0.88, "#b35439");
  plant(405, 148, 1, "#c36038", 238);
  plant(428, 148, 0.71, "#578a7a", 31);
  // Clothes line between homes.
  for (let i = 0; i < 85; i++) box(377 + i, 55 + 9 * Math.sin(i / 30), 1, 1, "#6b3e454f");
  for (let x of [386, 403, 422, 434]) {
    const y = 55 + 9 * Math.sin((x - 377) / 30);
    box(x, y, 9, 10 + (x % 7), x % 3 ? "#9e3f3ec4" : "#f4dc99db");
    box(x + 1, y - 1, 1, 3, "#462434");
    box(x + 8, y - 1, 1, 3, "#462434");
  }
}
function bathroom() {
  box(4, 10, 94, 170, "#281e30");
  box(11, 23, 81, 155, "#477678");
  shade(14, 30, 75, 140, ["#596769", "#639486", "#354852"]);
  for (let x = 14; x < 89; x += 12) box(x, 30, 1, 140, "#a9c19c63");
  for (let y = 30; y < 169; y += 12) box(14, y, 74, 1, "#304757a3");
  box(17, 160, 71, 16, "#352a38");
  box(17, 159, 71, 7, "#bba47b");
  box(17, 159, 71, 2, "#f8cc86");
  box(23, 63, 3, 92, "#363b47");
  box(25, 63, 1, 93, "#efb269");
  box(26, 61, 18, 3, "#df9c58");
  box(42, 62, 3, 7, "#996d5b");
  shape("#4c3940", 36, 74, 41, 67, 47, 67, 53, 74, 53, 76, 36, 76);
  box(36, 74, 17, 2, "#ffc47e");
  for (let i = 0; i < 3; i++) {
    const x = 33 + i * 8;
    box(x, 122, 6, 10, ["#d5a269", "#499188", "#ab5747"][i]);
    box(x + 1, 120, 4, 2, "#593646");
    box(x, 125, 6, 3, "#eee3af");
  }
  box(26, 132, 31, 2, "#9d745a");
  box(12, 42, 81, 3, "#41303b");
  box(12, 42, 81, 1, "#c58352");
  for (let j = 0; j < 5; j++) {
    const x = 60 + 6 * j;
    box(x, 40, 3, 8, "#e1914c");
    box(x - 2, 46, 9, 113 - j, "#304b53");
    box(x, 46, 6, 110 - j, "#559082");
    box(x + 2, 47, 3, 108 - j, "#7db397");
    box(x, 55, 6, 4, "#bbd397");
    box(x, 143 - j, 6, 4, "#a1c69a");
    box(x, 137 - j, 6, 2, "#b9cf91");
  }
  for (let x of [6, 91, 117]) {
    box(x, 10, 7, 174, ink);
    box(x + 4, 20, 2, 157, "#985334");
  }
  box(102, 77, 11, 63, "#572933");
  box(101, 75, 11, 3, "#fdaf5b");
  box(102, 79, 11, 53, "#ca8042");
  box(105, 79, 5, 53, "#ea9851");
  box(102, 126, 11, 3, "#713b38");
  box(5, 175, 90, 6, "#322332");
  box(6, 174, 84, 1, "#dd9256");
  lamp(50, 19, true, 0.72);
}
function cabinet(x, y, w, h) {
  box(x, y, w, h, "#252531");
  box(x + 1, y + 2, w - 2, h - 3, "#234346");
  box(x + 2, y + 1, w - 3, h - 5, "#44746b");
  frame(x + 4, y + 5, w - 8, h - 12, "#254449");
  box(x + 5, y + 6, w - 10, h - 15, "#2d5d59");
  box(x + 6, y + 7, w - 12, h - 17, "#396961");
  box(x + 4, y + h - 7, w - 9, 1, "#68906e");
  box(x + 3, y + 1, w - 5, 1, "#86a277");
  box(x + w - 8, y + 6, 4, 4, "#422b31");
  box(x + w - 8, y + 6, 3, 2, "#ffbe64");
}
function kitchen() {
  box(471, 20, 65, 161, "#342530");
  box(474, 25, 61, 105, "#c77e48");
  for (let i = 0; i < 7; i++)
    for (let j = 0; j < 9; j++) {
      const x = 475 + i * 9,
        y = 31 + j * 9;
      box(x, y, 8, 8, (i + j) % 2 ? "#dfaf74" : "#f1c381");
      box(x + 1, y, 6, 1, "#fada96");
    }
  cabinet(473, 17, 29, 44);
  cabinet(502, 17, 34, 44);
  box(471, 61, 67, 4, "#482932");
  box(473, 65, 62, 8, "#7d322946");
  box(476, 69, 58, 2, "#5f3833");
  for (let k = 0; k < 3; k++) {
    let x = 483 + k * 19;
    box(x - 1, 70, 2, 15, "#462833");
    oval(x, 87, 7, 8, "#69363b");
    oval(x + 1, 86, 6, 7, "#ab4b31");
    oval(x + 1, 87, 5, 5, "#d26c36");
    box(x + 3, 82, 2, 6, "#ffb358");
    box(x - 2, 92, 4, 1, "#ff9142");
  }
  cabinet(435, 122, 28, 59);
  cabinet(509, 122, 27, 59);
  box(462, 120, 48, 63, "#241e2f");
  box(464, 122, 44, 55, "#5c3d43");
  box(464, 123, 44, 8, "#ca8362");
  for (let i = 0; i < 4; i++) {
    oval(471 + i * 10, 127, 3, 3, "#402e37");
    box(471 + i * 10, 125, 1, 3, "#ffdc9b");
  }
  box(468, 137, 36, 33, "#272737");
  box(470, 140, 32, 27, "#363546");
  shape("#925546", 473, 164, 477, 155, 493, 155, 499, 164);
  box(468, 135, 36, 3, "#382737");
  box(469, 135, 34, 1, "#e09b64");
  box(470, 169, 30, 1, "#de8350");
  box(430, 118, 109, 6, "#4b2a33");
  box(430, 116, 108, 4, "#c47543");
  box(431, 116, 105, 1, "#ffcb74");
  box(466, 114, 40, 3, "#2b2430");
  box(471, 111, 22, 4, "#2d222c");
  // Long spout kettle.
  oval(481, 104, 9, 9, "#3b2931");
  oval(481, 104, 7, 7, "#ffd98a");
  oval(481, 108, 10, 6, "#462736");
  oval(481, 107, 8, 6, "#be462c");
  box(483, 104, 4, 6, "#f77436");
  box(485, 104, 2, 3, "#ffce6c");
  ln(471, 108, 467, 103, "#782d2f", 3);
  box(466, 102, 4, 2, "#ba5238");
  box(476, 100, 11, 2, "#f38f41");
  box(480, 98, 4, 2, ink);
  for (let j = 0; j < 2; j++) {
    const x = 516 + j * 10;
    box(x, 101, 8, 15, "#7e4040");
    box(x, 101, 8, 2, "#532b30");
    box(x + 1, 104, 6, 10, j ? "#c5a766" : "#b75b32");
    box(x + 1, 108, 6, 4, "#ffe0a2");
  }
  box(444, 99, 6, 17, "#5b3038");
  box(445, 101, 4, 14, "#a04934");
  ln(443, 102, 450, 93, "#8a4934", 2);
  plant(457, 116, 0.7, "#cc5632", 58);
}
function door(h) {
  box(538, 23, 57, 158, ink);
  box(543, 28, 48, 149, "#b56439");
  box(545, 30, 45, 146, "#69373a");
  box(547, 33, 40, 143, "#854138");
  for (let k = 0; k < 2; k++) {
    const y = 38 + k * 65;
    frame(551, y, 31, 61, "#482d35", 2);
    box(553, y + 2, 27, 56, k ? "#713138" : "#ffb963");
    if (!k) {
      shade(553, 40, 27, 56, ["#e17c45", "#ffcf82", "#ce7445"]);
      box(565, 40, 2, 57, "#804037");
      box(552, 64, 28, 3, "#7f3431");
      box(552, 83, 28, 2, "#803631");
    }
  }
  box(575, 99, 10, 15, "#582835");
  oval(580, 104, 4, 4, "#301f2c");
  oval(580, 103, 3, 3, "#ffae50");
  box(580, 101, 2, 2, "#fff0a7");
  box(550, 70, 34, 17, "#472532");
  box(551, 71, 32, 14, "#633139");
  pixelText(String(h).padStart(3, "0"), 567, 83, 16, "#ffde93", "center");
  box(540, 174, 55, 6, ink);
  box(541, 175, 53, 1, "#c27242");
  shape("#703132", 538, 181, 599, 181, 600, 196, 525, 196);
  for (let k = 0; k < 3; k++) box(537 - k * 3, 184 + 4 * k, 61, 1, "#bd6242");
}
function chairs() {
  oval(300, 206, 84, 10, "#371f3096");
  for (let k of [-1, 1]) {
    flip(300, 208, 1, k);
    box(38, -41, 6, 41, "#301e2d");
    box(40, -40, 3, 39, "#9b4a34");
    box(54, -62, 6, 62, "#321f30");
    box(55, -62, 3, 61, "#944632");
    box(55, -58, 1, 54, "#d07742");
    box(52, -64, 10, 7, "#472932");
    box(53, -64, 8, 2, "#ef9750");
    box(32, -23, 28, 6, "#401e2b");
    box(32, -23, 27, 3, "#aa4a33");
    box(32, -23, 27, 1, "#d9914d");
    box(41, -13, 16, 2, "#573031");
    g.restore();
  }
}
function mug(x, y, c, d = 1) {
  flip(x, y, 1, d);
  frame(2, -6, 5, 5, c, 1);
  box(-4, -7, 8, 7, "#583648");
  box(-3, -7, 7, 6, c);
  box(1, -6, 2, 4, "#f5c575");
  box(-4, -7, 8, 1, "#ffefa0");
  box(-3, -7, 5, 1, "#60303a");
  g.restore();
}
function breakfastTable(u, darkness) {
  for (let k of [0, 1]) {
    const x = 267 + k * 57;
    box(x, 178, 10, 36, "#301b29");
    box(x + 1, 180, 6, 32, "#814035");
    box(x + 1, 184, 2, 26, "#ba5736");
    box(x - 1, 206, 12, 6, "#4c2830");
    box(x, 207, 9, 2, "#984637");
  }
  box(261, 176, 77, 13, "#492634");
  box(261, 178, 76, 6, "#974638");
  box(261, 181, 76, 3, "#7d3430");
  box(257, 171, 85, 9, "#38202c");
  box(257, 172, 85, 5, "#bd5e32");
  box(257, 172, 84, 2, "#ffac52");
  shape("#ffc378", 257, 172, 264, 166, 335, 166, 342, 172);
  shape("#ffe9a2", 286, 166, 313, 166, 318, 172, 282, 172);
  box(282, 172, 36, 19, "#9b3731");
  box(283, 172, 34, 16, "#dd5034");
  for (let i = 0; i < 6; i++) box(283 + 6 * i, 172, 2, 17, "#ffbc6d");
  for (let j = 0; j < 3; j++) box(283, 174 + j * 6, 34, 2, "#ffe499c5");
  for (let i = 0; i < 9; i++) box(283 + i * 4, 189, 2, 4, "#e39158");
  oval(299, 169, 13, 2, "#a74833");
  oval(299, 168, 12, 2, "#fff4bc");
  oval(298, 165, 9, 3, "#994139");
  oval(298, 164, 8, 3, "#da772d");
  for (let k = 0; k < 3; k++) ln(293 + k * 4, 162, 291 + k * 4, 164, "#ffca67", 2);
  mug(275, 168, "#d8573e", -1);
  mug(325, 168, "#427779");
  if (!darkness) {
    steam(274, 157, u);
    steam(324, 157, u + 321);
  }
}
function roomBase(id, night) {
  for (const x of [0, 466]) {
    shade(x, 0, 135, 179, ["#5b3431", "#a25b39", "#703633"]);
    for (let i = 0; i < 9; i++) box(x + 5 + i * 16, 0, 2, 180, "#652b36a6");
  }
  plankFloor(night);
  box(103, 146, 375, 37, "#412735");
  for (let x = 124; x < 463; x += 12) {
    box(x, 159, 11, 21, "#763739");
    box(x, 159, 2, 22, "#ae533a");
  }
  box(122, 176, 352, 7, "#3c2430");
  box(125, 176, 346, 2, "#9a4532");
  windowFrame(night);
  bathroom();
  kitchen();
  door(id);
  // The high ceiling is a counterweight to the bright window.
  box(0, 0, W, 10, "#261f2d");
  box(0, 10, W, 6, "#55303a");
  box(0, 15, W, 3, "#301e2b");
  box(0, 14, W, 1, "#995738");
  for (let i of [127, 459]) {
    box(i, 14, 13, 13, "#452735");
    box(i + 2, 18, 9, 6, "#7b3d33");
    box(i + 6, 20, 2, 2, gold);
  }
  // Wall cable, postcard and reading light.
  for (let x = 0; x < 124; x++) box(102 + x, 16 + 18 * Math.sin((x * Math.PI) / 121), 1, 2, "#372332");
  for (let i = 0; i < 4; i++) {
    let x = 148 + i * 15,
      y = 17 + 18 * Math.sin(((x - 102) * Math.PI) / 121);
    box(x, y, 2, 5, "#4c2b30");
    oval(x, y + 5, 2, 3, "#f7b24c");
    box(x, y + 4, 2, 2, "#fff1b1");
  }
  lamp(300, 43, true, 1.15);
  lamp(494, 15, false, 0.67);
  box(109, 117, 24, 24, "#3b2431");
  box(114, 120, 16, 20, "#88412e");
  box(124, 127, 8, 12, "#edad5e");
  box(125, 129, 6, 3, "#bb4531");
  // Cabinet with books, a radio and a house plant.
  box(118, 145, 84, 51, "#2e2330");
  cabinet(120, 150, 38, 43);
  cabinet(159, 150, 41, 43);
  box(115, 144, 90, 6, "#683334");
  box(115, 144, 90, 2, "#ef904b");
  plant(133, 144, 1.36, "#b64a30", 26);
  box(153, 123, 37, 21, "#4e2931");
  box(155, 123, 35, 19, "#be5d35");
  box(156, 125, 20, 15, "#5d3430");
  for (let y = 126; y < 139; y += 3) box(157, y, 18, 1, "#d58d4e");
  box(179, 126, 9, 5, "#ffcc69");
  box(182, 125, 1, 6, "#9e3d2e");
  oval(183, 136, 3, 3, ink);
  oval(183, 136, 2, 2, "#bf8955");
  ln(184, 123, 195, 100, "#5b343a");
  plant(431, 190, 1.25, "#bd5937", 20);
  // Long shadows stretch towards the viewer.
  if (night) {
    box(0, 0, W, H, "#0b173b5f");
    shape("#ffbd5112", 286, 53, 314, 53, 425, 205, 175, 205);
    oval(298, 178, 110, 46, "#ffa44712");
    lamp(300, 43, true, 1.15);
  } else {
    shape("#ffd46614", 164, 39, 215, 39, 124, 216, 3, 216);
    shape("#ffd4661b", 228, 39, 369, 39, 284, 218, 130, 218);
    shape("#ffce561a", 381, 39, 447, 39, 366, 218, 303, 218);
  }
  chairs();
}
/** @returns {[number,number,string,number]} */
function indoors(m, time, k) {
  const [act, pos] = m,
    x = pos % 13,
    y = Math.floor(pos / 13);
  const facing = k ? -1 : 1;
  if (time >= 585 || act === 4) return [k ? 340 : 260, 208, time >= 585 ? "sit" : "talk", facing];
  if (pos === 15) return [47, 168, "shower", 1];
  if (pos === 23) return [453, 194, "cook", 1];
  if (pos === 110 || pos === 111) return [k ? 565 : 530, 198, "stand", facing];
  if (pos === 79 || pos === 92) return [k ? 205 : 172, 210, act === 1 ? "pack" : "stand", 1];
  return [144 + x * 26, 168 + y * 5, "walk", facing];
}
function showerCurtain(u, left) {
  box(16, 46, 72, 112, "#427474");
  box(18, 48, 68, 108, "#639990");
  for (let i = 0; i < 6; i++) {
    const x = 19 + i * 11;
    box(x, 49, 4, 107, "#90b797");
    box(x + 7, 47, 2, 109, "#375762");
    box(x + 3, 45, 2, 6, "#d69449");
    box(x, 57, 10, 5, "#f0d489");
    box(x, 146, 10, 4, "#dbcc8b");
  }
  for (let i = 0; i < 7; i++) oval(22 + i * 9, 43 - ((u / 95 + i * 7) % 22), 5, 6, "#c7efea65");
  box(91, 72, 4, 13, "#ffc557");
  box(24, 97, 56, 18, "#1e2337ee");
  pixelText(left + " min left", 52, 110, 14, "#fff1bf", "center");
}
function dailyTask(a, m, x, y, facing, pose, u) {
  if (pose === "shower") {
    showerCurtain(u, m[2]);
    return;
  }
  if (pose !== "talk" && pose !== "sit") oval(x, y + 1, 20, 4, "#41203485");
  person(a.id, x, y, facing, pose, u, 2);
  if (pose === "cook") {
    box(470, 112, 23, 2, "#ff9632");
    steam(481, 93, u);
    if (m[2] === 1) thought(x, y - 92, "late", u);
  }
  if (pose === "pack") {
    box(x + 13, y - 27, 19, 23, ink);
    box(x + 15, y - 25, 15, 16, "#b65939");
    box(x + 15, y - 18, 15, 2, "#ec9047");
  }
}
function occupant(a, k, t, u, move) {
  if (a.phase > 0 && !move) {
    return null;
  }
  if (move && move.absent[k]) {
    return null;
  }
  const m = move ? move.minds[k] : a.mind;
  let [x, y, pose, facing] = indoors(m, t, k);
  if (t < a.wake) {
    return null;
  }
  if (move) {
    let [sx, sy] = indoors(move.was[k], t, k);
    if (move.f < 0.97 && (sx !== x || sy !== y)) {
      facing = x > sx ? 1 : -1;
      x = sx + (x - sx) * move.f;
      y = sy + (y - sy) * move.f;
      pose = "walk";
    }
  }
  dailyTask(a, m, x, y, facing, pose, u);
  return pose;
}
function apartment(st, h, t, u, move) {
  const night = t >= 1155 || t < 345;
  cached("sky" + Math.floor(t / 15) + "/" + st.town, () => skyline(t, st.town));
  clip(129, 18, 346, 138);
  freshAir(t, u, st.town);
  g.restore();
  cached("home" + h.id + ":" + night, () => roomBase(h.id, night));
  wallClock(109, 51, t);
  if (!night) steam(466, 100, u + 20);
  if (h.bike) {
    oval(511, 211, 45, 6, "#25172599");
    bicycle(514, 211, 0, false, "#ef9942", 1.48, -1);
    bicycle(493, 220, 0, false, "#71b5a4", 1.42, -1);
  }
  let both = true,
    talking = false;
  for (let k = 0; k < 2; k++) {
    const a = h.pair[k];
    const pose = occupant(a, k, t, u, move);
    if (!pose) both = false;
    if (pose === "talk") talking = true;
  }
  breakfastTable(u, night);
  if (both && (talking || night))
    thought(300, 114, night || Math.floor(u / 2600) % 2 === 0 ? "heart" : "chat", u);
  if (!night) {
    for (let i = 0; i < 43; i++) {
      let x = 172 + ((i * 17 + Math.floor(8 * Math.sin(i * 5 + u / 3300))) % 229);
      let y = 71 + ((i * 27 + Math.floor(u / 215)) % 145);
      box(x, y, 1, 1, i % 2 ? "#ffec9370" : "#fffed953");
    }
  }
  shade(0, 222, 600, 38, ["#160f2400", "#150f213b", "#140e228c"]);
  plant(7, 273, 2.8, "#5a3632", 11);
  plant(602, 278, 2.5, "#6c3938", 18);
}

export { apartment, indoors, lamp };
