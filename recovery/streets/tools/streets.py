"""Construct candidate thresholds using the locked graph and the observed street inventory.
Work in EPSG:25833 offset east,north. Render and simulation both convert north to negative z.
"""
from foundation import *
from shapely.affinity import translate
import street_graph
from scipy.spatial import cKDTree

U=10000
def grid(p):return (int(round(p[0]*U)),int(round(-p[1]*U)))
def en(pt):return np.array([pt[0],-pt[1]])/U
def xy(pt):return np.array(pt.coords[0])[:2]
def unit(v):return v/max(np.linalg.norm(v),1e-12)
def simple(v,d=4):return np.asarray(v,dtype=float).round(d).tolist()
def loc(p,o):return translate(p,-o[0],-o[1])
def basis(p):
    r=np.asarray(p.minimum_rotated_rectangle.exterior.coords)
    d=np.diff(r,axis=0)
    u=unit(d[np.argmax(np.linalg.norm(d,axis=1))])
    if u[0]<0:u=-u
    return xy(p.centroid),u,np.array([-u[1],u[0]])

# Shared with the model. Approximate, deliberately excluded from surveyed infrastructure.
FENCE=[[469.,155.],[495.,162.5],[491.,182.],[464.,174.]]
def church_wall(obj):
    d=obj['approach'];n=np.array(d['normal']);u=np.array([-n[1],n[0]])
    bottom=np.array(d['apron'])
    for side,ext in [(1,12.),(-1,12.5)]:
        yield [bottom+side*u*1.85,bottom+side*u*7.4-n*.42,bottom+side*u*ext-n*2.1,bottom+side*u*(ext+.43)-n*16.]
def src_digest(p,b):
    return digest([b,s.to_wkt(s.normalize(p),rounding_precision=5)])
def nvdb(mid,o):
    stats={};found=[]
    for k in [87,95,96,5,48,174,25,1016]:
        raw=json.loads((ROOT/f'refs/roads/{k}.json').read_text())
        rows=raw['objekter']
        assert raw['metadata']['returnert']==raw['metadata']['antall']==len(rows)==len(set(x['id'] for x in rows))
        n=0
        for row in rows:
            geo=row['geometri'];assert geo['srid']==5973
            p=s.force_2d(s.from_wkt(geo['wkt']))
            if p.distance(mid)>125:continue
            if not geo.get('egengeometri'):raise ValueError('non-surveyed inventory item')
            found.append(dict(layer=k,source_id=row['id'],points=simple(np.asarray(p.coords)-o,3)))
            n+=1
        stats[str(k)]=[len(rows),n]
    return dict(coverage=stats,objects=found)
class Surface:
    """Sample top of the same packed dry ground and road triangles used by the game."""
    def __init__(self,centre,margin=260):
        g=Glb(PACK/'RustCity.glb')
        arr=[]
        for name in ['Terrain','Roads']:
            t=g.arrays(name)[0].reshape(-1,3,3)
            planar=t[:,:,[0,2]]*[1,-1]
            ix=((planar.max(1)>centre-margin)&(planar.min(1)<centre+margin)).all(1)
            arr.append(t[ix][:,:,[0,2,1]]*[1,-1,1])
        f=np.concatenate(arr)
        a,b,c=np.moveaxis(f,1,0)
        A=np.stack([b[:,:2]-a[:,:2],c[:,:2]-a[:,:2]],axis=2)
        mask=abs(np.linalg.det(A))>1e-7
        self.a=a[mask]; self.inv=np.linalg.inv(A[mask])
        self.dy=np.stack([b[:,2]-a[:,2],c[:,2]-a[:,2]],axis=1)[mask]
        self.tree=s.STRtree(s.polygons(f[mask,:,:2]))
    def __call__(self,pt):
        idx=self.tree.query(s.Point(pt))
        rel=(self.inv[idx]@(pt-self.a[idx,:2])[...,None])[:,:,0]
        ok=(rel.min(axis=1)>=-1e-5)&(rel.sum(axis=1)<=1.00001)
        if not ok.any():raise ValueError(('missing dry ground',pt))
        return float(np.max((self.a[idx,2]+(rel*self.dy[idx]).sum(1))[ok]))
def roads(items,o):
    ways=[];two={};local=[]
    for x in items:
        t=x.get('tags',{})
        if not (street_graph._walkable(t) or t.get('natural') in ('water','coastline') or t.get('waterway') in ('river','stream')):continue
        pts=np.array(line(x).coords)-o
        coords=list(map(grid,pts)); ways.append((t,x['nodes'],coords))
        if not street_graph._walkable(t):continue
        local.append((key(x),t,pts))
        for a,b in zip(coords,coords[1:]):
            two.setdefault(tuple(sorted([a,b])),set()).add(t['highway'])
    return street_graph._dry_mask(s,ways,CITY),two,local
def read_graph():
    lines=(PACK/'RustCity.streets').read_text().splitlines()
    nodes=[];edges=[];anchors={}
    for ln in lines[1:]:
        t,a,b=ln.split('\t')
        if t=='N':nodes.append((int(a),int(b)))
        elif t=='E':edges.append((int(a),int(b)))
        elif t=='A':anchors[a]=int(b)
        else:raise ValueError(t)
    return nodes,edges,anchors
class Network:
    def __init__(self,items,polys,o,nv):
        self.dry,source,self.ways=roads(items,o)
        self.nodes,self.edges,self.anchors=read_graph()
        self.xy=np.asarray([en(n) for n in self.nodes])
        self.tree=cKDTree(self.xy)
        self.tags={};self.borders=s.union_all(list(polys.values()))
        s.prepare(self.borders)
        self.rails=s.union_all([s.LineString(r['points']) for r in nv['objects'] if r['layer']==5])
        self.guards=s.union_all([self.rails.buffer(.27),self.borders.buffer(.25)])
        s.prepare(self.guards)
        self.touch={}
        for i,j in self.edges:
            k=tuple(sorted([self.nodes[i],self.nodes[j]]))
            if not source.get(k):raise ValueError(('unmapped',k))
            for n,m in [(i,j),(j,i)]:
                self.touch.setdefault(n,[]).append(m)
                self.tags.setdefault(n,set()).update(source[k])
        q=[next(iter(self.anchors.values()))];live=set(q)
        for n in q:
            for m in self.touch[n]:
                if m not in live:q.append(m);live.add(m)
        assert set(self.anchors.values())<=live
        self.live=live
    def candidates(self,k,p,choice=None):
        """Enumerate side-normal exits. Guard against clipped corners, another wall, rail or water.
        Door location is never certified by an OSM endpoint, ownership or accessibility unknown.
        """
        cen=xy(p.centroid); ring=list(p.exterior.coords); choices=[]
        options=sorted((np.linalg.norm(self.xy[i]-cen),i) for i in self.tree.query_ball_point(cen,89) if i in self.live)
        for j,(a,b) in enumerate(zip(ring,ring[1:])):
            d=np.subtract(b,a);L=np.linalg.norm(d)
            if L<1.76:continue
            u=unit(d);n=np.array([u[1],-u[0]])
            if choice and n@choice['facing']<.96:continue
            for dist,i in options:
                node=self.xy[i];along=(node-a)@u;away=(node-a)@n
                if away<.75 or away>65:continue
                proposed=[L*.5,np.clip(along,1.0,L-1.0),np.clip(round(along/2.65)*2.65,1.,L-1.)]
                if choice:proposed=[L*choice['along']]
                for h in sorted(set(proposed)):
                    door=a+h*u
                    if min(h,L-h)<.84:continue
                    approach=choice.get('apron',1.07) if choice else 1.07
                    landing=door+n*min(approach,away*.86)
                    if choice and away<approach+.08:continue
                    z=[en(grid(x)) for x in (door,landing,node)]
                    visible=s.LineString([z[0]+.30*n,z[1],z[2]])
                    inside=s.LineString([cen,door])
                    if not p.buffer(.015).covers(inside) or self.guards.intersects(visible):continue
                    if not self.dry(grid(door),grid(landing)) or not self.dry(grid(landing),grid(node)):continue
                    length=s.LineString(z).length
                    if length>70:continue
                    path=bool(self.tags[i]&{'footway','cycleway','path','pedestrian'})
                    tip='footway' in self.tags[i] and len(self.touch[i])==1
                    score=(length+abs(h-along)*.40+.12*abs(h-L*.5)+.05*inside.length
                            +max(0,4-L)*1.25-(3 if path else 0)-(4 if tip and length<5 else 0))
                    if choice:score+=math.dist(door,choice['near'])*30
                    choices.append((round(score,4),j,i,round(float(h),4),dict(
                        door=simple(z[0]),apron=simple(z[1]),street=simple(z[2]),index=i,
                        wall=j,fraction=round(h/L,6),side_m=round(L,4),normal=simple(n,7),access=sorted(self.tags[i]),
                        distance_m=round(length,4),indoor_m=round(inside.length,4),at_path_tip=tip)))
        if choices:return min(choices,key=lambda x:x[:4])[-1]
        return None
def insert(network,records,dest):
    nodes=network.nodes.copy();edges=network.edges.copy()
    anchors=network.anchors.copy()
    land=(PACK/'RustCity.land').read_text().splitlines()
    head=land[0].split('\t')
    assert (int(head[6]),int(head[7]))==(len(nodes),len(edges))
    for k,r in records.items():
        if r is None:continue
        j=len(nodes);anchors[k]=j
        nodes.extend([grid(r['door']),grid(r['apron'])])
        for a,b in ((j,j+1),(j+1,r['index'])):
            edges.append((a,b))
            v,w=sorted([nodes[a],nodes[b]])
            # Conservative dismount on the short approach. A carried bicycle remains a bicycle trip.
            land.append('\t'.join(map(str,['E',*v,*w,2])))
    assert len(nodes)==len(set(nodes))
    head[6:8]=[str(len(nodes)),str(len(edges))];land[0]='\t'.join(head)
    out=['rustcity-streets\t1\tRustCity']
    for x,lst in [('N',nodes),('E',edges),('A',sorted(anchors.items()))]:
        out.extend(f'{x}\t{a}\t{b}' for a,b in lst)
    dest.mkdir(exist_ok=True)
    (dest/'RustCity.land').write_text('\n'.join(land)+'\n')
    (dest/'RustCity.streets').write_text('\n'.join(out)+'\n')
    (dest/'RustCity.plan').write_bytes((PACK/'RustCity.plan').read_bytes())
def analyse():
    o,items,p,b=load()
    centre,ids=sample(p)
    nv=nvdb(centre,o)
    polygons={k:loc(q,o) for k,q in p.items()}
    network=Network(items,polygons,o,nv)
    c=xy(centre)-o;surface=Surface(c)
    existing=json.loads((ROOT/'baseline/door-centres.json').read_text())
    data={};check=[]
    # Reserve fitted landings before trying generic exits from nearby buildings.
    # A graph endpoint at another entrance is a particularly misleading short cut.
    patches={k:ROOT/'corrections'/(k.replace('/','-')+'.json') for k in ids}
    manual={k:json.loads(v.read_text())['door'] for k,v in patches.items()
            if v.is_file() and 'door' in json.loads(v.read_text())}
    keep=[network.guards,s.LineString(FENCE).buffer(.52)]
    fitted={}
    for k,choice in sorted(manual.items()):
        door=network.candidates(k,polygons[k],choice)
        if not door or math.dist(door['door'],choice['near'])>.35:raise ValueError('misregistered threshold '+k)
        fitted[k]=door
        keep.append(s.LineString([door['door'],door['apron']]).buffer(1.95 if k==CHURCH else .98))
        if k==CHURCH:
            keep.extend(s.LineString(z).buffer(.68) for z in church_wall({'approach':door}))
    network.guards=s.union_all(keep);s.prepare(network.guards)
    for k in ids:
        q=polygons[k]
        r=fitted.get(k) or network.candidates(k,q)
        if not r:raise ValueError('no clear entrance, review '+k)
        if r:
            r['ground_m']=[round(surface(a),4) for a in [r['door'],r['apron'],r['street']]]
            r['input']=src_digest(q,b[k])
        data[k]=r
        pos=xy(q.centroid)
        nearest=next(i for _,i in sorted((math.dist(x,pos),i) for i,x in enumerate(network.xy)) if network.dry(grid(pos),network.nodes[i]))
        j=network.anchors.get(k,nearest)
        old=s.LineString([pos,network.xy[j]])
        off=old.distance(s.Point(np.asarray(existing[k])-o))
        check.append(dict(id=k,in_plan=k in network.anchors,gap=round(off,4),length=round(old.length,4),old=simple(network.xy[j]),neighbour_blocked=any(old.intersects(v) for m,v in polygons.items() if m!=k)))
        print(k[-5:],b[k]['osm_building'],('anchor' if k in network.anchors else 'unused'),round(off,2),simple(network.xy[j],1),'->',([simple(r[a],1) for a in ('door','street','ground_m')],r['access'],r['wall']) if r else 'UNRESOLVED')
    write(ROOT/'evidence/link-baseline.json',check)
    write(ROOT/'variants/approaches.json',data)
    write(ROOT/'variants/inventory.json',nv)
    print(nv['coverage'],sum(r is not None for r in data.values()))
    insert(network,data,ROOT/'pack')
if __name__=='__main__':analyse()
