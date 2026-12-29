"""Build a self-contained game, including the Rust simulation and font licences."""
from __future__ import annotations

import argparse
import base64
import html
import os
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parent
TARGET = "wasm32-unknown-unknown"
SCRIPTS = ["city.js", "people.js", "rooms.js", "rules.js", "street.js", "game.js", "moves.js", "book.js", "boot.js"]
# Bundle a single acyclic graph. Every source file uses only named imports
# from earlier local files, with unique names and no re-exports or aliases.
IMPORT = re.compile(r'^import\s*\{([\w\s,$]+)\}\s*from\s*"\./(\w+\.js)";', re.M)
EXPORT = re.compile(r"^export\s*\{([\w\s,$]+)\};", re.M)


def names(text):
    result = {n.strip() for n in text.split(",") if n.strip()}
    if any(not re.fullmatch(r"[\w$]+", n) for n in result):
        raise ValueError("Only named imports and exports are supported")
    return result


def scripts_in_order(web):
    known = {}
    for path in SCRIPTS:
        source = (web / path).read_text(encoding="utf-8")
        for block, origin in IMPORT.findall(source):
            if origin not in known or not names(block) <= known[origin]:
                raise ValueError(f"Unresolved import from {origin} in {path}")
        exported = {name for block in EXPORT.findall(source) for name in names(block)}
        if any(exported & taken for taken in known.values()):
            raise ValueError(f"Conflicting names in {path}")
        known[path] = exported
        body = EXPORT.sub("", IMPORT.sub("", source)).strip()
        # A property named "import" or "export" in the action table is data.
        if re.search(r"^\s*(?:import|export)\b(?!\s*:)", body, re.M):
            raise ValueError(f"Unsupported import or export syntax in {path}")
        yield "// " + path + "\n" + body + "\n"


def binary(path: Path) -> str:
    return base64.b64encode(path.read_bytes()).decode("ascii")


def build_wasm() -> Path:
    folder = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")).resolve()
    subprocess.run(
        ["cargo", "build", "--manifest-path", str(ROOT / "Cargo.toml"), "--lib", "--release",
         "--locked", "--offline", "--target", TARGET, "--target-dir", str(folder)],
        check=True,
    )
    return folder / TARGET / "release/rustcity_live.wasm"


def bundle(wasm: Path) -> str:
    web = ROOT / "web"
    assets = ROOT / "assets"
    fonts = ""
    for name, src, weight in [("Jersey", "Jersey10-Regular", "400"), ("DM Sans", "DMSans", "100 1000")]:
        data = binary(assets / (src + ".ttf"))
        fonts += ("@font-face{font-family:'" + name + "';font-weight:" + weight +
                  ";font-display:swap;src:url(data:font/ttf;base64," + data + ") format('truetype')}\n")
    licences = "\n\n".join(p.read_text(encoding="utf-8") for p in sorted(assets.glob("*-OFL.txt")))
    scripts = "\n".join(scripts_in_order(web))
    if "</script" in scripts.lower():
        raise ValueError("Unsafe inline script delimiter")
    parts = {
        "STYLES": fonts + (web / "game.css").read_text(encoding="utf-8"),
        "LICENCES": html.escape(licences),
        "WASM": binary(wasm),
        "GAME": scripts,
    }
    page = (web / "game.html").read_text(encoding="utf-8")
    for key, text in parts.items():
        token = "<!--" + key + "-->"
        if page.count(token) != 1:
            raise ValueError("Missing place for " + key)
        page = page.replace(token, text)
    return page


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", nargs="?", type=Path, default=ROOT / "RustCity.html")
    parser.add_argument("--wasm", type=Path, help="Use a previously built rustcity_live.wasm")
    parser.add_argument("--replace", action="store_true", help="Replace a previous HTML build")
    args = parser.parse_args()
    if args.output.suffix.lower() != ".html":
        parser.error("Choose an .html output path")
    if args.output.exists() and not args.replace:
        parser.error("Choose a fresh file name or specify --replace")
    page = bundle(args.wasm or build_wasm())
    with args.output.open("w" if args.replace else "x", encoding="utf-8", newline="\n") as out:
        out.write(page)
    print(f"Wrote {args.output} ({args.output.stat().st_size:,} bytes)")


if __name__ == "__main__":
    main()
