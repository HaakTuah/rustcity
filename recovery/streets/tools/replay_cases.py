"""Check the delivered headless executable against 30 journals and the person-level results.
Use python3 -IB tools/replay_cases.py linux/headless evidence in the private delivery.
Works offline and does not touch any of the player's own storage.
"""
import csv, hashlib, json, subprocess, sys
from pathlib import Path
if not __debug__:
    raise RuntimeError("Use Python without -O")
game=Path(sys.argv[1]).resolve()
evidence=Path(sys.argv[2]).resolve()
cases=evidence/'paired-3'
binfile=game/'replay_session'
def digest(f):
    return hashlib.sha256(f.read_bytes()).hexdigest()
def rows(file):
    with file.open(encoding='utf-8') as f:
        return list(csv.DictReader(f,delimiter='\t'))
def key(r):
    return tuple(r[i] for i in ('town','seed','action','day'))
def fields(s):
    return dict(piece.split('=',1) for piece in s.split() if '=' in piece)
def pair(r,k):
    a,b=map(int,r[k].split('/'))
    return a-b
assert digest(binfile)=='62e24fb675c9299586697a17e18537f1dc654e678ad4f6de61506892290de9f4'
for name,root in [('consistent.sha256',cases),('inputs.sha256',game)]:
    for line in (cases/name).read_text().splitlines():
        sha,relative=line.split('  ')
        assert digest(root/Path(relative).name)==sha
days={key(r):r for r in rows(cases/'days.tsv')}
people=rows(cases/'people.tsv')
assert len(days)==126 and len(people)==296
summary=hashlib.sha256()
calls=verified=person_days=0
def replay(town,file,day):
    global calls
    command=[binfile,game/(town+'.plan'),game/(town+'.streets'),str(day)]
    response=subprocess.run(command,input=file.read_bytes(),stdout=subprocess.PIPE,check=True).stdout
    calls+=1
    summary.update(len(response).to_bytes(4,'little'));summary.update(response)
    lines=response.decode('utf-8').splitlines()
    meta=fields(lines[0])
    assert fields(lines[1])['day']==str(day) and meta['direct_reload']=='equal'
    assert lines[-1].startswith('total through_tick=')
    individuals=[fields(x) for x in lines if x.startswith('resident=')]
    by_id={int(x['resident']):x for x in individuals}
    assert len(individuals)==len(by_id)
    return meta,fields(lines[2]),fields(lines[3]),by_id,lines
for town in ('RustCity','LongyearCity'):
    journal=evidence/'journals'/(town+'-reconsider-28.play')
    meta,a,b,persons,lines=replay(town,journal,1)
    assert meta['active']=='23' and meta['tick']=='28' and a==b
    assert meta['orders']=='3' and set(persons)=={46,47}
    assert any(x.startswith('morning=06:47') and 'away=true' in x and 'Talk, requested: false' in x for x in lines)
    assert any(x.startswith('morning=06:54') and 'away=true' in x and 'Talked' in x for x in lines)
    print(town,'home 23 returned at 07:00 after 3 selections',flush=True)
    for seed in ('20261227','448289','786133'):
        files=sorted(cases.glob(town+'-'+seed+'-*.play'))
        assert len(files)==5
        for f in files:
            action=f.stem.split('-')[2]
            for day in range(1,2 if action=='opening' else 8):
                meta,a,b,persons,lines=replay(town,f,day)
                assert meta['active']=='129' and meta['seed']==seed
                assert meta['tick']==('27' if action=='opening' else '672')
                assert all(i in persons for i in (258,259))
                if action in ('control','opening'):
                    assert a==b and set(persons)=={258,259}
                    continue
                item=(town,seed,action,str(day))
                d=days[item]
                assert a['wages']==b['wages'] and a['paid']==b['paid']
                assert int(a['balance'])-int(b['balance'])==int(d['all_cash_delta'])
                for k,name in [('balance','cash_delta'),('home_food','food_delta'),('home_bike','bikes_delta')]:
                    assert persons[258][k]==persons[259][k]
                    assert pair(persons[258],k)==int(d[name])
                assert sum(pair(persons[i],'wage') for i in (258,259))==int(d['wages_delta'])
                for sign,label in [(1,'wage_gained'),(-1,'wage_lost')]:
                    ids=sorted(i for i,r in persons.items() if sign*pair(r,'wage')>0)
                    assert ids==json.loads(d[label]),(item,label)
                changed=[r for r in people if key(r)==item]
                assert len(changed)==int(d['trips_changed'])
                for r in changed:
                    i=int(r['resident'])
                    actual=persons[i]
                    for k,v in [('home','household'),('job','job'),('leave_choice','departed'),('arrive_choice','arrived'),
                                ('start_choice','rotation'),('rank_choice','rank'),('openings_choice','places'),
                                ('hired_choice','admitted'),('paid_choice','paid')]:
                        assert r[k]==actual[v],(item,i,k)
                    assert actual['wage']==r['wage_choice']+'/'+r['wage_base']
                    assert actual['meetings']==r['talks_choice']+'/'+r['talks_base']
                    person_days+=1
                verified+=1
        print(town,seed,'opening, control and three actions matched',flush=True)
assert (calls,verified,person_days)==(176,126,296)
print('Matched',calls,'processes,',verified,'daily cases,',person_days,'changed person-days.')
print('Framed reports',summary.hexdigest())
assert summary.hexdigest()=='3f679f6d5c39369b6d3c085c292300caea6204bf112d32e3bf56c3cefd74181b'
