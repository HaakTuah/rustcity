"""Independent read-only joins. All planar calculations use full EPSG:25833 east,north metres.
Private. © OpenStreetMap contributors, ODbL 1.0. © Kartverket. © Norsk Polarinstitutt, PGC ArcticDEM where applicable. See original credits.
"""
import csv, hashlib, json, math, struct
from pathlib import Path
from collections import Counter
import numpy as np
import shapely as s
from shapely.ops import polygonize
from pyproj import Transformer

KIT=Path('/flight')
PACK=Path('/data/pack')
ROOT=Path('/lab')
CHURCH='osm/way/174344133'
SCHOOL='osm/way/174345554'
CITY='RustCity'
VALLEY='LongyearCity'
project=Transformer.from_crs('EPSG:4326','EPSG:25833',always_xy=True)
def digest(obj):return hashlib.sha256(canonical(obj).encode()).hexdigest()
def canonical(obj):return json.dumps(obj,sort_keys=True,ensure_ascii=False,allow_nan=False,separators=(',',':'))
def write(p,obj):Path(p).write_text(canonical(obj)+'\n')
def key(o):return 'osm/'+o['type']+'/'+str(o['id'])
def line(o):return s.LineString([project.transform(pt['lon'],pt['lat']) for pt in o['geometry']])
def footprint(o):
    if o['type']=='way':
        g=s.Polygon(line(o))
        if not g.is_valid:g=g.buffer(0)
    else:
        polys=list(polygonize([line(t) for t in o['members'] if t.get('role')=='outer']))
        if len(polys)!=1:raise ValueError(key(o)+' needs separate review')
        g=polys[0]
    if g.is_empty or not g.is_valid or g.geom_type!='Polygon':raise ValueError(key(o))
    return s.orient_polygons(g)
def load(city=CITY):
    meta=json.loads((KIT/'simulation'/(city+'.json')).read_text())
    assert meta['axes']==['east','up','south'] and meta['units']=='m' and meta['crs']=='EPSG:25833'
    origin=np.array([meta['origin_east_m'],meta['origin_north_m']])
    raw=json.loads((KIT/'gis'/('ros.json' if city==CITY else 'lyn.json')).read_text())
    elements=raw['elements']
    polygons={key(x):footprint(x) for x in elements if 'building' in x.get('tags',{})}
    buildings={b['id']:b for b in meta['buildings']}
    assert polygons.keys()==buildings.keys() and len(buildings)==len(meta['buildings'])
    return origin,elements,polygons,buildings
def sample(polys):
    e,n=np.mean([polys[i].centroid.coords[0] for i in (CHURCH,SCHOOL)],axis=0)
    p=s.Point(e,n)
    return p,sorted((i for i,v in polys.items() if p.distance(v.centroid)<=125))
class Glb:
    def __init__(self,p):
        raw=Path(p).read_bytes()
        magic,ver,total,n,typ=struct.unpack_from('<5I',raw)
        assert magic==0x46546c67 and ver==2 and total==len(raw) and typ==0x4e4f534a
        self.j=j=json.loads(raw[20:20+n])
        size,typ=struct.unpack_from('<2I',raw,20+n)
        self.data=memoryview(raw)[n+28:n+28+size]
        assert typ==0x004e4942 and size==len(self.data)
        self.named={node['name']:node for node in j['nodes'] if 'mesh' in node}
        assert len(self.named)==len(j['meshes'])
    def arrays(self,k):
        node=self.named[k]
        mesh=self.j['meshes'][node['mesh']]
        prim,=mesh['primitives']
        attrs=prim['attributes']
        assert mesh['name']==k and set(attrs)=={'POSITION','COLOR_0'} and 'indices' not in prim and prim.get('mode',4)==4
        def array(a,dtype,num):
            ac=self.j['accessors'][attrs[a]]
            view=self.j['bufferViews'][ac['bufferView']]
            assert 'byteStride' not in view and ac['type']=='VEC'+str(num)
            assert ac['componentType']==(5126 if num==3 else 5121)
            return np.frombuffer(self.data,dtype,ac['count']*num,view.get('byteOffset',0)+ac.get('byteOffset',0)).reshape(-1,num)
        return array('POSITION','<f4',3),array('COLOR_0','u1',4)
def painted(xyz):
    """Detect a nested pair of trim and panel quads in emitted triangle data, independent of random number generator."""
    t=xyz.reshape(-1,3,3).astype(float)
    # The exporter rounds metre coordinates onto a 1 cm grid before subtracting the model origin.
    starts=np.flatnonzero((abs(t[:,0,1]+.35)<.011)&(abs(t[:,1,1]+.35)<.011)&(t[:,2,1]>1.8))
    result=[]
    for a,b in zip(starts,starts[1:]):
        if b!=a+2:continue
        frame,panel=t[a],t[b]
        w1,w2=[np.linalg.norm(q[0]-q[1]) for q in (frame,panel)]
        d=panel[:2].mean(0)-frame[:2].mean(0)
        if abs(w1-w2-.22)<.03 and abs(frame[2,1]-panel[2,1]-.14)<.011 and abs(np.linalg.norm(d)-.058)<.016:
            result.append(panel[:2,[0,2]].mean(0)*[1,-1])
    return result
def audit(city):
    o,items,ps,bld=load(city)
    here=city==CITY
    c,ids=sample(ps) if here else (None,[])
    orig=Glb(KIT/(city+'.glb'))
    curr=Glb(PACK/(city+'.glb'))
    assert curr.named.keys()==orig.named.keys()==set(ps)|({'Terrain','Roads','Water'} if here else {'Terrain','Water'})
    assert not any(x in curr.j for x in ('images','textures'))
    rows=list(csv.DictReader((KIT/('gis/rost.csv' if here else 'lyr/height_screen.csv')).open()))
    stats=dict(city=city,count=len(ps),inputs={g:hashlib.sha256((base/(city+'.glb')).read_bytes()).hexdigest() for g,base in [('kit',KIT),('current',PACK)]})
    levels=Counter(row['height_source'] for row in bld.values())
    stats.update(heights=levels,all_capacities_null=all(x['capacity'] is None for x in bld.values()),raw_counter=Counter(x['type'] for x in items if 'building' in x.get('tags',{})),survey_rows=len(rows))
    if here:
        r={'osm/way/'+x['osm_id']:x for x in rows}
        assert r.keys()==ps.keys()
        def surveys(k):return sum(bool(r[k]['p90_'+y]) for y in ('19','24'))
        def gable(k):
            b=r[k]
            return bool(b['axis_19']) and b['axis_19']==b['axis_24'] and abs(float(b['pitch_19'])-float(b['pitch_24']))<=5
        assert all(gable(k)==(bld[k]['height_source']=='fit') and bool(surveys(k))==(bld[k]['height_source']!='proxy') for k in ps)
        stats.update(year_pairs=Counter(surveys(k) for k in ps),gable_agree=sum(map(gable,ps)),centroid_EN=list(c.coords[0]),inside=ids,
            sample_years=Counter(surveys(k) for k in ids),sample_fits=sum(map(gable,ids)),wall_crossing=sorted(k for k,v in ps.items() if v.distance(c)<=125<max(c.distance(s.Point(p)) for p in v.exterior.coords)),
            closest_excluded=min((p.centroid.distance(c),k) for k,p in ps.items() if k not in ids))
    else:stats.update(height_screen=Counter(r['status'] for r in rows))
    changes=[];records=[];verts=0;res=[];ds=[];lookup={};sverts=0
    raw_error={}; stats['modified_anchor_delta_m']=raw_error
    for k in curr.named:
        a,b=curr.arrays(k)
        x,y=orig.arrays(k)
        if not (curr.named[k]==orig.named[k] and np.array_equal(x,a) and np.array_equal(y,b)):changes.append(k)
        if k not in ps:continue
        p=ps[k];rec=bld[k]
        v=np.array(rec['position_m'])
        assert curr.named[k]['translation']==v.tolist()
        cen=o+v[[0,2]]*[1,-1]
        raw=p.centroid.distance(s.Point(cen))
        if not here:
            if raw>.003:raw_error[k]=round(raw,6)
            if k=='osm/way/369374414': # documented above-ground portal, not vault footprint
                cx=o[0]-3322.2
                p=s.box(cx-2.3,p.bounds[3]-12,cx+2.3,p.bounds[3])
            p=p.simplify(.045)
        drift=p.centroid.distance(s.Point(cen));res.append(drift)
        if drift>.003:raise ValueError((k,drift))
        assert len(a)==len(b)==rec['vertex_count'] and len(a)%3==0
        verts+=len(a)
        if not here:continue
        panels=painted(a)
        if len(panels)==1:
            offset=float(np.linalg.norm(panels[0]))
            ds.append(offset);lookup[k]=(cen+panels[0]).round(4).tolist()
        if k in ids:
            d=round(p.centroid.distance(c),4);sverts+=len(a)
            rect=p.minimum_rotated_rectangle
            dims=sorted({round(math.dist(a0,b0),2) for a0,b0 in zip(rect.exterior.coords,list(rect.exterior.coords)[1:])})
            records.append(dict(id=k,name=rec['name'],kind=rec['osm_building'],e=round(p.centroid.x,4),n=round(p.centroid.y,4),d=d,WH=dims,area=round(p.area,2),base=v[1],h=rec['model_height_m'],method=rec['height_source'],year19=r[k]['p90_19'],year24=r[k]['p90_24'],door_m=round(offset,4) if len(panels)==1 else None,vertices=len(a),rings=len(p.exterior.coords)-1))
    stats.update(mesh_or_transform_changed=changes,vertices=verts,max_centroid_error_m=max(res),outside_centres=sum(not p.covers(p.centroid) for p in ps.values()))
    if here:
        assert len(ds) and all(r['door_m'] is not None for r in records)
        stats.update(panel_matches=len(lookup),panel_median_m=float(np.median(ds)),panel_sample_median_m=float(np.median([x['door_m'] for x in records])),sample_vertices=sverts)
        write(ROOT/'baseline/door-centres.json',lookup)
        with (ROOT/'baseline/neighbourhood.tsv').open('w') as f:
            w=csv.DictWriter(f,fieldnames=records[0].keys(),delimiter='\t')
            w.writeheader();w.writerows(sorted(records,key=lambda x:x['d']))
    assert not (set(changes)&set(bld))
    return stats
if __name__=='__main__':
    for city in (CITY,VALLEY):
        counts=audit(city)
        write(ROOT/'baseline'/(city+'.json'),counts)
        print(canonical(counts))
