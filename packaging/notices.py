"""Collate the local build's source, asset and standard library notices without fetching anything."""
import argparse
import csv
import hashlib
import json
from html.parser import HTMLParser
from pathlib import Path


class Text(HTMLParser):
    def __init__(self):
        super().__init__()
        self.out = []
        self.hide = False

    def handle_starttag(self, tag, _attrs):
        if tag in ("style", "script"):
            self.hide = True

    def handle_endtag(self, tag):
        if tag in ("style", "script"):
            self.hide = False

    def handle_data(self, data):
        if not self.hide:
            self.out.append(data)


def collect(work, rust, out):
    q = work / "qualification"
    reg, = (work / "cargo/registry/src").glob("index.crates.io-*")
    names = json.loads((q / "notices.json").read_text("utf-8"))
    values = {}
    terms = {}
    with (q/"inventory.tsv").open(encoding="utf-8") as f:
        for row in csv.DictReader(f, delimiter="\t"):
            if row["linux"] == row["wasm"] == "-":
                continue
            package = row["name"]+"-"+row["version"]
            source = names[package]
            root = reg/package
            if source["origin"] == "repository":
                root = q/"public/notices"/row["vcs"]
            if not source["files"]:
                if package != "constgebra-0.1.4":
                    raise ValueError(package)
                rights = (rust/"licenses/Apache-2.0.txt").read_bytes()
                sha = hashlib.sha256(rights).hexdigest()
                source = {"files":{"Apache-2.0.txt":sha},
                          "declaration":"MIT OR Apache-2.0 (Apache-2.0 text from the Rust toolchain)"}
                root = rust/"licenses"
            values[package] = [source["declaration"]]
            for name, digest in source["files"].items():
                data = (root/name).read_bytes()
                if digest != hashlib.sha256(data).hexdigest():
                    raise ValueError(f"Changed notice {package}/{name}")
                terms.setdefault(digest, (len(terms)+1, data.decode("utf-8")))
                values[package].append(f"{name} [{terms[digest][0]}]")
    if set(values) != set(names):
        raise ValueError("Incomplete inventory")
    intro = """RustCity | third-party credits and notices

These materials accompany the local Linux and WebAssembly development builds.
They include terms for the selected Rust packages on both platforms, including build tools.
Identical notice texts appear once, with a numbered cross-reference from each package.
These terms apply to the associated materials.

Fonts
"""
    fonts = work / "source/play/assets"
    pieces = [intro]
    for name in ["DMSans-OFL.txt", "Jersey10-OFL.txt"]:
        pieces.extend([name, (fonts/name).read_text(encoding="utf-8")])
    pieces.append("Rust package inventory")
    pieces.extend(package+" — "+" · ".join(value) for package, value in sorted(values.items()))
    for index, text in terms.values():
        pieces.append(f"[{index}]\n{text}")
    pieces.append("Additional shader credits")
    for file in ["atmosphere/bruneton_functions.wesl", "ssr/raymarch.wesl"]:
        lines = (reg/"bevy_pbr-0.20.1/src"/file).read_text(encoding="utf-8").splitlines()
        header = []
        for line in lines:
            if line and not line.startswith("//"):
                break
            header.append(line.removeprefix("//"))
        pieces.append(file+"\n"+"\n".join(header))
    parser = Text()
    parser.feed((rust/"COPYRIGHT-library.html").read_text(encoding="utf-8"))
    pieces.append("".join(parser.out))
    out.write_text("\n\n".join(pieces)+"\n", encoding="utf-8")
    print(len(values), "selected packages,", len(terms), "distinct notice texts,", out.stat().st_size, "bytes")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("work", type=Path)
    parser.add_argument("rust_notices", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    collect(args.work, args.rust_notices, args.output)
