"""Audit the supplied snapshots against route exports without using the graph builder."""
from collections import defaultdict
import json
from math import isqrt, dist
from pathlib import Path
import stat
import sys
import shapely as sh
from shapely.ops import polygonize, unary_union
from pyproj import Transformer


def read(path, limit):
    if not stat.S_ISREG(path.lstat().st_mode):
        raise ValueError("Expected regular file")
    with path.open("rb") as src:
        raw = src.read(limit + 1)
    if len(raw) > limit:
        raise ValueError("Unexpected file size")
    return raw.decode("utf8")


def segment(a, b):
    return (a,b) if a < b else (b,a)


def length(a, b):
    v = (a[0]-b[0])**2 + (a[1]-b[1])**2
    return isqrt(v-1)+1 if v else 0


def check(kit, folder, name):
    # Reproject the raw geometry one point at a time, with latitude first.
    raw = json.loads(read(kit / 'simulation' / (name+'.json'), 1048576))
    assert raw['world'] == name and raw['crs'] == 'EPSG:25833'
    base = raw['origin_east_m'], raw['origin_north_m']
    projector = Transformer.from_crs("EPSG:4326", raw['crs'])
    def point(node):
        x, y = projector.transform(node['lat'], node['lon'], errcheck=True)
        return round(10000*(x-base[0])), round(10000*(base[1]-y))

    coasts, lakes, rivers = [], [], []
    streets, tagged = defaultdict(list), set()
    endpts = set()
    files = ['gis/ros.json'] if name=='RustCity' else ['gis/lyn.json', 'fly/long/extra.json']
    for source in files:
        for part in json.loads(read(kit / source, 4194304))['elements']:
            tags = part.get('tags', {})
            if not any(k in tags for k in ('highway', 'natural', 'waterway')):
                continue
            locs = list(map(point, part.get('geometry', ())))
            if tags.get('natural') == 'coastline':
                coasts.append(sh.LineString(locs))
            if tags.get('natural') == 'water':
                lakes.append(sh.Polygon(locs).buffer(0))
            if tags.get('waterway') in ('stream','river') and tags.get('tunnel','no')=='no':
                rivers.append(sh.LineString(locs))
            if 'highway' in tags:
                for a,b in zip(locs,locs[1:]):
                    streets[segment(a,b)].append(tags)
                    if tags.get('bridge')=='yes':
                        tagged.add(segment(a,b))
                if tags.get('bridge')=='yes':
                    endpts.update((locs[0],locs[-1]))
    # Polygonize the clipped coastline with the scene boundary. Keep polygons containing
    # a building. This independent audit only asks about the supplied occupied land.
    buildings = {tuple(round(x*10000) for x in b['position_m'][::2]) for b in raw['buildings']}
    if name=='LongyearCity':
        box = sh.box(-120000000,-120000000,120000000,120000000)
        cells = list(polygonize(unary_union([box.boundary,*coasts])))
        coast = max(cells,key=lambda area:sum(area.covers(sh.Point(p)) for p in buildings))
    else:
        coast = unary_union(list(polygonize(coasts)))
    land = coast.difference(unary_union(lakes))
    water = unary_union(rivers)
    sh.prepare(land)
    sh.prepare(water)
    def dry(a,b):
        line = sh.LineString((a,b)) if a!=b else sh.Point(a)
        return land.covers(line) and not water.intersects(line)
    def allowed(way):
        return (way.get('foot',way.get('access')) not in ('no','private')
                and way.get('ford','no')=='no' and 'sac_scale' not in way)
    bridge_count = stairs = bike_no = caution = 0
    shared = set()
    legs = 0
    exceptions = set()
    sample = {}
    lines = read(folder / (name+'.routes.tsv'), 16777216).splitlines()
    assert len(lines) == 500
    for i,line in enumerate(lines):
        fields = line.split('\t')
        path = [tuple(map(int,w.split(','))) for w in fields[4:]]
        assert 3 <= len(path) <= 20002 and path[0] in buildings and path[-1] in buildings
        for a,b in ((path[0],path[1]),(path[-1],path[-2])):
            assert dry(a,b) and length(a,b) <= 900000
        total = sum(length(a,b) for a,b in zip(path,path[1:]))
        middle = total - length(*path[:2]) - length(*path[-2:])
        assert list(map(int,fields[:4]))==[i,total,middle,max(1,(total+4999999)//5000000)]
        has_bridge = has_steps = restricted = False
        for x,y in zip(path[1:-2],path[2:-1]):
            legs += 1
            k = segment(x,y)
            ways = [w for w in streets[k] if allowed(w)]
            assert ways, "unmatched or restricted centreline"
            has_bridge |= k in tagged
            has_steps |= all(w['highway']=='steps' for w in ways)
            restricted |= all(w.get('bicycle')=='no' for w in ways)
            if k not in shared and k not in tagged and not dry(x,y):
                exceptions.add(k)
            shared.add(k)
        bridge_count += has_bridge
        stairs += has_steps
        bike_no += restricted
        caution += has_steps or restricted
        if name=='RustCity' and i==213:
            sample=dict(bridge=has_bridge,walk_ticks=int(fields[3]),street_m=middle/10000,
                        access_m=(total-middle)/10000,grid_m=sum(abs(x-y) for x,y in zip(path[0],path[-1]))/10000)
    # Check the total length from each wet crossing endpoint through all exception segments.
    left = set(exceptions)
    longest = 0
    for root in sorted(endpts):
        if dry(root,root):
            continue
        queue=[(root,0)]
        while queue:
            point,offset = queue.pop()
            for edge in list(left):
                if point in edge:
                    left.remove(edge)
                    nxt = edge[1] if edge[0]==point else edge[0]
                    d = offset + dist(*edge)
                    assert d<=250000
                    if dry(nxt,nxt):
                        longest=max(longest,d)
                    else:
                        queue.append((nxt,d))
    assert not left and (not exceptions or longest>0)
    print(name,'commutes',len(lines),'street_steps',legs,'unique_segments',len(shared),
          'bridge_users',bridge_count,'approach_edges',len(exceptions),
          'longest_approach_m',round(longest/10000,3),'stairs',stairs,'bicycle_no',bike_no,'either',caution)
    if sample:
        print('fictional_resident_213',sample)


if __name__ == '__main__':
    if not __debug__ or len(sys.argv)!=3:
        sys.exit("Use Python without -O. Supply the FlightKit and separate routes folder.")
    for world in ('RustCity','LongyearCity'):
        check(Path(sys.argv[1]),Path(sys.argv[2]),world)
