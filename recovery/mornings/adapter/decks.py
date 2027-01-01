"""Private vertical survey of the supplied surfaces. Neither placement nor routes change."""
import hashlib
import json
from pathlib import Path
import numpy as np
import shapely as sh
from tools.verify_link import model

DIGEST = {
    'RustCity': '962a91bf48e520366145be2f91a0702a0a5d7a2a50d05b780a60a75d7b4d1a11',
    'LongyearCity': 'f6fd67699116699644836609b14d23ae6357c7e70b6f7372dac799198f6644c9',
}

def read(city, root=Path('/kit/FlightKit')):
    result={}
    path=root/(city+'.glb')
    if root == Path('/kit/FlightKit'):
        assert hashlib.sha256(path.read_bytes()).hexdigest()==DIGEST[city]
    with model(path) as (g, f, base, size):
        for m in g['meshes']:
            if m['name'] not in ['Terrain','Roads']:
                continue
            prim,=m['primitives']
            at=prim['attributes']
            for what,dt in [('POSITION','<f4'),('COLOR_0','u1')]:
                a=g['accessors'][at[what]]; v=g['bufferViews'][a['bufferView']]
                assert a.get('byteOffset',0)==0 and v['buffer']==0
                f.seek(base+v['byteOffset'])
                raw=np.frombuffer(f.read(v['byteLength']),dt).reshape(a['count']//3,3,-1)
                if what=='POSITION':
                    p=raw.astype(float)
                    pos=base+v['byteOffset']
                    acc=a
                else:
                    c=raw
            assert len(p)==len(c)
            result[m['name']]=(p,c,pos,acc)
            if m['name']=='Terrain' and 'displayStepFaces' in m.get('extras',{}):
                count=m['extras']['displayStepFaces']
                assert city=='LongyearCity' and 0<count<1000
                result['steps']=count
    return result

def linear(rgb):
    a=np.array(rgb)/255.
    return np.round(255*np.where(a<=.04045,a/12.92,((a+.055)/1.055)**2.4)).astype(int)

def chosen(colors, options):
    return (colors[:,None,:]==linear(options)[None,:,:]).all(axis=2).any(axis=1)

def split(city, data):
    if city=='RustCity':
        p,c,ptr,acc=data['Roads']
        ordinary=chosen(c[:,0,:3],[[106,112,111],[136,137,127],[162,155,129],[236,230,201]])
        paint=chosen(c[:,0,:3],[[236,230,201]])
        return data['Terrain'][0],p,ptr,acc,ordinary,paint
    p,c,ptr,acc=data['Terrain']
    road=[[77,78,76],[104,100,93],[155,139,113],[153,148,135]]
    other=[[73,128,133],[119,112,101],[63,67,69],[214,213,203],[218,217,208]]
    # The export writes the Delaunay ground once, followed by the ribbon runs.
    original=len(c)-data.get('steps',0)
    start=np.flatnonzero(~chosen(c[:original,0,:3],road+other))[-1]+1
    assert not (c[start:,0]!=c[start:,2]).any()
    ordinary=chosen(c[start:,0,:3],road)
    if original!=len(c):
        # Only horizontal walking faces. Edge detail has no area in plan.
        ordinary[original-start:]=chosen(c[original:,0,:3],[[130,137,134],[198,198,180]])
    return p[:start],p[start:],ptr+36*start,acc,ordinary,np.zeros(len(ordinary),bool)

def height(triangles,xz):
    a,b,c=triangles.transpose(1,0,2)
    v,w=b-a,c-a
    q=xz-a[:,[0,2]]
    area=v[:,0]*w[:,2]-v[:,2]*w[:,0]
    area[np.abs(area)<1e-7]=np.nan
    i=(q[:,0]*w[:,2]-q[:,1]*w[:,0])/area
    j=(v[:,0]*q[:,1]-v[:,2]*q[:,0])/area
    y=a[:,1]+i*v[:,1]+j*w[:,1]
    return np.where((i>=-1e-5)&(j>=-1e-5)&(i+j<=1.00001),y,np.nan)

def surface(ts):
    xy=ts[:,:,[0,2]]
    return sh.STRtree(sh.box(xy[:,:,0].min(1),xy[:,:,1].min(1),xy[:,:,0].max(1),xy[:,:,1].max(1)))

def sample(ts,index,points):
    pts=points.reshape(-1,2)
    idx,tid=index.query(sh.points(pts))
    values=np.full(len(pts),np.nan)
    np.fmax.at(values,idx,height(ts[tid],pts[idx]))
    return values.reshape(points.shape[:-1])

def spans(city):
    values=np.array([s.split('\t')[1:] for s in Path('/maps',city+'.land').read_text().splitlines() if s.startswith('E\t')],dtype=int)
    edges=values[values[:,-1]&1!=0,:4].reshape(-1,2,2)/1e4
    lines=sh.get_parts(sh.line_merge(sh.multilinestrings(sh.linestrings(edges))))
    return [sh.get_coordinates(l) for l in lines]

def survey(city, root=Path('/kit/FlightKit')):
    land,road,off,acc,select,paint=split(city,read(city,root))
    print(city,'terrain',len(land),'appended',len(road),'road',select.sum(), 'paint',paint.sum(), flush=True)
    t=surface(land)
    q=road[select].mean(1)
    overlap=sample(land,t,q[:,[0,2]])-q[:,1]
    print('centres intersecting ground',np.sum(overlap>0),'max',round(float(np.nanmax(overlap)),2),'m',flush=True)
    r=surface(road)
    for i,line in enumerate(spans(city)):
        bridge=sh.LineString(line)
        def extend(a,b):
            return a+(a-b)*5/np.linalg.norm(a-b)
        path=sh.LineString([extend(*line[:2]), *line, extend(*line[:-3:-1])])
        d=np.arange(0,path.length,.1)
        at=sh.get_coordinates(sh.line_interpolate_point(path,d))
        y=sample(road,r,at)
        h=np.fmax(sample(land,t,at),0)
        trace=np.fmax(h,y)
        m=round(float(np.max(abs(np.diff(trace)))),3)
        print(i,'length',round(bridge.length,1),'ends',np.round(y[[48,52,-53,-49]],2).tolist(),'missing',np.isnan(y).sum(),'largest step',m,flush=True)

if __name__=='__main__':
    for name in DIGEST: survey(name)
