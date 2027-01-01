"""Exercise the actual production files in an isolated network with loopback only."""
import sys,threading,os,functools,hashlib
from http.server import ThreadingHTTPServer, SimpleHTTPRequestHandler
from check_browser import Visit,launch,sync_playwright,frames,Path,steps
assert os.getcwd()=='/game'
for line in Path('/site/SHA256SUMS').read_text().splitlines():
    sha,name=line.split('  ');assert hashlib.sha256((Path('/site')/name).read_bytes()).hexdigest()==sha
case=sys.argv[1];mobile=case in ('web-phone','web-taps')
where=Path('/out')/case
where.mkdir()
preview='Household preview' in Path('/site/index.html').read_text()
prefix='rustcity/pr-3' if preview else 'rustcity'
slot='rustcity-island.play' if preview else 'street-study-island.play'
directory=Path('/tmp/site');branch=directory/prefix
branch.parent.mkdir(parents=True)
branch.symlink_to('/site',target_is_directory=True)
server=ThreadingHTTPServer(('127.0.0.1',0),functools.partial(SimpleHTTPRequestHandler,directory=str(directory)))
threading.Thread(target=server.serve_forever,daemon=True).start()
base=f'http://127.0.0.1:{server.server_port}/{prefix}/'
def snap(v,label):
    frames(v,3);v.snap(label)
    assert v.page.evaluate("document.documentElement.scrollWidth <= innerWidth+1")
def shown(v,tag):
    p=v.page
    p.wait_for_function("document.querySelector('#picture img')?.naturalWidth === 1152")
    assert p.locator('#picture img').get_attribute('alt')
    assert p.locator('#picture img').get_attribute('src')==p.locator('#enlarge').get_attribute('href')
    assert p.locator('#picks button[aria-pressed=true]').count()==1
    assert p.locator('#loading').evaluate('(el)=>el.scrollWidth<=el.clientWidth+1')
    assert not p.locator('#bar').is_visible()
    snap(v,tag)
def cards(v):
    p=v.page
    p.goto(base,wait_until='domcontentloaded')
    assert p.evaluate("document.createElement('canvas').getContext('webgl2')===null")
    p.locator('#lesson').wait_for(state='visible')
    assert 'WebGL 2' in p.locator('#detail').text_content()
    assert 'regular browser' in p.locator('#count').text_content()
    assert p.locator('#again').text_content()=='Try again'
    assert ('Leave street' in p.locator('#caption').text_content())!=preview
    shown(v,'intro')
    for width,height in [(390,844),(320,568),(844,390),(1152,720)]:
        p.set_viewport_size(dict(width=width,height=height))
        for name,expected in [('start','People'),('return','Back 23'),('later','06:47')]:
            p.locator('[data-shot='+name+']').click()
            assert expected in p.locator('#caption').text_content()
            shown(v,name+'-'+str(width))
    p.locator('#info').click()
    assert p.locator('#credits').is_visible()
    p.locator('#done').click()
    assert not p.locator('#credits').is_visible()
    assert p.evaluate('localStorage.length===0')
    with p.expect_navigation():p.locator('#again').click()
    p.locator('#lesson').wait_for(state='visible')
    assert 'WebGL 2' in p.locator('#detail').text_content()
    p.add_init_script('Object.defineProperty(window,"DecompressionStream",{value:undefined})')
    p.reload()
    p.locator('#lesson').wait_for(state='visible')
    assert 'gzip' in p.locator('#count').text_content()
    assert p.evaluate('localStorage.length===0')
    assert not [url for url in v.requests if not url.startswith(base) or url.endswith(('.zip','.bin'))]
    assert not v.issues
    print('WebGL disabled, three screened game images, four sizes, retry, missing gzip, no game data or storage.')
def interruption(v):
    """Simulate a short part from loopback, retry the real files and load a prior visit."""
    p=v.page
    p.goto(base+'#morning',wait_until='domcontentloaded')
    p.locator('#lesson').wait_for(state='visible')
    assert p.evaluate('localStorage.length===0')
    save=Path('/spot/RustCity-reconsider-28.play').read_text()
    other='street-study-island.play' if preview else 'rustcity-island.play'
    keep={slot:save,other:'unrelated-probe'}
    p.evaluate('values=>{for(const [k,v] of Object.entries(values))localStorage.setItem(k,v)}',keep)
    def verify_slots():
        assert p.evaluate('Object.fromEntries(Object.entries(localStorage))')==keep
    def shorten(route):
        assert route.request.url.startswith(base)
        route.fulfill(status=200,content_type='application/octet-stream',body=b'incomplete')
    p.route('**/*.bin',shorten,times=1)
    with p.expect_navigation():p.locator('#again').click()
    p.locator('#lesson').wait_for(state='visible')
    assert p.url==base
    assert 'download was interrupted' in p.locator('#detail').text_content()
    assert p.locator('#again').text_content()=='Try again'
    assert not [m for _,_,m in v.entries if 'RUSTCITY_SCENE' in m]
    shown(v,'interrupted')
    verify_slots()
    count=len(v.requests)
    with p.expect_navigation():p.locator('#again').click()
    p.locator('#loading').wait_for(state='hidden',timeout=110000)
    v.poll('RUSTCITY_SCENE .*valley=false')
    assert len(set(r for r in v.requests[count:] if r.endswith('.bin')))==8
    if not preview:v.poll('RUSTCITY_MODEL edition=2')
    frames(v,10);snap(v,'started')
    verify_slots()
    if not preview:v.input('o');frames(v,5)
    from check_browser import restore
    restore(v,28,'home-23')
    assert any('intent=Load(1)' in m and 'tick=28 home=23 member=1' in m for _,_,m in v.entries)
    v.input('y');snap(v,'recovered-history')
    v.input('Escape')
    v.input('v');frames(v)
    v.input((676,462),'intent=Save .*tick=28 home=23 ',.5)
    verify_slots()
    assert not [q for q in v.requests if not q.startswith(base)] and not v.issues
    print('Short part handled. Retry fetched all eight files. Loaded and saved 23 identically. Other edition slot preserved.')
def test(v):
    p=v.page
    if case=='web-cards':return cards(v)
    if case=='web-retry':return interruption(v)
    if case=='web-pages':
        p.goto(base+'#morning',wait_until='domcontentloaded')
        p.locator('#lesson').wait_for(state='visible')
        shown(v,'prelude')
        assert 'Play in 3D' in p.locator('#again').text_content()
        assert not [url for url in v.requests if url.endswith(('.zip','.bin'))]
        assert p.evaluate('localStorage.length===0')
        with p.expect_navigation():p.locator('#again').click()
        assert p.url==base
    else:p.goto(base,wait_until='domcontentloaded')
    p.locator('#loading').wait_for(state='hidden',timeout=110000)
    if mobile:assert not [url for url in v.requests if url.endswith('.png')]
    if preview:
        v.poll('RUSTCITY_SCENE .*valley=false')
        assert 'OpenStreetMap contributors' in p.locator('#credits').text_content()
        assert p.locator('#credits a[href="../"]').count()==1
    else:
        v.poll('RUSTCITY_VARIANTS sites=18')
        v.poll('RUSTCITY_MODEL edition=2')
    frames(v,10);snap(v,'start')
    assert p.locator('#keys').is_visible()==mobile
    if not mobile:
        if not preview:
            v.input('n');v.input('3','RUSTCITY_MODEL edition=0')
            snap(v,'different');v.input('5','RUSTCITY_MODEL edition=2')
            v.input('o');frames(v,4)
        from check_browser import visitP
        visitP(v,23,True)
        visitP(v,33)
        steps(v,27,28)
        v.input((279,644),r'intent=Enter\(23\).*home=23 ',.75)
        snap(v,'return')
        v.input('y');snap(v,'later')
        v.input('Escape');v.input('v');frames(v)
        v.input((676,462),"intent=Save .*tick=28 ",.5)
        val=p.evaluate("key=>localStorage.getItem(key)",slot)
        assert val==Path('/spot/RustCity-reconsider-28.play').read_text()
        print('Only navigation, exact direct save.')
        v.input('t','RUSTCITY_SCENE .*valley=true')
        snap(v,'valley')
    else:
        def tap(selector,pattern=None):
            i=len(v.entries);p.locator(selector).tap(timeout=15000)
            if pattern:v.poll(pattern,i,timeout=28)
            frames(v,3)
        def press(code,pattern=None):tap('[data-code="'+code+'"]',pattern)
        if case=='web-taps':
            # Use real pointer events on the Bevy canvas and only the on-screen
            # controls. Check both navigation and the town's resulting journal.
            p.evaluate("""() => {
                const c=document.getElementById('town')
                console.log('Display', c.width,c.height, c.clientWidth,c.clientHeight,devicePixelRatio)
                for(const type of ['pointerdown','pointermove','pointerup','pointerenter'])
                  window.addEventListener(type,e=>{if(e.target===c)
                    console.log('Pointer',e.type,e.pointerType,e.offsetX,e.offsetY,e.button,document.activeElement.id)},true)
            }""")
            tap('#home')
            if not preview:press('KeyO')
            def pick_pair(h):
                press('KeyP','RUSTCITY_RESIDENTS .*in_view=500')
                frames(v,5)
                box=p.locator('#town').bounding_box()
                s=box['width']/748
                assert box['height']/700>s
                x=box['x']+box['width']/2+(-362+50+26*(h%25+.5))*s
                y=box['y']+box['height']/2+(-297+108+25*(h//25+.5))*s
                p.touchscreen.tap(x,y);snap(v,'pair-'+str(h))
            pick_pair(23)
            press('Enter','RUSTCITY_FOCUSED .*home=23');frames(v,8)
            press('KeyR','RUSTCITY_PICK .*households=.*23')
            press('Enter','intent=Enter.*home=23 ');press('KeyY');snap(v,'refusal')
            press('Escape');pick_pair(33)
            press('Enter','intent=Enter.*home=33 ');press('Period','intent=Step.*tick=28')
            snap(v,'elsewhere')
            box=p.locator('#town').bounding_box();s=box['width']/748
            i=len(v.entries);p.touchscreen.tap(293*s,box['height']-74*s)
            v.poll(r'intent=Enter\(23\).*home=23 ',i,timeout=12)
            snap(v,'returned');press('KeyY');snap(v,'reconsidered')
            tap('#zoom');frames(v,4)
            assert p.locator('#town').bounding_box()['width']>=747.99
            snap(v,'magnified')
            assert p.locator('#view').evaluate('(v)=>v.scrollLeft>0')
            tap('#zoom');frames(v,4);press('Escape')
            tap('#more');press('KeyV');snap(v,'save-box')
            # Enter must not silently overwrite a save. Use the labelled button.
            box=p.locator('#town').bounding_box();s=box['width']/748
            i=len(v.entries)
            p.touchscreen.tap(box['width']/2+100*s,box['height']/2+102*s)
            v.poll('intent=Save .*tick=28 ',i,timeout=15)
            val=p.evaluate("key=>localStorage.getItem(key)",slot)
            assert val==Path('/spot/RustCity-reconsider-28.play').read_text()
            assert not [q for q in v.requests if not q.startswith(base)] and not v.issues
            print('Touch navigation only, identical direct save.',flush=True)
            return
        if not preview:
            press('KeyN');snap(v,'next')
            press('KeyX','RUSTCITY_MODEL edition=0')
            press('KeyX','RUSTCITY_MODEL edition=1')
            snap(v,'variant')
            tap('#home')
            press('KeyO','RUSTCITY_MODEL edition=2')
        press('KeyG','RUSTCITY_FOCUSED');frames(v,10);snap(v,'focus')
        press('KeyR','RUSTCITY_PICK');snap(v,'pick')
        press('Enter','intent=Enter.*home=106')
        snap(v,'home')
        press('Period','intent=Step.*tick=28')
        press('KeyY');snap(v,'history')
        press('Escape')
        press('KeyP','RUSTCITY_RESIDENTS .*in_view=500');snap(v,'people')
        press('ArrowDown');press('ArrowLeft');press('ArrowLeft')
        snap(v,'home-129-pair')
        press('Enter',r'intent=Enter\(129\).*home=129 ')
        press('KeyY');tap('#zoom');frames(v,5);snap(v,'large-history')
        assert p.locator('#town').bounding_box()['height']>=699.9
        tap('#zoom');frames(v,5);press('Escape')
        tap('#more');press('Help');snap(v,'credits');tap('#done')
        p.set_viewport_size(dict(width=844,height=390));frames(v,6);snap(v,'wide')
        press('KeyT','RUSTCITY_SCENE .*valley=true')
        snap(v,'valley')
    assert not [q for q in v.requests if not q.startswith(base)]
    assert not v.issues
with sync_playwright() as pw:
    if case=='web-cards':
        b=pw.chromium.launch(executable_path='/usr/bin/chromium',headless=False,
            args=['--disable-webgl','--disable-dev-shm-usage','--disable-background-networking','--ozone-platform=x11'])
    else:b=launch(pw)
    try:
        context=b.new_context(viewport=dict(width=390,height=844) if mobile else dict(width=1152,height=720),
                              has_touch=mobile,is_mobile=mobile,device_scale_factor=2 if case=='web-taps' else 1)
        v=Visit(context.new_page(),where)
        try:test(v)
        except Exception:
            v.snap('failure');raise
        finally:v.save_report()
    finally:b.close()
server.shutdown()
