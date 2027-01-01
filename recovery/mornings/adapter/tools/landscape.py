"""Client metadata for the two frozen local scenes. No household assignments.

The game owns pathfinding. Here we only decorate the graph it already uses
with tags from the source ways. Key each edge by *both* endpoints in game
units to match RoadTrip in either direction, never by a nearby vertex.
"""
from collections import defaultdict
from typing import NamedTuple

from pyproj import Transformer

import overlay
import street_graph
from tools import verify_link


class Opening(NamedTuple):
    place: str
    source: str
    radius: int
    ceiling: int
    eye: tuple
    target: tuple
    haze: int


# Camera poses, lens and travel envelope from the frozen web/flight.js.
# The atmosphere is an artistic choice carried over from the Bevy trial.
OPENINGS = {
    "RustCity": Opening("Røst", "Adapted elevations © Kartverket", 4950, 3350,
                        (-1510, 147, 1350), (-1030, 0, 695), 5700),
    "LongyearCity": Opening("Longyearbyen", "Modified map data © Norsk Polarinstitutt  ·  ArcticDEM",
                           6550, 4000, (-276, 557, -1495), (78, 32, 414), 9000),
}


def _surface(path):
    with verify_link.model(path) as (g, _, _, _):
        meshes = {m["name"]: m for m in g["meshes"]}
        position = meshes["Water"]["primitives"][0]["attributes"]["POSITION"]
        water = g["accessors"][position]
        edge = water["max"][0]
        if (not verify_link.number(edge) or edge <= 0 or water["count"] != 6
                or water["min"] != [-edge, 0, -edge] or water["max"] != [edge, 0, edge]
                or "Terrain" not in meshes):
            raise ValueError("Check terrain and water bounds in the local scene")
        return "separate" if "Roads" in meshes else "combined", edge


def _header(kit, catalog, nodes, edges):
    """Counts and lens are data. Coordinates are always local east, up, south in metres."""
    city = catalog.world
    layout, extent = _surface(kit / (city + ".glb"))
    p = OPENINGS[city]
    attribution = "© OpenStreetMap contributors  ·  " + p.source
    return ("rustcity-land", 2, city, p.place, attribution, len(catalog), nodes, edges,
            layout, extent, p.radius, p.ceiling, 2.1, *p.eye, *p.target, 57, 42000, 140, p.haze)


def _tags(kit, raw):
    paths = {"RustCity": ("gis/ros.json",),
             "LongyearCity": ("gis/lyn.json", "fly/long/extra.json")}
    transform = Transformer.from_crs(4326, 25833, always_xy=True)
    east, north = raw["origin_east_m"], raw["origin_north_m"]
    descriptions = defaultdict(list)
    for name in paths[raw["world"]]:
        for way in street_graph._read(kit / name)["elements"]:
            tags = way.get("tags", {})
            if not street_graph._walkable(tags):
                continue
            points = way["geometry"]
            x, y = transform.transform([p["lon"] for p in points],
                                       [p["lat"] for p in points], errcheck=True)
            locations = [(round((a-east)*overlay.UNITS), round((north-b)*overlay.UNITS))
                         for a, b in zip(x, y)]
            for a, b in zip(locations, locations[1:]):
                descriptions[tuple(sorted((a, b)))].append(tags)
    return descriptions


def _mask(tags):
    if not tags:
        raise ValueError("Street segment has no matching source way")
    bridge = any(t.get("bridge") in ("yes", "viaduct", "boardwalk", "movable") for t in tags)
    caution = all(t.get("highway") == "steps" or t.get("bicycle") == "no" for t in tags)
    return int(bridge) + 2 * int(caution)


def encode(kit, catalog, streets):
    """Only called after the full catalog and street input validations."""
    city = catalog.world
    verify_link.inspect(kit, city)
    raw = street_graph._read(kit / "simulation" / (city + ".json"), overlay.MAX_JSON)
    tags = _tags(kit, raw)
    rows = []
    for building in raw["buildings"]:
        key = building["id"]
        rows.append(("B", key, catalog[key].tag, *building["position_m"]))
    nodes = []
    for record in streets.splitlines():
        marker, *fields = record.split("\t")
        if marker == "N":
            nodes.append(tuple(map(int, fields)))
        elif marker == "E":
            a, b = sorted(nodes[int(index)] for index in fields)
            rows.append(("E", *a, *b, _mask(tags.get((a, b)))))
    rows.insert(0, _header(kit, catalog, len(nodes), len(rows)-len(catalog)))
    return overlay._lines(rows)


def credits(kit, folder):
    """Keep notices with all local derivatives, including the unmodified licence."""
    for src, dest in [("_Lisens_License.txt", "_Lisens_License.txt"),
                      ("README.md", "FlightKit.md")]:
        path = kit / src
        verify_link.bounded(path, verify_link.MIB)
        with (folder / dest).open("xb") as out:
            out.write(path.read_bytes())
