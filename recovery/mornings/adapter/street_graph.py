"""Build a local pedestrian graph from the two FlightKit snapshots.

Roads join at shared OSM nodes only. Never join disconnected islands by proximity.
The short, dry centre-to-road links approximate access to buildings.
Derived graph data retains the original © OpenStreetMap contributors, ODbL 1.0
attribution. Keep the graph with the private map inputs.
"""

import json
import math
from pathlib import Path
import stat

import overlay

U = overlay.UNITS
SNAP = 90 * U
APPROACH = 25 * U
HIGHWAYS = frozenset(("secondary", "tertiary", "residential", "living_street",
                      "service", "unclassified", "pedestrian", "footway",
                      "path", "track", "cycleway", "steps"))


def _read(path, limit=4_194_304):
    if not stat.S_ISREG(path.lstat().st_mode):
        raise ValueError("Expected a regular FlightKit file")
    with path.open("rb") as fh:
        data = fh.read(limit + 1)
    if len(data) > limit:
        raise ValueError("FlightKit file exceeds its size limit")
    return json.loads(data.decode("utf8"))


def _walkable(tags):
    return (tags.get("highway") in HIGHWAYS
            and tags.get("foot", tags.get("access")) not in ("no", "private")
            and tags.get("area") != "yes"
            and tags.get("ford", "no") == "no"
            and "sac_scale" not in tags)


def _dry_mask(sh, ways, world):
    """Match the supplied flight meshes' coastline conventions in east/south."""
    coasts, lakes, streams = [], [], []
    for tags, _, points in ways:
        if tags.get("natural") == "coastline":
            coasts.append(sh.LineString(points))
        elif tags.get("natural") == "water":
            if len(points) < 4 or points[0] != points[-1]:
                raise ValueError("Expected closed water outlines")
            lakes.append(sh.Polygon(points).buffer(0))
        elif tags.get("waterway") in ("river", "stream") and tags.get("tunnel", "no") == "no":
            streams.append(sh.LineString(points))
    if world == "RustCity":
        land = sh.union_all(sh.get_parts(sh.polygonize(coasts)))
    else:
        # This snapshot has one coast crossing the north and west scene edges.
        box = sh.box(-12000*U, -12000*U, 12000*U, 12000*U)
        if len(coasts) != 1:
            raise ValueError("Expected the LongyearCity coastline")
        coast = box.intersection(coasts[0])
        if (coast.geom_type != "LineString" or coast.is_empty
                or coast.coords[0][1] != -12000*U or coast.coords[-1][0] != -12000*U):
            raise ValueError("Unexpected LongyearCity scene bounds")
        sea = sh.Polygon([*coast.coords, (-12000*U, -12000*U)]).buffer(0)
        land = box.difference(sea)
    if land.is_empty:
        raise ValueError("Missing usable coastlines")
    land = land.difference(sh.union_all(lakes))
    streams = sh.union_all(streams)
    sh.prepare(land)
    sh.prepare(streams)

    def dry(a, b):
        segment = sh.Point(a) if a == b else sh.LineString((a, b))
        return land.covers(segment) and not streams.intersects(segment)

    return dry


def _approach(nodes, position, bridges, dry):
    """Only extend a tagged bridge along its mapped road to the first dry node.

    The asphalt approach on Røst continues beyond the bridge tag while still
    offshore in the shoreline snapshot. Reject a gap longer than 25 m, a wet
    dead end, or a departure from an already dry bridge endpoint.
    """
    for source, a in enumerate(nodes):
        if a not in bridges or dry(position[a], position[a]):
            continue
        for direction in (-1, 1):
            length = 0
            run = []
            i = source
            while 0 <= i + direction < len(nodes):
                u, v = nodes[i], nodes[i + direction]
                length += math.dist(position[u], position[v])
                if length > APPROACH:
                    break
                run.append(tuple(sorted((u, v))))
                if dry(position[v], position[v]):
                    yield from run
                    break
                i += direction


def _network(ways, dry):
    """Take the largest connected component, as in the routing probe."""
    position, roads, bridges = {}, [], set()
    for tags, nodes, points in ways:
        if not _walkable(tags):
            continue
        if len(nodes) != len(points) or len(nodes) < 2:
            raise ValueError("Incomplete OSM road geometry")
        for n, point in zip(nodes, points):
            if type(n) is not int or n <= 0 or position.setdefault(n, point) != point:
                raise ValueError("Invalid road node identity")
        bridge = tags.get("bridge") in ("yes", "viaduct", "boardwalk", "movable")
        if bridge:
            bridges.update((nodes[0], nodes[-1]))
        roads.append((nodes, bridge))

    graph = {}
    for nodes, bridge in roads:
        approach = set(_approach(nodes, position, bridges, dry)) if not bridge else set()
        for a, b in zip(nodes, nodes[1:]):
            if position[a] == position[b]:
                continue
            if bridge or tuple(sorted((a, b))) in approach or dry(position[a], position[b]):
                graph.setdefault(a, set()).add(b)
                graph.setdefault(b, set()).add(a)
    if not graph:
        raise ValueError("No usable street network")
    best, seen = set(), set()
    for start in sorted(graph):
        if start in seen:
            continue
        component, stack = {start}, [start]
        while stack:
            for neighbour in graph[stack.pop()]:
                if neighbour not in component:
                    stack.append(neighbour)
                    component.add(neighbour)
        seen.update(component)
        if len(component) > len(best):
            best = component
    nodes = sorted(best)
    index = {node: i for i, node in enumerate(nodes)}
    edges = sorted((index[a], index[b]) for a in nodes for b in graph[a] if a < b)
    return [position[n] for n in nodes], edges


def _anchors(points, catalog, keys, dry):
    anchors = {}
    for key in sorted(keys):
        b = catalog[key]
        origin = b.east, b.south
        options = ((math.dist(origin, p), i) for i, p in enumerate(points)
                   if abs(origin[0] - p[0]) <= SNAP and abs(origin[1] - p[1]) <= SNAP)
        for distance, i in sorted(options):
            if distance > SNAP:
                break
            if dry(origin, points[i]):
                anchors[key] = i
                break
    return anchors


def build(kit: Path, catalog: overlay.Catalog, keys: set[str]
          ) -> tuple[list[tuple[int, int]], list[tuple[int, int]], dict[str, int]]:
    """Return local 100 µm points, undirected index pairs and reachable anchors."""
    try:
        from pyproj import Transformer
        import shapely as sh
        if not hasattr(sh, "prepare"):
            raise ImportError("Shapely 2 required")
    except ImportError as exc:
        raise ValueError("Street routing needs pyproj and Shapely 2 or later") from exc

    try:
        world = catalog.world
        if world not in overlay.WORLDS:
            raise ValueError("Unsupported street graph world")
        manifest = _read(kit / "simulation" / f"{world}.json", overlay.MAX_JSON)
        east, north = manifest["origin_east_m"], manifest["origin_north_m"]
        project = Transformer.from_crs(4326, 25833, always_xy=True)
        files = {"RustCity": ("gis/ros.json",),
                 "LongyearCity": ("gis/lyn.json", "fly/long/extra.json")}
        ways = []
        for name in files[world]:
            for item in _read(kit / name)["elements"]:
                t = item.get("tags", {})
                if (not _walkable(t) and t.get("natural") not in ("coastline", "water")
                        and t.get("waterway") not in ("river", "stream")):
                    continue
                geom = item["geometry"]
                if not 2 <= len(geom) <= 20_000:
                    raise ValueError("Incomplete street or water geometry")
                x, y = project.transform([v["lon"] for v in geom], [v["lat"] for v in geom],
                                         errcheck=True)
                points = [(round((a-east)*U), round((north-b)*U)) for a, b in zip(x, y)]
                if any(max(abs(x), abs(y)) > 100_000*U for x, y in points):
                    raise ValueError("Street graph lies outside the expected region")
                ways.append((t, item.get("nodes", ()), points))
        dry = _dry_mask(sh, ways, world)
        points, edges = _network(ways, dry)
        return points, edges, _anchors(points, catalog, keys, dry)
    except (LookupError, TypeError, AttributeError, OverflowError, RecursionError,
            sh.errors.GEOSException, RuntimeError) as exc:
        raise ValueError("Check the local FlightKit street and water data") from exc
