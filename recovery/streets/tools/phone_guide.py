"""Generate a small private reading copy using only original game captures."""
from pathlib import Path
import hashlib,sys
from reportlab import rl_config
from reportlab.pdfgen import canvas
from reportlab.pdfbase import pdfmetrics
from reportlab.pdfbase.ttfonts import TTFont
from reportlab.lib.colors import HexColor as color
from reportlab.lib.utils import ImageReader
rl_config.useA85=0
app=Path(sys.argv[1])
site=Path(sys.argv[2])
target=Path(sys.argv[3])
assert not target.exists()
assets=app/'Views'
dates={name:h for h,name in (x.split('  ') for x in (assets/'SHA256SUMS').read_text().splitlines())}
def shot(name):
    path=assets/name
    assert hashlib.sha256(path.read_bytes()).hexdigest()==dates[name]
    return str(path)
later=site/'morning-68a090e65b6845ab.png'
assert hashlib.sha256(later.read_bytes()).hexdigest()=='68a090e65b6845ab27825cb644d1826744e3ee037332a89f1969d3d4d6b97ca4'
for k,f in [('Regular','Sans'),('Strong','Sans-Bold'),('Numbers','SansMono-Bold'),('Title','Serif-Bold')]:
    pdfmetrics.registerFont(TTFont(k,'/usr/share/fonts/truetype/dejavu/DejaVu'+f+'.ttf'))
W,H=360,640
ink='#103033';native='#0C363A';off='#FBF6E9';green='#11615A';dim='#415F5C'
line='#B2C4B6';light='#D1ECE1';accent='#FFBB51';brick='#983C23'
base='https://haaktuah.github.io/rustcity/'
c=canvas.Canvas(str(target),pagesize=(W,H),invariant=1,pageCompression=1)
c.setTitle('RustCity   /   Before the morning shift')
c.setAuthor('RustCity')
c.setSubject('A private guide to a morning in Røst and Longyearbyen')
def rect(x,y,w,h,colour):
    c.setFillColor(color(colour));c.rect(x,H-y-h,w,h,fill=1,stroke=0)
def txt(x,y,string,face='Regular',size=12.4,tint=ink,limit=320):
    width=pdfmetrics.stringWidth(string,face,size)
    assert width<=limit+.001 and width+x<=W-5,(string,width,limit)
    c.setFillColor(color(tint));c.setFont(face,size);c.drawString(x,H-y,string)
    return width
def words(x,y,w,string,size=12.1,dy=17,face='Regular',tint=ink):
    run=''
    for s in string.split():
        a=(run+' '+s).strip()
        if pdfmetrics.stringWidth(a,face,size)>w:
            txt(x,y,run,face,size,tint,w);y+=dy;run=s
        else:run=a
    txt(x,y,run,face,size,tint,w)
    return y
def pic(path,x,y,w):
    img=ImageReader(str(path));iw,ih=img.getSize()
    assert iw*5==ih*8
    c.drawImage(img,x,H-y-w*5/8,width=w,height=w*5/8)
def link(x,y,label,url,inv=False,size=11.5):
    tint=accent if inv else green
    width=txt(x,y,label,'Strong',size,tint)
    rect(x,y+3,width,.6,tint)
    c.linkURL(url,(x,H-y-8,x+width,H-y+size+5),relative=0,thickness=0)
def head(page,title,line1,line2=''):
    rect(0,0,W,H,off)
    txt(19,27,'RUSTCITY    /    '+title,'Numbers',10.6,green)
    txt(300,27,f'0{page}/05','Numbers',10,dim)
    txt(18,66,line1,'Title',22.4)
    if line2:txt(18,93,line2,'Title',22.4)
def foot():
    rect(19,591,322,1,line)
    link(19,616,'Play RustCity',base)
    link(215,616,'Maps and credits',base+'credits.txt',size=10.6)
    c.showPage()
def entry(y,tag,message):
    txt(19,y,tag,'Numbers',12.7,brick,60)
    return words(83,y,258,message,size=11.9,dy=16.1)
def step(n,y,body):
    txt(19,y,str(n).zfill(2),'Numbers',12,brick)
    return words(48,y,293,body,size=12.1,dy=17)
rect(0,0,W,H,native)
txt(19,28,'RUSTCITY    /    A PHONE GUIDE','Numbers',10.6,accent)
txt(300,28,'01/05','Numbers',10,light)
txt(17,75,'Before the','Title',31,off)
txt(17,111,'morning shift','Title',31,off)
txt(19,139,'Røst and Longyearbyen    /    Day 1','Regular',12,light)
pic(shot('00-D.png'),0,158,360)
txt(19,404,'06:45    /    RØST KIRKE','Numbers',11,accent)
bottom=words(19,432,321,'Spend fifteen game minutes in another home. When you return, see why two people changed their minds while you were away.',size=13.5,dy=18.5,tint=off)
assert bottom<=491
rect(19,508,322,43,accent)
txt(34,535,'Play RustCity','Strong',15,ink)
txt(306,535,'→','Strong',16,ink)
c.linkURL(base,(19,H-551,341,H-508),relative=0,thickness=0)
link(19,576,'Open the three-picture walkthrough',base+'#morning',True,12)
txt(19,606,'Game view  ·  © OpenStreetMap contributors','Regular',9.4,light)
txt(19,620,'Kartverket  ·  Statens vegvesen  ·  31 December 2026','Regular',9.4,light)
c.showPage()
head(2,'HOME 23','Leave them to it')
bottom=step(1,100,'Start paused. Tap Homes, Leave street, then People. Pick pair 23, second from the right in the first row.')
assert bottom<149
bottom=step(2,162,'Tap Enter to aim. Once the camera stops, tap Pick roof and Enter. Open History. Åse wanted to talk. Lars chose a shower.')
assert bottom<209
bottom=step(3,224,'Give no orders. Close History, open People and visit 33. Tap +15 min, then Back 23. In History, look for Away.')
assert bottom<273
pic(later,19,284,322)
assert entry(510,'06:47','Lars finishes his shower. This time both choose to talk.')<537
assert entry(553,'06:54','Åse gains two trust and Lars three. He starts packing for work.')<580
foot()
head(3,'HOME 129','Who got the shift?')
bottom=words(19,100,322,'Start fresh. Tap Homes, Leave street and Aim. Wait for the camera. Tap Pick roof and Enter. From 106 open People, pick 129 and enter.',size=12.4)
assert bottom<149
bottom=words(19,168,322,'In History choose Time together. Return to 106 and skip to evening. Revisit 129. At 06:58 Knut chose to talk with Nora before breakfast. He left at 07:30, a quarter hour later than usual.',size=12.4)
assert bottom<243
rect(19,256,322,1,line)
for i,(label,one,two) in enumerate([('ARRIVAL','Ordinary','Together'),('Røst','08:45','09:00'),('Longyearbyen','07:45','08:00')]):
    y=278+i*31
    txt(19,y,label,'Strong',11.7,green if i==0 else ink,134)
    txt(163,y,one,'Strong' if i==0 else 'Numbers',11.7,green if i==0 else ink,88)
    txt(258,y,two,'Strong' if i==0 else 'Numbers',11.7,green if i==0 else (brick if i==1 else ink),80)
    rect(19,y+10,322,.6,line)
txt(19,383,'Røst    /    63 kr lost','Strong',14,brick)
bottom=words(19,405,322,'At job 47 the other Knut, from home 29, took the opening at 08:45. He earned 63 kr at 16:45. Arriving first at 09:00 did no good. All places were full.',size=12)
assert bottom<469
txt(19,490,'Longyearbyen    /    63 kr earned','Strong',14,green)
bottom=words(19,513,322,'Six places remained at job 15 at 08:00. Knut ranked third and got paid at 16:00. Try “What if? Compare” to see the same day without the priority.',size=12)
assert bottom<578
foot()
head(4,'RØST KIRKE','The same viewpoint')
txt(19,91,'A    /    EARLIER BUILDINGS','Numbers',10.5,dim)
pic(shot('00-A.png'),19,102,322)
txt(19,330,'D    /    REVISED STREET','Numbers',10.5,green)
pic(shot('00-D.png'),19,340,322)
txt(19,563,'Tap Compare at the church. Check the stair, porch','Regular',11.25,ink)
txt(19,578,'and guardrail. Some details are still estimates.','Regular',11.25,ink)
foot()
head(5,'HOME 57','A door on Jon’s route')
pic(shot('linux-exit.png'),19,84,322)
bottom=words(19,312,322,'From the street, choose Journeys and Jon leaves. The town advances to 08:30. The replay shows his 08:15 departure. Tap Door and use the metre controls. Try Jon returns for the other direction.',size=12.1)
assert bottom<389
txt(19,409,'Why a doorway matters','Strong',14,green)
bottom=words(19,432,322,'Try Ada arrives. Her estimated approach changed a walk of 1,043 m to 998 m. Crossing the 1 km threshold moves arrival from 08:00 to 07:45. Both routes still earn the same wage.',size=12)
assert bottom<507
rect(19,519,322,.7,line)
bottom=words(19,538,322,'Game captures from the 18-building study. People and jobs are fictional. Paths are unsuitable for navigation. Map data © OpenStreetMap contributors, ODbL 1.0. Heights © Kartverket. Road inventory © Statens vegvesen, NLOD 2.0.',size=9.45,dy=12.2,tint=dim)
assert bottom<586
foot()
c.save()
print(target.name,target.stat().st_size,hashlib.sha256(target.read_bytes()).hexdigest())
