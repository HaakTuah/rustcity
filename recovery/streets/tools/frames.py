"""Only the rendered public game window, as served. Never substitute a desktop or study capture."""
from hashlib import sha256
from pathlib import Path
import struct,zlib
# Two cold worlds. Filenames correspond to the fixed navigation in tests/verify/pages.py.
# Independent hash allowlist. Changing the walkthrough requires checking all imagery again.
SEEN={
    False:{
        'start':'fd2eb45a9ac308205fac20817577f71cf4a634a229f0c0e87d86d7bd4f09d47f',
        'return':'ad662f30dffa42345f3172dd5d3708d2903e2aa56e27612a03aa5f56bc8c37e5',
        'later':'68a090e65b6845ab27825cb644d1826744e3ee037332a89f1969d3d4d6b97ca4',
    },
    True:{
        'start':'fb5af5616758316640856c731f0977e0110842099af4a2e16c97d24b1b3dcd12',
        'return':'088e551ca630ad76d0ad336c24ba548e4acd33dc6985747a4cb4c8bb72095024',
        'later':'8495c87207598eed6774cc13bd179a47699848a69d0cdbb1be92a1b7048a8aef',
    },
}
def screen(raw,digest):
    if sha256(raw).hexdigest()!=digest:raise ValueError('Unreviewed game view')
    assert raw.startswith(b'\x89PNG\r\n\x1a\n')
    pos=8;kinds=[]
    while pos<len(raw):
        size,kind=struct.unpack_from('>I4s',raw,pos)
        assert kind in (b'IHDR',b'IDAT',b'IEND')
        end=pos+8+size
        assert zlib.crc32(raw[pos+4:end])==struct.unpack_from('>I',raw,end)[0]
        if kind==b'IHDR':assert struct.unpack('>IIBBBBB',raw[pos+8:end])==(1152,720,8,2,0,0,0)
        kinds.append(kind);pos=end+4
    assert pos==len(raw) and kinds[0]==b'IHDR' and kinds[-1]==b'IEND' and set(kinds[1:-1])=={b'IDAT'}
def use(preview,source,out,page):
    for tag,h in SEEN[preview].items():
        name='morning-'+h[:16]+'.png'
        raw=(source/(tag+'.png')).read_bytes()
        screen(raw,h)
        with (out/name).open('xb') as f:f.write(raw)
        assert '@@'+tag+'@@' in page
        page=page.replace('@@'+tag+'@@',name)
    return page
if __name__=='__main__':
    import sys
    # Restore the reviewed cards from an existing, pinned gh-pages checkout into a fresh directory.
    site=Path(sys.argv[1]);dest=Path(sys.argv[2])
    dest.mkdir(exist_ok=False)
    for key,digests in SEEN.items():
        src=site/('pr-3' if key else '.')
        target=dest/('pr-3' if key else 'current')
        target.mkdir()
        for name,h in digests.items():
            raw=(src/('morning-'+h[:16]+'.png')).read_bytes()
            screen(raw,h)
            (target/(name+'.png')).write_bytes(raw)
