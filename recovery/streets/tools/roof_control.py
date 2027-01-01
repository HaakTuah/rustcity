"""Outside the 18. Generate and compare in memory only. See report/Roof-control.md."""
from heights import context,meta,samples,loc,rays,Glb,ROOT,PACK,build,s
from rooffit import solve
import numpy as np
import hashlib,csv,statistics,json
def scores(x,h):
    a=np.abs(x-h)
    if len(x)<20 or not np.isfinite(a).all():return None
    return (float(a.mean()),float(np.percentile(a,90)))
def result():
    ctx=context()
    o,items,ps,b,mid,ids,sv,gr,props=ctx
    table=ROOT/'evidence/scaling.tsv'
    with table.open() as f:
        digests={r['site']:r['sha256'] for r in csv.DictReader(f,delimiter='\t') if r['city']=='RustCity' and r['variant']=='D'}
    assert set(digests)==set(ps)-set(ids) and len(digests)==753
    raw=Glb(PACK/'RustCity.glb')
    report=[]
    for k in sorted(digests):
        row=dict(site=k,method='A',weak=True)
        survey=gr.get(k.split('/')[-1]);record=meta(k,ctx)
        record['roof_parts']=solve(record,samples(survey,o,'24'))
        fit=record['roof_parts']
        row['weak']=not fit or max(x['p90_m'] for x in fit)>.95
        m,_=build(record,'D',None,ctx)
        data=m.encode(b[k]['position_m'])
        assert hashlib.sha256(data).hexdigest()==digests[k],k
        pm=np.frombuffer(data,'<f4',count=len(data)//16*3).reshape(-1,3)
        anchor=np.array(b[k]['position_m'])[[0,2,1]]*[1,-1,0]
        tris={t:mesh.astype(float)[:,[0,2,1]]*[1,-1,1]+anchor for t,mesh in [('A',raw.arrays(k)[0]),('D',pm)]}
        clip=loc(ps[k],o).buffer(-.65)
        for yr in ['24','19']:
            ar=samples(survey,o,yr)
            if ar is None:continue
            pts,h=ar
            keep=s.contains_xy(clip,*pts.T)
            row['n'+yr]=int(keep.sum())
            if keep.sum()<20:continue
            values=[]
            for variant,mesh in tris.items():
                estimated=rays(mesh,pts[keep])
                missed=int(np.count_nonzero(~np.isfinite(estimated)))
                if missed: print('partial',k,yr,variant,missed, 'of',len(estimated),flush=True)
                values.append(scores(estimated,h[keep]))
            if None in values:continue
            (a,b90),(d,d90)=values
            row.update({'A'+yr:a,'D'+yr:d,'A90_'+yr:b90,'D90_'+yr:d90})
            if yr=='24' and not row['weak'] and d<=a-.10 and d90<=b90+.05:row['method']='D'
        report.append(row)
    by_year={}
    for yr in ['24','19']:
        rr=[r for r in report if 'A'+yr in r];review=[r for r in rr if r['method']=='D']
        def assess(rows):
            if not rows:return dict(count=0)
            n=sum(r['n'+yr] for r in rows)
            aa=[r['A'+yr] for r in rows]
            dd=[r['D'+yr] for r in rows]
            sel=[r[r['method']+yr] for r in rows]
            return dict(count=len(rows),rays=n,better_D=sum(d<a for a,d in zip(aa,dd)),
                worse_by_over_10cm=sum(d>a+.10 for a,d in zip(aa,dd)),
                building_ADS=[round(statistics.mean(x),5) for x in [aa,dd,sel]],
                ray_ADS=[round(sum(y*r['n'+yr] for y,r in zip(x,rows))/n,5) for x in [aa,dd,sel]])
        by_year[yr]=dict(all=assess(rr),shortlist=assess(review),
            no_survey=sum('n'+yr not in r for r in report),
            fewer_than_20=sum(r.get('n'+yr,20)<20 for r in report),
            partial=sum(r.get('n'+yr,0)>=20 and 'A'+yr not in r for r in report))
    dest=ROOT/'evidence'
    with (dest/'roof-control.tsv').open('w') as f:
        w=csv.DictWriter(f,fieldnames=sorted(set.union(*(set(r) for r in report))),delimiter='\t',lineterminator='\n')
        w.writeheader();w.writerows(report)
    summary=json.dumps(by_year,sort_keys=True)
    print(summary);(dest/'roof-control.json').write_text(summary+'\n')
if __name__=='__main__':result()
