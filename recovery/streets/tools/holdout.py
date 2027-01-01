"""Reconstruct the first scene, without yard or siding corrections.
Verify the checksum recorded before consulting the second photograph. The corrections
change the decorative layer, collision limits and siding. No opening or route changes.
"""
import copy
from compile import *
from register import run as camera_check
ctx=context()
recs=json.loads((ROOT/'variants/hybrid.json').read_text())
scene=(ROOT/'pack/layers.bin').read_bytes()
n=len(recs)
assert n==18
surface=Surface(xy(ctx[4])-ctx[0])
def built(sites):
    return dress(copy.deepcopy(sites),ctx,surface).encode()
changed=built(recs)
assert scene.endswith(changed)
earlier=copy.deepcopy(recs)
patch=earlier[CHURCH]['override']
patch.pop('yard')
for k in ['yard_side','yard_offsets']:patch['basis'].pop(k)
prior=built(earlier)
assert len(prior)==len(changed)
raw=json.loads((ROOT/'variants/sites/osm-way-174344133.json').read_text())
def payload(rec):
    tmp=bytearray()
    m,_=build(rec,'D',surface,ctx)
    emit(tmp,'D'+CHURCH,m.encode(ctx[3][CHURCH]['position_m']))
    return bytes(tmp)
current=payload(raw)
assert scene.count(current)==1
raw['override']['features']['grain']='horizontal'
before=scene[:-len(changed)].replace(current,payload(raw))+prior
first=hashlib.sha256(before).hexdigest()
key=next(l.split()[0] for l in (ROOT/'evidence/pre-k2.sha256').read_text().splitlines() if l.endswith(' pack/layers.bin'))
print('Restored before looking at K2',first,'matched',key==first)
assert key==first
camera_check()
