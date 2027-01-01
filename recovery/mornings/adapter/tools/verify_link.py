"""Read two local FlightKit snapshots without a viewer. Print aggregate evidence only.

Run with Python 3's standard library: python3 -I -B verify_link.py PATH_TO_KIT
This checks the kit's flat, nonindexed export profile, not general glTF validity.
No external buffers, supplied scripts or runtime browser data are loaded.
"""

from collections import Counter
from contextlib import contextmanager
import json
import math
from pathlib import Path
import re
import struct
import sys

CITIES = ('RustCity', 'LongyearCity')
ID = re.compile(r'osm/(way|relation|node)/([1-9][0-9]{0,18})')
MIB = 1024 * 1024
F32 = struct.Struct('<f')


class InputError(ValueError):
    pass


def require(ok, check):
    if not ok:
        raise InputError(check)


def integer(value, low=0, high=10_000_000):
    return type(value) is int and low <= value <= high


def number(value):
    return type(value) in (int, float) and math.isfinite(value) and abs(value) <= 100_000_000


def triple(v):
    return type(v) is list and len(v) == 3 and all(map(number, v))


def table(d, k, limit=20000):
    t = d[k]
    require(type(t) is list and 1 <= len(t) <= limit, 'array size or type')
    return t


def unique(pairs):
    result = dict(pairs)
    require(len(pairs) == len(result), 'duplicate JSON key')
    return result


def reject_constant(_):
    raise InputError('invalid JSON constant')


def parse(raw):
    return json.loads(raw.decode('utf8'), object_pairs_hook=unique, parse_constant=reject_constant)


def bounded(path, cap):
    require(not path.is_symlink() and path.is_file(), 'expected regular file')
    size = path.stat().st_size
    require(0 < size <= cap, 'file length')
    return size


@contextmanager
def model(path):
    size = bounded(path, 128 * MIB)
    with path.open('rb') as f:
        sig, version, length, n, kind = struct.unpack('<4sIII4s', f.read(20))
        require((sig, version, length, kind) == (b'glTF', 2, size, b'JSON'), 'GLB header')
        require(0 < n <= 8 * MIB and not n % 4, 'GLB JSON length')
        g = parse(f.read(n))
        length, kind = struct.unpack('<I4s', f.read(8))
        require(kind == b'BIN\0' and length == size - f.tell() and not length % 4, 'GLB BIN chunk')
        require(g['asset']['version'] == '2.0' and g['buffers'] == [{'byteLength':length}], 'GLB version or buffer')
        yield g, f, f.tell(), length


def check_mesh(g, length, mesh, record, occupied):
    primitives = table(mesh, 'primitives', 1)
    primitive = primitives[0]
    require(primitive.get('mode', 4) == 4 and 'indices' not in primitive, 'indexed or non-triangular mesh')
    for name, fmt, ty, width in (('POSITION', 5126, 'VEC3', 12), ('COLOR_0', 5121, 'VEC4', 4)):
        j = primitive['attributes'][name]
        require(integer(j), 'accessor index')
        acc = g['accessors'][j]
        count = record['vertex_count']
        require(integer(acc['count']) and acc['count'] == count and acc['componentType'] == fmt and acc['type'] == ty, 'accessor shape')
        k = acc['bufferView']
        require(integer(k) and acc.get('byteOffset', 0) == 0 and 'sparse' not in acc, 'accessor layout')
        view = g['bufferViews'][k]
        start, total = view['byteOffset'], view['byteLength']
        require(view['buffer'] == 0 and view.get('byteStride', width) == width, 'view layout')
        require(integer(start, 0, length) and integer(total, 1, length) and total == width*count and start+total <= length, 'view span')
        occupied.append((start,start+total,name))
        if name == 'POSITION':
            require(triple(acc['min']) and triple(acc['max']), 'position extrema')


def inspect(root, city):
    path = root / 'simulation' / (city + '.json')
    require(not path.parent.is_symlink(), 'simulation directory')
    bounded(path, 4*MIB)
    s = parse(path.read_bytes())
    require(integer(s['schema_version'], 1, 1) and s['world'] == city, 'schema or world')
    require(s['axes'] == ['east','up','south'] and s['crs'] == 'EPSG:25833' and s['units'] == 'm', 'frame')
    require(number(s['origin_east_m']) and number(s['origin_north_m']), 'origin')
    records = table(s,'buildings', 5000)
    names, numeric, kinds, spans = set(), set(), Counter(), []
    cursor = 0
    max_error = max_float_error = max_axis_error = 0
    with model(root / (city+'.glb')) as (g, f, base, length):
        require(integer(g['scene'],0,0), 'default scene')
        roots = table(table(g,'scenes',1)[0],'nodes')
        nodes = table(g,'nodes')
        meshes = table(g,'meshes')
        table(g,'accessors')
        table(g,'bufferViews')
        require(all(integer(i) for i in roots) and sorted(roots)==list(range(len(nodes))), 'scene coverage')
        by_name = {}
        for i in roots:
            node = nodes[i]
            require(set(node) <= {'name','mesh','translation'}, 'nested transform or unknown node field')
            name = node['name']
            require(type(name) is str and 1 <= len(name) <= 96 and name not in by_name, 'node name uniqueness')
            require(integer(node['mesh']) and meshes[node['mesh']]['name'] == name, 'mesh name or index')
            by_name[name] = node
        for rec in records:
            key = rec['id']
            m = ID.fullmatch(key)
            require(m and key not in names and key in by_name, 'missing or duplicate building')
            names.add(key)
            kinds[m[1]] += 1
            numeric.add(int(m[2]))
            require(rec['capacity'] is None, 'capacity must remain null')
            count = rec['vertex_count']
            require(integer(rec['first_vertex']) and rec['first_vertex'] == cursor, 'vertex gap or overlap')
            require(integer(count, 3) and count % 3 == 0, 'triangle vertex count')
            cursor += count
            node = by_name[key]
            pos, trans = rec['position_m'], node['translation']
            require(triple(pos) and triple(trans), 'position shape')
            max_error = max(max_error, math.dist(pos, trans))
            rounded = [F32.unpack(F32.pack(x))[0] for x in trans]
            max_float_error = max(max_float_error, math.dist(pos, rounded))
            max_axis_error = max(max_axis_error, *(abs(a-b) for a,b in zip(pos,rounded)))
            check_mesh(g, length, meshes[node['mesh']], rec, spans)
        spans.sort()
        require(all(b <= c for (_, b, _), (c, _, _) in zip(spans,spans[1:])), 'overlapping mesh spans')
        for start, end, attribute in spans:
            if attribute == 'POSITION':
                f.seek(base+start)
                for i in range(start,end,12*4096):
                    n = min(12*4096,end-i)
                    block = f.read(n)
                    require(len(block) == n, 'mesh payload')
                    for vertex in struct.iter_unpack('<fff', block):
                        require(all(map(math.isfinite, vertex)), 'nonfinite position')
        other = set(by_name) - names
        require(other <= {'Terrain','Roads','Water'} and all('translation' not in by_name[n] for n in other), 'unexpected extra node')
        require(max_error == 0, 'translation mismatch')
    print(city, json.dumps(dict(buildings=len(names), null_capacities=len(names), types=kinds,
        unique_numeric_suffixes=len(numeric), safe_JS=max(numeric)<2**53, scene0=len(roots),
        nonbuilding=len(other), vertices=cursor, triangles=cursor//3, max_translation_error_m=max_error,
        max_f32_distance_error_m=max_float_error, max_f32_axis_error_m=max_axis_error),sort_keys=True))
    return names, numeric


def main():
    require(len(sys.argv) == 2, 'pass one kit root')
    root = Path(sys.argv[1])
    (a, an), (b, bn) = [inspect(root,c) for c in CITIES]
    print('Cross-world duplicate typed IDs:',len(a & b),'duplicate numeric suffixes:',len(an & bn))


if __name__ == '__main__':
    try:
        main()
    except (ValueError, KeyError, IndexError, OSError, OverflowError, TypeError, AttributeError, RecursionError, struct.error) as exc:
        reason = str(exc) if isinstance(exc, InputError) else 'malformed or unreadable input'
        sys.exit('Verification failed: ' + reason)
