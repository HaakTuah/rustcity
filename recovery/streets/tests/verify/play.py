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
    wait_for('RUSTCITY_VARIANTS sites=18 infrastructure=true gates=18',100)
    case=sys.argv[2]
    frames(10)
    snap('00-start',175000)
    if case in ('gallery','look'):
        key('i')
        for j in range(12):
            if j>0:key('n')
            snap(f'{j:02}-D')
            if case=='look':continue
            for model,k,idx in [('A','3',0),('B','4',1),('E','6',3)]:
                key(k,'RUSTCITY_MODEL edition='+str(idx))
                snap(f'{j:02}-{model}')
            key('5','RUSTCITY_MODEL edition=2')
    if case in ('native','demo'):
        key('f')
        snap('notes')
        key('j','RUSTCITY_REEL resident=9 back=false')
        snap('approach')
        key('v')
        snap('jobdoor')
        key('bracketleft')
        snap('atwork')
        key('m','RUSTCITY_REEL resident=115 back=false')
        key('v')
        snap('exit')
        for i in range(5):key('bracketright',delay=.01)
        snap('apron')
        key('comma')
        frames(62)
        snap('road')
        key('y','RUSTCITY_REEL resident=115 back=true')
        snap('back')
        key('v')
        snap('homeward')
        key('bracketleft')
        snap('home')
        key('n')
        key('o')
        snap('regular')
    if case=='homes':
        def hold(name,n):
            code=x.XKeysymToKeycode(d,x.XStringToKeysym(name.encode()))
            assert code
            test.XTestFakeKeyEvent(d,code,1,0);x.XFlush(d)
            frames(n)
            test.XTestFakeKeyEvent(d,code,0,0);x.XFlush(d)
            frames(3)
        hold('w',19)
        snap('walk',changed_from='00-start')
        key('c')
        hold('w',8)
        snap('cycle',changed_from='walk')
        key('c')
        frames(16)
        snap('air',changed_from='cycle')
        key('z')
        snap('takeoff')
        for j in range(1,9):
            frames(32)
            snap('tour'+str(j))
    if case=='native-bench':
        period={}
        for k,name,m in [('3','A','0'),('4','B','1'),('6','E','3'),('5','D','2')]:
            key(k,'RUSTCITY_MODEL edition='+m); frames(8)
            off=len(log.read_text());frames(42)
            lt=log.read_text()[off:]
            period[name]=list(map(float,re.findall(r'RUSTCITY_FRAME ms=([\d.]+)',lt)))
            print('Steady',name,len(period[name]))
        (out/'times.json').write_text(json.dumps(period)+'\n')
    if case=='native-draw':
        table=Path('/out/draw.csv')
        assert table.is_file()
        for k,name,m in [('3','A','0'),('4','B','1'),('6','E','3'),('5','D','2')]:
            key(k,'RUSTCITY_MODEL edition='+m);frames(10)
            line=lambda:len(table.read_text().splitlines())
            a=line()
            frames(18)
            print('Draw rows',name,a,line(),table.read_text().splitlines()[-1:])
        # Rows may be buffered. Allow one more sample to reach disk.
        frames(4)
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
