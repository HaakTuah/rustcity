"""Independent geometry and route checks on serialized outputs, with no renderer or game internals.
Compares against the original route export and all 500 resident day records in each of three paths.
"""
from pathlib import Path
import csv, math, json, struct, hashlib
from collections import Counter
import numpy as np
import shapely as sh
from foundation import load, sample, Glb, ROOT, PACK, write, CHURCH, SCHOOL
from shapely.affinity import translate
from streets import Surface
ev=ROOT/'evidence'
read=lambda f:json.loads(f.read_text())
def decode():
    data=(ROOT/'pack/layers.bin').read_bytes()
    b=read(ROOT/'variants/batches.json')
    assert hashlib.sha256(data).hexdigest()==b['blob'] and data[:4]==b'RCS1'
    h=4;parts={}
    while h<len(data):
        size,n=struct.unpack_from('<BI',data,h);h+=5
        k=data[h:h+size].decode();h+=size
        assert n>0 and n%3==0 and k not in parts
        end=h+16*n
        p=np.frombuffer(data,'<f4',count=3*n,offset=h).astype(float).reshape((-1,3))
        cl=np.frombuffer(data,'u1',count=4*n,offset=h+12*n).reshape(-1,4)
        assert np.isfinite(p).all() and np.all(cl[:,3]==255)
        if k[1:].startswith('osm/'):
            assert b[k[0]][k[1:]]['digest']==hashlib.sha256(data[h:end]).hexdigest()
        parts[k]=(p[:,[0,2,1]]*[1,-1,1],cl)
        h=end
    assert len(parts)==18*4+2 and h==len(data)
    return parts
def route(path):
    data={}
    for line in path.read_text().splitlines():
        raw=line.split('\t')
        i,d=int(raw[0]),int(raw[1])
        assert i not in data
        points=[tuple(map(int,x.split(','))) for x in raw[4:]]
        def dist(a,b):
            q=sum((u-v)**2 for u,v in zip(a,b));return math.isqrt(q-1)+1 if q else 0
        length=sum(map(dist,points,points[1:]))
        assert d==length, (i,d,length)
        data[i]=(d,points)
    assert set(data)==set(range(500))
    return data
def decisions():
    delta={}
    for test in ['own','breakfast','together']:
        f='RustCity-'+test+'.tsv'
        before,after=[list(csv.DictReader((p/f).open(),delimiter='\t')) for p in (Path('/prior'),ev)]
        assert len(before)==500==len(after)
        changed={}
        for i,(a,b) in enumerate(zip(before,after)):
            assert i==int(a['resident'])==int(b['resident']) and a.keys()==b.keys()
            fields={k:[a[k],b[k]] for k in a if a[k]!=b[k]}
            if fields: changed[str(i)]=fields
        delta[test]=changed
    return delta
def audit_obstructions(nodes,adj,local,trips):
    """Use actual viewer stops and quantised game routes, including unused approaches."""
    fixed=[]
    for ln in (ROOT/'pack/thresholds.tsv').read_text().splitlines():
        if ln.startswith('F\t'):
            x,y,u,v,r=map(float,ln.split('\t')[1:])
            assert 0<r<=.6
            centre=sh.LineString([(x,y),(u,v)]) if (x,y)!=(u,v) else sh.Point(x,y)
            fixed.append(centre.buffer(r))
    obs=sh.union_all(fixed)
    assert len(fixed)>0 and obs.is_valid
    sh.prepare(obs)
    stairs={k:sh.LineString([r['approach'][x] for x in ['door','apron']]).buffer(r['approach']['stair_width']*.5)
            for k,r in local.items()}
    gaps={};edges=0;hit=[]
    for k,r in local.items():
        path=sh.LineString([r['approach'][x] for x in ['door','apron','street']])
        hard=obs.distance(path)
        other=min(f.distance(path) for m,f in stairs.items() if m!=k)
        gaps[k]=dict(furniture=round(hard,3),another_stair=round(other,3))
        if min(hard,other)<.3:hit.append([k,'approach'])
    for i,lst in adj.items():
        for j in lst:
            if i>=j:continue
            edges+=1
            if obs.intersects(sh.LineString(np.array([nodes[i],nodes[j]])*[.0001,-.0001])):hit.append(['edge',i,j])
    for i,(_,p) in trips.items():
        if obs.intersects(sh.LineString(np.array(p)*[.0001,-.0001])):hit.append(['path',i])
    out={'sites':gaps,'links':edges,'paths':len(trips),'viewer_barriers':len(fixed),'contacts':hit}
    write(ev/'barriers.json',out)
    print(edges,'edges,',len(fixed),'stops,',len(trips),'routes,',len(gaps),'approaches.',len(hit),'conflicts')
    assert not hit,hit[:5]
def trace(i,old,new):
    a,b=old[i],new[i]
    j=next(j for j,(p,q) in enumerate(zip(a[1],b[1])) if p!=q)
    def leg(r):
        def length(v,w):
            sq=sum((x-y)**2 for x,y in zip(v,w))
            return math.isqrt(sq-1)+1 if sq else 0
        points=r[1][j-1:];parts=list(map(length,points,points[1:]))
        return dict(common_m=(r[0]-sum(parts))/10000,total_m=r[0]/10000,tail_m=sum(parts)/10000,
                    parts_m=[n/10000 for n in parts],tail_en=[[x/10000,-y/10000] for x,y in points])
    x,y=leg(a),leg(b)
    assert x['common_m']==y['common_m']
    return dict(before=x,after=y,saved_m=(a[0]-b[0])/10000)
def run():
    parts=decode()
    out={}
    o,_,ps,model=load()
    origin=sh.Point(*np.subtract(sample(ps)[0].coords[0],o)); region=origin.buffer(125)
    walls={k:translate(q,-o[0],-o[1]) for k,q in ps.items()}
    local=read(ROOT/'variants/hybrid.json')
    assert set(local)==set(sample(ps)[1])
    surf=Surface(np.array(origin.coords[0]))
    all_walls=sh.union_all(list(walls.values()))
    obstructions=read(ROOT/'variants/inventory.json')['objects']
    rails=sh.union_all([sh.LineString(x['points']) for x in obstructions if x['layer']==5])
    poles=sh.union_all([sh.Point(x['points'][0]) for x in obstructions if x['layer'] in [87,95]])
    graph=(ROOT/'pack/RustCity.streets').read_text().splitlines()[1:]
    nodes=[];adj={};anchors={}
    for row in graph:
        tag,x,y=row.split('\t')
        if tag=='N':nodes.append((int(x),int(y)))
        if tag=='A':anchors[x]=int(y)
        if tag=='E':
            i,j=int(x),int(y)
            adj.setdefault(i,set()).add(j)
            adj.setdefault(j,set()).add(i)
    gates={};measured=[];warnings={}
    for k,rec in local.items():
        e=rec['approach']
        i=anchors[k]
        assert adj[i]=={i+1} and adj[i+1]=={i,e['index']}
        pts=np.array([nodes[j] for j in (i,i+1,e['index'])])*[.0001,-.0001]
        q=walls[k]
        assert q.boundary.distance(sh.Point(pts[0]))<.0001
        assert np.max(np.abs(pts-[e[a] for a in ('door','apron','street')]))<.00006
        assert q.buffer(.0001).covers(sh.LineString([q.centroid,pts[0]]))
        assert (pts[1]-pts[0])@e['normal']>.5 and abs(np.cross(np.r_[pts[1]-pts[0],0],np.r_[e['normal'],0])[2])<.00012
        line=sh.LineString([pts[0]+np.array(e['normal'])*.30,*pts[1:]])
        assert not line.intersects(all_walls) and not line.intersects(rails)
        gates[nodes[i]]=k
        label='!%d,%d,%d,%d'%(*nodes[i],*np.rint(np.array(e['hinge'])*[10000,-10000]))
        leaf=parts[label][0]+[*e['hinge'],0]
        n=np.array(e['normal']);u=np.array([-n[1],n[0]])
        rel=leaf[:,:2]-pts[0]
        t=rel@u;mid=(t.min()+t.max())*.5
        assert abs(mid)<.0002 and abs(np.ptp(t)-e['width'])<.0002 and abs((rel@n).min()-.0735)<.0002
        # The centre join of a double leaf continues to the floor.
        assert abs(leaf[:,2].min()-e['threshold']-(0 if e['width']>1.4 else .012))<.001
        sill=abs(leaf[:,2]-e['threshold']-.012)<.001
        assert sill.sum()==3 and abs(np.ptp(t[sill])-e['width'])<.001
        for mode in 'BDE':
            mesh=parts[mode+k][0]+np.array(model[k]['position_m'])[[0,2,1]]*[1,-1,1]
            assert np.isfinite(mesh).all()
            assert abs((mesh[:,:2].mean(0)-np.array(q.centroid.coords[0]))@u)<max(10,math.sqrt(q.area))
            # A fitted roof may intentionally project beyond a wall. Distance is planar.
            extent=sh.multipoints(mesh[:,:2]).convex_hull
            measured.append([k,mode,len(mesh)//3,float(mesh[:,2].max()-rec['base_m']),float(q.intersection(extent).area/q.area),float(extent.difference(q).area)])
        heights=np.r_[e['threshold'],e['sills'],np.ravel(e['profile']),surf(pts[2])]
        series=np.linspace(pts[1],pts[2],max(3,round(math.dist(*pts[1:])/.24)+1))
        ground=np.array([surf(p) for p in series])
        pitch=np.abs(np.diff(ground))/np.linalg.norm(np.diff(series,axis=0),axis=1)
        warnings[k]={'approach_m':e['distance_m'],'max_step_m':round(float(max(abs(np.diff(heights)))),4),'max_local_slope':round(float(max(pitch)),3),
                        'total_slope':round(float(abs(ground[0]-ground[-1])/math.dist(*pts[1:])),3),
                        'max_finish_jump_m':round(float(abs(heights[-1]-heights[-2])),4),
                        'extra_risers_over_5cm':int((abs(np.diff(heights[len(e['sills']):]))>.05).sum()),
                        'pole_clearance_m':round(line.distance(poles),3),'rail_clearance_m':round(line.distance(rails),3),'wall_clearance_m':round(line.distance(all_walls),3)}
    with (ev/'footprints.tsv').open('w') as f:
        w=csv.writer(f,delimiter='\t',lineterminator='\n');w.writerow(['id','method','triangles','top_above_base_m','outline_inside_hull','excess_hull_m2']);w.writerows(measured)
    write(ev/'approach-audit.json',warnings)
    assert len(gates)==18
    old=route(Path('/data/route-export/RustCity.routes.tsv'));new=route(ev/'routes.tsv')
    audit_obstructions(nodes,adj,local,new)
    write(ev/'two-routes.json',{str(i):trace(i,old,new) for i in [9,310]})
    counts=Counter();hits=Counter();risky=[];affected=[];seen={}
    inset=all_walls.buffer(-.03);sh.prepare(inset)
    sampled=sh.union_all([walls[k] for k in local]).buffer(-.03);sh.prepare(sampled)
    for i,(d,p) in new.items():
        if old[i]!=(d,p):affected.append(i)
        for sign,leg in [(1,p),(-1,p[::-1])]:
            k=gates.get(leg[1])
            if not k:continue
            root=anchors[k]
            assert nodes[root+1]==leg[2] and nodes[local[k]['approach']['index']]==leg[3]
            counts['home' if sign==1 else 'job']+=1;hits[k]+=1
        # Check the full stored path in the catchment, except intentional inside-building spans.
        for j,(a,b) in enumerate(zip(p,p[1:])):
            key=tuple(sorted([a,b]))
            if key in seen:
                seen[key]['residents'].add(i)
                continue
            line=sh.LineString(np.array([a,b])*[.0001,-.0001])
            problems=[]
            intentional=(j==0 and b in gates) or (j+2==len(p) and a in gates)
            if line.intersects(region) and not intentional:
                section=line.intersection(region)
                if section.intersects(rails):problems.append('rail')
                if section.intersects(poles.buffer(.35)):problems.append('pole')
                if section.intersects(inset):
                    problems.append('sampled-outline' if section.intersects(sampled) else 'existing-outline-outside-sample')
            seen[key]=dict(issues=problems,residents={i})
    for seg,item in sorted(seen.items()):
        if item['issues']:risky.append(dict(ends=seg,issues=item['issues'],residents=sorted(item['residents'])))
    write(ev/'route-warnings.json',risky)
    out=dict(marked_doors=len(gates),legs=counts,by_site=hits,changed=affected,changes=decisions(),warnings=len(risky),
        categories=Counter(t for r in risky for t in r['issues']),residents_warned=len(set(i for r in risky for i in r['residents'])),steps_over_18cm=[k for k,x in warnings.items() if x['max_step_m']>.18],
        approaches_steeper_than_8pc_mean=[k for k,x in warnings.items() if x['total_slope']>.08])
    write(ev/'physical.json',out)
    print(len(affected),'changed.',counts,'Doors with trips',len(hits),'Issues',out['categories'],out['residents_warned'],'residents, high steps',out['steps_over_18cm'])
    print('Movement or outcome deltas',[(k,len(v),sorted(set(k2 for c in v.values() for k2 in c))) for k,v in out['changes'].items()])
if __name__=='__main__':run()
