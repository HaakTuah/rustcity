from decks import *
from tools.landscape import _tags
for city in DIGEST:
    kit=Path('/kit/FlightKit')
    raw=json.loads((kit/'simulation'/(city+'.json')).read_bytes())
    tags=_tags(kit,raw)
    trip=np.array([a.split(',') for a in Path('/out/route-export',city+'.routes.tsv').read_text().splitlines()[213].split('\t')[4:]],float)/1e4
    route=sh.LineString(trip)
    for directory in [kit,Path('/out/alignment4'),Path('/out/alignment5')]:
        land,roads,off,acc,keep,paint=split(city,read(city,directory))
        asphalt=roads[keep & ~paint]
        road=surface(asphalt)
        ground=surface(land)
        d=np.arange(0,route.length,.1)
        pts=sh.get_coordinates(sh.line_interpolate_point(route,d))
        top=sample(asphalt,road,pts)
        earth=sample(land,ground,pts)
        visible=np.fmax(top,np.fmax(earth,0))
        def runs(criterion):
            indices=np.flatnonzero(criterion)
            if len(indices)==0:return []
            groups=np.split(indices,np.flatnonzero(np.diff(indices)!=1)+1)
            return [(round(float(d[g[0]]),1),round(float(d[g[-1]]),1)) for g in groups]
        print(city,directory,'under',sum(top<earth),'worst step',round(np.max(abs(np.diff(visible))),3))
        print('under',runs(top<earth)[:70])
        print('no surface',runs(np.isnan(top))[:40])
        print('step',runs(abs(np.diff(visible))>.35)[:40])
        for j,line in enumerate(spans(city)):
            if route.intersection(sh.LineString(line).buffer(.025)).length<1:continue
            a,b=sorted([route.project(sh.Point(v)) for v in (line[0],line[-1])])
            kinds=set()
            for u,v in zip(line,line[1:]):
                edge=tuple(sorted(tuple(int(round(x*1e4)) for x in p) for p in [u,v]))
                kinds.update((t.get("highway"),t.get("bridge")) for t in tags[edge])
            mask=(d>=a-.5)&(d<=b+.5)
            print('bridge',j,round(a,1),round(b,1),kinds,'no asphalt',sum(mask&np.isnan(top)), 'ground above',sum(mask&(earth>top)), 'step',max(abs(np.diff(visible[mask]))))
