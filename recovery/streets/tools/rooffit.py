"""Fit a small family of measured roof planes. No building IDs or GPU types here."""
import math
import shapely as sh
import numpy as np

def divide(ring, changes):
    p=np.array(ring,dtype=float)
    whole=sh.Polygon(p)
    parts=changes.get('parts',[{'nodes':list(range(len(p))),'form':'auto'}])
    blocks=[]
    if not (1<=len(parts)<=8):raise ValueError('part count')
    for d in parts:
        if set(d)-{'nodes','form','axis'} or d['form'] not in ('auto','pitch','plane'):raise ValueError('unknown part parameter')
        ids=d['nodes']
        if len(set(ids))!=len(ids) or any(type(i)!=int or not 0<=i<len(p) for i in ids):raise ValueError('part corner')
        if 'axis' in d and (type(d['axis'])!=int or d['axis'] not in ids):raise ValueError('part axis')
        q=sh.Polygon(p[ids])
        if not q.is_valid or not q.exterior.is_ccw or q.area<1:raise ValueError('invalid part polygon')
        blocks.append(q)
    if abs(sum(q.area for q in blocks)-whole.area)>.0001 or whole.symmetric_difference(sh.union_all(blocks)).area>.0001:
        raise ValueError('subdivision gaps or overlapping wings')
    return parts,blocks

def robust(a,h):
    # Resistant to a chimney or mixed boundary pixels. Keep metres of residual for inspection.
    model=np.linalg.lstsq(a,h,rcond=None)[0]
    for j in range(3):
        e=np.abs(a@model-h)
        scale=max(.11,1.5*np.median(e))
        w=1/np.sqrt(1+(e/scale)**2)
        model=np.linalg.lstsq(a*w[:,None],h*w,rcond=None)[0]
    return model

def fit_part(q,part,outline,pts,heights):
    keep=(heights>1.45)&(heights<32)&sh.contains_xy(q.buffer(-.4),*pts.T)
    m=int(keep.sum())
    if m<14:return None
    # Thin regularly in raster traversal order on very large, dense facilities.
    c=np.array(q.centroid.coords[0]);step=max(1,m//1750)
    rel=(pts[keep]-c)[::step];h=heights[keep][::step]
    corners=np.array(q.exterior.coords)[:-1]-c
    if 'axis' in part:
        j=part['axis']
        u=outline[(j+1)%len(outline)]-outline[j]
    else:
        sides=np.diff(np.array(q.minimum_rotated_rectangle.exterior.coords),axis=0)
        u=sides[np.argmax(np.linalg.norm(sides,axis=1))]
    u/=np.linalg.norm(u)
    axes=[np.array([-u[1],u[0]])]
    if not 'axis' in part:axes.append(u)
    choices=[]
    def evaluate(v,ridge,fold,shoulder=None):
        # Local model h(x,y) = z0 + ax + by - t |v.p - ridge|.
        basis=np.column_stack((np.ones(len(h)),rel))
        def span(x):
            ran=np.abs(x@v-ridge)
            return ran if shoulder is None else np.minimum(ran,shoulder)
        if fold:basis=np.column_stack((basis,-span(rel)))
        coef=robust(basis,h)
        z,dx,dy=coef[:3];tilt=coef[3] if fold else 0.
        drift=math.hypot(dx,dy)
        if tilt<0 or tilt>1.45 or (not fold and drift>.45) or (fold and drift>.65):return
        if fold and tilt<=abs(dx*v[0]+dy*v[1])+.075:return
        zcorner=z+corners@coef[1:3]-tilt*span(corners)
        if np.min(zcorner)<1.94 or max(zcorner)>36. or z>38:return
        abs_err=abs(basis@coef-h)
        penalty=(.07+abs(float(ridge)-(max(corners@v)+min(corners@v))/2)*.035) if fold else 0.
        error=float(np.mean(np.minimum(abs_err,2.0)))
        score=error+penalty+.09*drift+(.027 if shoulder is not None else 0.)
        choices.append((score,dict(nodes=part['nodes'],offset=c.round(5).tolist(),normal=v.round(7).tolist(),
              ridge_m=round(float(ridge),6),height_m=round(float(z),5),gradient=coef[1:3].round(7).tolist(),
              slope=round(float(tilt),6),form='pitch' if fold else 'plane',n=m,
              shoulder_m=round(float(shoulder),6) if shoulder is not None else None,
              trimmed_mae_m=round(error,4),p90_m=round(float(np.percentile(abs_err,90)),4))))
    if part['form']!='pitch':evaluate(axes[0],0.,False)
    if part['form']!='plane':
        for v in axes:
            a=min(corners@v);b=max(corners@v)
            for f in [.50,.46,.54,.41,.59,.35,.65]:
                ridge=a+(b-a)*f
                if np.count_nonzero(rel@v<ridge)<5 or np.count_nonzero(rel@v>ridge)<5:continue
                evaluate(v,ridge,True)
                if len(corners)>6 and f in [.50,.46,.54]:evaluate(v,ridge,True,(b-a)*.345)
    if not choices and part['form']!='pitch' and 2.1<=np.median(h)<=33:
        # A short extension can have mixed edge pixels. Prefer a documented
        # flat median to an extrapolation through ground level.
        med=float(np.median(h)); difference=abs(h-med)
        return dict(nodes=part['nodes'],offset=c.round(5).tolist(),normal=axes[0].round(7).tolist(),ridge_m=0.,
              height_m=round(med,4),gradient=[0.,0.],slope=0.,form='median',n=m,
              trimmed_mae_m=round(float(np.mean(np.minimum(difference,2.))),4),p90_m=round(float(np.percentile(difference,90)),4))
    if not choices:return None
    return min(choices,key=lambda x:x[0])[1]
def solve(site,measurements):
    edits=site.get('override',{})
    if edits.get('features',{}).get('pattern')=='timber-church':return None
    if measurements is None:return None
    parts,polys=divide(site['ring'],edits)
    out=[]
    for r,q in zip(parts,polys):
        part=fit_part(q,r,np.asarray(site['ring']),*measurements)
        if part is None:
            if 'parts' in edits:raise ValueError('wing with insufficient survey support '+site['id'])
            return None
        out.append(part)
    return out
def height(part,pos):
    rel=np.array(pos)-part['offset']
    arm=abs(rel@part['normal']-part['ridge_m'])
    if part.get('shoulder_m'):arm=min(arm,part['shoulder_m'])
    return part['height_m']+rel@part['gradient']-part['slope']*arm
def subdivide(a,b,part):
    n=np.array(part['normal']);m=np.array(part['offset'])@n+part['ridge_m']
    clip=part.get('shoulder_m')
    steps=[0.,1.]
    for off in ([m-clip,m,m+clip] if clip else [m]):
        if (a@n-off)*(b@n-off)<-1.e-8:steps.append((off-a@n)/((b-a)@n))
    return [a+t*(b-a) for t in sorted(steps)]
