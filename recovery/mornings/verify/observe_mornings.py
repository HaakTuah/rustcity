"""Observe ordinary native game windows on our private offline X server."""
import ctypes as ct
from pathlib import Path
import os, sys, re, time, subprocess, json
from PIL import Image
from read_directory import read as read_people

if os.getenv("DISPLAY") != ":89" or not Path("/work/xorg.conf").is_file():
    raise SystemExit("Requires the isolated test display")
x = ct.CDLL("libX11.so.6")
test = ct.CDLL("libXtst.so.6")
x.XOpenDisplay.restype = ct.c_void_p
x.XStringToKeysym.restype = ct.c_ulong
d = ct.c_void_p(x.XOpenDisplay(None))
assert d
out = Path('/out') / sys.argv[2]
out.mkdir(exist_ok=False)
os.chdir(out)
start=time.monotonic()
def now(): return round(time.monotonic() - start, 3)
log = out / "client.log"
log.touch()
proc = subprocess.Popen([sys.argv[1],"--frame-times"], stdout=log.open("ab"), stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL)
stamps = {}
rss = 0
def check():
    global rss
    assert proc.poll() is None, log.read_text()[-550:]
    status = Path(f"/proc/{proc.pid}/status").read_text()
    rss=max(rss,int(re.search(r'VmHWM:\s+(\d+)',status)[1]))
def wait_for(pattern,timeout=160,after=0):
    end = now() + timeout
    while now()<end:
        check()
        m=re.search(pattern,log.read_text()[after:])
        if m: return m[0]
        time.sleep(.18)
    raise RuntimeError(f'no action {pattern}. '+log.read_text()[-420:])
def frames(n,timeout=110):
    # The client may process two key presses in a single update when the
    # display is slow. Wait for fresh Bevy frames, never reissue a command.
    end=now()+timeout
    with log.open('rb') as stream:
        stream.seek(0,2)
        buffer=b''
        while now()<end:
            check()
            buffer+=stream.read()
            if buffer.count(b'RUSTCITY_FRAME ms=')>=n:
                return
            time.sleep(.11)
    raise RuntimeError(f'no progress waiting for {n} rendered frames')

def pixels(path):
    with Image.open(path) as image:
        return image.convert('RGB')

def visible(dest,previous,people,paper):
    # PNG timestamps can differ for the same frame. Inspect actual pixels.
    image=pixels(dest)
    if previous is not None and image.tobytes()==previous:
        return False
    if paper:
        # In this 1280 x 800 test the journal covers most of the center.
        center=image.crop((256,160,1024,610))
        colors=center.getcolors(center.width*center.height)
        surface=sum(count for count,rgb in colors
                    if all(abs(a-b)<=4 for a,b in zip(rgb,(255,247,223))))
        if surface<center.width*center.height//2:
            return False
    if people:
        try:
            read_people(dest,*people)
        except AssertionError:
            return False
    return True

def snap(title,minimum=50000,seconds=200,changed_from=None,people=None,paper=False):
    dest=out/(title+'.png')
    previous=pixels(out/(changed_from+'.png')).tobytes() if changed_from else None
    until=now()+seconds
    frames(5)
    while now()<until:
        check()
        subprocess.run(['/usr/bin/import-im7.q16','-window','root',str(dest)],check=True,timeout=50)
        if dest.stat().st_size>minimum and visible(dest,previous,people,paper):
            stamps[title]=now()
            print('Capture',title,now(),dest.stat().st_size,flush=True)
            return
        frames(2)
    raise RuntimeError(f'no complete frame {title}')
def key(name,pattern="",delay=1.6):
    before=len(log.read_text())
    sym=x.XStringToKeysym(name.encode())
    code=x.XKeysymToKeycode(d,sym)
    assert code
    for v in (1,0):
        test.XTestFakeKeyEvent(d,code,v,0)
        x.XFlush(d)
        time.sleep(.17)
    if pattern: print(name,wait_for(pattern,after=before),now(),flush=True)
    else: frames(3)
    time.sleep(min(delay,.35))
def click(px,py,pattern="",delay=2):
    before=len(log.read_text())
    test.XTestFakeMotionEvent(d,-1,px,py,0)
    x.XFlush(d)
    frames(2)
    for v in (1,0):
        test.XTestFakeButtonEvent(d,1,v,0)
        x.XFlush(d)
        time.sleep(.23)
    if pattern: print(px,py,wait_for(pattern,after=before),now(),flush=True)
    else: frames(3)
    time.sleep(min(delay,.4))
def commute(town,first):
    key('f','intent=Follow')
    for tick in range(first+1,35):
        key('period',f'intent=Step.* tick={tick} ',.3)
    snap(town+'-near')
    key('Return',delay=3)
    snap(town+'-record',changed_from=town+'-near',paper=True)
    key('Escape')
    click(347,461, 'intent=Inspect .*resident: 213')
    snap(town+'-bridge')
    click(415,547, 'intent=Replay')
    snap(town+'-replay')
    key('space', 'intent=Inspect')
    key('Escape', 'intent=Follow')
    for tick in range(35,40):
        key('period',f'intent=Step.* tick={tick} ',.4)
    click(1188,725, 'intent=Step.* tick=80 ', 3)
    snap(town+'-evening')
    key('Return',delay=3)
    snap(town+'-compare',changed_from=town+'-evening',paper=True)
    if town=='RustCity':
        click(309,649,'intent=Visit.*home=56 member=0 ',3)
        snap(town+'-other',changed_from=town+'-compare')
        key('period','intent=Step.* tick=81 ')
        click(279,724,'intent=Enter.*home=106 member=1 ',3)
        snap(town+'-returned',changed_from=town+'-other')
    else:
        key('Escape')
    key('v')
    click(740,502, 'intent=Save')
    local = out/('rustcity-island.play' if town=='RustCity' else 'rustcity-valley.play')
    expected = out.parent/'exact'/('RustCity-visit-81.play' if town=='RustCity' else 'LongyearCity-true-80.play')
    assert local.read_bytes()==expected.read_bytes()
    print("Direct bytes agree",expected.name,flush=True)
def morning(town):
    valley=town=='LongyearCity'
    save=out/('rustcity-valley.play' if valley else 'rustcity-island.play')
    def compare(t):
        key('v')
        frames(3)
        click(740,502,rf'intent=Save .*tick={t} ')
        assert save.read_bytes()==Path('/spot',f'{town}-together-{t}.play').read_bytes(),f'{town} tick {t}'
        (out/f'{town}-{t}.play').write_bytes(save.read_bytes())
        print('Compared native save',town,t,flush=True)
    if valley:
        key('t','intent=Switch')
        wait_for('RUSTCITY_SCENE .*valley=true')
        frames(7)
        snap('valley')
    key('g','RUSTCITY_FOCUSED')
    snap(town+'-roof')
    key('r','RUSTCITY_PICK .*homes='+('4' if valley else '1'))
    if valley: snap(town+'-shared')
    key('Return','intent=Enter.*home=106')
    frames(4)
    key('p','RUSTCITY_RESIDENTS .*in_view=500')
    frames(5)
    click(228+36*4,232+30*5)
    key('Return','intent=Enter.*home=129')
    snap(town+'-home')
    key('y')
    snap(town+'-aim',paper=True)
    click(637,209,r'intent=Order\(Priority\(Together\)\)')
    frames(3)
    click(279,724,r'intent=Enter\(106\).*home=106 ')
    compare(27)
    key('period','intent=Step.* tick=28 ')
    compare(28)
    key('period','intent=Step.* tick=29 ')
    key('l')
    frames(4)
    click(781,502,r'intent=Load\(1\).*tick=28 .*home=106 ')
    frames(8)
    snap(town+'-conversation-restore')
    for t in [29,30]: key('period',f'intent=Step.* tick={t} ')
    compare(30)
    click(415,724,'intent=Step.* tick=80 ')
    key('l')
    frames(4)
    click(781,502,r'intent=Load\(1\).*tick=30 .*home=106 ')
    frames(8)
    click(415,724,'intent=Step.* tick=80 ')
    click(279,724,r'intent=Enter\(129\).*home=129 ')
    snap(town+'-returned')
    click(175,196)
    snap(town+'-history',paper=True)
    click(978,662)
    snap(town+'-what-if',paper=True,changed_from=town+'-history')
    key('Escape')
    compare(80)
    key('y')
    frames(4)
    if not valley:
        click(979,600,r'intent=Visit\(58\).*home=29 member=0 ')
        snap(town+'-winner')
    else:
        click(979,600)
        snap(town+'-queue',paper=True,changed_from=town+'-history')
        key('Escape')
    assert 'RUSTCITY_REFUSED' not in log.read_text()

try:
    wait_for("Creating new window")
    stamps["window"]=now()
    wait_for("RUSTCITY_SCENE .*valley=false",340)
    stamps["scene"]=now()
    print("Loaded",stamps,flush=True)
    info=subprocess.check_output(["xwininfo","-root","-tree"]).decode()
    wid=int(re.search(r'(0x[0-9a-f]+) "RustCity',info)[1],16)
    x.XSetInputFocus(d,wid,2,0)
    x.XSync(d,0)
    snap("opening",195000,320)
    time.sleep(2.5)
    morning('RustCity')
    morning('LongyearCity')
finally:
    if proc.poll() is None:
        proc.terminate()
        try: proc.wait(timeout=15)
        except subprocess.TimeoutExpired: proc.kill();proc.wait()
    report=dict(elapsed=now(),time_s=stamps,process_high_water_kb=rss)
    log_text=log.read_text()
    if "RUSTCITY_SCENE" in log_text:
        data=sorted(map(float,re.findall(r'RUSTCITY_FRAME ms=([\d.]+)',log_text.split('RUSTCITY_SCENE',1)[1])))
        if data:
            report['interval_ms']={'n':len(data),'median':data[len(data)//2],'p95':data[(95*len(data)-1)//100],'max':max(data)}
            assert not re.search(r'(panicked|\bERROR\b)',log_text)
    print(report,flush=True)
    (out/'observed.json').write_text(json.dumps(report,indent=2)+'\n')
    x.XCloseDisplay(d)
