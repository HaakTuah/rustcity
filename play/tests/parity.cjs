// The web game must be the native game for every person, including unfinished
// activities, overnight meals and unpaid trips. Node standard library only.
"use strict";
const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const mode = process.argv[2];
if (!mode) throw new Error("Pass --commands or a path to rustcity_live.wasm");
/** @typedef {{rc_command: (...args: number[])=>number, rc_len: ()=>number, memory: WebAssembly.Memory}} Town */
const evening = [1, 84],
  night = [2, 0],
  step = [1, 1],
  bike = [3, 0],
  rush = [4, 0],
  talk = [5, 0];
const day = [evening, night],
  seven = Array.from({ length: 7 }, () => day).flat();
const cases = [];
function test(name, commands = [], town = 0, seed = 20261205, home = 130, view = -1) {
  cases.push({ name, commands, town, seed, home, view });
}
test("opening");
test("one minute short", [step, step]);
test("cut the talk", [rush, step]);
test("tied", [[1, 8]]);
test("visit the other home", [bike, [1, 8]], 0, 20261205, 130, 80);
test("daybook before moving", [bike]);
test("walking at purchase", [[1, 10], bike]);
test("unresolved order", [[7, 0]]);
test("cancel request", [[7, 0], [8, 0], step]);
test("wash first", [[7, 0], ...seven]);
test("cook first", [[6, 0], ...seven]);
test("start second morning", [rush, ...day, [1, 5]], 0, 20261227, 189);
test("return to breakfast", [...day, [1, 5]], 0, 20261227, 189);
test("Tuesday departure", [rush, ...day, [1, 7]], 0, 20261227, 189);
test("mixed morning and late home", [
  [1, 3],
  bike,
  ...day,
  ...day,
  talk,
  step,
  ...day,
  ...day,
  ...day,
  ...day,
  ...day,
]);
test("on foot", [rush, ...day, ...day, talk, ...day, ...day, ...day, talk, ...day, ...day]);
test("weekly transfers", [bike, ...seven], 0, 20261205, 130, 30);
test("new seed", [...seven], 0, 0, 0);
test("last home", [bike, ...seven], 1, 4294967295, 249);
test("opening in the valley", [], 1);
test(
  "Saturday choice",
  [bike, ...day, ...day, talk, ...day, talk, ...day, ...day, talk, [1, 3], rush, ...day, ...day],
  1,
);
test("valley on foot", [...day, ...day, talk, ...day, talk, ...day, ...day, talk, ...day, ...day], 1);
// The project runner supplies the real CLI's two JSON lines per case.
// Only the runner launches a program. No shell expressions are evaluated.
if (mode === "--commands") {
  for (const c of cases) {
    const args = [c.town ? "valley" : "island", String(c.seed), String(c.home)];
    for (const [op, n] of c.commands) args.push(op + "." + n);
    if (c.view >= 0) args.push("--view", String(c.view));
    console.log(args.join(" "));
  }
} else {
  const moduleData = new WebAssembly.Module(readFileSync(mode));
  assert.deepEqual(WebAssembly.Module.imports(moduleData), []);
  const api = /** @type {Town} */ (new WebAssembly.Instance(moduleData, {}).exports);
  const decode = new TextDecoder();
  function ask(...args) {
    const ptr = api.rc_command(...args);
    const result = JSON.parse(decode.decode(new Uint8Array(api.memory.buffer, ptr, api.rc_len())));
    assert.equal(result.error, undefined, JSON.stringify(args));
    return result;
  }

  const lines = readFileSync(0, "utf8").trimEnd().split("\n");
  assert.equal(lines.length, 2 * cases.length, "Missing native results");
  for (const [i, c] of cases.entries()) {
    let model = ask(0, c.town, c.seed, c.home);
    for (const [op, n] of c.commands) model = ask(op, n);
    if (c.view >= 0) model = ask(9, c.view);
    assert.deepEqual(model, JSON.parse(lines[2 * i]), "View mismatch in " + c.name);
    const local = JSON.parse(lines[2 * i + 1]);
    assert.deepEqual(ask(14), local, "Individual state mismatch in " + c.name);
    assert.ok(local.length > 20000);
    const mark = ask(13);
    if (c.name === "on foot") assert.equal(mark, "32a6dde17495eaf0");
    console.log(c.name, model.tick, model.home.cash, model.home.pair[0].mind[8], mark);
  }
  console.log(cases.length + " native and WebAssembly views and full-town saves agree.");
}
