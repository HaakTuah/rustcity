"""Offline browser checks for a page freshly generated from this checkout."""
from pathlib import Path
import shutil
import subprocess
from tempfile import TemporaryDirectory


def generate():
    with TemporaryDirectory() as folder:
        path = Path(folder) / "story.html"
        cmd = ["cargo", "run", "--release", "--locked", "--offline",
               "--example", "household", "--", str(path)]
        subprocess.run(cmd, check=True)
        first = path.read_bytes()
        assert subprocess.run(cmd, capture_output=True).returncode != 0
        assert path.read_bytes() == first
        return first.decode()


def exercise(page, html, width, height):
    page.set_viewport_size(dict(width=width, height=height))
    page.set_content(html)
    page.set_default_timeout(4000)
    def element(key):
        return page.locator("#" + key)

    def text(key):
        return element(key).inner_text()

    def click(key):
        element(key).click()

    def layout():
        assert page.evaluate("""() => document.documentElement.scrollWidth <= innerWidth &&
            Array.from(document.querySelectorAll("button,select,input")).filter(x=>x.offsetWidth)
            .every(x => x.offsetWidth >= 44 && x.offsetHeight >= 44)"""), width

    def at(minute):
        element("minute").evaluate("""(s, i) => {
            s.value=i; s.dispatchEvent(new Event("input"));
        }""", minute - 405)

    assert element("home").locator("option").count() == 250
    assert text("title") == "Six minutes together" and text("cash") == "153.68 kr"
    assert "6 min left" in text("people")
    layout()
    click("visit")
    assert element("home").input_value() == "80" and text("clock") == "06:45"
    assert not element("talk").is_visible()
    layout()
    click("return")
    element("talk").focus()
    page.keyboard.press("Enter")
    assert text("clock") == "06:46" and "5 min left" in text("people")
    assert text("people").count("Warmth 0") == 2
    click("eventStep")
    assert text("clock") == "06:51"
    assert "Warmth 7 · Trust 4" in text("people")
    assert "Warmth 6 · Trust 2" in text("people")
    at(435)
    assert text("title") == "One minute short" and "1 min left" in text("people")
    click("visit")
    click("shift")
    assert text("cash") == "177.01 kr"
    click("visit")
    assert text("clock") == "21:00" and text("cash") == "213.43 kr"
    assert "Talk" in text("compareBody") and "276.43 kr" in text("compareBody")
    click("leave")
    assert text("cash") == "276.43 kr" and "Warmth 7" not in text("people")
    click("visit")
    assert text("cash") == "114.01 kr"
    click("tomorrow")
    click("visit")
    assert text("clock") == "05:30" and text("day") == "DAY 2"
    assert text("cash") == "269.93 kr" and element("step").is_disabled()
    assert "Breakfast done" not in text("people")
    click("talk")
    assert text("cash") == "206.93 kr" and "Warmth 7 · Trust 4" in text("people")
    layout()
    click("restart")
    click("leave")
    assert text("title") == "Two bids, one shower"
    assert text("shower") == "Shower · B only"
    assert element("agent1").get_attribute("transform") == "translate(125 75)"
    click("step")
    assert text("clock") == "06:47" and text("stove") == "Stove · A only"
    assert element("agent0").get_attribute("transform") == "translate(525 75)"
    element("minute").focus()
    page.keyboard.press("ArrowRight")
    assert text("clock") == "06:48"
    at(418)
    assert text("cash") == "150.43 kr" and text("stove") == "Stove free"
    at(435)
    assert text("title") == "Out on time"
    at(525)
    assert "Resident 310" in text("message") and "On shift" in text("people")
    assert element("agent0").get_attribute("visibility") == "hidden"
    click("talk")
    assert "Turned away" in text("people")
    layout()
    if width == 1280:
        assert page.evaluate("""() => {
            const $ = id => document.getElementById(id);
            for(let h=0;h<250;h++){
                $("home").value=h;
                $("home").dispatchEvent(new Event("change"));
                if($("clock").textContent!=="08:45" ||
                   !$("people").textContent.includes("Resident "+(h*2+1)) ||
                   $("cash").textContent!==document.querySelector("tr.current td:last-child").textContent)
                    return false;
            }
            return true;
        }""")
    element("home").select_option("0")
    assert text("mapTitle") == "Home 000"
    click("restart")
    assert not element("timeline").is_visible() and text("clock") == "06:45"
    exercise_bike(page, element, text, click, layout, at)
    compare_towns(element, text, click, layout, at, width)
    print("PASS", width, height, "both towns, talk, departure, walk, bike, visit, return, weekly wages")


def exercise_bike(page, element, text, click, layout, at):
    assert "A 75 min · B 45 min" in text("impact")
    element("bike").focus()
    page.keyboard.press("Space")
    assert text("cash") == "108.68 kr" and "A 45 min · B 30 min" in text("impact")
    click("bike")
    assert text("cash") == "108.68 kr"
    click("visit")
    assert text("cash") == "123.76 kr" and not element("bike").is_visible()
    click("return")
    assert element("bike").get_attribute("aria-pressed") == "true"
    click("talk")
    click("eventStep")
    assert text("clock") == "06:51" and "Warmth 7 · Trust 4" in text("people")
    at(420)
    assert "Cycling to work" in text("people")
    at(450)
    assert "Cycling to work" in text("people") and "On shift" in text("people")
    at(495)
    assert text("people").count("On shift") == 2
    at(525)
    assert "Resident 310" in text("message") and "Turned away" not in text("people")
    click("visit")
    assert "walking home" in text("people") and "Cycling" not in text("people")
    click("shift")
    assert "08:15" in text("message") and "-63.00 kr" in text("impact")
    assert text("cash") == "114.01 kr"
    click("visit")
    assert text("cash") == "231.43 kr" and "+18.00 kr" in text("impact")
    assert element("compareBody").locator("tr").count() == 4
    click("leave")
    assert text("cash") == "231.43 kr" and "-45.00 kr" in text("impact")
    assert "08:00" in text("message") and "Warmth 7" not in text("people")
    click("walk")
    assert text("cash") == "276.43 kr" and "08:30" in text("message")
    assert "Talking and walking" in text("message")
    click("talk")
    assert text("cash") == "213.43 kr" and "08:45" in text("message")
    click("bike")
    click("visit")
    click("tomorrow")
    click("visit")
    assert text("cash") == "224.93 kr" and "Warmth 7 · Trust 4" in text("people")
    click("week")
    assert text("cash") == "461.93 kr" and "+144.00 kr" in text("impact")
    assert text("clock") == "24:00" and element("week").is_disabled()
    assert "1050 minutes" in text("travel") and "91.00 kr" in text("travel")
    assert element("moves").locator("li").all_inner_texts() == [
        "Day 1 · Job 010 · 160 (080) → 260 (130)",
        "Day 5 · Job 011 · 061 (030) → 261 (130)",
        "Day 7 · Job 010 · 310 (155) → 260 (130)"]
    assert "76 of 250" in text("allReport")
    assert "Hunger" in text("people") and "Social need" in text("people")
    assert "398.93 kr" in text("allRows") and "461.93 kr" in text("allRows")
    visit_food(element, text, click, layout)
    assert element("days").locator("tr").count() == 7
    assert element("days").locator("tr td:nth-child(2)").all_inner_texts() == [
        "2", "1", "0", "1", "1", "1", "1"]
    assert element("affected").locator("button").all_inner_texts() == ["030","080","130","155"]
    layout()
    for home, bought, walked in [(30, "496.78", "559.78"), (80, "662.76", "725.76"),
                                 (155, "486.79", "549.79"), (130, "461.93", "317.93")]:
        element("affected").locator(f'button[value="{home}"]').click()
        assert text("cash") == bought + " kr"
        click("walk")
        assert text("cash") == walked + " kr" and text("clock") == "24:00"
        click("bike")
        assert text("cash") == bought + " kr"
        layout()
    click("leave")
    assert "+81.00 kr" in text("impact") and "Warmth 7" not in text("people")
    assert "160 (080)" not in text("moves") and element("moves").locator("li").count() == 2
    click("walk")
    assert text("cash") == "380.93 kr" and "1680 minutes" in text("travel")
    assert "Compared with walking, buying" in text("message")
    click("shift")
    assert element("room").is_visible() and text("cash") == "276.43 kr"
    click("restart")
    assert text("cash") == "153.68 kr" and element("walk").get_attribute("aria-pressed") == "true"
    assert not element("ledger").is_visible()


def visit_food(element, text, click, layout):
    assert text("allReport").count("2100") == 2
    click("food")
    assert element("home").input_value() == "71" and text("clock") == "24:00"
    rows = element("allRows").locator("tr")
    assert rows.count() == 3
    assert rows.first.locator("td").all_inner_texts()[2:4] == ["28", "12 / 13"]
    assert rows.last.locator("td").all_inner_texts() == [
        "All 250", "10", "27", "12 / 52", "635.31 kr"]
    assert "one fewer meal" in text("allNeeds")
    layout()
    click("food")
    assert element("home").input_value() == "130" and text("clock") == "24:00"


def compare_towns(element, text, click, layout, at, width):
    def town(idx):
        element("world").select_option(str(idx))
        layout()

    assert element("world").input_value() == "0"
    click("talk")
    at(465)
    assert element("trips").is_visible() and not element("flat").is_visible()
    assert "Due 08:45" in text("trips") and "Walking to work · 60 min left" in text("trips")
    click("step")
    assert text("clock") == "07:46" and "Walking to work · 59 min left" in text("trips")
    at(465)
    click("bike")
    assert "Due 08:15" in text("trips") and "Cycling to work · 30 min left" in text("trips")
    town(1)
    assert text("clock") == "07:45" and "Due 08:00" in text("trips")
    assert "Cycling to work · 15 min left" in text("trips") and "Arrived 07:15" in text("trips")
    click("leave")
    assert "Arrived 07:45" in text("trips")
    click("talk")
    click("walk")
    at(525)
    assert "360" in text("message") and "Arrived 08:15" in text("trips")
    assert text("people").count("On shift") == 2
    town(0)
    assert "Turned away" in text("people") and "Arrived 08:45" in text("trips")
    town(1)
    click("shift")
    assert text("cash") == "276.43 kr" and "-45.00 kr" in text("impact")
    click("visit")
    assert "09:30" in text("message") and text("cash") == "114.01 kr"
    click("bike")
    assert text("cash") == "114.01 kr" and "0.00 kr" in text("impact")
    click("visit")
    assert text("cash") == "231.43 kr" and "08:00" in text("message")
    click("week")
    assert text("cash") == "650.93 kr" and "+18.00 kr" in text("impact")
    assert "630 minutes" in text("travel")
    assert text("moves") == "Day 6 · Job 010 · 160 (080) → 260 (130)"
    assert "82 of 250" in text("allReport")
    assert "461.93 kr" in text("allRows") and "650.93 kr" in text("allRows")
    visit_food(element, text, click, layout)
    assert element("affected").locator("button").all_inner_texts() == ["080", "130"]
    assert element("days").locator("tr").nth(5).locator("td").last.inner_text() == "600.93 kr"
    click("visit")
    assert text("cash") == "536.76 kr" and "-63.00 kr" in text("impact")
    town(0)
    assert text("cash") == "662.76 kr" and text("clock") == "24:00"
    town(1)
    click("walk")
    assert text("cash") == "599.76 kr"
    click("visit")
    assert text("cash") == "632.93 kr" and "840 minutes" in text("travel")
    assert "Warmth 7" in text("people")
    if width == 1280:
        for home in range(250):
            element("home").select_option(str(home))
            assert text("cash") == element("days").locator("td").last.inner_text()
            assert text("cash") == element("compareBody").locator("tr.current td").last.inner_text()
    click("restart")
    assert text("clock") == "06:45" and "A 45 min · B 15 min" in text("impact")
    assert not element("trips").is_visible() and element("flat").is_visible()
    town(0)
    assert "A 75 min · B 45 min" in text("impact")


def main():
    from playwright.sync_api import sync_playwright

    if not __debug__:
        raise SystemExit("Run without -O so the checks are enabled.")
    html = generate()
    with sync_playwright() as p:
        browser = p.chromium.launch(executable_path=shutil.which("chromium"), headless=True)
        errors = []
        for width, height in [(320, 700), (390, 844), (1280, 800)]:
            page = browser.new_page(offline=True)
            page.on("pageerror", lambda e: errors.append("script"))
            page.on("request", lambda r: errors.append("request")
                    if r.url.startswith(("http:", "https:")) else None)
            exercise(page, html, width, height)
            page.close()
        browser.close()
        assert not errors, errors


if __name__ == "__main__":
    main()
