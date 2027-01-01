"""Measure private, offline presentation. Count WebGL calls at the API boundary.
All measurements occur in an instrumented external test client. No telemetry."""
import sys, json, statistics
from pathlib import Path
from check_browser import Visit, launch, frames, sync_playwright, stats

COUNT = """
(() => {
 const out = [], proto = WebGL2RenderingContext.prototype;
 let per = [0,0,0,0,0], last = 0;
 for (const [i,key] of ['drawArrays','drawElements','drawArraysInstanced','drawElementsInstanced'].entries()){
    const native = proto[key];
    proto[key] = function(...args) {
       ++per[i];
       per[4] += (i > 1 ? args[args.length-1] : 1);
       return Reflect.apply(native, this, args);
    };
 }
 function count(t){
    if(last && out.length<20000) out.push([t,t-last,...per]);
    last=t;
    per=[0,0,0,0,0];
    requestAnimationFrame(count);
 }
 window.__count = out;
 requestAnimationFrame(count);
})();
"""

def sample(v, n):
    frames(v, 5)
    begin = v.page.evaluate('window.__count.length')
    frames(v, n)
    rows = v.page.evaluate('(k)=>window.__count.slice(k)',begin)
    drawn = [sum(r[2:6]) for r in rows if sum(r[2:6])]
    assert drawn
    return dict(rows=rows, painted=len(drawn), intervals_ms=stats([r[1] for r in rows]),
                all_draw_calls=stats(drawn), instances_including_unbatched=stats([r[6] for r in rows if r[6]]))

def play(v, case):
    v.poll('RUSTCITY_VARIANTS sites=18 infrastructure=true gates=18')
    if case=='webbench':
        records = {}
        for k,m,name in [('3',0,'A'),('4',1,'B'),('6',3,'E'),('5',2,'D')]:
            v.input(k,'RUSTCITY_MODEL edition='+str(m))
            rec=sample(v,42)
            print(name,'Steady',rec['all_draw_calls'],rec['intervals_ms'],flush=True)
            records[name]=rec
        (v.folder/'performance.json').write_text(json.dumps(records)+'\n')
    if case in ('webtest','webgallery'):
        v.input('i')
        for i in range(12 if case=='webgallery' else 3):
            if i: v.input('n')
            frames(v,4)
            v.snap(f'{i:02}-D')
            for label,k,m in [('A','3',0),('B','4',1),('E','6',3)]:
                v.input(k,'RUSTCITY_MODEL edition='+str(m))
                frames(v,4)
                v.snap(f'{i:02}-{label}')
            v.input('5','RUSTCITY_MODEL edition=2')
        v.input('i')
    if case in ('webdemo','webtest'):
        v.input('j','RUSTCITY_REEL resident=9 back=false')
        frames(v,4)
        v.snap('approach')
        v.input('v')
        frames(v,4)
        v.snap('jobdoor')
        v.input('[')
        frames(v,4)
        v.snap('atwork')
        v.input('m','RUSTCITY_REEL resident=115 back=false',0)
        v.input('v')
        frames(v,4)
        v.snap('exit')
        for _ in range(5):v.input(']',after=.03)
        frames(v,4)
        v.snap('apron')
        v.input(',')
        frames(v,64)
        v.snap('road')
        v.input('y','RUSTCITY_REEL resident=115 back=true')
        frames(v,5)
        v.snap('return')
        v.input('v')
        frames(v,4)
        v.snap('homeward')
        v.input('[')
        frames(v,4)
        v.snap('home')
        v.input('n')
        v.input('o')
        frames(v,4)
        v.snap('regular')

def photo(v,source):
    p=v.page
    p.goto(Path(source).as_uri())
    p.wait_for_selector('canvas[data-ready="lit"]',timeout=15000)
    def record(name):
        frames(v,2)
        assert p.evaluate("document.documentElement.scrollWidth<=innerWidth")
        assert p.locator('#msg').bounding_box()['width']>290
        v.snap(name)
    record('lit')
    for name in ['model','raw','mask','lit']:
        p.locator('#'+name).click()
        assert p.locator('canvas').get_attribute('data-ready')==name
        if name!='lit':record(name)
    p.locator('#turn').focus()
    p.keyboard.press('PageUp')
    assert int(p.locator('#turn').input_value())>0
    record('angle')
    p.locator('#whole').click()
    record('whole')
    p.locator('[data-image="one"]').click()
    p.locator('#native').click()
    record('full')
    p.locator('#close').click()
    p.locator('.references figure button').last.scroll_into_view_if_needed()
    record('compare')
    p.locator('#credit summary').click()
    assert 'CC BY-SA' in p.locator('#notice').inner_text()
    p.set_viewport_size({'width':390,'height':844})
    p.evaluate('window.scrollTo(0,0)')
    p.locator('#reset').click()
    p.evaluate('window.scrollTo(0,0)')
    record('narrow')
    hashes={__import__('hashlib').sha256((v.folder/(s+'.png')).read_bytes()).hexdigest() for s in ['raw','model','mask','lit','angle','whole']}
    assert len(hashes)==6

def guide(v, source):
    p=v.page
    p.goto(Path(source).as_uri())
    def ok():
        for img in p.locator('section:not([hidden]) img').all():
            assert img.evaluate("async img=>{await img.decode(); return img.complete&&img.naturalWidth===1280}")
        assert p.evaluate('document.documentElement.scrollWidth<=innerWidth')
    def snap(name):
        ok()
        p.evaluate("window.scrollTo(0,0)")
        v.snap(name)
    def click(name): p.locator('#'+name).click()
    snap('first')
    for i in range(12):
        p.locator('#jump').select_option(str(i))
        for variant in 'ABE':
            click('ver'+variant)
            p.locator('#loading').wait_for(state="hidden")
            assert p.locator('#before').get_attribute('src').endswith(f'{i:02}-{variant}.png')
            assert p.locator('#after').get_attribute('src').endswith(f'{i:02}-D.png')
            ok()
    click('old')
    assert p.locator('#cut').input_value()=='100'
    click('new')
    assert p.locator('#cut').input_value()=='0'
    click('both')
    p.locator('#cut').focus();p.keyboard.press('ArrowRight')
    assert p.locator('#cut').input_value()=='51'
    click('verA'); snap('west')
    click('next');assert p.locator('#jump').input_value()=='0'
    click('p1')
    for i in range(19):
        if i<7:
            for platform in ['web','native']:
                click(platform);ok()
        else:ok()
        if i==0:snap('exit')
        click('forth')
    click('p2');snap('house')
    assert 'Knut 58' in p.locator('#change').inner_text()
    assert 'Knut 258' in p.locator('#change').inner_text()
    for town in ['RustCity','LongyearCity']:
        p.locator('#town').select_option(town)
        for seed in ['20261227','448289','786133']:
            p.locator('#seed').select_option(seed)
            for action in ['together','breakfast','bike']:
                p.locator('#act').select_option(action)
                for d in range(1,8):
                    p.locator('#day'+str(d)).dispatch_event('click')
                    label=p.locator('#date').text_content()
                    assert label.startswith(f'Day {d} ')
                    count=p.locator('#rows tr').count()
                    if seed!='20261227' and action!='bike':assert count==0
                    if town=='RustCity' and seed=='20261227' and d==1 and action=='bike':
                        assert count==15 and 'Maja 64' in p.locator('#change').inner_text()
                    ok()
    p.set_viewport_size({'width':390,'height':844})
    snap('narrowday')
    click('p1');snap('narrowtrip')
    click('p0');snap('narrow')
    print("Checked 36 pairs, 26 journey frames and 126 day comparisons")

def main():
    source,case=sys.argv[1:]
    out=Path('/out')/case
    out.mkdir()
    with sync_playwright() as p:
        b=launch(p)
        try:
            print('Chromium',b.version,flush=True)
            context=b.new_context(viewport={'width':1280,'height':800}, offline=True)
            v=Visit(context.new_page(),out)
            if case=='webbench':
                v.page.add_init_script(COUNT)
            try:
                if case=='webphoto':photo(v,source)
                elif case=='webguide':guide(v,source)
                else:
                    v.start_game(Path(source))
                    play(v,case)
                assert not v.issues and not v.requests
            finally:
                v.save_report()
        finally:
            b.close()
if __name__=='__main__':main()
