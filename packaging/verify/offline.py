"""Bundle an already bound Bevy client for a local file. No network or JavaScript renderer."""
import argparse
import base64
import gzip
import hashlib
import html
from pathlib import Path

ROOT = Path(__file__).resolve().parent


def ascii64(raw):
    return base64.b64encode(raw).decode("ascii")


def digest(raw):
    return ascii64(hashlib.sha256(raw).digest())


def assemble(pkg, kit, output, notices):
    glue = (pkg / "game.js").read_text("utf-8")
    wasm = (pkg / "game_bg.wasm").read_bytes()
    if not wasm.startswith(b"\0asm") or "export default" not in glue and "as default" not in glue:
        raise ValueError("Use wasm-bindgen --target web --out-name game.")
    if "function __wbg_init" not in glue or "</script" in glue.lower():
        raise ValueError("Unexpected bindings. Check generator and version.")
    text = (kit / "README.md").read_text("utf-8")
    evidence = text[text.index("## Sources, transformations"):]
    terms = (kit / "_Lisens_License.txt").read_bytes()
    credits = [evidence, terms.decode("utf-16"), (kit / "web/third-party.txt").read_text("utf-8")]
    if notices:
        credits.append(notices.read_text("utf-8"))
    loader = (ROOT / "start.js").read_text("utf-8")
    script = glue + "\n" + loader
    data = ascii64(gzip.compress(wasm, compresslevel=6, mtime=0))
    values = {
        "HASH": digest(script.encode("utf-8")),
        "CREDITS": html.escape("\n\n".join(credits)),
        "LICENCE": ascii64(terms),
        "BINARY": data,
        "BOOT": script,
    }
    page = (ROOT / "launch.html").read_text("utf-8")
    for key, value in values.items():
        token = "<!--" + key + "-->"
        if page.count(token) != 1:
            raise ValueError(key)
        page = page.replace(token, value)
    encoded = page.encode("utf-8")
    output.write_bytes(encoded)
    print(f"Offline page {output.name}, {len(encoded)} bytes, SHA256 {hashlib.sha256(encoded).hexdigest()}")
    print("Original Wasm", len(wasm), "bytes", hashlib.sha256(wasm).hexdigest())


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("pkg", type=Path)
    parser.add_argument("kit", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--notices", type=Path)
    args = parser.parse_args()
    assemble(args.pkg, args.kit, args.output, args.notices)
