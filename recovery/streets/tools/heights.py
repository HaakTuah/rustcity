"""Independent height screen and vertical rays through serialized meshes (metres)."""
from audit import decode
from houses import *
from scipy.ndimage import label
def grid_data(item,o):
    # Integer units avoid flipping an equality at 2.0 m due to floating point.
    arrays=[]
    for year in ['19','24']:
        if not item.get(year):return None
        ar=np.frombuffer(base64.b64decode(item[year],validate=True),dtype='u1').reshape(-1,item['w'])
        arrays.append(ar.astype(np.int16))
    yy,xx=np.indices(ar.shape)
    return (item['origin'][0]-o[0]+.25+.5*xx,item['origin'][1]-o[1]-.25-.5*yy,*arrays)
def contiguous(a):
    lab,n=label(a)
    return int(np.bincount(lab.ravel())[1:].max()) if n else 0
def screen(ctx):
    o,items,ps,b,mid,ids,sv,gr,props=ctx
    fields=['id','sample','year_pair','p90_gap_m','paired','over_two','connected','inspection','strict','alt_eligible','alt_flag','inset_mismatch','clipped']
    rows=[]
    for k,p in ps.items():
        grid=gr.get(k.split('/')[-1])
        pair=int(bool(sv[k]['p90_19'] and sv[k]['p90_24']))
        dp=abs(float(sv[k]['p90_19'])-float(sv[k]['p90_24'])) if pair else None
        values=grid_data(grid,o) if grid else None
        if values is None:
            rows.append([k,int(k in ids),pair,dp,0,0,0,0,0,0,0,0,0]);continue
        x,y,a,t=values
        poly=loc(p,o)
        valid=(a>0)&(a<255)&(t>0)&(t<255)
        def scan(buffer,units):
            inside=s.contains_xy(poly.buffer(-buffer),x,y)
            keep=inside&valid
            change=np.where(keep,t-a,0)
            patch=max(contiguous(change>units),contiguous(change< -units))
            n=int(keep.sum());c=int(np.sum(abs(change)>units))
            return n,c,patch,int(inside.sum()),int((inside&((a==255)|(t==255))).sum())
        n,c,g,ae,clipped=scan(.65,20)
        alt,ac,ag,_,_=scan(1.,21)
        agree=pair and dp<=.5
        test=agree and n>=20
        isalt=agree and alt>=20
        rows.append([k,int(k in ids),pair,round(dp,3) if pair else None,n,c,g,int(test and 10*c>=n and g>=20),int(test and 5*c>=n and g>=40),int(isalt),int(isalt and 10*ac>=alt and ag>=20),int(ae!=int(sv[k]['n_inset'] or 0)),clipped])
    file=ROOT/'evidence/change-screen.tsv'
    with file.open('w') as f:
        w=csv.writer(f,delimiter='\t',lineterminator='\n');w.writerow(fields);w.writerows(rows)
    for j in [1,0]:
        p=[v for v in rows if v[1]==j]
        ok=[a for a in p if a[2] and a[4]>=20]
        print('selected',j,len(p),'paired',sum(a[2] for a in p),'>=20',len(ok),'agree',sum(a[3]<=.5 for a in ok),
            'flag, strict, alternate eligible/flag, inset difference, clipped cells',np.array([a[7:] for a in p]).sum(0))
def rays(tri,pts):
    # Highest visible surface, two-sided. No guessed value where rays miss.
    tri=tri.reshape(-1,3,3)
    a,b,c=tri.transpose(1,0,2)
    mat=np.stack((b[:,:2]-a[:,:2],c[:,:2]-a[:,:2]),axis=2)
    ok=abs(np.linalg.det(mat))>1.e-8
    triangles=tri[ok]
    result=np.full(len(pts),-np.inf)
    if not len(triangles) or not len(pts):return result
    a,b,c=triangles.transpose(1,0,2)
    tree=s.STRtree(s.polygons(triangles[:,:,:2]))
    u,v=tree.query(s.points(pts))
    w=np.einsum('ijk,ik->ij',np.linalg.inv(mat[ok])[v],pts[u]-a[v,:2])
    selected=(w.min(1)>-1.e-6)&(w.sum(1)<1.000001)
    z=a[v,2]+w[:,0]*(b[v,2]-a[v,2])+w[:,1]*(c[v,2]-a[v,2])
    np.maximum.at(result,u[selected],z[selected]);return result
def metrics(observed,h):
    mask=np.isfinite(h)
    if not mask.any():return [len(h),0,None,None,None]
    err=h[mask]-observed[mask]
    return [len(h),int(mask.sum()),*simple([np.mean(abs(err)),np.quantile(abs(err),.9),np.mean(err)],4)]
def roofs(ctx):
    o,items,ps,b,mid,ids,sv,gr,props=ctx
    parts=decode();raw=Glb(PACK/'RustCity.glb')
    records=json.load((ROOT/'variants/hybrid.json').open())
    result=[];groups=defaultdict(list)
    for k in ids:
        obj=records[k];p=loc(ps[k],o);field=gr[k.split('/')[-1]]
        v=np.array(b[k]['position_m'])[[0,2,1]]*[1,-1,0]
        meshes={t:parts[t+k][0]+v for t in 'BDE'}
        orig,_=raw.arrays(k);meshes['A']=orig.astype(float)[:,[0,2,1]]*[1,-1,1]+v
        for year in ['24','19']:
            available=samples(field,o,year)
            if available is None: continue
            pts,h=available
            mask=s.contains_xy(p.buffer(-.65),*pts.T)
            xy0=pts[mask];obs=h[mask]
            for t,tri in meshes.items():
                predicted=rays(tri,xy0)
                score=metrics(obs,predicted)
                result.append([k,year,t,*score])
                groups[year,t].append((obs,predicted))
        # Strict 2024 spatial hold-out for E only. Hide whole 2x2 metre blocks by a fixed hash.
        pts,h=samples(field,o,'24')
        reserved=(np.floor(pts[:,0]/2)+np.floor(pts[:,1]/2)*3)%5==0
        test=reserved&s.contains_xy(p.buffer(-.65),*pts.T)
        mesh=Mesh()
        try:
            roof_geometry(mesh,obj,p,'E',(pts[~reserved],h[~reserved]))
            est=rays(mesh.arrays()[0]-[0,0,obj['base_m']],pts[test])
        except ValueError:est=np.full(test.sum(),-np.inf)
        result.append([k,'24','E-held',*metrics(h[test],est)])
        groups['24','E-held'].append((h[test],est))
    file=ROOT/'evidence/height-rays.tsv'
    with file.open('w') as f:
        w=csv.writer(f,delimiter='\t',lineterminator='\n')
        w.writerow(['site','year','variant','n','hits','mae_m','p90_abs_error_m','bias_m']);w.writerows(result)
        for (yr,m),data in sorted(groups.items()):
            x,h=map(np.concatenate,zip(*data))
            row=['total',yr,m,*metrics(x,h)]
            w.writerow(row);print(*row)
if __name__=='__main__':
    ctx=context()
    screen(ctx);roofs(ctx)
