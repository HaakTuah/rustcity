"""Private display-only derivative. Preserve model origins, typed sites, routing and ground.
Only the road surface can change. A survey always checks the original input digest first.
"""
from pathlib import Path
from hashlib import sha256
import numpy as np
import shapely as sh

from decks import DIGEST, read, split, surface, height, sample, spans, survey

def side_contacts(p, ids, point, direction):
    # The original road strip ends in an edge centred on the survey point.
    # Check both ends. Never infer a connection across a river or an absent way.
    nearby=p[ids]
    out=[[],[]]
    for left, right, opposite in [(0,1,2),(1,2,0),(2,0,1)]:
        a,b=nearby[:,left],nearby[:,right]
        edge=b[:,[0,2]]-a[:,[0,2]]
        mid=(b[:,[0,2]]+a[:,[0,2]])/2-point
        side=(nearby[:,opposite][:,[0,2]]-point)@direction
        width=np.linalg.norm(edge,axis=1)
        ok=(np.linalg.norm(mid,axis=1)<.025)&(abs(edge@direction)<width*.45)&(width>.7)&(width<9)&(abs(side)>.08)
        for i in np.flatnonzero(ok):
            j=ids[i]
            start,end=(left,right) if direction[0]*edge[i,1]-direction[1]*edge[i,0]>0 else (right,left)
            out[int(side[i]>0)].append((j,start,end))
    return out

def bridge_joins(city,orig,keep,paint):
    road=orig.copy()
    ordinary=np.flatnonzero(keep & ~paint)
    index=surface(orig[ordinary])
    for i,span in enumerate(spans(city)):
        for line in [span,span[::-1]]:
            point=line[0]
            direction=line[1]-point
            direction/=np.linalg.norm(direction)
            ids=ordinary[index.query(sh.box(*(point-5),*(point+5)))]
            approaches,decks=side_contacts(orig,ids,point,direction)
            if len(decks)!=1 or len(approaches)!=1:continue
            a,l,r=approaches[0]; b,L,R=decks[0]
            start=orig[a,[l,r]]
            target=orig[b,[L,R]]
            # A width change is real. The matching cross-sections can only be
            # joined when their end points are within half a metre in plan.
            horizontal=np.linalg.norm((start-target)[:,[0,2]],axis=1)
            height_delta=target[:,1]-start[:,1]
            if horizontal.max()>.5 or np.max(abs(height_delta))>2.1 or height_delta.mean()<=.035:continue
            # Keep the measured centreline fixed. Fade the transverse seam
            # correction into the preceding ribbon. Don't lift intersecting objects.
            xz=orig[:,:,[0,2]]-point
            before=-(xz@direction)
            lateral=xz@(direction[[1,0]]*[-1,1])
            half=np.linalg.norm(target[1,[0,2]]-target[0,[0,2]])/2
            along=np.minimum(1,np.maximum(0,before/(7+6*max(height_delta))))
            fade=(1-along)**2
            dx=(np.clip(lateral/half,-1,1)+1)/2
            lift=np.maximum(0, target[0,1]*(1-dx)+target[1,1]*dx-orig[:,:,1])
            approach=(keep[:,None]&(before>0.52)&(np.abs(np.abs(lateral)-half)<.9))
            road[:,:,1]=np.maximum(road[:,:,1],np.where(approach,orig[:,:,1]+lift*fade,orig[:,:,1]))
            for j in range(2):
                matches=(orig==start[j]).all(2)&keep[:,None]
                road[matches]=target[j]
            # Paint follows the entry lip and stays slightly above the asphalt.
            mark=paint[:,None]&(abs(before)<.55)&(np.abs(np.abs(lateral)-half)<.7)
            if mark.any():
                edge=target[1]-target[0]
                road[mark]=target[0]+edge*dx[mark,None]+np.array([0,.025,0])
            print('joined',city,'crossing',i,'gap m',round(float(height_delta.max()),2),'plan m',round(float(horizontal.max()),3),flush=True)
    return road

def clearance(road,land,ids,index):
    # Intersect the original triangle footprints. Height difference is affine
    # in each intersection and therefore maximal at a polygon vertex.
    out=np.zeros(len(road))
    for start in range(0,len(ids),1500):
        q=ids[start:start+1500]
        boxes=sh.polygons(road[q][:,:,[0,2]])
        ri,li=index.query(boxes)
        a=sh.polygons(land[li][:,:,[0,2]])
        ok=sh.intersects(boxes[ri],a)
        li=li[ok];ri=ri[ok]
        clips=sh.intersection(boxes[ri],a[ok])
        pts, pair=sh.get_coordinates(clips,return_index=True)
        ti=q[ri[pair]]
        delta=height(land[li[pair]],pts)-height(road[ti],pts)
        np.fmax.at(out,ti,delta+.045)
    return out

def blend(coords, index, heights):
    """Limit new slopes to 10% or three points above an already steep grade.
    Stay on connected mesh edges, leaving parallel roads and the ground alone.
    """
    edges=index.reshape(-1,3)
    a=edges.ravel()
    b=np.roll(edges,-1,axis=1).ravel()
    delta=coords[a]-coords[b]
    run=np.linalg.norm(delta[:,[0,2]],axis=1)
    allowed=np.maximum(.1*run,abs(delta[:,1])+.03*run)
    y=coords[:,1]+heights
    for _ in range(80):
        before=y.copy()
        np.maximum.at(y,a,before[b]-allowed)
        np.maximum.at(y,b,before[a]-allowed)
        if np.max(y-before)<.0001:
            return y
    raise ValueError("Road height constraint has not converged")

def build(city,root):
    data=read(city)
    land,orig,off,acc,keep,paint=split(city,data)
    road=bridge_joins(city,orig,keep,paint)
    index=surface(land)
    ids=np.flatnonzero(keep&~paint)
    diff=clearance(road,land,ids,index)
    print('needed corrections',int(sum(diff>0)),np.round(np.quantile(diff[diff>0],[.5,.9,.99,1]),3),flush=True)
    # Share the highest required correction across each coincident vertex.
    # Primary geometry, railings and building translations are untouched.
    points=road[ids].reshape(-1,3)
    coords,ii=np.unique(points,return_inverse=True,axis=0)
    raised=np.zeros(len(coords))
    np.maximum.at(raised,ii.ravel(),np.repeat(diff[ids],3))
    # Clear the ground using the smallest per-triangle translation. Blend
    # high points to the adjacent segments before draping any line paint.
    coords[:,1]=blend(coords,ii,raised)
    road[ids]=coords[ii.ravel()].reshape(-1,3,3)
    if paint.any():
        surf=road[keep&~paint]
        marks=road[paint].copy()
        under=sample(surf,surface(surf),marks[:,:,[0,2]])
        marks[:,:,1]=np.fmax(marks[:,:,1],under+.028)
        road[paint]=marks
    # Respect the surveyed upper bound too, including remote mountain tracks.
    road[:,:,1]=np.minimum(road[:,:,1],acc['max'][1])
    changed=(road!=orig).any(2)
    assert not changed[~keep].any()
    print('modified vertices',changed.sum(),'x/z shifts',np.any((road!=orig)[:,:,[0,2]],2).sum(),flush=True)
    print('largest shift',np.max(abs(road-orig),axis=(0,1)),flush=True)
    assert np.all(np.isfinite(road))
    assert np.max(np.abs(road[:,:,1]-orig[:,:,1]))<2.5
    if city=='LongyearCity':
        check=np.vstack((land,road))
    else:
        check=road
    assert np.allclose(check.min((0,1)),acc['min'],atol=.002), (check.min((0,1)),acc['min'])
    assert np.allclose(check.max((0,1)),acc['max'],atol=.002), (check.max((0,1)),acc['max'])
    source=Path('/kit/FlightKit',city+'.glb')
    binary=bytearray(source.read_bytes())
    assert sha256(binary).hexdigest()==DIGEST[city]
    block=road.astype('<f4').tobytes()
    binary[off:off+len(block)]=block
    original=source.read_bytes()
    assert original[:off]==binary[:off] and original[off+len(block):]==binary[off+len(block):]
    assert np.max(np.linalg.norm((road-orig)[:,:,[0,2]],axis=2))<.51
    out=root/source.name
    with out.open('xb') as f:f.write(binary)
    print('display',city,len(binary),sha256(binary).hexdigest(),flush=True)
    assert sha256(source.read_bytes()).hexdigest()==DIGEST[city]
    assert np.array_equal(read(city,root)['Terrain'][0][:len(land)],land)
    assert np.array_equal(split(city,read(city,root))[1],road.astype('<f4'))
    survey(city,root)

if __name__=='__main__':
    import sys
    root=Path('/out',sys.argv[1])
    root.mkdir(exist_ok=False)
    for name in DIGEST: build(name,root)
