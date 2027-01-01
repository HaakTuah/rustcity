"""Read-only rendered-frame test, one visible wool coat per expected resident.
The simulation phases here are from a separate direct game with no client.
"""
from collections import Counter
from pathlib import Path
from PIL import Image
import sys

PALETTE={'T': (225,65,34), 'H':(41,137,142), 'W': (255,176,26), '-': (25,52,60)}


def coat(img, x, y):
    # Do not count hats, borders, headings or the selected pair outline.
    values=[img.getpixel((x+dx,y+dy))[:3] for dx in range(-2,2) for dy in range(-2,2)]
    def closest(rgb):
        distance, key=min((sum((a-b)**2 for a,b in zip(rgb,value)), name)
                          for name,value in PALETTE.items())
        return key if distance < 42**2 else '?'
    tag,count=Counter(map(closest,values)).most_common(1)[0]
    return tag if count>=9 else '?'


def read(file,town,tick,n,active):
    with Image.open(file) as image:
        assert image.width in [1152,1280] and image.height in [720,800]
        img=image.convert('RGB')
        values=[]
        for ident in range(500):
            row,col=divmod(ident//2,25)
            x=(img.width-990)//2+65+col*36+11+14*(ident%2)
            y=(img.height-594)//2+6+108+row*30+12
            values.append(coat(img,x,y))
    phases=(file.parents[1]/'exact'/f'{town}-true-{tick}.phase').read_text('ascii')
    assert len(phases)==500
    expected=[c if n==500 or n==2 and i//2==active else '-' for i,c in enumerate(phases)]
    mismatch=[(i,c,v) for i,(c,v) in enumerate(zip(expected,values)) if c!=v]
    print(f'{town} tick {tick} {file.name} shown {n} measured {dict(Counter(values))} mismatches {len(mismatch)}',flush=True)
    assert not mismatch, mismatch[:14]


if __name__=='__main__':
    root=Path(sys.argv[1])
    for table,tick,home in [('residents',27,0),('work',33,106)]:
        for k,n in [('0',0),('2',2),('a',500)]:
            read(root/(table+'-'+k+'.png'),'RustCity',tick,n,home)
    if (root/'valley-all.png').exists():
        read(root/'valley-all.png','LongyearCity',27,500,0)
