"""Assemble an offline field guide from the unchanged programme captures and paired receipts.
Read completed native and web tests only. No photographs, saved games or executable code in Views."""
import csv, json, re, hashlib, struct, os, sys, shutil
from pathlib import Path
base=Path(__file__).resolve().parents[1]
product=Path(sys.argv[1]).resolve()
gallery,journey,homes,web=[Path(x).resolve() for x in sys.argv[2:]]
def sha(x):return hashlib.sha256(x.read_bytes()).hexdigest()
def rows(which):
    return list(csv.DictReader((base/'evidence/paired-3'/(which+'.tsv')).open(),delimiter='\t'))
where=(base/'source/window/src/landscape/street.rs').read_text()
def series(name):
    group=where.split('pub const '+name+':')[1].split(' = [',1)[1].split('];')[0]
    return json.loads('['+group.rstrip().rstrip(',')+']')
title,notes=map(series,['VIEWS','NOTES'])
keys=json.loads('['+re.search(r'const CAMERAS:.*?= \[(.*?)\];',where,re.S).group(1).strip().replace('.,','.0,').replace('.]','.0]').rstrip(',')+']')
assert len(keys)==len(notes)==len(title)==12
host=(base/'source/window/src/host.rs').read_text()
names=json.loads('['+host.split('let names = [')[1].split('];')[0].strip().rstrip(',')+']')
assert names[115%len(names)]=='Jon'
days=rows('days')
people=rows('people')
first=rows('first')
assert len(days)==126 and sum(int(x['trips_changed']) for x in days)==len(people)
def same(x,d):
    return all(x[k]==d[k] for k in ('town','seed','action','day'))
for d in days:
    t=[r for r in people if same(r,d)]
    assert len(t)==int(d['trips_changed'])
    for op,label in [(1,'wage_gained'),(-1,'wage_lost')]:
        assert [int(r['resident']) for r in t if (int(r['wage_choice'])-int(r['wage_base']))*op>0]==json.loads(d[label])
for r in people:
    assert int(r['resident'])//2==int(r['home'])
data=dict(views=title,notes=notes,cameras=keys,names=names,days=days,people=people,first=first)
views=product/'Views';views.mkdir(exist_ok=True)
files={}
for test in (gallery,journey,homes,web):
    head='RustCity.html' if test==web else 'linux/rustcity-window'
    assert (test.parent/'product.sha256').read_text().strip()==sha(product/head)
def add(src,dst):
    image=src.read_bytes()
    assert image.startswith(b'\x89PNG') and struct.unpack('>II',image[16:24])==(1280,800)
    dst=views/(dst+'.png')
    if not dst.exists():
        try:os.link(src,dst)
        except OSError:shutil.copyfile(src,dst)
    assert sha(src)==sha(dst)
    files[dst.name]=sha(dst)
for i in range(12):
    for model in 'ABDE':
        key=f'{i:02}-{model}'
        add(gallery/(key+'.png'),key)
for key in ['walk','cycle','air','takeoff','tour1','tour2','tour3','tour4','tour5','tour6','tour7','tour8']:
    add(homes/(key+'.png'),key)
for key in ['jobdoor','atwork','exit','apron','road','homeward','home']:
    for test,platform in [(journey,'linux'),(web,'web')]:
        add(test/(key+'.png'),platform+'-'+key)
assert len(files)==74
(views/'SHA256SUMS').write_text(''.join(v+'  '+k+'\n' for k,v in sorted(files.items())))
page=(base/'tools/guide.html').read_text()
assert page.count('@@DATA@@')==1
raw=json.dumps(data,ensure_ascii=False,separators=(',',':')).replace('<',r'\u003c')
(product/'Field-guide.html').write_text(page.replace('@@DATA@@',raw))
print('Unmodified captures',len(files),'daily comparisons',len(days),'changed trips',len(people),'diagnostic events',len(first))
print('Field-guide.html',sha(product/'Field-guide.html'))
