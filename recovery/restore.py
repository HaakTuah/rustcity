"""Reassemble two pinned source kits without networking, extracting archives or running their code."""
import argparse
import hashlib
import json
import lzma
import os
import re
import stat
from pathlib import Path


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def member(root, name):
    pieces = name.split("/")
    require(all(part not in ("", ".", "..") and "\\" not in part for part in pieces), "bad path")
    p = root
    for part in pieces:
        p = p / part
        require(not p.is_symlink(), "unexpected symlink")
    return p


def read(root, name):
    p = member(root, name)
    require(stat.S_ISREG(p.stat().st_mode), "expected regular file")
    return p.read_bytes()


def checksum_table(data, count):
    table = {}
    for row in data.decode("utf-8").splitlines():
        key, sep, path = row.partition("  ")
        require(re.fullmatch("[0-9a-f]{64}", key) and sep and path not in table, "bad manifest")
        table[path] = key
    require(len(table) == count, "unexpected file count")
    return table


def recover(entry, name, roots):
    source, expected, edits = entry
    if source == "empty":
        raw = b""
    else:
        file = name + (".in" if source == "template" else "")
        raw = read(roots[source], file)
    require(digest(raw) == expected, "source mismatch for " + name)
    if not edits:
        return raw
    old = raw.decode("utf-8").splitlines(keepends=True)
    new = []
    cursor = 0
    for start, end, replacement in edits:
        require(cursor <= start <= end <= len(old), "invalid edit range")
        new.extend(old[cursor:start])
        new.append(replacement)
        cursor = end
    new.extend(old[cursor:])
    return "".join(new).encode("utf-8")


def kit(group, bundle, args, manifest, count):
    directory = args.output / group
    directory.mkdir()
    repo = Path(__file__).resolve().parent / group
    roots = dict(repo=repo, template=repo)
    if group == "mornings":
        roots["base"] = args.base
    else:
        roots["previous"] = args.previous
    raw = bundle["manifest"].encode("utf-8")
    table = checksum_table(raw, count)
    require(set(table) == set(bundle["files"]) and manifest not in table, "inventory mismatch")
    for name, expected in table.items():
        data = recover(bundle["files"][name], name, roots)
        require(digest(data) == expected, "output mismatch for " + name)
        output = member(directory, name)
        output.parent.mkdir(exist_ok=True, parents=True)
        with output.open("xb") as stream:
            stream.write(data)
    if group == "mornings":
        (directory / "game/scripts").mkdir()
    (directory / manifest).write_bytes(raw)
    print(group, len(table), "files verified,", manifest, digest(raw))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("base", type=Path, help="prepared 154 files in game, checks, originals and NOTICES.txt")
    parser.add_argument("previous", type=Path, help="verified earlier overlay directory")
    parser.add_argument("supplement", type=Path, help="reviewed JSON supplement compressed with xz")
    parser.add_argument("sha256", help="independently obtained digest of that supplement")
    parser.add_argument("output", type=Path, help="new directory outside version control")
    args = parser.parse_args()
    os.umask(0o077)
    folder = args.output.resolve()
    for p in (folder, *folder.parents):
        marker = p / ".git"
        # Some workspaces reserve an empty directory at the mount root.
        if marker.exists() or marker.is_symlink():
            require(marker.is_dir() and not marker.is_symlink() and not any(marker.iterdir()),
                    "output must be outside version control")
        require(not ((p / "HEAD").is_file() and (p / "objects").exists()),
                "output must be outside a bare repository")
    raw = args.supplement.read_bytes()
    require(digest(raw) == args.sha256 and len(raw) < 256000, "wrong supplement")
    decoder = lzma.LZMADecompressor(format=lzma.FORMAT_XZ, memlimit=128 << 20)
    decoded = decoder.decompress(raw, max_length=1 << 20)
    require(decoder.eof and not decoder.unused_data, "invalid, trailing or oversized input")
    bundle = json.loads(decoded)
    require(bundle["format"] == 1, "unknown supplement format")
    args.output.mkdir()
    kit("mornings", bundle["mornings"], args, "SHA256SUMS", 194)
    kit("streets", bundle["streets"], args, "SOURCE.sha256", 93)


if __name__ == "__main__":
    main()
