"""External exercise of the local Bevy build in Chromium with real keyboard and pointer events."""
import argparse
import json
import math
import os
import re
import statistics
import time
from pathlib import Path

from playwright.sync_api import sync_playwright


def stats(series):
    if not series:
        return {}
    s = sorted(series)
    return dict(n=len(s), median=round(statistics.median(s), 3),
                p95=round(s[math.ceil(len(s)*0.95)-1], 3),
                max=round(s[-1], 3), average=round(sum(s)/len(s), 3))


def memory():
    total = 0
    for p in Path("/proc").glob("[0-9]*/status"):
        try:
            data = p.read_text()
            if "chromium" in data.splitlines()[0].lower():
                total += int(re.search(r"\bVmRSS:\s+(\d+)", data)[1])
        except (FileNotFoundError, PermissionError, ProcessLookupError, TypeError):
            continue
    return total


class Visit:
    def __init__(self, page, folder):
        self.page = page
        self.start = time.perf_counter()
        self.folder = folder
        self.entries = []
        self.actions = []
        self.responses = []
        self.issues = []
        self.frames = []
        self.requests = []
        self.stamps = {}
        self.peak = 0
        page.on("console", lambda m: self.add(m.type, m.text))
        page.on("pageerror", lambda e: self.add("exception", str(e)))
        page.on("request", self.request)
        page.on("crash", lambda: self.add("crash", "Browser page crashed"))
        page.set_default_timeout(60000)
        page.add_init_script("""{
          const times = [];
          let last = 0;
          function tick(now) {
            if (last > 0 && times.length < 50000) times.push([now, now - last]);
            last = now;
            requestAnimationFrame(tick);
          }
          window.__visitFrames = times;
          requestAnimationFrame(tick);
        }""")

    def request(self, req):
        if not req.url.startswith(("file:", "data:", "blob:")):
            self.requests.append(req.url.split("?")[0][:160])

    def add(self, typ, message):
        message = re.sub(r"\x1b\[[0-9;]*m", "", message)[:3200].strip()
        self.entries.append([self.now(), typ, message])
        if (typ in ["exception", "error", "crash"] or "panicked" in message
                or "%cERROR%c" in message or "Caught rendering error" in message):
            self.issues.append(message)
        line = "[%7.2f] %s  %s" % (self.now(), typ, message)
        if "RUSTCITY" in message or typ in ["exception", "error", "crash"]:
            print(line[:620], flush=True)
        with (self.folder / "console.log").open("a", encoding="utf-8") as f:
            print(line, file=f)

    def now(self):
        return round(time.perf_counter() - self.start, 4)

    def poll(self, pattern, since=0, timeout=120):
        end = self.now() + timeout
        while self.now() < end:
            for stamp, typ, msg in self.entries[since:]:
                if re.search(pattern, msg):
                    return stamp
            if self.issues:
                raise RuntimeError(self.issues[-1][:450])
            self.page.wait_for_timeout(200)
            self.peak = max(memory(), self.peak)
        raise RuntimeError("no visible game response for " + pattern)

    def snap(self, name):
        self.page.screenshot(path=self.folder / (name + ".png"), timeout=160000)
        self.stamps[name] = self.now()
        self.peak = max(memory(), self.peak)
        print(f"Captured {name} at {self.now()}s", flush=True)

    def input(self, key, pattern="", after=0.5):
        before, stamp = len(self.entries), self.now()
        if isinstance(key, tuple):
            self.page.mouse.click(*key, delay=85)
        else:
            self.page.keyboard.press(key, delay=90)
        self.actions.append([stamp, key, pattern])
        if pattern:
            end = self.poll(pattern, since=before, timeout=55)
            self.responses.append(round((end-stamp)*1000, 2))
        elif after > 0:
            # A menu can take longer than the nominal pause to close on a
            # software renderer. Wait for the input to reach the game before
            # sending a shortcut to the next screen. Never retry a purchase.
            frames(self)
        self.page.wait_for_timeout(after*1000)

    def start_game(self, source, initial="RUSTCITY_SCENE", settle=4000):
        self.page.goto(source.resolve().as_uri(), wait_until="domcontentloaded", timeout=180000)
        self.stamps["dom"] = self.now()
        self.stamps["scene"] = self.poll(initial, timeout=180)
        self.page.wait_for_timeout(settle)
        deadline = self.now() + 130
        while self.now() < deadline:
            self.snap("opening")
            if (self.folder / "opening.png").stat().st_size > 125000:
                return
            if self.issues:
                raise RuntimeError(self.issues[-1][:450])
            self.page.wait_for_timeout(1800)
        raise RuntimeError("No detailed opening scene")

    def save_report(self):
        try:
            self.frames = self.page.evaluate("window.__visitFrames")
        except Exception as e:
            self.issues.append(str(e)[:300])
        after = self.stamps.get("scene", 0)*1000
        report = dict(timing_sec=self.stamps, interval_ms=stats([d for t, d in self.frames if t > after]),
                      key_to_console_ms=stats(self.responses), peak_chromium_rss_sum_kb=self.peak,
                      browser_intervals=self.frames, actions=self.actions, issues=self.issues, network=self.requests)
        text = json.dumps(report, ensure_ascii=False, indent=1)
        (self.folder/"visit.json").write_text(text+"\n", encoding="utf-8")
        print({k:v for k,v in report.items() if k not in ("browser_intervals", "actions", "issues")})
        print("Errors", len(self.issues))


def frames(v, count=2):
    v.page.evaluate("""n => new Promise((resolve) => {
      function next(){ if (--n <= 0) resolve(); else requestAnimationFrame(next); }
      requestAnimationFrame(next);
    })""", count)


def checkpoint(v, town, tick, label, take=True, variant="true"):
    v.input("v", after=.6)
    frames(v)
    if take: v.snap("checkpoint-" + label)
    v.input((676,462), f"intent=Save .*tick={tick} ", .4)
    key = "rustcity-" + ("island" if town == "RustCity" else "valley") + ".play"
    value = v.page.evaluate("key => localStorage.getItem(key)", key)
    assert value and len(value) < 2097152
    (v.folder / (label + ".play")).write_text(value)
    suffix = label if variant in {"payday","second"} else tick
    compare = v.folder.parent / 'exact' / f'{town}-{variant}-{suffix}.play'
    assert compare.read_bytes() == value.encode(), f"{town} {tick} doesn't match direct"
    print(f'Full direct save verified at {tick} for {town}', flush=True)


def restore(v, tick, label, member=1):
    v.input('l', after=.5)
    frames(v)
    v.snap('load-' + label)
    v.input((717 if member else 535,462), rf"intent=Load\({member}\).*tick={tick} .*member={member} ", 1.1)
    frames(v)
    v.snap('resumed-' + label)


def steps(v, begin, end):
    for tick in range(begin+1, end+1):
        v.input('Period', f'intent=Step.* tick={tick} ', .25)


def check_default(v, label):
    before = len(v.entries)
    v.input('Enter', after=.6)
    frames(v)
    v.snap('default-' + label)
    v.input('Escape', after=.55)
    frames(v)
    assert not [msg for _, _, msg in v.entries[before:] if 'intent=' in msg], label


def prove(v, town):
    island = town == 'RustCity'
    if not island:
        v.input('t', 'RUSTCITY_SCENE .*valley=true', 2)
        frames(v, 4)
        v.snap('valley')
    # Real pointer pick on a measured roof. Camera focus alone cannot enter a home.
    v.input((157,631), 'RUSTCITY_FOCUSED .*home=106', 1.1)
    frames(v)
    v.snap('target')
    v.input((718,365), r'RUSTCITY_PICK .*households=\[[^]]*106', 0.8)
    v.snap('residents')
    v.input((180,630) if island else 'Enter', 'intent=Enter.*home=106', 1)
    v.snap('room')
    v.input((930,407), 'Order.*Bike', 1)
    v.snap('decision')
    checkpoint(v, town, 27, 'inside')
    steps(v, 27, 28)
    for key in ('v','l'):
        v.input(key,after=.6)
        frames(v)
        v.input('Enter',after=.5)
        frames(v)
        slot = "rustcity-" + ("island" if island else "valley") + ".play"
        assert v.page.evaluate("key => localStorage.getItem(key)", slot).encode()==(v.folder/'inside.play').read_bytes()
    steps(v,28,29)
    restore(v, 27, 'routine')
    v.input((858,611), 'intent=Follow', .8)
    check_default(v, 'pre-bridge')
    steps(v, 27, 33)
    frames(v)
    v.snap('on-road')
    checkpoint(v, town, 33, 'cycling')
    steps(v, 33, 34)
    restore(v, 33, 'journey')
    v.input('f', 'intent=Follow', .6)
    steps(v, 33, 34)
    v.snap('after-ride')
    checkpoint(v, town, 34, 'continued', False)
    check_default(v, 'on-bridge')
    v.input((347,381), r'intent=Inspect .*resident: 213', .6)
    frames(v)
    v.snap('bridge')
    if not island:
        # The first crossing contains a tagged stair on each bank. Inspect the
        # two flights, the unrestricted footway in between, and both approaches.
        for i in range(7):
            v.input((201,580), 'intent=Inspect', .27)
            if i in (3,6):
                frames(v)
                v.snap('lower-' + str(i))
        for i in range(14):
            v.input((320,580), 'intent=Inspect', .27)
            if i in (6,10,13):
                frames(v)
                v.snap('higher-' + str(i))
        for _ in range(7):
            v.input((201,580), 'intent=Inspect', .27)
        frames(v)
    v.input((415,467), 'intent=Replay',.8)
    frames(v,6)
    v.snap('replaying')
    if island:
        # While the cursor is changing, focus Back to now, then move back
        # through the four active distance buttons to Stop replay.
        v.input('Tab',after=.2)
        frames(v)
        v.page.keyboard.down('Shift')
        try:
            for _ in range(5):
                v.input('Tab',after=.2)
                frames(v)
        finally:
            v.page.keyboard.up('Shift')
        frames(v,3)
        v.snap('replay-focus')
        v.input('Enter','intent=Inspect',.6)
    else:
        v.input('Space', 'intent=Inspect',.6)
    v.snap('replay-stopped')
    v.input('Escape', 'intent=Follow',.6)
    v.input((347,381), r'intent=Inspect .*resident: 213', .6)
    for label, x in [('left',201),('centre',320),('right',320),('across',320),('second',130)]:
        v.input((x,580 if label!='second' else 633), 'intent=Inspect', .3)
        v.snap('bridge-' + label)
    checkpoint(v, town, 34, 'still', False)
    v.input((390,630), 'intent=Follow', .6)
    steps(v, 34, 39)
    v.input('j', after=1)
    v.snap('hired')
    v.input((444,212), after=1)
    v.snap('desk')
    v.input('Escape',after=1)
    frames(v)
    v.input((1060,645), r'intent=Step.* tick=80 ', .8)
    frames(v)
    v.snap('evening')
    check_default(v, 'evening')
    v.input((358,315),after=.7)
    frames(v,3)
    v.snap('compare-shortcut')
    v.input('Escape',after=.6)
    frames(v)
    steps(v, 80, 84)
    checkpoint(v, town, 84, 'paid', False)
    v.input('j',after=.8)
    v.snap('wages')
    v.input((461,164),after=1)
    v.snap('compare')
    if island:
        v.input((245,608), 'intent=Visit.*home=56 member=0 ', .8)
        v.snap('affected')
        steps(v,84,85)
        v.input((279,644), 'intent=Enter.*home=106 member=1 ', .8)
        v.snap('returned')
        checkpoint(v, town, 85, 'returned', False, 'visit')
    else:
        v.input('Escape',after=.75)
    assert not any('RUSTCITY_REFUSED' in e[-1] for e in v.entries)
    assert any('RUSTCITY_BRIDGE' in e[-1] and 'on=true' in e[-1] for e in v.entries)


def read_queues(v, label, who=(444,212)):
    before = len(v.entries)
    v.input(who, after=.72)
    frames(v)
    v.snap(label + '-your-town')
    v.input('Tab', after=.3)
    frames(v)
    v.input('Enter', after=.8)
    frames(v)
    v.snap(label + '-unplayed')
    v.input((252,612), after=.7)
    frames(v)
    v.snap(label + '-again')
    assert not any('intent=' in m for _,_,m in v.entries[before:])


def second_purchase(v):
    town = 'RustCity'
    v.input('g', 'RUSTCITY_FOCUSED .*home=106', 1.1)
    frames(v)
    v.input((718,365), r'RUSTCITY_PICK .*households=\[[^]]*106', .7)
    v.input('Enter', 'intent=Enter.*home=106 ', .7)
    v.input('b', 'Order.*Bike', .65)
    frames(v)
    v.input((415,644),'intent=Step.*tick=80 home=106 ',.8)
    frames(v)
    v.input((902,556),after=.8)
    frames(v)
    v.snap('day-one')
    v.input((245,608),r'intent=Visit\(112\).*home=56 member=0 ',.9)
    frames(v)
    checkpoint(v,town,80,'evening',True,'second')
    frames(v)
    for buy in (False, True):
        if buy:
            # Start a clean process, leave just the actual saved checkpoint.
            count=len(v.entries)
            v.page.reload(wait_until='domcontentloaded',timeout=180000)
            v.poll('RUSTCITY_SCENE .*valley=false',since=count,timeout=180)
            frames(v,8)
            restore(v,80,'tove',member=0)
            v.input('b',r'Order.*Bike.*tick=80 home=56 member=0 ',.85)
            frames(v)
            v.snap('second-purchase')
        v.input((415,644),'intent=Step.*tick=123 home=56 member=0 ',.8)
        frames(v)
        v.input((415,644),'intent=Step.*tick=176 home=56 member=0 ',.8)
        frames(v)
        v.snap('with-purchase' if buy else 'kept')
    checkpoint(v,town,176,'acted',False,'second')
    frames(v)
    v.input((924,557),after=.8)
    frames(v)
    v.snap('no-orders')
    for case, point in [
            ('only-latest',(928,212)), ('still-latest',(453,166)),
            ('next',(679,611)), ('previous',(434,611)), ('all-again',(928,213))]:
        v.input(point,after=.7)
        frames(v)
        v.snap(case)
    v.input((224,611),r'intent=Visit\(12\).*home=6 member=0 ',.9)
    frames(v)
    v.snap('third-home')
    checkpoint(v,town,176,'third',False,'second')
    frames(v)
    v.input((279,645),'intent=Enter.*home=56 member=0 ',.9)
    frames(v)
    v.input('p','RUSTCITY_RESIDENTS .*tick=176 home=56 ',.6)
    frames(v,3)
    v.input((164+36*6,192+30*4),after=.8)
    frames(v)
    v.input('Enter',r'intent=Enter\(106\).*home=106 ',.8)
    v.input('1',r'intent=Member\(0\).*member=0 ',.6)
    frames(v)
    for tick in [219,272]:
        v.input((415,644),f'intent=Step.*tick={tick} home=106 ',.8)
        frames(v)
    v.snap('day-three')
    checkpoint(v,town,272,'day-three',False,'second')
    frames(v)
    v.input((916,558),after=.8)
    frames(v)
    v.snap('headline-worker')
    v.input('Escape',after=.65)
    v.input('j',after=.6)
    frames(v)
    v.input((910,211),after=.65)
    frames(v)
    v.snap('headline-desk')
    v.input((477,609),after=.75)
    frames(v)
    v.snap('headline-comparison')
    v.input((224,611),r'intent=Visit\(318\).*home=159 member=0 ',.85)
    frames(v)
    v.snap('sondre')
    assert not any('RUSTCITY_REFUSED' in e[-1] for e in v.entries)


def payday(v):
    town = "RustCity"
    v.input("g", "RUSTCITY_FOCUSED .*home=106", 1.1)
    frames(v)
    v.input((718,365), r"RUSTCITY_PICK .*households=\[[^]]*106", .7)
    v.input('Enter', 'intent=Enter.*home=106 ', .7)
    v.input('b', 'Order.*Bike', .7)
    v.input('f', 'intent=Follow', .5)
    steps(v,27,39)
    frames(v)
    v.input((1060,645),r'intent=Step.* tick=80 ',.8)
    steps(v,80,84)
    frames(v)
    v.snap('employed')
    v.input('Enter',after=.6)
    frames(v)
    v.snap('difference')
    v.input((245,608),'intent=Visit.*home=56 member=0 ', .8)
    frames(v)
    assert any('Visit(112)' in msg for _,_,msg in v.entries)
    v.snap('affected')
    checkpoint(v,town,84,'visited',False,'payday')
    v.input('j',after=.65)
    frames(v)
    v.snap('other-wages')
    read_queues(v, 'changed')
    v.input((461,164),after=.75)
    frames(v)
    v.snap('afford')
    v.input('Escape',after=.6)
    frames(v)
    v.input('b',r'Order.*Bike.*tick=84 home=56 member=0 ',.8)
    frames(v)
    v.snap('bought')
    checkpoint(v,town,84,'bought',False,'payday')
    steps(v,84,85)
    frames(v)
    v.input((279,644), 'intent=Enter.*home=106 member=1 ', .8)
    frames(v)
    v.snap('returned')
    checkpoint(v,town,85,'returned',False,'payday')
    steps(v,85,86)
    checkpoint_bytes = v.page.evaluate("localStorage.getItem('rustcity-island.play')")
    assert checkpoint_bytes.encode() == (v.folder/"returned.play").read_bytes()
    restore(v,85,'return')
    assert any(re.search(r'intent=Load\(1\).*tick=85 home=106 member=1 ',m) for _,_,m in v.entries)
    steps(v,85,86)
    checkpoint(v,town,86,'continued',False,'payday')
    frames(v)
    v.input((415,644),r'intent=Step.*tick=123 home=106 ',.9)
    steps(v,123,125)
    frames(v)
    v.snap('tomorrow')
    checkpoint(v,town,125,'tomorrow',False,'payday')
    # Check what persisted in the second household after the last direct match.
    frames(v)
    v.input((279,644),'intent=Enter.*home=56 ',.9)
    frames(v)
    v.snap('revisit')
    # Reopen day one from the next morning to find a workplace where
    # there really was a last-place tie but it changed neither paycheck.
    v.input('p','RUSTCITY_RESIDENTS .*tick=125 home=56 ',.7)
    frames(v,3)
    v.input((164+36*6,192), after=.8)
    frames(v)
    v.snap('unchanged-selected')
    v.input('Enter', r'intent=Enter\(6\).*home=6 ', .8)
    v.input('j',after=.65)
    frames(v)
    v.input((704,108),after=.8)
    frames(v)
    v.snap('unchanged-day')
    read_queues(v, 'unchanged', (913,212))
    assert not any('RUSTCITY_REFUSED' in e[-1] for e in v.entries)


def directory(v, town):
    from read_directory import read
    island = town == 'RustCity'
    if not island:
        v.input('t', 'RUSTCITY_SCENE .*valley=true', 2)
        frames(v, 4)
    v.input('g', 'RUSTCITY_FOCUSED .*home=106', 1.1)
    frames(v)
    v.input((718,365), r'RUSTCITY_PICK .*households=\[[^]]*106', .65)
    v.input('Enter', 'intent=Enter.*home=106 ', .8)
    v.input('b', 'Order.*Bike', .75)
    v.input('f', 'intent=Follow', .5)
    steps(v, 27, 33)
    checkpoint(v, town, 33, 'departure', False)
    slot = "rustcity-" + ("island" if island else "valley") + ".play"
    original = v.page.evaluate("key => localStorage.getItem(key)",slot)
    saves = []
    for key,n in [('0', 0),('2', 2),('a', 500)]:
        if n:
            v.page.evaluate("([k,s]) => localStorage.setItem(k,s)",[slot, original])
            restore(v,33,'before-'+key)
        v.input('p', 'RUSTCITY_RESIDENTS .*tick=33 home=106 ',.6)
        frames(v, 3)
        v.input(key, f'RUSTCITY_RESIDENTS .*requested={n} in_view={n}',.7)
        for tick in range(33,40):
            if tick>33:
                v.input('Period',f'RUSTCITY_RESIDENTS .*tick={tick} home=106 requested={n} in_view={n}', .5)
            if tick not in (33,34,35,39): continue
            frames(v, 3)
            name=f'portraits-{tick}-{n}'
            v.snap(name)
            read(v.folder / (name+'.png'),town,tick,n,106)
        v.input('Escape',after=.75)
        frames(v)
        checkpoint(v,town,39,'arrived-'+key,False)
        # Advance every person to payroll with the same projection setting.
        # On load the settled household is inside again, so follow explicitly.
        v.input('f','intent=Follow',.5)
        frames(v)
        v.input((1060,645),r'intent=Step.* tick=80 ',.8)
        steps(v,80,84)
        v.input('p',f'RUSTCITY_RESIDENTS .*tick=84 home=106 requested={n} in_view={n}',.6)
        frames(v,3)
        name=f'portraits-84-{n}'
        v.snap(name)
        read(v.folder/(name+'.png'),town,84,n,106)
        v.input('Escape',after=.7)
        frames(v)
        checkpoint(v,town,84,'wages-'+key,False)
        saves.append(tuple((v.folder/(stage+key+'.play')).read_bytes() for stage in ('arrived-','wages-')))
    assert saves[0]==saves[1]==saves[2]
    v.input('p','RUSTCITY_RESIDENTS .*tick=84 home=106 requested=500 in_view=500')
    frames(v, 3)
    # Click an actual portrait, change selection by keyboard, visit and keep playing.
    v.input((164+36*6,192+30*2), after=.8)
    frames(v)
    v.snap('pair-56')
    v.input('ArrowRight',after=.65)
    frames(v)
    v.snap('pair-57')
    v.input('Enter', r'intent=Enter\(57\).*home=57 ', .6)
    v.input('Period', r'intent=Step.*tick=85 home=57 ', .6)
    v.snap('pair-visit')
    assert not any('RUSTCITY_REFUSED' in e[-1] for e in v.entries)


def minimum(v):
    # Exercise the two-row navigation, both comparison scopes and the dated
    # morning clue at the smallest supported logical desktop size.
    assert v.page.viewport_size == {"width":748,"height":700}
    def see(name):
        frames(v,3)
        v.snap(name)
    v.input("g","RUSTCITY_FOCUSED .*home=106",1)
    v.input("r",r"RUSTCITY_PICK .*households=\[106\]",1)
    v.input("Enter","intent=Enter.*home=106 ",1)
    see("opening-home")
    v.input("b","Order.*Bike",1)
    v.input((193,624),r"intent=Step.*tick=80 ",1)
    see("evening")
    v.input((541,557))
    see("both-jobs")
    v.input((437,596))
    see("next")
    v.input((251,596))
    see("previous")
    v.input((123,596),"intent=Visit.*home=56 member=0 ",1)
    see("first-evening")
    v.input((193,624),r"intent=Step.*tick=123 ",1)
    see("morning")
    v.input("j")
    v.input((303,200))
    see("queue")
    v.input((156,600))
    see("queue-no-orders")
    v.input((349,600))
    see("one-job")
    v.input((635,198))
    see("one-job-last")
    v.input("Escape")
    v.input("2","intent=Member",.6)
    see("partner")
    v.input("1","intent=Member",.6)
    v.input("b","Order.*Bike",.6)
    v.input((193,624),r"intent=Step.*tick=176 ",1)
    v.input((541,557))
    v.input((635,198))
    see("second-evening")
    assert not any("RUSTCITY_REFUSED" in e[-1] for e in v.entries)

def compact(v):
    # At 768 x 900 the main modal is 724 x 582 with its origin at (22,165).
    def press(k, label):
        v.input(k,after=.6)
        frames(v)
        v.snap(label)
    v.input('j',after=.5)
    frames(v)
    v.snap('before-entry')
    v.input('Escape',after=.5)
    v.input('g','RUSTCITY_FOCUSED .*home=106',.62)
    v.input('r',r'RUSTCITY_PICK .*households=\[[^]]*106',.6)
    v.snap('roof')
    v.input('Enter','intent=Enter.*home=106 ',.7)
    v.input('b','Order.*Bike',.7)
    v.snap('home')
    steps(v,27,28)
    press('j','journal')
    press((613,255),'minutes')
    press((450,255),'orders')
    v.input('Escape',after=.5)
    v.input('f','intent=Follow',.7)
    steps(v,28,34)
    v.snap('follow')
    press((371,499),'bridge')
    v.input('Escape','intent=Follow',.7)
    v.input((679,826),'intent=Step.*tick=80 ',.6)
    steps(v,80,84)
    press('j','paid')
    press((322,303),'desk')
    press((296,255),'compare')
    v.input('Escape',after=.5)
    press('p','all')
    press((73+26*6+13,268+25*2+12),'pair')
    v.input('Enter',r'intent=Enter\(56\).*home=56 ',.6)
    v.snap('neighbour')
    press('k','options')
    press((490,530),'larger')
    v.input('Escape',after=.6)
    v.snap('large-home')
    v.input('t','RUSTCITY_SCENE .*valley=true',1)
    frames(v,4)
    v.snap('valley')
    assert not any('RUSTCITY_REFUSED' in e[-1] for e in v.entries)

def social(v,town):
    valley=town=="LongyearCity"
    if valley:
        v.input('t','RUSTCITY_SCENE .*valley=true',1.4)
        frames(v,3)
    slot="rustcity-"+("valley" if valley else "island")+".play"
    def read():
        return v.page.evaluate("k=>localStorage.getItem(k)",slot)
    def other_writer(text):
        v.page.evaluate("([k,t])=>localStorage.setItem(k,t)",[slot,text])
    def expected(t):
        return (v.folder.parent/'social'/f'{town}-33-{t}.play').read_text()
    def visit(home,first=False):
        v.input('p','RUSTCITY_RESIDENTS .*in_view=500',.8)
        frames(v)
        v.input((164+36*(home%25),192+30*(home//25)),after=.55)
        frames(v)
        if first:
            v.input('Enter',f'RUSTCITY_FOCUSED .*home={home}',.7)
            v.input('r',rf'RUSTCITY_PICK .*households=\[[^]]*{home}',.5)
        v.input('Enter',rf'intent=Enter\({home}\).*home={home} ',.7)
        frames(v)
    def save(t):
        v.input('v',after=.5)
        frames(v)
        v.input((676,462),f'intent=Save .*tick={t} ',.5)
        assert read()==expected(t),f'{t} disagrees with direct'
        (v.folder/f'quarter-{t}.play').write_text(read())
        print('Direct play bytes match',town,t,flush=True)

    visit(33,True)
    v.snap('morning')
    v.input((1033,532),r'Order\(Plan\(1, Talk\)\)',.6)
    v.snap('waiting')
    visit(106)
    # A second writer changes storage while the dialog is open.
    # Exercise both the empty-slot Enter default and explicit existing targets.
    assert read() is None
    for kind,t,button in [('v',28,'Enter'),('v',29,(676,462)),('l',30,(676,462))]:
        v.input(kind,after=.55)
        frames(v)
        other_writer(expected(t))
        v.input(button,'RUSTCITY_REFUSED.*tick=27.*save changed',.6)
        assert read()==expected(t)
    v.snap('conflict')
    save(27)
    steps(v,27,28)
    restore(v,27,'pending')
    steps(v,27,28)
    save(28)
    steps(v,28,29)
    visit(33)
    v.snap('returned')
    save(29)
    v.input('j',after=.65)
    frames(v)
    v.snap('completed')
    v.input((444,163),after=.7)
    frames(v)
    v.snap('difference')
    v.input('Escape',after=.6)
    count=len(v.entries)
    v.page.reload(wait_until='domcontentloaded',timeout=180000)
    v.poll('RUSTCITY_SCENE .*valley=false',since=count,timeout=180)
    frames(v,6)
    if valley:
        v.input('t','RUSTCITY_SCENE .*valley=true',1.4)
        frames(v,3)
    restore(v,29,'fresh-page')
    steps(v,29,30)
    save(30)
    v.input((410,646),'intent=Step.*tick=80 ',.6)
    steps(v,80,84)
    save(84)
    v.input('j',after=.5)
    frames(v)
    v.input((444,163),after=.7)
    frames(v)
    v.snap('evening')
    assert len([e for e in v.entries if 'RUSTCITY_REFUSED' in e[-1]])==3

def fly(v):
    def no_cast(since):
        frames(v, 3)
        attempts = [m for _,_,m in v.entries[since:]
                    if re.search('RUSTCITY_PICK|RUSTCITY_MISS|intent=Enter',m)]
        assert not attempts, attempts

    def hold(keys, count=4):
        for key in keys:
            v.page.keyboard.down(key)
        try:
            frames(v,count)
        finally:
            for key in keys:
                v.page.keyboard.up(key)
        frames(v)

    def focus():
        v.input('g','RUSTCITY_FOCUSED .*home=106',.5)
        frames(v)

    start=len(v.entries)
    hold(['Shift','w','q'])
    v.snap('lower')
    hold(['d','e','ArrowRight'])
    v.snap('turn')
    v.page.mouse.wheel(0,-200)
    frames(v,3)
    v.snap('wheel')
    no_cast(start)
    v.input((1075,650),'intent=Fly',.4)
    frames(v,4)
    v.snap('overview')
    v.page.mouse.move(718,365)
    v.page.mouse.down()
    frames(v)
    start=len(v.entries)
    focus()
    v.page.mouse.up()
    no_cast(start)
    v.snap('marked')
    v.input((718,365),r'RUSTCITY_PICK .*households=\[106\]',.55)
    v.snap('hit')
    # Actual gesture over a roof, followed by a click over open water.
    start=len(v.entries)
    v.page.mouse.down()
    frames(v)
    v.page.mouse.move(808,427,steps=7)
    v.page.mouse.up()
    no_cast(start)
    v.snap('drag')
    focus()
    v.input((718,365),r'RUSTCITY_PICK .*households=\[106\]',.55)
    v.input((303,130),'RUSTCITY_MISS',.55)
    v.snap('miss')
    for i,pos in enumerate([(1061,360),(497,507),(902,83)]):
        since = len(v.entries)
        v.input(pos,'RUSTCITY_(PICK|MISS)',.5)
        if any(re.search(r'RUSTCITY_PICK .*homes=0 ',m) for _,_,m in v.entries[since:]):
            v.snap('empty')
            break
        v.snap('nearby-'+str(i))
    else:
        raise AssertionError('No unoccupied building among these picks')
    v.input((718,365),r'RUSTCITY_PICK .*households=\[106\]',.5)
    v.page.mouse.down()
    frames(v)
    start=len(v.entries)
    v.input('t','RUSTCITY_SCENE .*valley=true',1)
    v.page.mouse.up()
    no_cast(start)
    v.snap('new-scene')
    focus()
    v.input((718,365),r'RUSTCITY_PICK .*homes=4 households=\[0, 106, 158, 210\]',.55)
    v.snap('shared')
    v.input((205,582),r'intent=Enter\(158\).*home=158 ',.55)
    v.snap('neighbor')
    steps(v,27,28)
    v.input('t','RUSTCITY_SCENE .*valley=false',.9)
    frames(v,3)
    v.snap('original-clock')
    v.input('t','RUSTCITY_SCENE .*valley=true',.9)
    frames(v,3)
    v.snap('parked-clock')
    assert not any('RUSTCITY_REFUSED' in m for _,_,m in v.entries)


def occlusion(v):
    """Check following through a roof with both display options on."""
    v.input('k',after=.5)
    frames(v,3)
    v.input((446,443),'intent=Reduced',.5)
    frames(v)
    v.input((698,436),after=.8)
    frames(v,3)
    v.snap('options')
    v.input((595,217),'RUSTCITY_SCENE .*valley=true',2)
    frames(v,5)
    v.input('g','RUSTCITY_FOCUSED .*home=106',.8)
    frames(v,3)
    v.input('r',r'RUSTCITY_PICK .*households=\[0, 106',.8)
    frames(v,3)
    v.snap('families')
    v.input((243,486),'intent=Enter.*home=0 ',.7)
    frames(v,3)
    v.input((842,502),r'Order\(OnTime\(1\)',.7)
    frames(v)
    v.snap('priority')
    steps(v,27,29)
    v.input('f','intent=Follow.*member=1 ',.4)
    steps(v,29,30)
    frames(v,3)
    v.snap('follow')
    v.input((382,370),r'intent=Inspect .*resident: 1,',.45)
    frames(v,3)
    v.snap('bridge')
    v.input((415,456),r'intent=Replay .*resident: 1,',.1)
    for t in range(6):
        frames(v,2)
        v.snap('roof-'+str(t))
    v.input((386,630),after=.7)
    frames(v,2)
    v.snap('resumed')
    v.input((1070,638),r'intent=Step.*tick=80 home=0 ',.7)
    frames(v,3)
    v.snap('evening')
    v.input((89,633),'intent=Enter.*home=0 ',.6)
    frames(v,3)
    v.snap('home')
    v.input('t','RUSTCITY_SCENE .*valley=false',1.2)
    frames(v,4)
    v.input('t','RUSTCITY_SCENE .*valley=true',1.2)
    frames(v,4)
    v.snap('return')
    assert not any('RUSTCITY_REFUSED' in m for _,_,m in v.entries)

def two_jobs(v):
    # Repeat the player's decisions. Returning to the page that was left
    # should allow the intended visit directly from the second row.
    city = "RustCity"

    def see(label):
        frames(v, 3)
        v.snap(label)

    v.input("u")
    v.input((729,316), "RUSTCITY_FOCUSED .*home=107", 1)
    v.input("r", r"RUSTCITY_PICK .*households=\[107\]", 1)
    v.input("Enter", r"intent=Enter.*home=107 ", 1)
    see("mats")
    v.input("1", "intent=Member.*member=0 ", .6)
    v.input((933,407), "Order.*Bike", .6)
    v.input("2", "intent=Member.*member=1 ", .6)
    v.input((851,488), r"Order.*OnTime\(1\)", .6)
    v.input((415,644), "intent=Step.*tick=80 home=107 ", .8)
    v.input("j")
    v.input((940,214))
    see("arrival")
    v.input((935,614))
    see("outsiders")
    v.input((229,617))
    see("other-queue")
    v.input((711,617))
    see("other-first")
    v.input((229,617))
    see("returned")
    v.input((919,382), r"intent=Visit\(20\).*home=10 member=0 ", .8)
    see("sander")
    checkpoint(v, city, 80, "visited", False, "choice")
    count = len(v.entries)
    v.page.reload(wait_until="domcontentloaded", timeout=180000)
    v.poll("RUSTCITY_SCENE .*valley=false", since=count, timeout=180)
    frames(v, 8)
    restore(v, 80, "ola")
    v.input("1", "intent=Member.*member=0 ", .6)
    see("tie")
    v.input("2", "intent=Member.*member=1 ", .6)
    see("full")
    v.input("f", "intent=Follow.*member=1 ", .6)
    see("full-following")
    restore(v, 80, "sander", member=0)
    v.input("2", "intent=Member.*member=1 ", .6)
    v.input((415,644), "intent=Step.*tick=123 home=10 ", .8)
    see("morning-ola")
    v.input("1", "intent=Member.*member=0 ", .6)
    see("morning-sander")
    v.input("b", "Order.*Bike", .6)
    v.input((415,644), "intent=Step.*tick=176 home=10 ", .8)
    checkpoint(v, city, 176, "day-two", False, "choice")
    v.input((920,555))
    see("since-first")
    v.input((930,213))
    see("last-purchase")
    v.input("Escape")
    v.input("t", "RUSTCITY_SCENE .*valley=true", 1)
    frames(v, 5)
    v.input("t", "RUSTCITY_SCENE .*valley=false", 1)
    frames(v, 5)
    v.input("h", r"intent=Enter\(10\).*tick=176 home=10 member=0 ", .6)
    see("returned-to-sander")
    assert not any("RUSTCITY_REFUSED" in m for _,_,m in v.entries)


def visitP(v,home,first=False):
    v.input('p','RUSTCITY_RESIDENTS .*in_view=500',.55)
    frames(v)
    v.input((164+36*(home%25),192+30*(home//25)),after=.55)
    frames(v)
    if first:
        v.input('Enter',f'RUSTCITY_FOCUSED .*home={home}',.8)
        v.input('r',rf'RUSTCITY_PICK .*households=\[[^]]*{home}',.65)
    v.input('Enter',rf'intent=Enter\({home}\).*home={home} ',.65)
    frames(v)

def returning(v,town):
    valley=town=='LongyearCity'
    if valley:
        v.input('t','RUSTCITY_SCENE .*valley=true',1.6)
        frames(v,3)
    slot="rustcity-"+("valley" if valley else "island")+".play"
    def check(t):
        v.input('v',after=.6)
        frames(v)
        v.input((676,462),f"intent=Save .*tick={t} ",.55)
        val=v.page.evaluate("k=>localStorage.getItem(k)",slot)
        (v.folder/f'tick-{t}.play').write_text(val)
        assert val==Path('/spot',f'{town}-together-{t}.play').read_text(),f'Different direct and browser saves at {t}'
        print('Matched full direct bytes',town,t,flush=True)
    visitP(v,106,True)
    v.snap('first-room')
    visitP(v,129)
    v.snap('visit')
    v.input('y',after=.7)
    v.snap('choose')
    v.input((573,169),r'Order\(Priority\(Together\)\)',.7)
    v.snap('goal')
    v.input((279,644),r'intent=Enter\(106\).*home=106 ',.7)
    check(27)
    steps(v,27,28)
    check(28)
    steps(v,28,29)
    restore(v,28,'conversation')
    steps(v,28,30)
    check(30)
    v.input((415,644),r'intent=Step.* tick=80 ',1.1)
    restore(v,30,'trip')
    v.input((415,644),r'intent=Step.* tick=80 ',1.1)
    v.snap('elsewhere')
    v.input((279,644),r'intent=Enter\(129\).*home=129 ',.85)
    v.snap('return')
    v.input((169,195),after=.7)
    v.snap('story')
    v.input((902,622),after=1.4)
    v.snap('compare')
    v.input('Escape')
    check(80)
    restore(v,80,'evening')
    v.input('y')
    v.snap('restored')
    v.page.set_viewport_size({'width':748,'height':700})
    frames(v,5)
    v.snap('minimum')
    v.input('Escape')
    v.snap('return-small')
    v.page.set_viewport_size({'width':1152,'height':720})
    frames(v,5)
    v.input('y',after=.7)
    if valley:
        v.input((912,558),after=.8)
        v.snap("real-arrivals")
        v.input('Escape')
        return
    v.input((915,560),r'intent=Visit\(58\).*home=29 member=0 ',.7)
    v.snap('last-hire')
    v.input('y')
    v.snap('other-morning')
    v.input('Escape')
    v.input((279,644),r'intent=Enter\(129\).*home=129 ',.8)
    for day in [2,3,4]:
        start=(day-1)*96+27
        v.input((415,644),rf'intent=Step.* tick={start} ',.8)
        v.snap(f'morning-{day}')
        v.input((279,644),r'intent=Enter\(29\).*home=29 ',.85)
        v.input((415,644),rf'intent=Step.* tick={start+53} ',1.3)
        v.input((279,644),r'intent=Enter\(129\).*home=129 ',.7)
        v.snap(f'return-{day}')
        v.input('y')
        v.snap(f'day-{day}')
        if day==4:
            for back in [3,2,1]:
                v.input((846,254))
                v.snap(f'history-{back}')
        v.input('Escape')
    v.input('v')
    frames(v)
    v.input((676,462),'intent=Save .*tick=368 ',.65)
    val=v.page.evaluate("k=>localStorage.getItem(k)",slot)
    (v.folder/'four-days.play').write_text(val)
    restore(v,368,'four-days')
    v.input('y')
    for _ in range(3):
        v.input((846,254))
    v.snap('day-one-restored')

def unprompted(v):
    visitP(v,23,True)
    v.snap('before')
    v.input('y')
    v.snap('refusal')
    v.input('Escape')
    visitP(v,33)
    steps(v,27,28)
    v.snap('unseen')
    v.input('y')
    v.snap('other-choice')
    v.input('Escape')
    v.input((279,644),r'intent=Enter\(23\).*home=23 ',.75)
    v.snap('return')
    v.input('y')
    v.snap('later')
    v.input('Escape')
    v.input('v')
    frames(v)
    v.input((676,462),"intent=Save .*tick=28 ",.5)
    val=v.page.evaluate("()=>localStorage.getItem('rustcity-island.play')")
    (v.folder/'autonomous.play').write_text(val)
    assert all(' select ' in line for line in val.splitlines()[2:-1])
    assert val==Path('/spot/RustCity-reconsider-28.play').read_text()
    print('Only navigation before return, direct bytes match',flush=True)

def week(v):
    """Replay the second player's simulation orders. Replace play/pause with one step."""
    def jump(tick):
        v.input((776,44))
        v.input((540,345 if tick%96==27 else 404),rf'intent=Step.* tick={tick} ',.8)
    def back(home):
        v.input((289,650),rf'intent=Enter\({home}\).*home={home} ',.75)
    def goal(x,kind):
        v.input('y')
        v.input((x,169),rf'Order\(Priority\({kind}\)\)',.7)
    visitP(v,106,True)
    goal(890,'Breakfast')
    v.input('f','intent=Follow')
    v.input('h','intent=Enter')
    steps(v,27,28)
    v.input('b','Order.*Bike')
    visitP(v,8)
    goal(573,'Together')
    steps(v,28,34)
    back(106)
    v.snap('first-return')
    v.input('f','intent=Follow')
    steps(v,34,35)
    v.input('h','intent=Enter')
    jump(48)
    v.input('y')
    v.input((902,622),after=1.25)
    v.snap('day-one-job')
    v.input((240,604),r'intent=Visit\(112\).*home=56 ',.75)
    goal(573,'Together')
    v.input('b','Order.*Bike')
    back(106)
    v.input((414,644),r'intent=Step.* tick=80 ',.8)
    v.input((414,644),r'intent=Step.* tick=123 ',.8)
    jump(144)
    back(56)
    v.snap('day-two')
    v.input('y')
    v.snap('day-two-story')
    v.input((902,622),after=1.25)
    v.input((908,211),after=1.25)
    v.snap('different-ida')
    v.input((240,604),r'intent=Visit\(12\).*home=6 ',.75)
    jump(219)
    v.input('2',r'intent=Member')
    jump(240)
    back(56)
    back(6)
    jump(315)
    jump(336)
    back(56)
    v.input((414,644),r'intent=Step.* tick=368 ',.8)
    back(6)
    jump(411)
    jump(432)
    back(56)
    v.snap('day-five')
    back(6)
    jump(507)
    jump(603)
    jump(624)
    back(56)
    v.snap('long-return')
    v.input('y')
    v.snap('highlight')
    v.input((940,291))
    v.snap('highlight-later')
    v.input((946,255))
    v.snap('day-seven')
    v.input('Escape')
    v.input('v',after=.6)
    frames(v)
    v.input((676,462),r'intent=Save .*tick=624 ',.65)
    val=v.page.evaluate("()=>localStorage.getItem('rustcity-island.play')")
    (v.folder/'seven-days.play').write_text(val)
    restore(v,624,'week',member=0)
    v.input('y')
    v.snap('restored-highlight')
    v.input('Escape')
    visitP(v,106)
    v.snap('home-again')
    v.input('y')
    v.snap('breakfast')
    assert not any("RUSTCITY_REFUSED" in m for _,_,m in v.entries)

def neighbours(v):
    """Use the third player's decisions in LongyearCity, including the fork on load."""
    def jump(tick):
        v.input((414,644),rf'intent=Step.* tick={tick} ',.85)
    def back(home):
        v.input((289,644),rf'intent=Enter\({home}\).*home={home} ',.75)
    def save(t,label):
        v.input('v',after=.65)
        frames(v)
        v.input((680,462),rf'intent=Save .*tick={t} ',.65)
        val=v.page.evaluate("()=>localStorage.getItem('rustcity-valley.play')")
        assert val.startswith('RustCity-play 1\nLongyearCity ')
        (v.folder/(label+'.play')).write_text(val)
    v.input('t','RUSTCITY_SCENE .*valley=true',1.6)
    frames(v,5)
    visitP(v,106,True)
    v.input('y')
    v.input((949,621))
    v.input((974,108))
    v.input((280,644))
    v.snap('help')
    v.input('Escape')
    v.input('b','Order.*Bike')
    v.input('y')
    v.input((881,173),r'Order\(Priority\(Breakfast\)\)')
    v.input((1026,529),'RUSTCITY_REFUSED .*No six minutes together')
    v.snap('no-overlap')
    v.input('y')
    v.input((934,616),after=1.15)
    v.input((250,604),r'intent=Visit\(17\).*home=8 ')
    v.input('y')
    v.input((556,166),r'Order\(Priority\(Together\)\)')
    steps(v,27,31)
    back(106)
    v.input('y')
    v.snap('breakfast')
    v.input('Escape')
    steps(v,31,33)
    v.input('f','intent=Follow')
    v.snap('road')
    save(33,'liv')
    steps(v,33,34)
    v.input((949,651),r'intent=Enter\(8\)')
    v.input('y')
    v.snap('miss')
    v.input('Escape')
    steps(v,34,38)
    back(106)
    v.input('y')
    v.input((918,619),after=1.05)
    v.input((243,611),r'intent=Visit\(17\)')
    restore(v,33,'liv')
    v.input('f','intent=Follow')
    v.snap('road-after-load')
    v.input((937,643),r'intent=Enter\(8\)')
    v.input((1031,526),r'intent=Order\(Plan\(1, Talk\)\)')
    back(106)
    v.input('f','intent=Follow')
    steps(v,33,34)
    v.input((947,647),r'intent=Enter\(8\)')
    v.input('y')
    v.snap('suggestion')
    v.input('Escape')
    steps(v,34,38)
    v.input('y')
    v.input((925,619),after=1.1)
    v.input((922,210),after=1.1)
    v.snap('last-order')
    v.input((243,608),r'intent=Visit\(115\)')
    back(8)
    jump(80)
    visitP(v,106)
    jump(123)
    back(8)
    jump(176)
    v.input('j')
    v.snap('two-days')
    v.input('Escape')
    jump(219)
    back(106)
    steps(v,219,223)
    back(8)
    v.input('y')
    v.snap('day-three')
    v.input('Escape')
    for tick in [272,315,368,411,464,507]:
        jump(tick)
    v.input('y')
    v.snap('own-idea')
    v.input((919,619),after=1.15)
    v.snap('same-choice')
    v.input('Escape')
    jump(560)
    v.input('j')
    v.snap('day-six')
    v.input('Escape')
    save(560,'later')
    assert sum('RUSTCITY_REFUSED' in m for _,_,m in v.entries) == 1

def sequence(v, case):
    if case == "neighbours":
        return neighbours(v)
    if case == "week":
        return week(v)
    if case.startswith("returning-"):
        return returning(v,case.removeprefix("returning-"))
    if case == "unprompted":
        return unprompted(v)
    if case == "choice":
        return two_jobs(v)
    if case == "minimum":
        return minimum(v)
    if case == "second":
        return second_purchase(v)
    if case == "payday":
        return payday(v)
    if case == 'occlusion':
        return occlusion(v)
    if case == 'fly':
        return fly(v)
    if case.startswith("social-"):
        return social(v,case.removeprefix("social-"))
    if case == "compact":
        return compact(v)
    if case.startswith("directory-"):
        return directory(v,case.removeprefix('directory-'))
    if case in ["RustCity","LongyearCity"]:
        return prove(v,case)
    if case == "towns":
        v.input("t", "RUSTCITY_SCENE .*valley=true", 3)
        v.snap("valley")
        return
    if case == "first":
        v.input("g", "intent=Focus", 3.1)
        v.snap("find")
        v.input("r", "RUSTCITY_PICK", 1)
        v.snap("pick")
        v.input("Enter", "intent=Enter", 2)
        v.snap("home")
        v.input("b", "Order\\(Bike", 1)
        v.snap("bike")
        v.input("f", "intent=Follow", 1.6)
        v.snap("follow")
        for i in range(1, 13):
            v.input("Period", "intent=Step", 0.5)
            if i in (4, 5, 6, 7, 8, 10, 12):
                v.snap(f"go-{27+i}")
        v.input("j", after=1)
        v.snap("journal")
    if case == "gallery":
        v.input("g", "intent=Focus", 3)
        v.snap("find")
        v.input("r", "RUSTCITY_PICK", 1)
        v.snap("pick")
        v.input("Enter", "intent=Enter", 1)
        v.snap("home")
        for key, name in [("k","options"), ("u","directory"), ("j","journal"), ("v","save")]:
            v.input(key, after=0.9)
            v.snap(name)
            v.input("Escape", after=0.55)


def launch(p):
    if os.getenv("DISPLAY"):
        return p.chromium.launch(executable_path="/usr/bin/chromium", headless=False,
                                 args=["--use-gl=angle", "--use-angle=gl", "--enable-gpu",
                                       "--ignore-gpu-blocklist", "--disable-dev-shm-usage",
                                       "--ozone-platform=x11", "--disable-features=Vulkan",
                                       "--no-first-run", "--disable-background-networking"])
    return p.chromium.launch(executable_path="/usr/bin/chromium", headless=True,
                             args=["--use-gl=angle", "--use-angle=swiftshader",
                                   "--enable-unsafe-swiftshader", "--disable-dev-shm-usage",
                                   "--no-first-run", "--disable-background-networking",
                                   "--disable-extensions", "--no-default-browser-check"])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("page", type=Path)
    parser.add_argument("path", type=Path)
    parser.add_argument("case", choices=["neighbours","week","returning-RustCity","returning-LongyearCity","unprompted","boot", "towns", "first", "gallery","RustCity","LongyearCity",
                                        "directory-RustCity","directory-LongyearCity","compact","minimum",
                                        "social-RustCity","social-LongyearCity","fly","occlusion","payday","second","choice"])
    parser.add_argument("--width", type=int, default=1280)
    parser.add_argument("--height", type=int, default=800)
    parser.add_argument("--settle", type=int, default=4000)
    args = parser.parse_args()
    args.path.mkdir(exist_ok=False, parents=True)
    with sync_playwright() as p:
        b = launch(p)
        try:
            print("Chromium", b.version)
            context = b.new_context(viewport={"width": args.width, "height": args.height},
                                    offline=True, reduced_motion="no-preference")
            v = Visit(context.new_page(), args.path)
            try:
                v.start_game(args.page, settle=args.settle)
                sequence(v, args.case)
                if v.issues or v.requests:
                    raise RuntimeError("Check console and any network attempts")
            except Exception:
                try:
                    v.snap("failed")
                except Exception:
                    pass
                raise
            finally:
                v.save_report()
        finally:
            b.close()


if __name__ == "__main__":
    main()
