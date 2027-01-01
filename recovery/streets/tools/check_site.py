"""Offline by default. Use --live only for the two approved public game addresses."""
import argparse, hashlib, re, gzip, base64, zipfile, json, subprocess
from pathlib import Path
def sha(data):return hashlib.sha256(data).hexdigest()
def parse(text):
    rows={}
    for line in text.splitlines():
        item=re.fullmatch(r'([a-f0-9]{64})  ([._A-Za-z0-9-]+)',line)
        assert item,line[:64]
        h,name=item.groups()
        assert name not in ('.','..') and name not in rows
        rows[name]=h
    return rows
def public(name,pr):
    root='https://haaktuah.github.io/rustcity/'+('pr-3/' if pr else '')
    address=root+('' if name=='index.html' else name)
    return subprocess.run(['curl','-fsS','--max-time','90','--retry','1','--proto','=https',address],
        check=True,stdout=subprocess.PIPE).stdout
def run():
    from importlib.util import spec_from_file_location,module_from_spec
    spec=spec_from_file_location('cards',Path(__file__).with_name('frames.py'))
    frames=module_from_spec(spec);spec.loader.exec_module(frames)
    a=argparse.ArgumentParser()
    a.add_argument('stage',type=Path)
    a.add_argument('source_page',type=Path)
    a.add_argument('--pr-3',action='store_true')
    a.add_argument('--live',action='store_true')
    args=a.parse_args()
    stage=args.stage;pr=args.pr_3
    fetch=lambda name: (stage/name).read_bytes()
    manifest=fetch('SHA256SUMS');records=parse(manifest.decode())
    allowed={'.nojekyll','credits.txt','_Lisens_License.txt','map-data.zip','index.html'}
    frames_expected={'morning-'+h[:16]+'.png':h for h in frames.SEEN[pr].values()}
    allowed.update(frames_expected)
    parts={n for n in records if re.fullmatch(r'game-[a-f0-9]{16}.bin',n)}
    scripts=[n for n in records if re.fullmatch(r'game-[a-f0-9]{16}.js',n)]
    assert len(parts)==8 and len(scripts)==1
    assert set(records)==allowed|parts|set(scripts)
    assert {p.name for p in stage.iterdir()}==set(records)|{'SHA256SUMS'}
    for name,h in records.items():
        assert not (stage/name).is_symlink() and sha(fetch(name))==h
        if name in parts or name in scripts:assert name[5:21]==h[:16]
    page=fetch('index.html').decode()
    for name,h in frames_expected.items():
        frames.screen(fetch(name),h)
        assert name in page
    assert '@@' not in page and 'id="lesson"' in page
    assert ('Household preview' in page)==pr and scripts[0] in page
    assert 'OpenStreetMap contributors' in page and 'map-data.zip' in page
    code=fetch(scripts[0]).decode()
    seq=json.loads(code.split('const files=',1)[1].splitlines()[0])
    assert len(seq)==len(parts) and set(n for n,_ in seq)==parts
    for n,length in seq:assert (stage/n).stat().st_size==length
    asm=b''.join(fetch(n) for n,_ in seq)
    expected=args.source_page.read_text().split('id="bin">',1)[1].split('</script>',1)[0]
    assert asm==base64.b64decode(expected,validate=True)
    wasm=gzip.decompress(asm)
    assert wasm[:4]==b'\0asm'
    with zipfile.ZipFile(stage/'map-data.zip') as z:
        inventory=parse(z.read('SHA256SUMS').decode())
        table={c+'.'+s for c in ('RustCity','LongyearCity') for s in ('plan','streets','glb','land')}
        if not pr:table.update({'layers.bin','thresholds.tsv'})
        assert set(inventory)==table|{'_Lisens_License.txt','README.txt'}
        assert len(z.namelist())==len(inventory)+1 and set(z.namelist())==set(inventory)|{'SHA256SUMS'}
        assert z.read('_Lisens_License.txt')==fetch('_Lisens_License.txt')
        assert fetch('credits.txt').startswith(z.read('README.txt'))
        for n,h in inventory.items():
            f=z.read(n)
            assert sha(f)==h
            if n in table:assert f in wasm
    print('Verified local',sha(manifest),len(wasm),sha(wasm),len(table),'embedded map files',flush=True)
    if args.live:
        # Compare the exact anonymous responses. No sign-in, cache tricks, tokens or writes.
        for name in ['index.html','SHA256SUMS']+[n for n in records if n not in ('.nojekyll','index.html')]:
            assert public(name,pr)==fetch(name),name
            print('Live match',name,flush=True)
if __name__=='__main__':run()
