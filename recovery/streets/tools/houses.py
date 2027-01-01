"""Independent B (typologies), D (reviewed components) and E (robust height surface)."""
import random
from shapely.ops import split
from mesh import *
from catalogue import *
from rooffit import height as fitted_height,subdivide

def enrich(site,variant,surface):
    from copy import deepcopy
    obj=deepcopy(site); cfg=obj['defaults'].copy()
    if variant=='D':cfg.update(obj.get('override',{}).get('features',{}))
    obj['cfg']=cfg
    q=s.Polygon(obj['ring'])
    if not q.is_valid or q.area<1:raise ValueError('outline')
    d=obj.get('approach')
    if d:
        p=np.asarray(d['door'])
        if q.boundary.distance(s.Point(p))>.001:raise ValueError('door-wall drift')
        if abs(surface(p)-d['ground_m'][0])>.03:raise ValueError('stale ground')
        ischurch=site['type']=='church'
        d['width']=min(d['side_m']-.72,1.94 if ischurch else 1.10)
        d['height']=2.55 if ischurch else 2.10
        d['paint']='c4895f' if ischurch else ('814331' if cfg['wall'] in ['cream','cloud','pale','ice','ochre'] else '26505b')
        d['trim']='ice'
        d['threshold']=round(max(d['ground_m'][0]+.12,min(obj['base_m']+.34,d['ground_m'][0]+.57)),3)
        span=math.dist(d['door'],d['apron'])
        runs=max(1,math.floor((span-.25)/.257))
        d['threshold']=round(max(d['ground_m'][0]+.11,min(d['threshold'],d['ground_m'][1]+runs*.167)),3)
        d['steps']=min(14,max(1,math.ceil(abs(d['threshold']-d['ground_m'][1])/.174)))
        d['top_m']=min(1.18 if ischurch else .40,max(.24,span-.26*d['steps']))
        d['step_depth']=round((math.dist(d['door'],d['apron'])-d['top_m'])/d['steps'],5)
        d['stair_width']=3.3 if ischurch else max(1.36,d['width']+.22)
        # Stretch the top landing on steep banks and reserve a final riser.
        # Do not pretend the photographed front step is on a flat plane.
        if span>3.2 and abs(d['threshold']-d['ground_m'][1])>.62:
            d['steps']=max(d['steps'],math.ceil(span*.57/.345))
            d['top_m']=round(span*.43,5)
        d['step_depth']=round((span-d['top_m'])/d['steps'],5)
        v=np.array(d['normal']); u=left(v)
        def floor(run):
            return max(surface(p+v*run+x*u) for x in np.linspace(-d['stair_width']*.5,d['stair_width']*.5,5))
        d['threshold']=round(max(d['threshold'],max(floor(t) for t in np.linspace(0,d['top_m'],5))+.032),4)
        end=d['ground_m'][1]+.048
        minimum=[]
        for j in range(d['steps']):
            start=d['top_m']+j*d['step_depth']
            minimum.append(max(floor(t) for t in np.linspace(start,start+d['step_depth'],3))+.018)
        # Least elevation satisfying the local samples and a nominal riser limit.
        d['threshold']=round(max(d['threshold'],max(m-(j+1)*.168 for j,m in enumerate(minimum))),4)
        y=d['threshold']
        levels=[max(m,y+(end-y)*(j+1)/(d['steps']+1)) for j,m in enumerate(minimum)]
        for j in range(len(levels)-2,-1,-1):levels[j]=max(levels[j],levels[j+1]-.168)
        for j in range(1,len(levels)):levels[j]=max(levels[j],levels[j-1]-.168)
        d['sills']=simple(levels,4)
        d['flags']=['dismount','unverified','no_accessibility_claim']
        if d['step_depth']<.23 or d['threshold']<d['ground_m'][1] or abs(levels[-1]-end)>.18:d['flags'].append('review-grade')
    return obj
def rooflines(obj,poly,variant):
    cfg=obj['cfg'];base=obj['base_m']
    hi=cfg.get('roofline',obj['model_height_m'])
    u=np.asarray(obj['long_axis']);a=left(u)
    fit=obj.get('fit')
    if fit:a=np.asarray(fit['cross'])
    u=out(a)
    values=np.asarray(poly.exterior.coords)@a
    D=values.ptp() if hasattr(values,'ptp') else np.ptp(values)
    slope=math.tan(math.radians(fit['pitch_deg'][1])) if fit else (.56 if cfg['kind'] in ('home','shed','public') else .24)
    eave=cfg.get('eave',max(2.25,hi-min(slope*D/2,max(1.45,hi*.4))))
    return base+hi,base+eave,u,a,.5*(values.max()+values.min()),D/2
def gable(mesh,c,u,length,width,eave,top,col,trim,detail=1,over=.27):
    """Two slates with ridge, bargeboards, gutters and standing seams."""
    v=left(u);half=length/2+over
    for side in (-1,1):
        n=side*v;d=side*u
        hi=c+d*half;lo=c-d*half
        low=eave-(top-eave)*over/(width*.5)
        q=n*(width/2+over)
        mesh.quad(z(hi,top),z(hi+q,low),z(lo+q,low),z(lo,top),col)
        mesh.wall(hi+q,lo+q,low-.152,low+.012,tint(col,.64))
        mesh.beam(z(hi+q,low-.055),z(lo+q,low-.055),.069,'4c565a',5)
        for end in [hi,lo]:
            mesh.beam(z(end+q,low-.07),z(end,top-.045),.116,trim,4)
            mesh.beam(z(end+q,low+.034),z(end,top+.073),.042,tint(col,1.1),4)
        if detail:
            N=max(3,round(2*half/(.76 if detail==2 else 1.11)))
            for t in np.linspace(-half,half,N+1)[1:-1]:
                w=c+d*t
                mesh.beam(z(w,top+.012),z(w+q,low+.01),.014,tint(col,.76),3)
            if detail==2:
                for f in np.linspace(0,1,max(4,round(math.dist(z(c,top),z(c+q,low))/.45)))[1:-1]:
                    y=top+(low-top)*f+.016
                    mesh.beam(z(lo+f*q,y),z(hi+f*q,y),.009,tint(col,1.25),3)
    mesh.beam(z(c-half*u,top),z(c+half*u,top),.084,tint(col,1.1),6)
def pediment(mesh,c,u,length,width,eave,peak,paint):
    for sign in [-1,1]:
        q=c+sign*length*.5*u;v=left(u)*width*.5*sign
        mesh.tri(z(q-v,eave),z(q+v,eave),z(q,peak),paint)
def roof_geometry(mesh,obj,poly,variant,samplemap):
    peak,eave,u,v,mid,R=rooflines(obj,poly,variant)
    cfg=obj['cfg'];col=cfg['roof'];trim=cfg['trim']
    c=xy(poly.centroid)
    if variant=='E':
        # A separate solution. Fit local surface using 8 robust neighbours, without a ridge primitive.
        pts,zs=samplemap
        use=(zs>1.2)&(zs<28)&s.contains_xy(poly.buffer(-.25),*pts.T)
        if use.sum()<9:raise ValueError('insufficient sample support for E')
        tree=cKDTree(pts[use]);h=zs[use]
        def heights(points):
            _,indices=tree.query(points,k=8)
            return obj['base_m']+np.median(h[indices],axis=1)
        def kernels(a,b,c,n):
            if not n:
                yield (a,b,c)
            else:
                l=(a+b)/2;m=(a+c)/2;r=(b+c)/2
                for f in [(a,l,m),(l,b,r),(m,r,c),(l,r,m)]:yield from kernels(*f,n-1)
        depth=3 if poly.area<1000 else 4
        cells=np.array([f for t in s.constrained_delaunay_triangles(poly).geoms for f in kernels(*np.array(s.orient_polygons(t).exterior.coords[:3]),depth)])
        data=np.unique(cells.reshape(-1,2).round(6),axis=0,return_inverse=True)
        samples=data[0]
        actual=heights(samples)
        for tri in np.column_stack([samples,actual])[data[1].reshape(-1,3)]:mesh.tri(*tri,col)
        def hfun(p):return float(heights(np.array([p]))[0])
        return hfun,2**depth
    # Typology roof cut against the whole polygon. Concave wings and hips are not replaced by a bounding box.
    def hfun(p):return max(eave,peak-(peak-eave)*abs(p@v-mid)/R)
    ridge=c+v*(mid-c@v)
    for piece in split(poly,s.LineString([ridge-u*200,ridge+u*200])).geoms:
        for t in s.constrained_delaunay_triangles(piece).geoms:
            mesh.tri(*(z(p,hfun(p)) for p in np.asarray(s.orient_polygons(t).exterior.coords[:3])),col)
    for p in s.get_parts(poly.intersection(s.LineString([ridge-u*200,ridge+u*200]))):
        if p.geom_type=='LineString' and p.length>.35:
            a,b=np.array(p.coords)[[0,-1]]
            mesh.beam(z(a,peak+.02),z(b,peak+.02),.093,tint(col,1.16),5)
    return hfun,0
def siding(mesh,a,b,h0,h1,cols,direction,spacing=.225):
    d=unit(b-a);n=out(d);a=a+.015*n;b=b+.015*n
    if h1<=h0 or direction=='plain':return
    if direction=='horizontal':
        for y in np.arange(h0+.10,h1-.015,spacing):
            mesh.wall(a,b,y,y+.045,tint(cols,.91))
    else:
        for x in np.arange(.12,math.dist(a,b)-.04,spacing*1.45):
            p=a+x*d
            mesh.wall(p,p+.060*d,h0,h1,tint(cols,.90))
def shell(mesh,obj,variant,hfun,subdivision=0,wall_tops=None):
    cfg=obj['cfg']; col=cfg['wall'];trim=cfg['trim'];kind=cfg['kind']
    rich=variant=='D';base=obj['base_m']
    corners=[np.array(p) for p in obj['ring']]
    door=obj.get('approach');shed=kind=='shed'
    _,_,_,axis,mid,_=rooflines(obj,s.Polygon(corners),variant)
    for j,(a,b) in enumerate(ends(corners)):
        # A wall belongs to a storey. A coordinate cut through the wing
        # would slope the entire face across the step down to an annex.
        if wall_tops is not None:
            part=wall_tops[j]
            axis=np.array(part['normal'])
            mid=np.array(part['offset'])@axis+part['ridge_m']
            hfun=lambda p:base+fitted_height(part,p)
        L=math.dist(a,b)
        if L<.025:continue
        u=unit(b-a);n=out(u)
        pos=dpos=None
        if door and j==door['wall']:
            pos=np.array(door['door'])
            dpos=(pos-a)@u
        pts=[a,b]
        if wall_tops is not None:pts=subdivide(a,b,part)
        elif subdivision:pts=np.linspace(a,b,subdivision+1)
        elif (a@axis-mid)*(b@axis-mid)<-1e-8:pts=[a,a+(b-a)*((mid-a@axis)/((b-a)@axis)),b]
        stop=999.
        edge=[hfun(p) for p in pts]
        stop=min(edge)-.185
        for x,y,h,t in zip(pts,pts[1:],edge,edge[1:]):
            mesh.quad(z(x,base-2.5),z(y,base-2.5),z(y,t-.13),z(x,h-.13),col)
            mesh.quad(z(x,h-.13),z(y,t-.13),z(y,t),z(x,h),tint(cfg['roof'],.8))
            off=n*.047
            mesh.quad(z(x+off,h-.18),z(y+off,t-.18),z(y+off,t+.01),z(x+off,h+.01),trim)
            if rich:
                mesh.beam(z(x+off,h-.08),z(y+off,t-.08),.067,'434947',4)
                over=n*.19
                mesh.quad(z(y,t),z(x,h),z(x+over,h-.065),z(y+over,t-.065),cfg['roof'])
        plinth=.58 if kind=='home' else .37
        if cfg['pattern']=='two-wings':plinth=1.0 if stop-base>6 else .35
        mesh.wall(a+.028*n,b+.028*n,base-2.50,base+plinth,'bab9ae' if not shed else '797c79')
        mesh.wall(a+.036*n,b+.036*n,base+plinth,base+plinth+.075,tint(col,.58))
        if rich:siding(mesh,a,b,base+plinth,stop,col,cfg['grain'])
        if L<1.3:continue
        for end in [0,L-.14]:
            bay(mesh,a+u*(end+.07),u,.14,base+plinth,stop-base-plinth,trim,.05)
        if rich and L>4.0:
            tube=a+.21*u+.08*n
            mesh.beam(z(tube,base+.34),z(tube,hfun(a)-.12),.061,'4b5658',5)
            mesh.beam(z(tube,base+.34),z(tube+n*.22,base+.20),.063,'424d50',4)
        num=cfg.get('windows',{}).get(str(j),int((L+.10)/(cfg['spacing'] if not shed else 4.4)))
        if not num or L/num<1.35:continue
        bands=cfg.get('bands',min(3,max(1,int((stop-base-.2)/2.65))))
        if cfg['pattern']=='two-wings' and j in (4,5,6,7,8,9,10,15):bands=1
        if cfg['pattern']=='hall':bands=1
        for idx in range(num):
            at=L*(idx+.5)/num
            w=min(L/num-.69,1.16 if shed else 1.45 if kind=='home' else 1.31)
            if cfg['pattern']=='gable-shop':w=min(L/num-.64,2.85)
            if cfg['pattern']=='hall':w=min(L/num-.62,2.24)
            if w<.54:continue
            x=a+u*at
            for level in range(bands):
                if level==0 and dpos is not None and abs(at-dpos)<(w+door['width'])/2+.38:continue
                bottom=base+plinth+.44+level*(3.26 if cfg['pattern']=='two-wings' else 2.83)
                height=1.38 if kind=='home' else 1.16
                if cfg['pattern']=='hall':bottom=base+max(1,min(5.,stop-base-1.4));height=.89
                if cfg['pattern']=='two-wings':
                    height=1.77 if j!=13 else 1.27
                    bottom+=.34
                if cfg['pattern']=='low-wings':bottom=base+.99;height=1.04
                height=min(height,min(hfun(x+t*u*w) for t in (-.47,.0,.47))-bottom-.34)
                if height<.51:continue
                if cfg['pattern']=='two-wings' and j==13:
                    for sign in (-1,1):glass(mesh,x+sign*.39*u,u,.65,bottom,height,trim,False,rich,1)
                else:glass(mesh,x,u,w,bottom,height,trim,False,rich,2 if kind=='home' else 1)
                if rich and cfg['pattern']=='two-wings' and not level and plinth>.65:
                    glass(mesh,x,u,.86,base+.10,.52,'concrete',False,False,1)
    if door:portal(mesh,obj,rich,moving=rich)

def church(mesh,obj):
    # Profile in a measured local frame. Stations and widths are taken from paired breaks of the ring.
    poly=s.Polygon(obj['ring']);c,u,v=basis(poly);y=obj['base_m'];col=obj['cfg']['wall']
    cfg=obj['cfg'];trim=cfg['trim'];roof=cfg['roof']
    def at(x,t=0):return c+x*u+t*v
    def span(lo,hi,half,h,top,dx=0,plank=True):
        a=at((lo+hi)*.5,dx);width=half*2;L=hi-lo
        mesh.box(a,u,L,width,y-2.55,y+h,col)
        mesh.box(a,u,L+.048,width+.048,y-2.56,y+.35,'766d66')
        mesh.box(a,u,L+.068,width+.068,y+.35,y+.45,'b0a397')
        pediment(mesh,a,u,L,width,y+h,y+top,col)
        if plank:
            for x,t in ends(ring(a,u,L,width)):
                if cfg['grain']=='vertical':
                    # 6–7 px at ~58 px/m and 4–5 px at ~40 px/m in the two references.
                    axis=unit(t-x);outward=out(axis)
                    for a0 in np.arange(.11,math.dist(t,x)-.05,.117):
                        anchor=x+axis*a0+.015*outward
                        mesh.wall(anchor,anchor+.019*axis,y+.46,y+h,tint(col,.87))
                else:siding(mesh,x,t,y+.46,y+h,'ice',cfg['grain'],.193)
                d=unit(t-x);bay(mesh,x+.077*d,d,.155,y+.36,h-.35,'ice',.041)
        gable(mesh,a,u,L,width,y+h,y+top,roof,trim,2,.25)
    eave=cfg['eave'];ridge=cfg['nave_ridge']
    span(-7.71,6.93,5.415,eave,ridge)
    span(6.82,12.70,3.05,6.12,8.78)
    span(6.88,10.45,5.075,3.76,6.02)
    span(-11.34,-7.55,4.87,3.09,6.12)
    span(-11.18,-7.64,4.77,6.22,10.41)
    span(-11.83,-7.72,2.22,12.44,14.47)
    span(-12.91,-11.40,1.83,3.11,4.84)
    def lean(a,b,n,depth,base,top):
        mesh.quad(z(a,top),z(a+n*depth,base),z(b+n*depth,base),z(b,top),roof)
        mesh.beam(z(a+n*depth,base),z(b+n*depth,base),.093,trim)
        for q in (a,b):
            mesh.tri(z(q,base),z(q+n*depth,base),z(q,top),col)
            mesh.beam(z(q+n*depth,base),z(q,top),.077,trim)
    for sign in (-1,1):
        d=u*(-sign);n=v*sign
        # Four observed openings on the southern nave. The north pattern is a mirror inference.
        for x in (-4.94,-2.02,.90,3.82):
            glass(mesh,at(x,sign*5.415),d,1.12,y+1.39,2.46,'463c35',True,True,5)
        for x in (-7.62,-6.29,-3.42,-.48,2.45,5.37,6.84):
            mesh.box(at(x,sign*5.49),u,.135,.175,y+.30,y+eave-.09,'56463d')
        for x in (-7.53,6.76):
            pipe=at(x,sign*5.67)
            mesh.beam(z(pipe,y+.23),z(pipe,y+eave-.24),.068,'504a42',6)
        glass(mesh,at(11.62,sign*3.05),d,1.07,y+2.27,2.43,'534238',True,True,4)
        glass(mesh,at(8.53,sign*5.075),d,.83,y+1.27,1.68,'594a41',True,True,3)
        glass(mesh,at(-10.08,sign*4.87),d,.77,y+1.26,1.24,'48453e',False,True,2)
        lean(at(6.84,sign*3.08),at(10.57,sign*3.08),n,2.24,y+3.83,y+5.74)
        pine=at(-9.71,sign*2.22)
        bay(mesh,pine,d,1.,y+9.22,2.11,'403d37',.06)
        bay(mesh,pine,d,.84,y+9.32,1.92,'986543',.087)
        for t in [.21,.44,.66,.88,1.10,1.32,1.54,1.76]:
            bay(mesh,pine,d,.84,y+9.32+t,.025,'805438',.098)
        glass(mesh,at(-11.18,sign*3.46),-v,.91,y+4.48,1.21,'4a4943',True,True,4)
    glass(mesh,at(-11.83),-v,.91,y+4.87,1.52,'4f453d',True,True,4)
    bay(mesh,at(-11.83),-v,1.01,y+9.24,2.10,'52483e',.059)
    bay(mesh,at(-11.83),-v,.89,y+9.30,1.99,'ba875e',.085)
    bay(mesh,at(-11.83),-v,.032,y+9.3,1.99,'765849',.102)
    # Slate spire, ridge rail and weather vane. No borrowed asset.
    sp=at(-9.77);pole=cfg['roofline']
    mesh.beam(z(sp,y+13.34),z(sp,y+pole-1.68),1.02,'33383d',8,.074)
    mesh.beam(z(sp,y+pole-1.70),z(sp,y+pole),.046,'413a31',6,.026)
    mesh.beam(z(sp,y+pole-1.57),z(sp,y+pole-1.40),.195,'b48644',7,.15)
    mesh.quad(z(sp,y+pole-.72),z(sp+.68*u,y+pole-.62),z(sp+.68*u,y+pole-.37),z(sp,y+pole-.42),'806739')
    for t in np.arange(-7.35,6.9,.85):
        mesh.beam(z(at(t),y+ridge),z(at(t),y+ridge+.19),.022,'393d3b',4)
    mesh.beam(z(at(-7.51),y+ridge+.19),z(at(6.98),y+ridge+.19),.025,'393d3b',4)
    portal(mesh,obj,moving=True)
    for sgn in [-1,1]:
        post=at(-13.10,sgn*1.46)
        mesh.box(post,v,.17,.17,y+.36,y+3.34,'ice')
    door=np.asarray(obj['approach']['door'])
    gable(mesh,door-.48*u,u,1.12,3.22,y+3.02,y+4.40,'slate','ice',1,.15)

def wings(mesh,obj):
    """Use the fitted planes on exact ring partitions, including internal returns."""
    p=[np.array(c) for c in obj['ring']];y=obj['base_m'];cfg=obj['cfg']
    pattern=cfg['pattern'];coat=cfg['roof'];tops={}
    for part in obj['roof_parts']:
        indexes=part['nodes'];poly=s.Polygon([p[i] for i in indexes])
        def height(pt):return fitted_height(part,pt)+y
        n=np.array(part['normal']);u=out(n)
        center=np.array(part['offset'])+n*part['ridge_m'];level=center@n
        reach=math.sqrt(max(poly.area,1))*25.
        edge=s.LineString([center-u*reach,center+u*reach])
        cells=[poly]
        if part['slope']>0:
            cells=split(poly,edge).geoms
            clip=part.get('shoulder_m')
            if clip:
                for a in [-clip,clip]:
                    axis=s.LineString([center+n*a-u*reach,center+n*a+u*reach])
                    cells=[sub for current in cells for sub in split(current,axis).geoms]
            for piece in s.get_parts(poly.intersection(edge)):
                if piece.geom_type!='LineString' or piece.length<.1:continue
                a,b=np.array(piece.coords)[[0,-1]]
                mesh.beam(z(a,height(a)+.025),z(b,height(b)+.025),.081,tint(coat,1.21),5)
            # Two chimneys on the school wing, at stations along its recovered ridge.
            if pattern=='two-wings' and 11 in indexes:
                for f in [-.42,.18]:
                    x=center+u*math.dist(p[11],p[12])*f
                    high=height(x)+.76
                    mesh.box(x,u,.62,.74,high-2.1,high,'934f41')
                    mesh.box(x,u,.79,.86,high-.04,high+.1,'4f5355')
        for cell in cells:
            for tri in s.constrained_delaunay_triangles(cell).geoms:
                corners=np.asarray(s.orient_polygons(tri).exterior.coords[:3])
                mesh.tri(*(z(q,height(q)) for q in corners),coat)
        for i,j in ends(indexes):
            if j==(i+1)%len(p):
                if i in tops:raise ValueError('multiple wall owners')
                tops[i]=part
            else:
                # Close a seam with two vertical faces where the annex roof
                # butts into a taller range. Only the upper reveal is exposed.
                a=p[i];b=p[j];t=subdivide(a,b,part)
                for x,d in zip(t,t[1:]):
                    mesh.quad(z(x,y),z(d,y),z(d,height(d)),z(x,height(x)),cfg['wall'])
    if len(tops)!=len(p):raise ValueError('missing wall owner')
    shell(mesh,obj,'D',None,0,tops)
    if pattern=='two-wings':
        # Supported canopies. Not an assertion that either is the current public service door.
        for j in (0,13):
            a=p[j];b=p[j+1];u=unit(b-a);n=out(u);c=(a+b)*.5+n*.86
            mesh.box(c,u,4.4,1.85,y+3.17,y+3.40,'4d5053')
            for sign in (-1,1):
                mesh.box(c+u*sign*1.92+n*.70,u,.11,.11,y-.3,y+3.23,'7b7064')
    if cfg['kind']=='home' and s.Polygon(p).area>55:
        c,u,v=basis(s.Polygon(p));pt=c+u*1.4+.37*v
        for part in obj['roof_parts']:
            q=s.Polygon([p[i] for i in part['nodes']])
            if not q.buffer(-.55).contains(s.Point(pt)):continue
            high=y+fitted_height(part,pt)
            mesh.box(pt,u,.57,.68,high-1.24,high+.91,'8b5c4e')
            mesh.box(pt,u,.70,.77,high+.87,high+1.04,'464647')

def build(raw,variant,surface,ctx):
    obj=enrich(raw,variant,surface)
    mesh=Mesh();cfg=obj['cfg'];p=s.Polygon(obj['ring'])
    if cfg['pattern']=='timber-church':church(mesh,obj)
    elif variant=='D' and obj.get('roof_parts'):wings(mesh,obj)
    else:
        grid=ctx[7].get(obj['id'].split('/')[-1])
        if variant=='B' and cfg['kind']=='church':cfg.update(roofline=10.9,eave=6.20)
        hfun,n=roof_geometry(mesh,obj,p,variant,samples(grid,ctx[0],'24') if grid else None)
        shell(mesh,obj,variant,hfun,n)
        if variant!='E' and cfg['kind']=='church':
            c,u,v=basis(p);a=c-u*8.2;y=obj['base_m']
            mesh.box(a,u,4,4,y+4,y+12,'cloud')
            mesh.beam(z(a,y+12),z(a,y+19.85),2.87,'coal',4,.038)
        if variant!='E' and cfg['kind']=='home' and p.area>55:
            c,u,v=basis(p);pt=c+u*1.4+.37*v
            if p.buffer(-.55).contains(s.Point(pt)):
                y=hfun(pt)
                mesh.box(pt,u,.57,.68,y-1.47,y+1.,'8b5c4e')
                mesh.box(pt,u,.70,.77,y+.87,y+1.08,'464647')
    return mesh,obj
