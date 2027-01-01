"""Prepare the optional street graph for the mapped game. No changes to source GIS."""
from pathlib import Path

import overlay
import street_graph


def assign(catalog, text, anchors, *, generated):
    """Replace disconnected sites in a newly generated roster only, never in a player file."""
    jobs, homes, roster = overlay._parse(catalog, text)
    used = set(homes) | set(jobs)
    missing = used.difference(anchors)
    if not missing:
        return text, 0, 0
    if not generated:
        raise ValueError(f"{len(missing)} custom sites have no road access. Edit the overlay.")

    # Workplaces first. Keep applicants, job counts, capacities and household IDs.
    # Replacements must be unused sites approved by the ordinary role filters.
    moved = {}
    for old in sorted(missing, key=lambda k: (k in homes, k)):
        if old in jobs:
            kinds = overlay.WORK
            neighbours = {h for h, a, b in roster.values() if old in (a, b) and h in anchors}
        else:
            kinds = overlay.HOMES
            neighbours = {moved.get(j, j) for h, a, b in roster.values() if old == h for j in (a, b)}
        candidates = (key for key in anchors if key not in used and catalog[key].tag in kinds
                      and all(overlay._near(catalog[key], catalog[n]) for n in neighbours))
        replacement = min(candidates, key=lambda key: (
            catalog[key].tag != catalog[old].tag,
            overlay._distance(catalog[old], catalog[key]), key), default=None)
        if replacement is None:
            raise ValueError("Not enough connected buildings. Supply a reachable overlay.")
        moved[old] = replacement
        used.add(replacement)
    rows = ([moved.get(field, field) for field in row.split("\t")] for row in text.splitlines())
    updated = overlay._lines(rows)
    overlay._parse(catalog, updated)
    return updated, len(missing.intersection(homes)), len(missing.intersection(jobs))


def prepare(kit: Path, catalog, text, *, generated):
    keys = {k for k, b in catalog.items() if b.tag in overlay.HOMES | overlay.WORK}
    points, edges, anchors = street_graph.build(kit, catalog, keys)
    roles, moves, swaps = assign(catalog, text, anchors, generated=generated)
    jobs, homes, _ = overlay._parse(catalog, roles)
    lines = [("rustcity-streets", 1, catalog.world)]
    lines.extend(("N", x, z) for x, z in points)
    lines.extend(("E", a, b) for a, b in edges)
    lines.extend(("A", k, anchors[k]) for k in sorted(set(jobs) | set(homes)))
    info = dict(street_nodes=len(points), street_edges=len(edges),
                replaced_home_sites=moves, replaced_work_sites=swaps)
    return roles, overlay._lines(lines), info
