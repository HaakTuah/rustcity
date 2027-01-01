"""Summarise one exact evidence set. Times are observations, never expected hashes."""
import csv, math, json, hashlib, re, statistics as S, sys
from pathlib import Path
from collections import defaultdict, Counter
def read(p):return json.loads(p.read_text())
def tsv(p):return list(csv.DictReader(p.read_text().splitlines(),delimiter='\t'))
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def series(xs,divisor=1):
    x=sorted(i/divisor for i in xs)
    return dict(n=len(x),median=round(S.median(x),4),lo=round(x[0],4),
                p95=round(x[math.ceil(.95*len(x))-1],4),hi=round(x[-1],4))
def timings(src):
    t=tsv(src/'timing.tsv');assert len(t)==24192
    groups=defaultdict(list)
    for r in t:groups[r['town'],r['mode']].append(r)
    out={}
    for (city,mode),rows in sorted(groups.items()):
        assert len(rows)==6*672
        assert len(set((int(r['trial']),int(r['end_tick'])) for r in rows))==4032
        start=[r for r in rows if r['end_tick']=='1']
        assert sorted(int(r['trial']) for r in start)==list(range(6))
        morning=[];rest=[]
        for r in rows:
            arr=morning if 23<=int(r['end_tick'])%96<=36 else rest
            arr.append(int(r['tick_ns']))
        assert len(morning)==588
        out.setdefault(city,{})[mode]=dict(
            init_ms=series((int(r['init_ns']) for r in start),1e6),
            week_ms=series((int(r['all_ns']) for r in start),1e6),
            all_us=series(morning+rest,1e3),
            morning_us=series(morning,1e3),other_us=series(rest,1e3),
            percent_morning=round(100*sum(morning)/sum(morning+rest),2),
            hits=sorted(set(r['hits'] for r in start)),entries=sorted(set(r['entries'] for r in start)))
    return out
def branches(src):
    for line in (src/'consistent.sha256').read_text().splitlines():
        check,name=line.split('  ');assert sha(src/name)==check,(check,name)
    days=tsv(src/'days.tsv');people=tsv(src/'people.tsv');first=tsv(src/'first.tsv')
    assert len(days)==126 and len(people)==296 and len(first)==109
    out=[];cases=defaultdict(list);key=lambda r:(r['town'],r['seed'],r['action'])
    for d in days:
        rows=[p for p in people if key(p)==key(d) and p['day']==d['day']]
        assert len(rows)==int(d['trips_changed'])
        by_job=Counter()
        for r in rows:
            for side in ('base','choice'):
                rank,slots=map(int,(r['rank_'+side],r['openings_'+side]))
                if r['arrive_'+side]!='-':
                    assert rank>0 and (rank<=slots)==(r['hired_'+side]=='true')
            by_job[r['job']]+=int(r['wage_choice'])-int(r['wage_base'])
        assert not any(by_job.values()),(d,by_job)
        cases[key(d)].append(d)
    for case,g in sorted(cases.items()):
        assert [int(r['day']) for r in g]==list(range(1,8))
        p=[r for r in people if key(r)==case]
        losers=[int(r['resident']) for r in p if int(r['wage_choice'])<int(r['wage_base'])]
        winners=[int(r['resident']) for r in p if int(r['wage_choice'])>int(r['wage_base'])]
        assert len(winners)==len(losers)
        outside={int(r['resident']) for r in p if r['home']!='129'}
        out.append(dict(town=case[0],seed=case[1],action=case[2],changed_days=len(p),
            non_target_residents=len(outside),changed_shifts=len(losers),lost=losers,won=winners,
            week_home_ore=int(g[-1]['cash_delta']),week_all_ore=int(g[-1]['all_cash_delta']),
            homes=int(g[-1]['homes_cash_changed']),first_differences=len([r for r in first if key(r)==case])))
    return out
def graphics(native,web,draw):
    n=read(native/'times.json');w=read(web/'performance.json')
    nmeta=read(native/'observed.json');wmeta=read(web/'visit.json')
    assert not wmeta['issues'] and not wmeta['network']
    raw=(draw/'draw.csv').read_text().splitlines()
    boundaries=re.findall(r'^Draw rows ([ABDE]) (\d+) (\d+)',(draw/'observe.log').read_text(),re.M)
    stats={}
    for model,a,b in boundaries:
        calls=[list(map(int,s.split(',')[5:])) for s in raw[int(a):int(b)]]
        assert calls and all(len(row)==6 for row in calls)
        frames=w[model]['rows']
        hit=[sum(r[2:6]) for r in frames if sum(r[2:6])]
        stats[model]=dict(native_ms=series(n[model]),native_draws=series(sum(x) for x in calls),
            native_histogram=sorted(set(tuple(x) for x in calls)),web_ms=series(r[1] for r in frames),
            web_draws=series(hit),web_instances=series(r[6] for r in frames if r[6]))
    assert set(stats)==set("ABDE")
    return dict(models=stats,native=nmeta,web={k:wmeta[k] for k in ['timing_sec','interval_ms','peak_chromium_rss_sum_kb']})
if __name__=='__main__':
    src,native,web,draw=map(Path,sys.argv[1:])
    print(json.dumps(dict(speed=timings(src),outcomes=branches(src),graphics=graphics(native,web,draw)),
                     sort_keys=True,ensure_ascii=False,indent=2))
