"""Exercise all non-showcase buildings, including unsupported cases. No scene writes."""
from houses import *
from rooffit import solve
import resource
def north(k,p,b,o):
    q=loc(p,o);c,u,v=basis(q)
    if k=='osm/way/369374414':raise ValueError('portal-vault-exception')
    if math.dist(c,[b['position_m'][0],-b['position_m'][2]])>.2:raise ValueError('registration-over-20cm')
    return dict(id=k,centroid=simple(c),ring=simple(np.array(q.exterior.coords[:-1]),5),long_axis=simple(u,7),
       type=b['osm_building'],base_m=b['position_m'][1],model_height_m=b['model_height_m'],height_source=b['height_source'],
       fit=None,approach=None,defaults=hypothesis(q,k,b))
def run():
    records=[];summaries={}
    for city in [CITY,VALLEY]:
        if city==CITY:
            ctx=context()
        else:
            ctx=(*load(city),None,[],{},{},{})
        o,items,ps,b,mid,ids,sv,gr,props=ctx
        modes='BDE' if city==CITY else 'BD'
        totals={k:Counter() for k in modes}
        starts=time.monotonic();exclusion=Counter()
        for k in sorted(ps):
            if k in ids:continue
            p=ps[k];t0=time.monotonic()
            try:
                if len(p.interiors):raise ValueError('courtyard-manual')
                if p.area<1:raise ValueError('sub-square-metre')
                r=meta(k,ctx) if city==CITY else north(k,p,b[k],o)
                assert not r.get('approach') and not r.get('override')
                grid=gr.get(k.split('/')[-1])
                meas=samples(grid,o,'24') if grid else None
                r['roof_parts']=solve(r,meas)
                if not r['roof_parts']:exclusion['no_plane']+=1
                elif max(a['p90_m'] for a in r['roof_parts'])>.95:exclusion['weak_plane']+=1
                if not p.covers(p.centroid):exclusion['centre_outside']+=1
            except ValueError as e:
                exclusion[str(e)]+=1
                for a in modes: records.append([city,k,a,'manual '+str(e),0,0,0,0,''])
                continue
            prep=time.monotonic()-t0
            for a in modes:
                t=time.monotonic();data=b'';status='geometry'
                try:
                    if a=='E' and meas is None:raise ValueError('no raster')
                    mesh,site=build(r,a,None,ctx)
                    data=mesh.encode(b[k]['position_m'])
                    if not data or len(data)%48:raise ValueError('empty geometry')
                    if a=='D':status='fit' if r['roof_parts'] else 'typology'
                except (ValueError,IndexError,FloatingPointError) as e:
                    status='manual '+str(e)[:80];data=b''
                stat=totals[a]
                stat['processed']+=1;stat['triangles']+=len(data)//48;stat['success']+=int(bool(data))
                stat['bytes']+=len(data);stat['ms']+=round(1000*(time.monotonic()-t),3)
                records.append([city,k,a,status,len(data)//48,len(data),round(prep*1e3,4),round((time.monotonic()-t)*1e3,4),hashlib.sha256(data).hexdigest() if data else ''])
        summaries[city]=dict(denominator=len(ps)-len(ids),time_s=round(time.monotonic()-starts,4),stats=totals,review=exclusion,peak_kib=resource.getrusage(resource.RUSAGE_SELF).ru_maxrss)
        print(canonical(summaries[city]),flush=True)
    write(ROOT/'evidence/scaling.json',summaries)
    with (ROOT/'evidence/scaling.tsv').open('w') as f:
        w=csv.writer(f,delimiter='\t',lineterminator='\n')
        w.writerow(['city','site','variant','result','triangles','bytes','shared_prep_ms','mesh_ms','sha256']);w.writerows(records)
if __name__=='__main__': run()
