"""Change one edit, damage one cache entry and reject invalid edits in disposable directories."""
import hashlib,json,shutil,tempfile,time,copy
from pathlib import Path
from catalogue import context,catalogue,validate,Surface,ROOT,CHURCH,xy,write
import compile as model

def check():
    initial=hashlib.sha256((ROOT/'pack/layers.bin').read_bytes()).hexdigest()
    ctx=context()
    surface=Surface(xy(ctx[4])-ctx[0])
    with tempfile.TemporaryDirectory() as td:
        work=Path(td)
        model.ROOT=work
        (work/'tools').symlink_to(ROOT/'tools')
        changes=work/'corrections'
        shutil.copytree(ROOT/'corrections',changes)
        shutil.copytree(ROOT/'variants',work/'variants')
        summary={}
        def go(name):
            t=time.monotonic()
            records,changed=catalogue(ctx,dest=work/'variants/sites',patches=changes)
            _obj,series=model.export(records,ctx,surface)
            key=hashlib.sha256((work/'pack/layers.bin').read_bytes()).hexdigest()
            miss=[['BDE'[m],k] for m,k,hit,*_ in series if not hit]
            summary[name]=dict(hash=key,seconds=round(time.monotonic()-t,4),recompiled=miss,rewritten=changed)
            return records,key,miss
        records,key,miss=go('warm')
        assert key==initial and not miss and not summary['warm']['rewritten']
        example='osm/way/956063675';file=changes/(example.replace('/','-')+'.json')
        old=file.read_bytes();data=json.loads(old);data['features']['wall']='berry'
        write(file,data)
        _,changed,miss=go('one_paint')
        assert miss==[['D',example]] and changed!=initial and summary['one_paint']['rewritten']==[example]
        file.write_bytes(old)
        _,key,miss=go('reverted')
        assert key==initial and miss==[['D',example]]
        path=work/'variants/tiles/E/osm-way-174344133.mesh'
        content=bytearray(path.read_bytes())
        content[-157]^=1
        path.write_bytes(content)
        _,key,miss=go('corrupt')
        assert key==initial and miss==[['E',CHURCH]]
        def reject(site,mutation):
            obj=records[site]
            patch=copy.deepcopy(obj['override']);mutation(patch)
            try:validate(patch,obj)
            except ValueError as e:return str(e)
            raise AssertionError('accepted contradictory change')
        summary['rejections']=[
            reject(CHURCH,lambda a:a.update(source='0'*64)),
            reject(CHURCH,lambda a:a['door']['near'].__setitem__(0,580.)),
            reject(CHURCH,lambda a:a['features'].update(roofline=30.)),
            reject(CHURCH,lambda a:a['features'].update(eave=23.)),
            reject(CHURCH,lambda a:a['features'].update(windows={'8':23})),
            reject(CHURCH,lambda a:a['yard'].update(bench_apron=[.75,.55])),
            reject(CHURCH,lambda a:a['features'].update(nave_ridge=5)),
            reject('osm/way/174343241',lambda a:a['parts'].pop()),
            reject('osm/way/375842874',lambda a:a['parts'].append(a['parts'][0])),
            reject(CHURCH,lambda a:a['features'].update(wall='other')),
            reject(CHURCH,lambda a:a.update(schema=2))]
        write(ROOT/'evidence/incremental.json',summary)
        print('change, restore, corruption, bad edits:',summary['one_paint']['recompiled'],summary['reverted']['hash']==initial,summary['corrupt']['recompiled'],len(summary['rejections']))
if __name__=='__main__':check()
