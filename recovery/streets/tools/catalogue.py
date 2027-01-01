"""Generate portable inspection records. A missing value stays null. No photograph is an input."""
from streets import *
import base64, time
from collections import defaultdict
from scipy.spatial import cKDTree

PAINT={'cloud':'ece9da','cream':'ebdfc2','ochre':'bf8144','berry':'943b34','wine':'813338','blue':'65818b','pale':'e6ded2','lichen':'9bada2','peach':'d2b7a6','slate':'384149','tin':'59636b','coal':'31343b','rust':'9b4337','teal':'31595b','ice':'f5f4e7','cap':'454749','concrete':'939491'}
def safe_write(path,raw):
    if path.exists() and path.read_bytes()==raw:return False
    path.parent.mkdir(exist_ok=True,parents=True)
    temp=path.with_suffix(path.suffix+'.pending')
    temp.write_bytes(raw); temp.replace(path)
    return True
def record(p,obj):return safe_write(p,(canonical(obj)+'\n').encode())
def samples(grid,o,year):
    if not grid or not grid.get(year):return None
    ar=np.frombuffer(base64.b64decode(grid[year],validate=True),dtype='u1').reshape(-1,grid['w'])
    rr,cc=np.where((ar>0)&(ar<255))
    return (np.stack([cc,rr],axis=1)+.5)*[.5,-.5]+grid['origin']-o,(ar[rr,cc].astype(float)-1)*.1
def hypothesis(q,k,b):
    kind=b['osm_building']
    if kind in ('shed','garage','garages','boathouse','barn','farm_auxiliary','farm','warehouse','hut'):kind='shed'
    elif kind in ('house','semidetached_house','detached','cabin','apartments','residential','terrace'):kind='home'
    elif kind in ('church','chapel'):kind='church'
    elif kind in ('industrial','sports_centre','hangar') or q.area>700:kind='large'
    else:kind='public'
    seed=int(digest(k)[:8],16)
    colors={'shed':['berry','wine','cream','berry','ochre'],'church':['cloud'],'home':['cloud','ochre','blue','cream','cloud','wine','lichen','pale'],'large':['lichen','blue','berry','concrete'],'public':['cream','pale','cloud','ochre']}
    return dict(kind=kind,wall=colors[kind][seed%len(colors[kind])],roof=['slate','tin','coal','slate','rust'][seed//7%5],trim='ice',grain='vertical' if seed%4==0 else 'horizontal',pattern='standard',spacing=round(2.55+(seed/2**32)*.8,2))
def validate(change,base):
    allowed={'id','schema','source','features','basis','date','rationale','door','parts','yard'}
    if not change.keys()<=allowed or change['schema']!=1 or change['id']!=base['id']:raise ValueError('unknown correction or mismatched ID')
    if change['source']!=base['source']:raise ValueError('stale correction '+base['id'])
    if not change['basis'] or not change['rationale'] or len(change['features'])>10:raise ValueError('missing evidence')
    if set(change['features'])-{'wall','roof','trim','grain','pattern','spacing','bands','eave','roofline','windows','nave_ridge'}:raise ValueError('unrecognised feature')
    f=change['features']
    if 'yard' in change:
        y=change['yard']
        if set(y)!={'bench_apron','pole_door','pole_height','source'} or f.get('pattern')!='timber-church' or not y['source']:
            raise ValueError('unknown yard')
        if not 4<=y['pole_height']<=14:raise ValueError('invalid pole height')
        for name in ['bench_apron','pole_door']:
            x,t=y[name]
            if not (3.35<=abs(x)<=7.4 and .55<=t<=2.5):raise ValueError('obstructed or unsupported yard object')
    if 'parts' in change:
        from rooffit import divide
        divide(base['ring'],change)
    if any(v not in PAINT for k,v in f.items() if k in ['wall','roof','trim']):raise ValueError('palette outside shared materials')
    if f.get('grain','horizontal') not in ['horizontal','vertical','plain']:raise ValueError('siding')
    if f.get('pattern','standard') not in ['standard','timber-church','two-wings','hall','low-wings','gable-shop']:raise ValueError('pattern')
    for k,lo,hi in [('eave',2.,30.),('roofline',2.,40.),('bands',1,6),('spacing',1.4,6.)]:
        if k in f and not lo<=f[k]<=hi:raise ValueError('unsafe value')
    if f.get('eave',0)>=f.get('roofline',base['model_height_m']+.6):raise ValueError('eave above ridge')
    if 'nave_ridge' in f or f.get('pattern')=='timber-church':
        if f.get('pattern')!='timber-church' or not (5.4<=f.get('eave',0)<f.get('nave_ridge',0)<f.get('roofline',0)-3):raise ValueError('invalid nave')
        if f.get('windows')!={'8':4,'18':4}:raise ValueError('unimplemented nave window correction')
    if abs(f.get('roofline',base['model_height_m'])-base['model_height_m'])>3:raise ValueError('unexplained height conflict')
    if 'door' in change:
        z=change['door']
        if not (set(z)=={'near','facing','apron','along'} and 0<z['along']<1 and math.isclose(math.hypot(*z['facing']),1,abs_tol=.01) and .7<z['apron']<10):raise ValueError('invalid door')
        if not base.get('approach') or math.dist(z['near'],base['approach']['door'])>.35:raise ValueError('misregistered door')
    if 'windows' in f:
        for i,v in f['windows'].items():
            if int(i)>=len(base['ring']) or int(i)<0 or not (0<=v<=24):raise ValueError('bad wall or bay count')
            if v*1.36>math.dist(base['ring'][int(i)],base['ring'][(int(i)+1)%len(base['ring'])]):raise ValueError('bays too close')
    if not all(v in ('seen','inferred','measured','invented') for v in change['basis'].values()):raise ValueError('invalid evidential status')
def context():
    o,items,a,b=load()
    mid,ids=sample(a)
    survey={'osm/way/'+r['osm_id']:r for r in csv.DictReader((KIT/'gis/rost.csv').open())}
    grids=json.load((KIT/'gis/samples.json').open())
    props=json.load((ROOT/'variants/approaches.json').open())
    return o,items,a,b,mid,ids,survey,grids,props
def meta(k,ctx):
    o,items,ps,b,mid,ids,sv,gr,props=ctx
    q=loc(ps[k],o); keygrid=k.split('/')[-1];field=gr.get(keygrid)
    ref=sv[k]
    if props.get(k) and props[k]['input']!=src_digest(q,b[k]):raise ValueError('stale entrance')
    c,u,v=basis(q)
    base=dict(schema=1,id=k,crs='EPSG:25833',axes=['east','north','up'],offset_m=o.tolist(),ring=simple(np.array(q.exterior.coords[:-1]),5),type=b[k]['osm_building'],centroid=simple(c,5),long_axis=simple(u,7),
            area_m2=round(q.area,3),base_m=b[k]['position_m'][1],model_height_m=b[k]['model_height_m'],height_source=b[k]['height_source'],approach=props.get(k),watermark='PRIVATE | OSM ODbL 1.0 | elevations Kartverket | NVDB Statens vegvesen NLOD',
            source=digest([src_digest(q,b[k]),ref,field]),surveys={},fit=None,defaults=hypothesis(q,k,b[k]),roles='Separate fictional plan. No real occupants implied.',flags=[])
    for t in ['19','24']:
        h=ref['p90_'+t]
        if h:
            pts,z=samples(field,o,t); use=s.contains_xy(q.buffer(-.65),*pts.T)
            base['surveys']['20'+t]=dict(p90_m=float(h),valid_unclipped=int(use.sum()),inside_percentiles_10_50_97_m=simple(np.percentile(z[use],[10,50,97]),2) if use.any() else None)
        else:base['surveys']['20'+t]=None
    if ref['difference'] and float(ref['difference'])>1:base['flags'].append('survey-disagreement-over-1m')
    if ref['gable_match']=='1':
        cols=np.diff(np.array(ps[k].minimum_rotated_rectangle.exterior.coords),axis=0)
        normal=unit(cols[int(ref['axis_19'])])
        base['fit']=dict(cross=simple(normal,7),pitch_deg=[float(ref['pitch_19']),float(ref['pitch_24'])])
    if not q.covers(q.centroid):base['flags'].append('centroid-outside')
    return base
def catalogue(ctx,dest=ROOT/'variants/sites',patches=ROOT/'corrections'):
    saved=[];records={}
    allowed=set(ctx[5])
    for file in patches.glob('*.json'):
        change=json.loads(file.read_text())
        if change.get('id') not in allowed or file.stem!=change['id'].replace('/','-'):raise ValueError('orphaned or misnamed correction')
    for k in ctx[5]:
        base=meta(k,ctx)
        patch=patches/(k.replace('/','-')+'.json')
        if patch.exists():
            change=json.loads(patch.read_text());validate(change,base)
            base['override']=change
        base['status']={'outline':'measured · mapped OSM ring, positional error unknown','height':'see survey support and conflicts','threshold':'candidate · check in person','accessibility':'unverified','siding, colour and trim':'invented unless individually marked','windows':'inferred unless individually marked','occupancy':'fictional'}
        from rooffit import solve
        base['roof_parts']=solve(base,samples(ctx[7].get(k.split('/')[-1]),ctx[0],'24'))
        records[k]=base
        if record(dest/patch.name,base):saved.append(k)
    return records,saved
if __name__=='__main__':
    start=time.perf_counter();ctx=context();r,saved=catalogue(ctx)
    print('site records',len(r),'writes',len(saved),'seconds',round(time.perf_counter()-start,3))
    for k,m in r.items():print(k[-10:],m['source'][:8],m['flags'],m['defaults']['kind'])
