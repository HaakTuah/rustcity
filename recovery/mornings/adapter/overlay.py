"""Offline FlightKit v1 reader and fictional household overlay. No GIS dependencies."""

import json
import re
import stat
from collections import Counter
from decimal import Decimal
from pathlib import Path
from typing import NamedTuple

MAX_JSON = 1_048_576
MAX_OVERLAY = 65_536
WORLDS = {"RustCity": 771, "LongyearCity": 804}
UNITS = 10_000  # tenths of a millimetre per metre
LIMIT = 4_000 * UNITS
HOMES = {"house", "semidetached_house", "residential", "terrace", "apartments", "dormitory"}
WORK = {
    "industrial", "commercial", "retail", "civic", "office", "religious", "hotel",
    "kindergarten", "warehouse", "church", "school", "transportation", "sports_centre",
    "hospital", "university",
}
HEADER = set("schema_version world crs origin_east_m origin_north_m axes units data_credits buildings".split())
FIELDS = set("id name osm_building position_m footprint_m2 model_height_m height_source capacity first_vertex vertex_count".split())


class Building(NamedTuple):
    east: int
    south: int
    tag: str
    area: Decimal | int


class Catalog(dict[str, Building]):
    def __init__(self, world: str):
        super().__init__()
        self.world = world


def _check(ok, message):
    if not ok:
        raise ValueError(message)


def _unique(pairs):
    obj = dict(pairs)
    _check(len(pairs) == len(obj), "Duplicate manifest field")
    return obj


def _numeric_token(token):
    _check(re.fullmatch(r"-?[0-9]{1,12}(?:\.[0-9]{1,4})?", token), "Expected a fixed-point number")
    return Decimal(token) if "." in token else int(token)


def _number(value, low, high, integral=False):
    _check((type(value) is int or (not integral and type(value) is Decimal))
           and low <= value <= high, "Missing or out-of-range manifest number")
    return value


def _label(value, limit):
    _check(isinstance(value, str) and 0 < len(value) <= limit and value.isprintable(),
           "Invalid manifest text")


def read_catalog(path: Path, world: str) -> dict:
    """Validate both the local frame and the ID-to-mesh mapping before use."""
    _check(isinstance(world, str) and world in WORLDS, "Choose RustCity or LongyearCity")
    _check(isinstance(path, Path), "Choose a local manifest path")
    try:
        _check(stat.S_ISREG(path.lstat().st_mode), "Choose a regular local manifest")
        with path.open("rb") as stream:
            raw = stream.read(MAX_JSON + 1)
        _check(len(raw) <= MAX_JSON, "Manifest exceeds size limit")
        data = json.loads(raw.decode("utf-8"), object_pairs_hook=_unique,
                          parse_int=_numeric_token, parse_float=_numeric_token,
                          parse_constant=_numeric_token)
    except (OSError, RecursionError, ValueError):
        raise ValueError("Check the local manifest's size and JSON format") from None
    _check(isinstance(data, dict) and type(data.get("schema_version")) is int
           and data["schema_version"] == 1, "Use a FlightKit schema version 1 manifest")
    _check(data.keys() == HEADER and data["world"] == world and data["crs"] == "EPSG:25833"
           and data["axes"] == ["east", "up", "south"] and data["units"] == "m",
           "Check manifest world, fields, CRS, axes and units")
    _number(data["origin_east_m"], 0, 1_000_000)
    _number(data["origin_north_m"], 0, 10_000_000)
    _label(data["data_credits"], 1024)
    rows = data["buildings"]
    _check(isinstance(rows, list) and len(rows) == WORLDS[world], "Unexpected building count")
    catalog = Catalog(world)
    spans = []
    for row in rows:
        _check(isinstance(row, dict) and row.keys() == FIELDS and row["capacity"] is None,
               "Use the original fields and null capacities")
        key = row["id"]
        _check(isinstance(key, str) and re.fullmatch(r"osm/(?:way|relation)/[1-9][0-9]{0,17}", key)
               and key not in catalog, "Invalid or duplicate typed OSM ID")
        if row["name"] is not None:
            _label(row["name"], 256)
        tag = row["osm_building"]
        _check(isinstance(tag, str) and re.fullmatch("[a-z_]{1,48}", tag), "Invalid building tag")
        _check(row["height_source"] in ("fit", "survey", "proxy", "estimate", "levels"),
               "Invalid height source")
        _number(row["model_height_m"], Decimal("0.0001"), 2_000)
        area = _number(row["footprint_m2"], Decimal("0.0001"), 1_000_000)
        pos = row["position_m"]
        _check(isinstance(pos, list) and len(pos) == 3, "Expected a three-axis position")
        east, up, south = pos
        _number(up, -1_000, 10_000)
        catalog[key] = Building(int(_number(east, -100_000, 100_000) * UNITS),
                                int(_number(south, -100_000, 100_000) * UNITS), tag, area)
        spans.append((_number(row["first_vertex"], 0, 10_000_000, True),
                      _number(row["vertex_count"], 3, 10_000_000, True)))
    offset = 0
    for start, size in sorted(spans):
        _check(start == offset and size % 3 == 0, "Invalid building vertex mapping")
        offset += size
    return catalog


def _distance(a, b):
    return abs(a.east - b.east) + abs(a.south - b.south)


def _near(a, b):
    return _distance(a, b) <= LIMIT


def _lines(rows):
    return "".join("\t".join(map(str, row)) + "\n" for row in rows)


def make_overlay(catalog) -> str:
    """Create a new roster once. Persist it to preserve IDs across later edits."""
    homes = sorted(key for key, b in catalog.items() if b.tag in HOMES)
    # Any two sites accessible to a strict majority have a common home.
    jobs = [key for key, b in catalog.items() if b.tag in WORK
            and sum(_near(b, catalog[h]) for h in homes) * 2 > len(homes)]
    jobs = sorted(jobs, key=lambda key: (-catalog[key].area, key))[:50]
    _check(len(jobs) == 50, "Need 50 work sites within 4 km of a majority of candidate homes")
    assignments = []
    residents = Counter()
    # Five circuits, two distinct jobs per household. Each site gets ten applicants.
    for i in range(250):
        first = jobs[i % 50]
        second = jobs[(i + 1 + i // 50) % 50]
        options = (h for h in homes if _near(catalog[h], catalog[first])
                   and _near(catalog[h], catalog[second]))
        home = min(options, key=lambda h: (
            bool(residents[h]) and catalog[h].tag == "house", residents[h], -catalog[h].area, h))
        residents[home] += 2
        assignments.append((i, home, first, second))
    rows = [("rustcity-overlay", 1, catalog.world)]
    rows.extend(("W", key, 6) for key in jobs)
    rows.extend(("H", i, home, residents[home], a, b) for i, home, a, b in assignments)
    return _lines(rows)


def _integer(token, low, high):
    _check(re.fullmatch("0|[1-9][0-9]{0,2}", token) and low <= int(token) <= high,
           "Check overlay ID or capacity")
    return int(token)


def _parse(catalog, text):
    _check(isinstance(text, str) and len(text) <= MAX_OVERLAY and text.isascii(),
           "Expected bounded ASCII overlay")
    rows = text.replace("\r\n", "\n").removesuffix("\n").split("\n")
    _check(rows[0] == f"rustcity-overlay\t1\t{catalog.world}",
           "Use overlay version 1 for the chosen world")
    _check(len(rows) == 301, "Expected 50 work sites and 250 households")
    jobs, homes, roster = {}, {}, {}
    residents = Counter()
    for line in rows[1:51]:
        fields = line.split("\t")
        _check(len(fields) == 3 and fields[0] == "W", "Invalid work row")
        _, key, capacity = fields
        _check(key in catalog and catalog[key].tag in WORK and key not in jobs,
               "Unknown, unsuitable or duplicate work site")
        jobs[key] = _integer(capacity, 1, 500)
    for line in rows[51:]:
        fields = line.split("\t")
        _check(len(fields) == 6 and fields[0] == "H", "Invalid household row")
        _, number, home, capacity, a, b = fields
        i = _integer(number, 0, 249)
        _check(i not in roster and home in catalog and catalog[home].tag in HOMES,
               "Duplicate household or unsuitable home")
        capacity = _integer(capacity, 2, 500)
        residents[home] += 2
        _check(homes.setdefault(home, capacity) == capacity and residents[home] <= capacity,
               "Inconsistent or insufficient home capacity")
        _check(a in jobs and b in jobs and a != b, "Expected two distinct listed work sites")
        _check(_near(catalog[home], catalog[a]) and _near(catalog[home], catalog[b]),
               "Unreachable assignment exceeds 4 km")
        roster[i] = (home, a, b)
    return jobs, homes, roster


def encode(catalog, world, overlay_text) -> str:
    """Resolve the selected fictional roles to exact positions for the Rust reader."""
    _check(world == catalog.world, "Catalog and requested worlds differ")
    jobs, homes, roster = _parse(catalog, overlay_text)
    rows = [("rustcity-mapped", 1, world)]
    for key, capacity in jobs.items():
        rows.append(("W", key, catalog[key].east, catalog[key].south, capacity))
    for i, (home, a, b) in sorted(roster.items()):
        rows.append(("H", i, home, catalog[home].east, catalog[home].south, homes[home], a, b))
    return _lines(rows)


def stats(catalog, overlay_text) -> dict:
    """Count unused structures and distance exclusions independently of role tags."""
    jobs, homes, roster = _parse(catalog, overlay_text)
    reach = {k: sum(_near(b, catalog[w]) for w in jobs) for k, b in catalog.items()}
    candidates = [w for w, b in catalog.items() if b.tag in WORK]
    distant = {w for w in candidates if not any(_near(catalog[h], catalog[w]) for h in homes)}
    commutes = [_distance(catalog[h], catalog[w])
                for h, a, b in roster.values() for w in (a, b)]
    return dict(structures=len(catalog), homes=len(homes), workplaces=len(jobs),
                households=len(roster), residents=2 * len(roster),
                candidate_homes=sum(b.tag in HOMES for b in catalog.values()),
                candidate_sites=len(candidates), unreachable_candidate_sites=len(distant),
                min_commute_units=min(commutes), max_commute_units=max(commutes),
                assigned=len(homes) + len(jobs), unassigned=len(catalog) - len(homes) - len(jobs),
                unreachable_buildings=sum(n == 0 for n in reach.values()),
                unreachable_pairs=sum(len(jobs) - n for n in reach.values()),
                unreachable_residents=2 * sum(reach[h] == 0 for h, _, _ in roster.values()),
                unreachable_sites=len(distant.intersection(jobs)))
