"""Audit the two completed game files from this private reconstruction."""
import argparse
import base64
import gzip
import hashlib
import html
from pathlib import Path
import sys


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


def check(binary, tag, inputs):
    print(tag, "bytes", len(binary), "sha256", sha(binary))
    for source in inputs:
        content = source.read_bytes()
        offset = binary.find(content)
        if offset < 0 or not content:
            raise ValueError(tag + " did not contain " + source.name)
        print(tag, source.name, "bytes", len(content), "at", offset, sha(content))
    # A supplementary smoke check only. Verify resolved features separately.
    for word in (b'bevy_remote', b'bevy_brp', b'brp_execute',
                 b'127.0.0.1:15702', b'127.0.0.1:15703'):
        if word in binary:
            raise ValueError("Check unexpected development marker " + word.decode())


def element(text, opening, end):
    if text.count(opening) != 1:
        raise ValueError("Unexpected page structure " + opening)
    body, sep, _ = text.split(opening, 1)[1].partition(end)
    if not sep:
        raise ValueError("Unclosed " + opening)
    return body


def inputs_for(pack, fonts):
    return ([pack / (city + ext) for city in ('RustCity', 'LongyearCity')
             for ext in ('.glb', '.land', '.streets', '.plan')]
            + [fonts / f for f in ('DMSans.ttf', 'Jersey10-Regular.ttf')])


def main(p):
    pack = p.data / 'pack'
    kit = Path(__file__).resolve().parents[1]
    terms = (kit / 'originals/FlightKit/_Lisens_License.txt').read_bytes()
    if (pack / '_Lisens_License.txt').read_bytes() != terms:
        raise ValueError('Changed licence in derived pack')
    inputs = inputs_for(pack, kit / 'game/play/assets')
    for name in ['FlightKit.md', '_Lisens_License.txt', 'NOTICES.txt']:
        source = (kit if name.startswith('NOTICES') else pack) / name
        if source.read_bytes() != (p.native.parent / name).read_bytes():
            raise ValueError('Missing or different ' + name)
    check(p.native.read_bytes(), "Linux", inputs)
    page = p.web.read_bytes()
    print("Offline page", len(page), sha(page))
    text = page.decode()
    script = element(text, '<script type="module">', '</script>').encode()
    digest = base64.b64encode(hashlib.sha256(script).digest()).decode()
    if "script-src 'sha256-" + digest + "' 'wasm-unsafe-eval'" not in text:
        raise ValueError('Unexpected browser script or content policy')
    link = element(text, 'href="data:application/octet-stream;base64,', '"')
    notice = html.unescape(element(text, '<pre>', '</pre>'))
    if base64.b64decode(link, validate=True) != terms or terms.decode('utf-16') not in notice:
        raise ValueError('Changed licence in page')
    if (kit / 'NOTICES.txt').read_text() not in notice:
        raise ValueError('Missing notices in page')
    data = element(text, '<script type="application/octet-stream" id="bin">', '</script>')
    wasm = gzip.decompress(base64.b64decode(data, validate=True))
    if not wasm.startswith(b'\0asm'):
        raise ValueError('Expected a WebAssembly module')
    check(wasm, 'WebAssembly', inputs)
    print('Both game files embed all eight inputs, both fonts and retain the original licence.')


if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "--in-build":
        product = Path(sys.argv[2])
        check(product.read_bytes(), product.name,
              inputs_for(Path('/pack'), Path('/source/play/assets')))
        sys.exit(0)
    options = argparse.ArgumentParser(description=__doc__)
    for name in ('data', 'native', 'web'):
        options.add_argument(name, type=Path)
    main(options.parse_args())
