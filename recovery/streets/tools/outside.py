"""Street components in a separate scene layer. No one, car or temporary object is baked in."""
from houses import *

def divisions(a,b,gap=1.5):
    return np.linspace(a,b,max(1,math.ceil(math.dist(a,b)/gap))+1)

def tread(mesh,site,surface):
    d=site['approach'];p,n,q,t=map(np.array,[d['door'],d['normal'],d['apron'],d['street']])
    u=left(n); y=d['threshold']; m=d['top_m'];count=d['steps']; depth=d['step_depth']; w=d['stair_width']
    mesh.box(p+n*m*.5,u,w,m+.026,y-.78,y,'97948c','b0a99c')
    sills=d['sills']
    for i in range(count):
        a=m+i*depth;b=a+depth
        h=sills[i]
        mesh.box(p+n*(a+b)*.5,u,w,depth+.002,h-.32,h,'817e75','aaa69c')
        mesh.bar(p+n*(b-.018)-u*(w*.5),p+n*(b-.018)+u*(w*.5),.043,h+.002,.01,'c8c6b9')
    if count>1:
        for sign in (-1,1):
            leftside=p+sign*u*(w*.5-.047)
            a=leftside+n*(m-.085);b=leftside+n*(m+count*depth-.11)
            for f in np.linspace(0,1,max(2,math.ceil(math.dist(a,b)/1.43)+1)):
                r=a+f*(b-a);h=y+f*(sills[-1]-y)
                mesh.beam(z(r,h-.12),z(r,h+.93),.042,'585d60',5)
            mesh.beam(z(a,y+.94),z(b,sills[-1]+.94),.053,'808986',6)
    # A pulse from a raised road ribbon can be higher than a kerb. Sample
    # the last link independently. Use short treads at sharp changes.
    length=math.dist(q,t)
    points=np.linspace(q,t,max(1,math.floor(length/.29))+1)
    slope=np.abs(np.diff([surface(p) for p in points]))/(length/(len(points)-1))
    floor=[surface(v)+.026 for v in points]
    for j in range(1,len(floor)):floor[j]=max(floor[j],floor[j-1]-.15)
    for j in range(len(floor)-2,-1,-1):floor[j]=max(floor[j],floor[j+1]-.15)
    profile=[]
    for i,(a,b) in enumerate(zip(points,points[1:])):
        ya,yb=floor[i:i+2];middle=surface((a+b)*.5)+.023
        if max(slope[i],abs(ya-yb)/math.dist(a,b))>.12 or middle>(ya+yb)*.5+.025:
            top=max(ya,yb,middle)
            ya=yb=top
        profile.append([ya,yb])
    for j in range(len(profile)-2,-1,-1):
        after=profile[j+1][0]
        if after-profile[j][1]>.16:profile[j]=[after-.16]*2
    for j in range(1,len(profile)):
        before=profile[j-1][1]
        if before-profile[j][0]>.16:profile[j]=[before-.16]*2
    if profile[0][0]-sills[-1]>.169:
        # A short, uphill join gets its own last tread rather than a tiny steep ramp.
        profile[0]=[max(sills[-1]+.16,surface((q+points[1])*.5)+.018)]*2
    for i,(a,b) in enumerate(zip(points,points[1:])):
        ya,yb=profile[i];diff=ya-(profile[i-1][1] if i else sills[-1])
        if abs(diff)>.055 or (ya==yb and max(slope[i],abs(diff))>.12):
            direction=unit(b-a);span=left(direction)*.56
            mesh.quad(z(a-span,ya),z(a+span,ya),z(a+span,ya-diff),z(a-span,ya-diff),'736f6a')
            for side in (-span,span):mesh.quad(z(a+side,ya-.32),z(b+side,yb-.32),z(b+side,yb),z(a+side,ya),'7e7970')
        mesh.strip(a,b,1.12,ya,yb,'958c79')
    d['link_m']=round(length,5)
    d['profile']=simple(profile,4)
def railing(mesh,coords,surface,style='metal'):
    for a,b in zip(coords,coords[1:]):
        a,b=map(np.array,[a,b])
        if math.dist(a,b)<.05:continue
        u=unit(b-a);n=out(u)
        pts=divisions(a,b,3.45 if style=='metal' else 2.65)
        for p in pts[:-1]:
            h=surface(p)
            mesh.box(p,u,.094,.108,h-.08,h+.8,'535f60')
        for p,q in zip(pts,pts[1:]):
            h=surface(p);h2=surface(q)
            if style=='metal':
                mesh.quad(z(p,h+.5),z(q,h2+.5),z(q,h2+.79),z(p,h+.79),'84959d')
                mesh.quad(z(p+n*.037,h+.615),z(q+n*.037,h2+.615),z(q+n*.037,h2+.69),z(p+n*.037,h+.69),'aeb6ba')
                mesh.strip(p,q,.102,h+.80,h2+.80,'c8cec8')
            else:
                for v in [.23,.51,.82]:mesh.beam(z(p,h+v),z(q,h2+v),.022,'515958',4)
def light(mesh,x,surface,d,low=False):
    h=surface(x);y=h+(3.45 if low else 6.59)
    mesh.beam(z(x,h-.09),z(x,y),.086,'829094',6,.046)
    mesh.beam(z(x,h),z(x,h+.45),.132,'566266',6,.095)
    if low:
        mesh.beam(z(x,y-.38),z(x,y-.085),.088,'efdfb2',7,.30)
        mesh.beam(z(x,y-.09),z(x,y+.052),.37,'586266',7,.073)
    else:
        mesh.beam(z(x,y-.25),z(x+d*.80,y+.02),.043,'717c81')
        mesh.box(x+d*.89,d,.72,.28,y-.11,y+.09,'505c61')
        mesh.box(x+d*.91,d,.51,.23,y-.14,y-.105,'eee2ba')
def bench(mesh,c,u,surface):
    n=out(u);h=surface(c)
    for w in (-.86,.86):mesh.box(c+u*w,u,.13,.48,h-.25,h+.45,'535e5a')
    for f in [-.19,0,.19]:
        mesh.box(c+n*f,u,2.11,.174,h+.45,h+.52,'e6dfcd')
    for d in [-.89,.89]:
        mesh.box(c+u*d-n*.30,u,.075,.073,h+.33,h+1.00,'757873')
    for dh in [.70,.87]:mesh.box(c-n*.26,u,2.11,.089,h+dh,h+dh+.14,'ede4cc')
def yard(obj):
    d=obj['approach'];p=np.array(d['door']);n=np.array(d['normal']);u=left(n)
    bottom=np.array(d['apron']);cfg=obj.get('override',{}).get('yard')
    if not cfg:return bottom-4.55*u+.61*n,p-7.55*u-n*1.21,10.65
    dx,a=cfg['bench_apron'];fx,b=cfg['pole_door']
    return bottom+dx*u+a*n,p+fx*u+b*n,cfg['pole_height']
def kirk(mesh,obj,surface):
    # Along-track dry-stone wall with a break at the front stair. Repeated courses are artistic.
    d=obj['approach'];p=np.array(d['door']);n=np.array(d['normal']);u=left(n)
    bottom=np.array(d['apron'])
    rng=random.Random(2379)
    for r in church_wall(obj):
        for a,b in zip(r,r[1:]):
            along=unit(b-a);stretch=math.dist(a,b)
            for course in range(5):
                length=0.
                while length<stretch-.02:
                    wide=min(stretch-length,rng.uniform(.39,1.12))
                    x=a+along*(length+wide*.5)
                    h=surface(x)
                    upper=max(h+.27,6.96-.018*math.dist(x,bottom))
                    dh=(upper-h+.22)/5
                    tone=rng.choice(['857467','998675','83776f','928b84','70675f','a39788','746c67'])
                    mesh.box(x+out(along)*rng.uniform(-.027,.027),along,wide-.009,.44,h-.22+course*dh,h-.22+(course+1)*dh-.014,tone)
                    length+=wide
            for i,(k,j) in enumerate(zip(divisions(a,b,2.5),divisions(a,b,2.5)[1:])):
                def high(x):return max(surface(x)+.27,6.96-.018*math.dist(x,bottom))
                mesh.beam(z(k,high(k)-.07),z(k,high(k)+.95),.035,'424d48')
                for dh in (.21,.44,.69,.93):
                    mesh.beam(z(k,high(k)+dh),z(j,high(j)+dh),.016,'4a554e',3)
    seat,flag,high=yard(obj)
    bench(mesh,seat,-u,surface)
    h=surface(flag)
    mesh.beam(z(flag,h-.2),z(flag,h+high-.13),.083,'e7dfc7',6,.035)
    mesh.beam(z(flag,h+high-.13),z(flag,h+high),.093,'cdb77b')
    # An indicative approach deck. We did not verify gradient, public access or compliance.
    start=p-u*1.53+.75*n;end=start-u*6.24
    mesh.strip(start,end,1.43,d['threshold'],surface(end)+.11,'958e80')
    for side in (-1,1):
        a=start+side*n*.70;b=end+side*n*.70
        for f in np.linspace(0,1,6):
            x=a+f*(b-a);y=(1-f)*d['threshold']+f*(surface(end)+.11)
            mesh.beam(z(x,y-.04),z(x,y+.81),.031,'647174')
        for h in [.5,.82]:mesh.beam(z(a,d['threshold']+h),z(b,surface(end)+.11+h),.034,'919999')
def verges(mesh,records,network,surface,c):
    rng=random.Random(7491950)
    # Keep dry land, existing ways, the surveyed apparatus and connecting paths separate.
    zones=[s.Polygon(r['ring']).buffer(2) for r in records.values()]
    zones.extend(s.LineString([r['approach'][q] for q in ('door','apron','street')]).buffer(1.5) for r in records.values())
    lanes=[]
    for key,t,line0 in network.ways:
        l=s.LineString(line0)
        if l.distance(s.Point(c))>145:continue
        wide={'secondary':3.5,'residential':2.7,'unclassified':2.62,'cycleway':1.5,'service':1.67,'footway':.96}.get(t['highway'],1.5)
        zones.append(l.buffer(wide+.24))
        if t['highway']=='secondary':lanes.append((l,wide))
    mask=s.union_all(zones); s.prepare(mask)
    def green(p):
        q=s.Point(p)
        return np.linalg.norm(p-c)<130 and not mask.intersects(q) and not network.guards.intersects(q)
    def shrub(p,r):
        h=surface(p)-.04;dark=rng.choice(['738242','7e8645','74864d','7a894b','818949'])
        q=[p+r*np.array([math.cos(i),math.sin(i)])*rng.uniform(.76,1.14) for i in np.linspace(0,math.tau,7,endpoint=False)]
        for a,b in ends(q):
            mid=p+.72*(a-p);opp=p+.72*(b-p)
            y=h+.26*r
            mesh.quad(z(a,h-.26),z(b,h-.26),z(opp,y),z(mid,y),tint(dark,rng.choice([.78,.82,.87,.92])))
            mesh.tri(z(mid,y),z(opp,y),z(p,h+.41*r),tint(dark,rng.choice([.88,1.,1.07,1.19])))
    for l,w in lanes:
        for d in np.arange(2,l.length-2,1.41):
            p=xy(l.interpolate(d))
            if math.dist(p,c)>130:continue
            v=left(unit(xy(l.interpolate(d+.32))-xy(l.interpolate(d-.32))))
            for sign in (-1,1):
                pt=p+sign*v*rng.uniform(w+.8,w+3.45)
                if not green(pt):continue
                if rng.random()<.043:
                    for _ in range(5):
                        q=pt+np.array([rng.uniform(-1.5,1.5),rng.uniform(-1.5,1.5)])
                        if green(q):shrub(q,rng.uniform(.26,.76))
    for _ in range(1640):
        x=c+np.array([rng.uniform(-125,125),rng.uniform(-125,125)])
        if not green(x):continue
        y=surface(x)
        d=unit(np.array([rng.uniform(-1,1),rng.uniform(-1,1)]));v=left(d)
        tone=rng.choice(['958953','869148','798546','9b9c56','748040','b1a45f'])
        for j in range(6):
            a=x+d*rng.uniform(-.22,.22);h=rng.uniform(.064,.205)
            mesh.tri(z(a-.035*d,y-.028),z(a+.035*d,y-.028),z(a+.072*v,y+h),tone)
            if j==0 and rng.random()<.18:
                mesh.tri(z(a+.09*v-.035*d,y+h-.03),z(a+.09*v+.035*d,y+h-.03),z(a+.09*v,y+h+.055),'e6cf8c')
def walk_limits(records):
    nv=json.loads((ROOT/'variants/inventory.json').read_text())
    barriers=[(FENCE,.19)]
    for r in records.values():
        if r['cfg']['pattern']=='timber-church':
            barriers.extend((wall,.35) for wall in church_wall(r))
            seat,flag,_=yard(r);u=left(np.array(r['approach']['normal']))
            barriers.extend([([seat-u*1.02,seat+u*1.02],.48),([flag,flag],.31)])
    for p in [[515.2,98.2],[502.,94.6],[488.,92.3]]:
        barriers.append(([p,p],.27))
    x=np.array([524.,102.]);u=unit(np.array([.86,.51]))
    barriers.append(([x-u*1.02,x+u*1.02],.49))
    for feature in nv['objects']:
        if feature['layer']==5:barriers.append((feature['points'],.23))
        elif feature['layer'] in (87,95):
            p=feature['points'][0]
            barriers.append(([p,p],.20))
    for line,width in barriers:
        for a,b in zip(line,line[1:]):yield simple(a,4),simple(b,4),width
def dress(records,ctx,surface):
    o,items,ps,b,centre,ids,*_=ctx
    centre=xy(centre)-o;nv=json.loads((ROOT/'variants/inventory.json').read_text())
    net=Network(items,{k:loc(q,o) for k,q in ps.items()},o,nv)
    mesh=Mesh()
    for r in records.values():
        tread(mesh,r,surface)
        if r['cfg']['pattern']=='timber-church':kirk(mesh,r,surface)
    roads=s.union_all([s.LineString(l) for _,t,l in net.ways if t['highway'] in ['secondary','unclassified']])
    for x in nv['objects']:
        coords=x['points'];p=np.array(coords[0]);layer=x['layer']
        if layer==5:railing(mesh,coords,surface);continue
        if layer==96:continue # plates do not multiply poles
        from shapely.ops import nearest_points
        face=unit(xy(nearest_points(roads,s.Point(p))[0])-p)
        if layer==87:light(mesh,p,surface,face)
        if layer==95:
            h=surface(p);a=left(face)
            mesh.beam(z(p,h-.08),z(p,h+2.54),.042,'717e85',5)
            mesh.box(p,a,.50,.045,h+1.83,h+2.47,'c6c9be')
            bay(mesh,p,a,.46,h+1.85,.6,'337c94',.028)
    for x,y in [(515.2,98.2),(502.,94.6),(488.,92.3)]:
        light(mesh,np.array([x,y]),surface,np.array([0.,1.]),True)
    # Conservative non-navigational local styling. Align to the grass side of the mapped cycle track.
    railing(mesh,FENCE,surface,'fence')
    bench(mesh,np.array([524.,102.]),unit(np.array([.86,.51])),surface)
    verges(mesh,records,net,surface,centre)
    return mesh
