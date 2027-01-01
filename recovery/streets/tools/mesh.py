"""Deterministic, non-indexed ENU triangles. Lengths are metres. Renders without an image texture."""
import math, struct
from functools import lru_cache
from pathlib import Path
import numpy as np
from catalogue import PAINT, unit, simple, safe_write

def z(p,y):return (float(p[0]),float(p[1]),float(y))
def left(d):return np.array([-d[1],d[0]])
def out(d):return np.array([d[1],-d[0]])
def ends(seq):return zip(seq,seq[1:]+seq[:1])
def ring(center,u,w,d):
    a=u*(w*.5);b=left(u)*(d*.5)
    return [center-a-b,center+a-b,center+a+b,center-a+b]
@lru_cache(maxsize=512)
def rgb(col):
    return tuple(bytes.fromhex(PAINT.get(col,col))) if isinstance(col,str) else col
@lru_cache(maxsize=4096)
def tint(col,scale):
    return tuple(max(0,min(255,round(int(x)*scale))) for x in rgb(col))
@lru_cache(maxsize=4096)
def lin(col):
    def f(n):
        x=n/255.
        return round(255*(x/12.92 if x<=.04045 else ((x+.055)/1.055)**2.4))
    return (f(col[0]),f(col[1]),f(col[2]),255)
class Mesh:
    def __init__(self):self.faces=[];self.color=[]
    def tri(self,a,b,c,paint):
        self.faces.append((a,b,c));self.color.append(rgb(paint))
    def quad(self,a,b,c,d,paint):
        self.tri(a,b,c,paint);self.tri(c,d,a,paint)
    def wall(self,a,b,h0,h1,paint):
        self.quad(z(a,h0),z(b,h0),z(b,h1),z(a,h1),paint)
    def strip(self,a,b,width,h1,h2,col):
        q=left(unit(b-a))*width*.5
        self.quad(z(a-q,h1),z(b-q,h2),z(b+q,h2),z(a+q,h1),col)
    def box(self,c,u,w,d,lo,hi,col,cap=None):
        a=ring(c,u,w,d)
        for p,q in ends(a):self.wall(p,q,lo,hi,col)
        self.quad(*(z(p,hi) for p in a),cap or tint(col,1.07))
    def bar(self,a,b,w,y,h,col):
        u=unit(b-a);self.box((a+b)*.5,u,math.dist(a,b),w,y,y+h,col)
    def beam(self,a,b,r,col,sides=5,r2=None):
        a=np.asarray(a);b=np.asarray(b);v=unit(b-a)
        u=unit(np.cross(v,[0.,0.,1.] if abs(v[2])<.95 else [1.,0.,0.]))
        w=np.cross(v,u)
        cir=[math.cos(t)*u+math.sin(t)*w for t in np.arange(sides)*(math.tau/sides)]
        r2=r if r2 is None else r2
        for p,q in ends(cir):
            self.quad(a+r*p,a+r*q,b+r2*q,b+r2*p,col)
        for j in range(1,sides-1):self.tri(b+r2*cir[0],b+r2*cir[j],b+r2*cir[j+1],col)
    def arrays(self):
        p=np.asarray(self.faces,dtype=np.float64)
        rgb=np.asarray([lin(c) for c in self.color],dtype='u1')
        if not np.isfinite(p).all():raise ValueError('non-finite vertex')
        ok=np.linalg.norm(np.cross(p[:,1]-p[:,0],p[:,2]-p[:,0]),axis=1)>1e-7
        return p[ok].reshape(-1,3),np.repeat(rgb[ok],3,axis=0)
    def encode(self,origin=(0.,0.,0.)):
        p,col=self.arrays()
        p=(p[:,[0,2,1]]*[1,1,-1]-origin).astype('<f4')
        return p.tobytes()+col.tobytes()

def bay(mesh,c,u,w,y,h,paint,off):
    v=c+off*out(u)
    mesh.wall(v-u*(w/2),v+u*(w/2),y,y+h,paint)
def glass(mesh,c,u,w,y,h,trim='ice',pitch=False,rich=True,rows=2):
    """Shadow reveal, painted casing, dark seal, two-toned glass, mullions, drip sill."""
    n=out(u)
    def pane(x,d,b,t,col,o):bay(mesh,c+x*u,u,d,y+b,t,col,o)
    rise=.52*w if pitch else 0
    def peak(w0,h0,col,off):
        p=c+off*n
        mesh.tri(z(p-u*w0*.5,y+h0-.015),z(p+u*w0*.5,y+h0-.015),z(p,y+h0+w0*.56),col)
    if pitch:
        peak(w+.19,h,trim,.069);peak(w,h-.01,'223746',.085)
    pane(.035,w+.23,-.105,h+.19,'323e43',.053)
    pane(0,w+.16,-.075,h+.14 if not pitch else h+.075,trim,.071)
    pane(0,w,-.01,h+.03,'203541',.087)
    pane(0,w-.085,.04,h-.08,'455d65',.095)
    pane(0,w-.085,h*.48,h*.52-.04,'617d86',.098)
    if rich:
        pane(0,w-.13,h*.68,.025,'7897a2',.1)
        mesh.bar(c-u*(w/2+.15)+n*.091,c+u*(w/2+.15)+n*.091,.17,y-.112,.08,trim)
        if pitch:
            for sign in (-1,1):
                mesh.beam(z(c+n*.112,y+h+rise+.052),z(c+u*sign*(w*.5+.105)+n*.112,y+h-.015),.045,trim,4)
                pane(sign*w*.167,.028,.01,h+rise*.64,'a5aeab',.111)
            pane(0,.029,.01,h+rise,'a5aeab',.112)
        else:pane(0,.064,.01,h-.02,trim,.105)
        for j in range(1,rows):pane(0,w,h*j/rows-.025,.046,'c3ccca' if pitch else trim,.107)
    else:pane(0,.052,.01,h-.02,trim,.105)

def portal(mesh,r,hinges=True,*,leaf_only=False,moving=False):
    """One set of source dimensions for every frame, hinged leaf and threshold.
    Doors have a dark reveal. No view through the wall or invented interior."""
    d=r['approach'];p=np.array(d['door']);n=np.array(d['normal']);u=left(n)
    floor=d['threshold'];width=d['width'];height=d['height']; trim=d['trim']
    color=d['paint']
    def panel(x,w,lo,h,paint,depth):bay(mesh,p+x*u,u,w,floor+lo,h,paint,depth)
    if leaf_only:
        hinge=p-.5*width*u+.088*n
        mesh.box(p+n*.091,u,width,.035,floor+.022,floor+height,tint(color,.81))
        leaf(mesh,p,n,u,width,height,floor,color,trim,hinges,panel)
        return hinge
    panel(.03,width+.38,-.10,height+.33,'4e4b45',.024)
    panel(0,width+.30,-.065,height+.235,trim,.048)
    panel(0,width+.06,0,height+.05,'232e31',.072)
    if not moving:leaf(mesh,p,n,u,width,height,floor,color,trim,hinges,panel)
    if hinges:
        if width<=1.4:
            mesh.box(p+n*.29,u,width+.61,.72,floor+height+.21,floor+height+.32,'coal')
            mesh.box(p+n*.62,u,width+.61,.065,floor+height+.18,floor+height+.28,trim)
            q=p+u*(width/2+.33)
            mesh.box(q+n*.14,u,.16,.17,floor+1.53,floor+1.76,'f4dfa6')
            mesh.box(q+n*.14,u,.20,.21,floor+1.76,floor+1.82,'293438')
    mesh.box(p+n*.13,u,width+.25,.31,floor-.05,floor+.012,'a7a6a0')

def leaf(mesh,p,n,u,width,height,floor,color,trim,hinges,panel):
    panel(0,width,.012,height-.012,color,.11)
    if width>1.4:
        panel(0,.036,0,height,'70523d',.127)
        for i in (-1,1):
            panel(i*width*.246,width*.393,.18,height-.37,tint(color,.94),.131)
            panel(i*width*.246,width*.36,.23,height-.49,color,.136)
    else:
        panel(0,width*.62,height-.99,.75,'323c3e',.128)
        panel(0,width*.52,height-.94,.64,'648186',.131)
        panel(0,.042,height-.94,.64,trim,.136)
        panel(0,width*.58,height-.60,.039,trim,.137)
        panel(0,width*.77,.17,.68,tint(color,.86),.124)
        panel(0,width*.69,.20,.61,color,.130)
    if hinges:mesh.box(p+n*.157+u*(.105 if width>1.4 else width*.36),u,.12,.067,floor+.93,floor+1.01,'d9b36f')
