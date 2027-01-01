"""A local display correction for the metal footbridge with tagged steps.
Read the archived way labels, controls, and fitted ground. Only the terrain
primitive in a private derivative receives extra faces. A step count, colours,
edge detail and handrail dimensions are illustrative. No routing rules here.
"""
from pathlib import Path
import hashlib
import json
import math
import struct
import sys
import numpy as np
import shapely as sh
from decks import read, split, surface, sample, spans, linear, DIGEST
from tools.landscape import _tags
from tools.verify_link import model


def survey(city, kit):
    raw = json.loads((kit / 'simulation' / (city+'.json')).read_bytes())
    tags = _tags(kit, raw)
    lines = []
    for path in spans(city):
        labels = []
        for a, b in zip(path, path[1:]):
            edge = tuple(sorted(tuple(int(round(x*1e4)) for x in p) for p in [a, b]))
            ways = tags[edge]
            labels.append(next(t for t in ways if t.get('bridge') == 'yes'))
        if not any(t.get('highway') == 'steps' for t in labels):
            continue
        assert [t.get('highway') for t in labels] == ['steps','footway','steps']
        assert all(t.get('layer') == '1' and t.get('surface') == 'metal' for t in labels)
        assert all(t.get('handrail') == 'yes' and t.get('ramp') == 'no' for t in labels[::2])
        lines.append(path)
    return lines


def unit(x):
    return x / np.linalg.norm(x)


def section(side, y):
    return np.column_stack((side[:,0], np.broadcast_to(y, 2), side[:,1]))


def outline(path, deck):
    # Endpoints are fixed by the tagged graph. Read the crossing's width from
    # its existing middle strip instead of selecting a width from the town.
    b, c = path[1:3]
    n = unit(c-b)
    q = deck[:,:,[0,2]]
    mid = (q + np.roll(q,-1,axis=1)) / 2
    lengths = np.linalg.norm(q-np.roll(q,-1,axis=1),axis=2)
    widths = []
    for center in (b,c):
        use = (np.linalg.norm(mid-center,axis=2)<.003) & (lengths>1)
        found = lengths[use]
        assert len(found) == 1 and 1.5 < found[0] < 2.5
        widths.extend(found)
    assert abs(widths[0]-widths[1]) < .01
    half = sum(widths)/4
    normal = np.array([unit(path[1]-path[0]),n,n,unit(path[3]-path[2])])[:,::-1]*[1,-1]
    return path[:,None,:]+normal[:,None,:]*np.array([-half,half])[None,:,None]


def reconstruct(path, fitted, ground):
    p = outline(path, fitted)
    at = surface(fitted)
    refs = np.array(path)
    # Preserve the two observed ends of the existing footway in plan and
    # height. On the near bank the cross section ends exactly at the node.
    refs[0] -= .025 * unit(path[1]-path[0])
    refs[1] += .015 * unit(path[2]-path[1])
    refs[2] -= .015 * unit(path[2]-path[1])
    refs[3] += .010 * unit(path[3]-path[2])
    h = sample(fitted, at, refs)
    assert np.isfinite(h).all() and np.all(np.diff(h)>0)
    print('section width',np.linalg.norm(p[1,0]-p[1,1]),'surveyed ends',np.round(h,3))
    # Use adjoining lower and upper banks. Include the underlying crossing
    # road at the tail so that the virtual treads cannot dip beneath it.
    faces, rgb = [], []
    def quad(x,y,z,w,col):
        faces.extend(((x,y,z),(z,w,x)))
        rgb.extend((col,col))
    def upwards(a,b,col):
        # The original file's material is double sided. Upward normals keep
        # the tread lighting consistent even if that material changes.
        left,right=a
        end,start=b
        if np.cross(right-left,start-left)[1] > 0:
            quad(left,right,start,end,col)
        else:
            quad(left,end,start,right,col)
    def fascia(a,b,col):
        for x,y in zip(a,b):
            down = np.array([0,.105,0])
            quad(x,y,y-down,x-down,col)
    dark=(68,75,75)
    metal=(130,137,134)
    pale=(198,198,180)
    rise = np.array([0.,1.,0.])
    # Give both missing edges a distinct top, tread lip and vertical riser.
    for i in [0,2]:
        span=np.linalg.norm(path[i+1]-path[i])
        count=math.ceil((h[i+1]-h[i])/.16)
        assert 4<=count<=10
        # One short landing at the top of each flight. The upper end of
        # the second edge already has a road surface. Stop stepping there.
        line=sh.LineString(path[i:i+2])
        ds=np.arange(0,line.length,.025)
        samples=sh.get_coordinates(sh.line_interpolate_point(line,ds))
        road=sample(fitted,at,samples)
        higher=np.flatnonzero((road>h[i]+.38)&(ds>1.0))
        run=min(span-.25,ds[higher[0]]-.30 if len(higher) else span-.25)
        assert run/count>.26
        distance=np.r_[np.linspace(0,run,count+1),span]
        def xz(d):
            return p[i]+(p[i+1]-p[i])*d/span
        low=h[i]+.025
        print('flight',round(span,3),'treads',count,'rise estimate',round((h[i+1]-h[i])/count,3))
        for j,(a,b) in enumerate(zip(distance,distance[1:])):
            y=h[i]+.025+(h[i+1]-h[i])*min(1.,(j+1)/count)
            x=section(xz(a),y)
            z=section(xz(b),y)
            lip=section(xz(min(a+.052,b)),y)
            if j<count:
                quad(x[0],x[1],x[1]-rise*(y-low),x[0]-rise*(y-low),dark)
            upwards(x,lip,pale)
            upwards(lip,z,metal)
            fascia(x,z,dark)
            low=y
        # Handrails are upright double-sided strips. They have no area
        # in plan and cannot be sampled by the clients as a walking surface.
        for j,(lo,hi) in enumerate(zip(distance,distance[1:])):
            y0=h[i]+.025+(h[i+1]-h[i])*min(1.,j/count)
            y1=h[i]+.025+(h[i+1]-h[i])*min(1.,(j+1)/count)
            for x,y in zip(section(xz(lo),y0),section(xz(hi),y1)):
                if j%2==0 or j==count or j==count-1:
                    post(x,y,quad,dark)
                rail(x,y,quad)
                if hi-lo>1.7:
                    for f in (.33,.67): post(x+(y-x)*f,y,quad,dark)
    # Fit rails to the existing centre strip, including its original bend
    # in elevation. A thin edge gives the paper-thin deck a visible lip.
    for j in [0,1]:
        center=path[1:3]
        def edge(f):
            mid=center[0]+(center[1]-center[0])*f
            y=sample(fitted,at,np.array([mid]))[0]
            end=section(p[1]+(p[2]-p[1])*f,y+.025)
            return end[j]
        points=[edge(f) for f in np.linspace(.001,.999,9)]
        for x,y in zip(points,points[1:]):
            quad(x+.025*rise,y+.025*rise,y-.115*rise,x-.115*rise,dark)
            rail(x,y,quad)
            post(x,y,quad,dark)
        post(points[-1],points[-2],quad,dark)
    pos=np.array(faces,dtype='<f4')
    out=np.full(pos.shape[:2]+(4,),255,dtype='u1')
    out[:,:,:3]=linear(rgb)[:,None,:]
    assert len(pos)==len(out)
    assert np.isfinite(pos).all()
    assert np.linalg.norm(np.cross(pos[:,1]-pos[:,0],pos[:,2]-pos[:,0]),axis=1).min()>1.e-6
    return pos,out


def rail(x,y,quad):
    v = np.array([0.,1.,0.])
    for delta,color in [(1.,(207,139,62)),(.53,(85,92,91))]:
        a,b=x+delta*v,y+delta*v
        quad(a,b,b-.055*v,a-.055*v,color)


def post(x,y,quad,color):
    v=np.array([0.,1.,0.])
    a=x+unit(y-x)*.045
    quad(x,a,a+v,x+v,color)


def write(source,out,pos,cols):
    # Repack just the first two views, keeping every subsequent byte exactly.
    with model(source) as (g,f,base,n):
        data=f.read(n)
    assert len(data)==n
    terrain=next(m for m in g['meshes'] if m['name']=='Terrain')
    assert terrain['primitives'][0]['attributes']=={'POSITION':0,'COLOR_0':1}
    assert len(terrain['primitives'])==1 and 'extras' not in terrain
    terrain['extras']={'displayStepFaces':len(pos)}
    views=g['bufferViews']
    vals=g['accessors']
    assert views[0]['byteOffset']==0
    i=views[0]['byteLength']
    j=i+views[1]['byteLength']
    assert views[1]['byteOffset']==i
    assert all(v['byteOffset']>=j for v in views[2:])
    add=pos.nbytes+cols.nbytes
    views[0]['byteLength']+=pos.nbytes
    views[1]['byteOffset']+=pos.nbytes
    views[1]['byteLength']+=cols.nbytes
    for view in views[2:]:
        view['byteOffset']+=add
    for val in vals[:2]:
        val['count']+=3*len(pos)
    assert (pos>=vals[0]['min']).all() and (pos<=vals[0]['max']).all()
    body=data[:i]+pos.tobytes()+data[i:j]+cols.tobytes()+data[j:]
    assert len(body)==n+add and len(body)%4==0
    g['buffers'][0]['byteLength']=len(body)
    text=json.dumps(g,separators=(',',':'),ensure_ascii=False).encode('utf-8')
    text+=b' '*(-len(text)%4)
    prefix=struct.pack('<4sIII4s',b'glTF',2,28+len(text)+len(body),len(text),b'JSON')
    raw=prefix+text+struct.pack('<I4s',len(body),b'BIN\0')+body
    with out.open('xb') as f:
        f.write(raw)
    with model(out) as (check,f,base,n):
        assert check==g
        f.seek(base+j+add)
        assert f.read()==data[j:]
    print('asset',out.name,'faces',len(pos),'bytes',len(raw),hashlib.sha256(raw).hexdigest())


def validate(path,data,new):
    land,roads,_,_,keep,_=split('LongyearCity',new)
    line=sh.LineString(path)
    d=np.arange(.001,line.length,.025)
    xz=sh.get_coordinates(sh.line_interpolate_point(line,d))
    allh=sample(roads,surface(roads),xz)
    deck=roads[keep]
    walk=sample(deck,surface(deck),xz)
    earth=sample(land,surface(land),xz)
    assert np.isfinite(walk).all()
    assert np.allclose(allh,walk,atol=.0001)
    largest=max(abs(np.diff(walk)))
    print('samples',len(d),'min clearance',np.nanmin(walk-earth),'largest change',largest)
    assert np.nanmin(walk-earth)>.05 and largest<.19
    for a,b in zip(data['Terrain'][:2],new['Terrain'][:2]):
        assert np.array_equal(a,b[:len(a)])


def create(source,out):
    source=Path(source)
    out=Path(out)
    assert source!=out
    kit=Path('/kit/FlightKit')
    out.mkdir()
    for city in DIGEST:
        assert hashlib.sha256((kit/(city+'.glb')).read_bytes()).hexdigest()==DIGEST[city]
        src=source/(city+'.glb')
        dest=out/src.name
        if city=='RustCity':
            dest.write_bytes(src.read_bytes())
            assert dest.read_bytes()==src.read_bytes()
            continue
        path,=survey(city,kit)
        data=read(city,source)
        land,roads,_,_,keep,_=split(city,data)
        pos,cols=reconstruct(path,roads[keep],land)
        write(src,dest,pos,cols)
        validate(path,data,read(city,out))
    for name in ['FlightKit.md','_Lisens_License.txt']:
        (out/name).write_bytes(Path('/maps',name).read_bytes())


if __name__=='__main__':
    create(*sys.argv[1:])

