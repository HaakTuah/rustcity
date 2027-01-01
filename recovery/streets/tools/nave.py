"""Repeat two local fits on the long wall of the nave and screen a more complex choir."""
from heights import *
ctx=context()
o,items,ps,b,mid,ids,sv,gr,props=ctx
k=CHURCH;p=loc(ps[k],o);field=gr[k.split('/')[-1]]
c,u,v=basis(p)
report={}
for year in ['24','19']:
    pts,h=samples(field,o,year)
    x=(pts-c)@u;y=(pts-c)@v
    for l,r,w,label in [(-7,6.5,5.415,'nave'),(7.3,12.3,3.05,'choir'),(-10.9,-8.4,2.22,'tower')]:
        ix=(x>l)&(x<r)&(abs(y)<w-.6)&(abs(y)>.55)
        ab=np.linalg.lstsq(np.c_[x[ix]*0+1,abs(y[ix])],h[ix],rcond=None)[0]
        res=h[ix]-ab[0]-ab[1]*abs(y[ix])
        report[year+'-'+label]=dict(n=int(ix.sum()),limits=[l,r,w],eave_m=round(float(ab[0]+ab[1]*w),4),
             ridge_m=round(float(ab[0]),4),pitch=round(math.degrees(math.atan(-ab[1])),2),
             residual_m_p05_p25_p50_p75_p95=simple(np.quantile(res,[.05,.25,.5,.75,.95])))
        print(year,label,ix.sum(),simple([ab[0]+ab[1]*w,ab[0],ab[1]]))
    report[year+'-highest']=float(h.max())
report['scope']='Relative DOM minus DTM. Two opposed slopes constrained to meet on the long axis. Only use the nave fit. The other two include annexes and a narrowing spire.'
write(ROOT/'evidence/nave.json',report)
