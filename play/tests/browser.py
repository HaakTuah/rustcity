"""Optional end-to-end test of the real single file. Needs Playwright and Chromium.

python3 play/tests/browser.py path/to/RustCity.html --chromium /usr/bin/chromium
Use bash play/check.sh --browser to replay the downloads in native Rust.
"""
import argparse
import json
from pathlib import Path
from tempfile import TemporaryDirectory

from playwright.sync_api import sync_playwright


def expect(ok, message):
    if not ok:
        raise AssertionError(message)


def play(chromium, args, width, height, scratch, errors):
    mobile = width <= 500
    context = chromium.new_context(offline=True, accept_downloads=True, has_touch=mobile,
                                   reduced_motion="reduce" if width != 390 else "no-preference",
                                   viewport={"width": width, "height": height})
    page = context.new_page()
    page.set_default_timeout(6000)
    page.on("pageerror", lambda e: errors.append(str(e)))
    page.on("request", lambda r: errors.append("Network request") if r.url.startswith("http") else None)
    page.goto(args.html.resolve().as_uri())
    page.evaluate("document.fonts.ready")

    def text(query):
        return page.locator(query).inner_text()

    def visible(query):
        return page.locator(query).is_visible()

    def fits():
        metrics = page.evaluate("""() => {
          const root=document.documentElement, app=document.querySelector("main");
          const buttons=[...document.querySelectorAll("#options button,#bar button,#residents button")];
          const rects=buttons.map(b=>b.getBoundingClientRect());
          const clipped=buttons.filter(b=>b.scrollWidth>b.clientWidth+1).map(b=>b.textContent);
          const bad=rects.some(b=>b.width<43||b.height<43||b.left<0||b.right>innerWidth+1);
          return [root.scrollWidth,app.getBoundingClientRect().bottom,clipped,bad];
        }""")
        expect(metrics[0] <= width and metrics[1] <= height + 1 and not metrics[2] and not metrics[3],
               f"Offscreen controls {width}×{height} {metrics} at {text('#story')}")

    def click(name):
        if name in ("A", "B"):
            target = page.locator("#options button").nth(name == "B" and 1 or 0)
        else:
            container = "dialog" if visible("#panel") else "main"
            target = page.locator(container + ' button[data-do="' + name + '"]').first
        expect(target.is_enabled(), f"Inactive option {name} at {text('#story')}")
        target.tap() if mobile else target.click()

    def capture(name):
        if args.shots:
            page.screenshot(path=str(args.shots / f"{name}-{width}.png"))

    def clock():
        return text("#clock")

    def choose(town, seed=20261205, home=130):
        click("settings")
        click("new")
        click(f"reset:{town}:{seed}:{home}")

    def tonight():
        click("evening")
        if visible("#panel"):
            click("finish")
        expect(clock() == "21:00", "Evening failed")

    def export_file():
        with page.expect_download() as info:
            click("export")
        path = scratch / info.value.suggested_filename
        info.value.save_as(path)
        return path

    def import_file(path):
        with page.expect_file_chooser() as info:
            click("import")
        info.value.set_files(str(path))
        page.get_by_text("Open this week?", exact=True).wait_for()
        click("replace")

    def to_time(t):
        for _ in range(20):
            fits()
            if clock() == t:
                return
            click("A")
        raise AssertionError("Did not stop at " + t)

    expect("Six minutes" in text("#story") and clock() == "06:45", "Wrong start")
    expect(page.evaluate("document.fonts.check('24px Jersey')"), "Display type missing")
    fits()
    capture("home")
    if width == 320:
        click("settings")
        click("toggle:large")
        click("close")
        fits()
        capture("large")
        click("settings")
        click("toggle:large")
        click("close")
    if width == 390:
        # No JS API is used for this choice. Move to the table on the drawing.
        entry = page.locator('#places button[data-do="task:5"]')
        entry.tap()
        expect("six minutes" in text("#sheet"), "Table help")
        click("close")
        click("plan")
        click("order:7:0")
        click("plan")
        click("stay")
        expect("Breakfast or" in text("#story"), "Kept talk after replacing a pending wash")
        click("undo")
        expect("shower" in text("#story"), "Undo restored pending plan")
        click("undo")
    click("A")
    expect(clock() == "07:00" and "11" in text("#story") and "10" in text("#story"), "Missing cue")
    fits()
    click("A")
    expect("One minute" in text("#story"), "Missed departure")
    fits()
    click("A")
    to_time("08:45")
    expect("Jan & Eli" in text("#story"), "Default last pair")
    capture("denial")
    click("B")
    proof = text("#sheet")
    expect("274" in proof and "310 Jan" in proof and "160 Eli" in proof and "260 Liv" in proof, proof)
    capture("queue")
    click("close")
    tonight()
    expect("213.43" in text("#stash"), "Default cash")
    click("day:0")
    click("morning:0")
    lines = text("#sheet")
    expect(all(s in lines for s in ["07:05", "07:15", "07:16", "07:30"]), lines)
    click("close")
    choose(0)
    if width != 390:
        click("B")
        to_time("08:45")
        expect("Liv gained" in text("#story") and "08:30" in text("#story"), "No on-time gain")
        capture("early")
        click("B")
        expect("080" in text("#story") and "080" in text("#stash"), "Wallet changed")
        click("B")
        expect("274" in text("#sheet"), "Inspect tie while visiting")
        click("close")
        click("A")
        expect(clock() == "08:45", "Visit advanced time")
        choose(0)
    click("bike")
    click("buy")
    click("days")
    click("day:0")
    expect("108.68" in text("#sheet"), "Stale cash")
    click("close")
    to_time("08:45")
    expect("08:15" in text("#story") and "080" in text("#story"), "Gain from bicycle")
    capture("transfer")
    click("B")
    expect("Visiting 080" in text("#story"), "Visit displaced home")
    click("A")
    tonight()
    for d in range(1, 7):
        click("A")
        if d in (2, 3, 5):
            expect("talk" in text("#options").lower(), f"Talk unavailable on day {d+1}")
            click("A")
        if d == 4 and width == 390:
            to_time("09:30")
            expect("Mina" in text("#story"), "Missing second worker")
            click("B")
            click("B")
            expect("Quay 11" in text("#heading"), "Wrong resident after visit")
            click("close")
            click("A")
        tonight()
        fits()
    click("A")
    summary = text("#sheet")
    expect("461.93" in summary and "4 talks" in summary and "317.93" in summary, summary)
    capture("win")
    if width == 390:
        click("look:0:80:0")
        expect("Monday" in text("#heading") and "110.76" in text("#sheet") and
               "173.76" in text("#sheet"), "Dated wallet")
        click("return")
        click("A")
    path = export_file()
    capture("sunday")
    data = json.loads(path.read_text(encoding="utf-8"))
    expect(set(data) == {"seed", "town", "home", "turns", "version"}, "Unexpected save fields")
    if args.record:
        # Keep the actual bytes downloaded by the browser, plus the full
        # world for an independent replay by the native runner.
        (args.record / f"{width}.json").write_bytes(path.read_bytes())
        world = json.dumps(page.evaluate("ask(14)")) + "\n"
        (args.record / f"{width}.world").write_text(world, encoding="ascii")
    page.reload()
    page.evaluate("document.fonts.ready")
    expect(clock() == "24:00" and "461.93" in text("#stash"), "Local resume")
    choose(1)
    expect("Longyearbyen" in text("#location"), "Switch town")
    capture("valley")
    if width >= 1000:
        page.keyboard.press("1")
        page.keyboard.press("z")
        expect(clock() == "06:45", "Keyboard undo")
        for d in range(7):
            if d in (0, 2, 3, 5):
                page.keyboard.press("1")
            tonight()
            page.keyboard.press("1")
        expect("632.93" in text("#sheet") and "4 talks" in text("#sheet"), "Valley goal")
        click("close")
    click("settings")
    import_file(path)
    expect("461.93" in text("#stash") and clock() == "24:00", "Restored file")
    click("days")
    click("day:2")
    click("rewind:2")
    click("restart:2")
    expect("Wed" in text("#day") and clock() == "08:15", "Day rewind")
    click("map")
    page.locator("#address").fill("249")
    click("goVisit")
    expect("249" in text("#location"), "Address visit")
    click("A")
    expect(clock() == "08:15", "Map changed time")
    for choice in ["B", "A"]:
        choose(0, 20261227, 189)
        click(choice)
        click("A")
        expect("106" in text("#location") or "A day away" in text("#story"), "No visit")
        click("A")
        expect(clock() == "07:00" and "Tue" in text("#day"), "Coming home")
        if choice == "B":
            expect("came back" in text("#story"), "Missing return conversation")
            capture("return")
            click("B")
            expect("95/100" in text("#sheet") and "36/100" in text("#sheet"), "Explain return")
            click("close")
            click("A")
            click("A")
            expect("still home" in text("#story") and "07:45" in text("#story"), "Late Leif")
            tonight()
            expect("either way" in text("#story"), "Paid in both")
        else:
            expect("Leif cooks" in text("#story"), "Untouched morning")
    expect(not errors, str(errors))
    context.close()
    print(f"Passed at {width}×{height}", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("html", type=Path)
    parser.add_argument("--record", type=Path, help="write downloads and canonical worlds here")
    parser.add_argument("--chromium", type=Path)
    parser.add_argument("--shots", type=Path)
    opts = parser.parse_args()
    if opts.record:
        opts.record.mkdir(parents=True, exist_ok=True)
    if opts.shots:
        opts.shots.mkdir(parents=True, exist_ok=True)
    with sync_playwright() as pw, TemporaryDirectory() as folder:
        b = pw.chromium.launch(executable_path=opts.chromium, headless=True)
        try:
            for width, height in [(390, 844), (320, 700), (1280, 800)]:
                play(b, opts, width, height, Path(folder), [])
        finally:
            b.close()


if __name__ == "__main__":
    main()
