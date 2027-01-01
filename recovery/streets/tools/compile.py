"""Compile typed intermediate data to local model layers. Nothing touches the original scene."""
import time, resource
from outside import *

def engine_frame(obj):
    p=np.asarray(obj['centroid'])
    return [p[0],obj['base_m'],-p[1]]
def layer_key(record,variant,tag):
    body=record.copy()
    if variant!='D':
        body.pop('override',None)
        body.pop('roof_parts',None)
    return digest([body,variant,tag])
def emit(blob,name,data):
    label=name.encode()
    assert 0<len(label)<100 and 0<len(data)<=48*65000 and len(data)%48==0
    blob.extend(struct.pack('<BI',len(label),len(data)//16))
    blob.extend(label);blob.extend(data)
def paving(ctx):
    """Keep deck triangles, bridge geometry, elevation and path graph fixed.
    Suppress only painted ribbons in this study. No claim on markings elsewhere."""
    pos,rgba=Glb(PACK/'RustCity.glb').arrays('Roads')
    center=xy(ctx[4])-ctx[0]
    at=pos.reshape(-1,3,3).mean(1)[:,[0,2]]*[1,-1]
    inside=np.linalg.norm(at-center,axis=1)<125
    rgb=rgba.reshape(-1,3,4)[:,0,:3]
    paint=inside&(rgb==[214,202,149]).all(1)
    col=rgba.reshape(-1,3,4).copy()
    targets=[([37,41,41],'525c61'),([63,64,54],'757773'),([92,84,56],'8a8982')]
    for old,new in targets:
        select=inside&(rgb==old).all(1)
        col[select]=lin(tuple(bytes.fromhex(new)))
    # Prefer dark asphalt on patches of side roads where ways overlap.
    main=[s.LineString(line) for _,t,line in roads(ctx[1],ctx[0])[2] if t['highway']=='secondary']
    overlap=inside&s.contains_xy(s.union_all(main).buffer(2.99),*at.T)
    col[overlap]=lin(tuple(bytes.fromhex('525c61')))
    mask=~paint
    result=pos.reshape(-1,3,3)[mask].astype('<f4').tobytes()+col[mask].tobytes()
    return result,dict(original=len(at),inside=int(inside.sum()),suppressed_paint=int(paint.sum()),road_overlap=int(overlap.sum()))
def export(records,ctx,surface,skip_cache=False):
    # Include generating code in the key. An override on one site cannot silently reuse an older result.
    src=ROOT/'tools'
    tag=digest({k:hashlib.sha256((src/k).read_bytes()).hexdigest() for k in ['catalogue.py','foundation.py','streets.py','mesh.py','houses.py','rooffit.py','compile.py']})
    blob=bytearray(b'RCS1');byvar={};hybrid={};metrics=[]
    for mode in 'BDE':
        tm=time.monotonic()
        parts={}
        for key,raw in records.items():
            file=ROOT/'variants/tiles'/mode/(key.replace('/','-')+'.mesh')
            start=time.monotonic()
            token=layer_key(raw,mode,tag)
            data=None
            if not skip_cache and file.is_file():
                cached=file.read_bytes()
                if cached[:64]==token.encode() and cached[64:96]==hashlib.sha256(cached[96:]).digest():data=cached[96:]
            reuse=data is not None
            if not reuse:
                mesh,obj=build(raw,mode,surface,ctx)
                data=mesh.encode(ctx[3][key]['position_m'])
                safe_write(file,token.encode()+hashlib.sha256(data).digest()+data)
            else:obj=enrich(raw,mode,surface)
            if mode=='D':hybrid[key]=obj
            stamp=hashlib.sha256(data).hexdigest()
            parts[key]=dict(triangles=len(data)//48,digest=stamp)
            metrics.append(['BDE'.index(mode),key,int(reuse),len(data)//48,len(data),round(time.monotonic()-start,6)])
            emit(blob,mode+key,data)
        byvar[mode]=parts
        print(mode,round(time.monotonic()-tm,3),'s',sum(t['triangles'] for t in parts.values()),'tris',flush=True)
    deck,deckstat=paving(ctx)
    emit(blob,'DRoads',deck)
    byvar['paving']=deckstat
    for k,r in hybrid.items():
        leaf_mesh=Mesh()
        hinge=portal(leaf_mesh,r,leaf_only=True)
        d=r['approach'];a=grid(d['door']);v=grid(hinge)
        d['hinge']=simple(hinge)
        emit(blob,'!%d,%d,%d,%d'%(*a,*v),leaf_mesh.encode([hinge[0],0.,-hinge[1]]))
    start=time.monotonic()
    street=dress(hybrid,ctx,surface).encode()
    emit(blob,'street',street)
    byvar['street']=dict(triangles=len(street)//48,digest=hashlib.sha256(street).hexdigest())
    print('furniture, ground and portals',round(time.monotonic()-start,3),'s',len(street)//48,'tris',flush=True)
    safe_write(ROOT/'pack/layers.bin',blob)
    byvar['blob']=hashlib.sha256(blob).hexdigest()
    record(ROOT/'variants/hybrid.json',hybrid)
    record(ROOT/'variants/batches.json',byvar)
    return hybrid,metrics
def portal_rows(records,origin):
    rows=[]
    for k,r in records.items():
        d=r['approach'];p=r['centroid']
        item=[k,*grid(p),*grid(d['door']),*grid(d['apron']),d['top_m'],d['threshold'],d['step_depth'],*d['sills']]
        link=[d['link_m'],*np.ravel(d['profile'])]
        rows.append('\t'.join(map(str,item))+'|'+','.join(map(str,link)))
    for a,b,w in walk_limits(records):
        rows.append('F\t'+'\t'.join(map(str,[*a,*b,w])))
    return '\n'.join(rows)+'\n'
def run(cold=False):
    start=time.monotonic()
    ctx=context()
    records,changed=catalogue(ctx)
    surf=Surface(xy(ctx[4])-ctx[0])
    data,metrics=export(records,ctx,surf,cold)
    safe_write(ROOT/'pack/thresholds.tsv',portal_rows(data,ctx[0]).encode())
    rows=['variant\tsite\tcache\ttriangles\tbytes\tseconds']
    for i,k,hit,n,b,t in metrics:rows.append(f'{"BDE"[i]}\t{k}\t{hit}\t{n}\t{b}\t{t:.6f}')
    tag='cold' if cold else 'warm'
    safe_write(ROOT/f'evidence/{tag}-tiles.tsv',('\n'.join(rows)+'\n').encode())
    tm=dict(cache=sum(r[2] for r in metrics),site_writes=len(changed),elapsed_s=round(time.monotonic()-start,4),peak_KiB=resource.getrusage(resource.RUSAGE_SELF).ru_maxrss)
    write(ROOT/f'evidence/{tag}.json',tm);print(tm)
if __name__=='__main__':
    import sys
    run('--cold' in sys.argv)
