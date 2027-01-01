"""Private numerical check, no added game inputs. Compare class tint to projected area.
Map © Longyearbyen lokalstyre, Norsk Polarinstitutt, Store Norske, Sysselmannen, Telenor.
NPI FKB Svalbard WMTS EPSG:25833 under CC BY, https://geodata.npolar.no/bruksvilkar/
Outlines © OpenStreetMap contributors, ODbL. This check reads only a frozen offline sample.
"""
from foundation import *
from PIL import Image
from shapely.affinity import translate
from collections import defaultdict

SERVICE='https://geodata.npolar.no/arcgis/rest/services/Basisdata/FKB_Svalbard_WMTS_25833/MapServer'
OWNERS=['Longyearbyen lokalstyre','Norsk Polarinstitutt','Store Norske','Sysselmannen','Telenor']
METRES={15:0.6614596562526459,17:0.16536491406316148}
TILES={
    (15,7766,33277):'be1a14eb8e84b570867da870730dc1cd73ee9488ae518eaa46e1103f5b841bb4',
    (17,31065,133109):'5a2b8765c22d15c6b19d5791bdc06b2b770fb8841cf63911fbfb2f56dad8fe8d',
    (17,31065,133110):'c773bd251c2433b6fc7e17cad1fc78257ed80d11704f4033b34bec98269f533b',
    (17,31066,133109):'16f75fba2b288966c0b76e984410b4cbac0ad403ac6657362d28ce402c1dbdf1',
    (17,31066,133110):'b21a3c9745da73d993362b8247b17de378d26749af44525914a09328b18ac107'
}
def observations(level,roi):
    # Read RGB at pixel centres. Do not resample, assemble or export any map images.
    east=[];north=[];chroma=[];step=METRES[level]
    for (z,r,c),expected in TILES.items():
        if z!=level:continue
        p=ROOT/f'refs/polar/{z}-{r}-{c}.jpg'
        if hashlib.sha256(p.read_bytes()).hexdigest()!=expected:raise ValueError('Map changed. Inspect the new edition before comparing.')
        with Image.open(p) as im:
            assert im.format=='JPEG' and im.mode=='RGB' and im.size==(256,256)
            rgb=np.asarray(im,dtype=np.int16)
        j,i=np.indices((256,256))
        x=-5120900+(256*c+i+.5)*step
        y=9998100-(256*r+j+.5)*step
        inside=s.contains_xy(roi,x,y)
        east.extend(x[inside]);north.extend(y[inside])
        chroma.extend((rgb[:,:,0]-rgb[:,:,2])[inside])
    x,y,c=map(np.array,(east,north,chroma))
    assert abs(len(c)*step**2-roi.area)<step*roi.length and len(set(zip(x,y)))==len(c)
    return x,y,c
def stats(ref,shape,step):
    common=int((ref & shape).sum());extra=int((ref & ~shape).sum());missing=int((shape & ~ref).sum())
    return dict(iou=round(common/(common+extra+missing),5),common_m2=round(common*step**2,2),
                map_only_m2=round(extra*step**2,2),footprint_only_m2=round(missing*step**2,2))
CONTROLS={
    (7766,33277):TILES[15,7766,33277],
    (7762,33280):'029c70d45d2f8d78686342e89a44bb9aabc1c009d8f0858e2fdf701877b149ec',
    (7767,33284):'c33858e7756e0f06449a823dfecef1c26a2f1a32ca4a9363c328c51e1afe386b',
    (7766,33282):'e4f3fb9513f486cbed78a22d21397160a3eae538a1602d7cc462baf262f13cea'
}
def alignment(ps):
    step=METRES[15];w=256*step
    def frame(r,c,margin=0):
        x=c*w-5120900;y=9998100-r*w
        return s.box(x+margin,y-w+margin,x+w-margin,y-margin)
    counts=defaultdict(int)
    for p in ps.values():
        c=math.floor((5120900+p.centroid.x)/w);r=math.floor((9998100-p.centroid.y)/w)
        if p.area>50 and frame(r,c,16).contains(p):counts[r,c]+=1
    assert sorted(counts,key=lambda x:-counts[x])[:3]==list(CONTROLS)[1:]
    test=[];church={}
    for (r,c),digest in CONTROLS.items():
        path=ROOT/f'refs/polar/15-{r}-{c}.jpg'
        if hashlib.sha256(path.read_bytes()).hexdigest()!=digest:raise ValueError('different FKB tile')
        with Image.open(path) as im:
            assert im.format=='JPEG' and im.mode=='RGB' and im.size==(256,256)
            rgb=np.asarray(im,dtype=np.int16)
        j,i=np.indices((256,256))
        bounds=frame(r,c); p=s.union_all([p for p in ps.values() if p.intersects(bounds)])
        x=-5120900+(256*c+i+.5)*step;y=9998100-(256*r+j+.5)*step
        area=s.contains_xy(p,x,y)
        t=dict(tile=f'15/{r}/{c}',digest=digest,inside_count=counts[r,c],scores={})
        for k in [33,26,38]:
            label=(rgb[:,:,0]-rgb[:,:,2]>k)[22:234,22:234]
            n=int(label.sum())
            def score(east,north):
                v=area[22+north:234+north,22-east:234-east]
                m=int(np.count_nonzero(v & label))
                return m/(n+np.count_nonzero(v)-m)
            best=max((score(a,b),a,b) for a in range(-22,23) for b in range(-22,23))
            church.setdefault(k,best[1:])
            t['scores'][str(k)]={'original':round(score(0,0),5),'east5':round(score(8,0),5),
                          'scale_control':round(score(17,-4),5),'from_church':round(score(*church[k]),5),
                          'fit':round(best[0],5),'fit_px_EN':best[1:],'mapped_count':n}
        test.append(t)
    return test
def result():
    import xml.etree.ElementTree as ET
    wmts=(ROOT/'refs/polar/wmts.xml').read_bytes()
    if hashlib.sha256(wmts).hexdigest()!='3c38f442e9b1b330ee0e4b3f11897eddd05b48cb0a4bd72a60cd356a3700629a':
        raise ValueError('Check the WMTS version and projection before using a new index.')
    matrices={int(n.findtext('{*}Identifier')):n for n in ET.fromstring(wmts).findall('.//{*}TileMatrix') if n.find('{*}ScaleDenominator') is not None}
    for z,v in METRES.items():
        n=matrices[z]
        assert math.isclose(float(n.findtext('{*}ScaleDenominator'))*.00028,v,abs_tol=1e-10)
        assert list(map(float,n.findtext('{*}TopLeftCorner').split()))==[-5120900,9998100]
        assert int(n.findtext('{*}TileWidth'))==int(n.findtext('{*}TileHeight'))==256
    _,_,ps,b=load(VALLEY)
    joined=['osm/way/523002643','osm/way/523002645']
    subject=s.union_all([ps[k] for k in joined]);other=ps['osm/way/523002642']
    assert subject.geom_type=='Polygon'
    roi=subject.buffer(7)
    assert {k for k,p in ps.items() if k not in joined and roi.intersects(p)}=={'osm/way/523002642'}
    # Keep the same region for every displacement. Do not score the separate building as a miss.
    roi=roi.difference(other.buffer(1))
    out=dict(date='2026-12-31',licence='CC BY 4.0, derived aggregate agreement only',owners=OWNERS,source=SERVICE,
        map_credits='© OpenStreetMap contributors, ODbL 1.0',origin=[-5120900,9998100],
        crs=25833,site=joined,polygon_m2=round(subject.area,3),buffer_m=7,exclusion='523002642 plus 1 m',
        comparison='red minus blue > threshold, no alignment fitted',levels={},
        digests={f'{z}/{r}/{c}':v for (z,r,c),v in TILES.items()})
    for z,step in METRES.items():
        x,y,c=observations(z,roi)
        basic=s.contains_xy(subject,x,y)
        inside=s.contains_xy(subject.buffer(-1),x,y)
        away=~s.contains_xy(subject.buffer(3),x,y)
        row=dict(count=len(x),step_m=step,roi_m2=round(len(x)*step**2,2),inside_rb=int(np.median(c[inside])),
                 beyond_rb=int(np.median(c[away])),comparison={},translations_33={})
        for t in [26,33,38]:
            row['comparison'][str(t)]=stats(c>t,basic,step)
        for d in (2,5):
            for de,dn in [(d,0),(0,d),(-d,0),(0,-d)]:
                test=s.contains_xy(translate(subject,de,dn),x,y)
                row['translations_33'][f'{de},{dn}']=stats(c>33,test,step)['iou']
        out['levels'][str(z)]=row
    out['translations_first']=alignment(ps)
    return out
if __name__=='__main__':
    answer=result()
    for t in answer['translations_first']:print(canonical(t))
    write(ROOT/'evidence/valley-map.json',answer)
