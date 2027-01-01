#!/usr/bin/env python3
"""Original dark-panel visuals for Amanah README (Pillow only)."""
import os, math
from PIL import Image, ImageDraw, ImageFont
ROOT=os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ASSETS=os.path.join(ROOT,"assets"); os.makedirs(ASSETS,exist_ok=True)
BG=(8,15,26); PANEL=(15,23,42); LINE=(51,65,85); TXT=(226,232,240); MUT=(148,163,184)
TEAL=(45,212,191); BLUE=(96,165,250); GREEN=(74,222,128); AMBER=(251,191,36); VIOLET=(167,139,250); RED=(248,113,113); ORANGE=(251,146,60)
def font(sz,bold=False):
    n="DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    p="/usr/share/fonts/truetype/dejavu/"+n
    return ImageFont.truetype(p,sz) if os.path.exists(p) else ImageFont.load_default()
def mono(sz):
    p="/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"
    return ImageFont.truetype(p,sz) if os.path.exists(p) else font(sz)
def rr(d,box,r,fill=None,outline=None,w=1): d.rounded_rectangle(box,radius=r,fill=fill,outline=outline,width=w)
def grad(w,h):
    im=Image.new("RGB",(w,h))
    for y in range(h):
        t=y/max(h-1,1); im.paste(tuple(int(BG[i]+((12,10,32)[i]-BG[i])*t) for i in range(3)),(0,y,w,y+1))
    d=ImageDraw.Draw(im,"RGBA")
    for i in range(110):
        x=(i*173)%w; y=(i*97)%h; d.ellipse([x,y,x+3,y+3],fill=(45,212,191,26))
    return im
def chip(d,x,y,text,color):
    f=font(24,True); tw=d.textlength(text,font=f)
    rr(d,[x,y,x+tw+36,y+44],22,fill=color+(28,),outline=color,w=2)
    d.text((x+18,y+8),text,font=f,fill=color); return x+tw+52
def window(d,box,title):
    rr(d,box,22,fill=PANEL,outline=LINE,w=2); x0,y0,x1,y1=box
    d.line([x0,y0+58,x1,y0+58],fill=LINE,width=2)
    for i,c in enumerate([RED,AMBER,GREEN]): d.ellipse([x0+24+i*34,y0+20,x0+42+i*34,y0+38],fill=c)
    d.text((x0+140,y0+15),title,font=mono(24),fill=MUT)
def panel(d,box,title,lines,color):
    rr(d,box,20,fill=PANEL,outline=color,w=2); x0,y0,x1,y1=box
    d.text((x0+26,y0+20),title,font=font(30,True),fill=color)
    for i,l in enumerate(lines): d.text((x0+26,y0+70+i*38),l,font=font(25),fill=MUT)

# banner
im=grad(1600,640); d=ImageDraw.Draw(im,"RGBA")
rr(d,[56,56,1544,584],32,fill=(11,18,34,238),outline=LINE,w=2)
pts=[(x,512-(80*math.exp(-((x-380)/30)**2)-30*math.exp(-((x-460)/18)**2))) for x in range(110,760,6)]
d.line(pts,fill=TEAL,width=6)
d.text((110,100),"AMANAH",font=font(112,True),fill=TXT)
d.text((112,232),"agent foundation",font=font(54,True),fill=TEAL)
d.text((112,318),"Verified memory. Proven claims. Safe hands.",font=font(32),fill=MUT)
d.text((112,360),"What AI agents need beyond a language.",font=font(32),fill=MUT)
x=112
for t,c in [("v0.1.0",TEAL),("Rust std-only",ORANGE),("Tests 22/22",GREEN)]: x=chip(d,x,408,t,c)
window(d,[990,105,1480,520],"terminal")
lines=[("$ cargo run --release",MUT),("claim: Verified",GREEN),("deposit allowed: false",RED),
       ("audit intact: true",TEAL),("plan ready: [publish]",BLUE),("amanah foundation ok",GREEN)]
for i,(l,c) in enumerate(lines): d.text((1025,195+i*50),l,font=mono(25),fill=c)
im.save(os.path.join(ASSETS,"banner.png"))

# architecture: 6 components
im=grad(1600,900); d=ImageDraw.Draw(im,"RGBA")
d.text((70,48),"Six foundations beyond language",font=font(52,True),fill=TXT)
items=[("1 VERIFIED MEMORY",["provenance + source","conflict blocked","expiry / TTL"],TEAL),
("2 CLAIM VERIFIER",["evidence required","missing named","no proof, no done"],GREEN),
("3 COORDINATION",["task locks","anti-duplicate","handoff + proof"],BLUE),
("4 SANDBOX POLICY",["permission tiers","money/KYC never auto","audit hash chain"],AMBER),
("5 LONG PLANNER",["dependencies","deadline + overdue","retry, then escalate"],VIOLET),
("6 IDENTITY",["signed work","verified history","reputation score"],ORANGE)]
for i,(t,ls,c) in enumerate(items):
    x=70+(i%3)*510; y=150+(i//3)*340
    panel(d,[x,y,x+470,y+290],t,ls,c)
im.save(os.path.join(ASSETS,"architecture.png"))

# comparison / needs table visual
im=grad(1600,900); d=ImageDraw.Draw(im,"RGBA")
d.text((70,48),"Future agent need  ->  built today",font=font(50,True),fill=TXT)
rows=[("Remember truth","provenance, conflict, expiry",TEAL),("Prove completion","evidence checklist verdict",GREEN),
("Work in a fleet","locks, handoff, anti-duplicate",BLUE),("Stay safe with money","tiers, money/KYC gate, audit",AMBER),
("Pursue long goals","deps, deadline, recovery",VIOLET),("Be accountable","signed work, reputation",ORANGE)]
for i,(a,b,c) in enumerate(rows):
    y=160+i*118; rr(d,[70,y,1530,y+92],18,fill=PANEL,outline=LINE,w=2)
    d.ellipse([105,y+30,137,y+62],fill=c)
    d.text((165,y+26),a,font=font(32,True),fill=TXT)
    d.text((760,y+28),b,font=font(30),fill=MUT)
im.save(os.path.join(ASSETS,"comparison.png"))

# guide 3 steps
im=grad(1600,760); d=ImageDraw.Draw(im,"RGBA")
d.text((70,48),"Zero to verified in 3 steps",font=font(52,True),fill=TXT)
steps=[("STEP 1  TEST",["cargo test --release","22 passed, 0 failed"],TEAL),
("STEP 2  RUN",["cargo run --release","claim: Verified"],GREEN),
("STEP 3  EMBED",["use amanah_agent_","foundation::*;"],BLUE)]
for i,(t,ls,c) in enumerate(steps):
    x=70+i*510; panel(d,[x,170,x+470,470],t,ls,c)
    if i<2: d.text((x+478,290),">",font=font(56,True),fill=MUT)
rr(d,[70,540,1530,680],20,fill=PANEL,outline=AMBER,w=2)
d.text((105,570),"Money and identity actions are never auto-granted.",font=font(34,True),fill=AMBER)
d.text((105,622),"Hashes are integrity tags, not cryptography. Experiment, honest scope.",font=font(28),fill=MUT)
im.save(os.path.join(ASSETS,"guide.png"))

# demo.gif 1000x525 48 frames
frames=[]
term=[("$ cargo test --release",MUT),("22 passed; 0 failed",GREEN),("$ cargo run --release",MUT),
("memory: repo=nadi-lang via github-page",TEAL),("claim: Verified",GREEN),
("deposit allowed: false",RED),("audit intact: true",TEAL),
("plan ready: [\"publish\"] progress (1, 3)",BLUE),("amanah foundation ok",GREEN)]
labels=["Memory","Verify","Coord","Sandbox","Planner","Identity"]
for f in range(48):
    im=grad(1000,525); d=ImageDraw.Draw(im,"RGBA")
    rr(d,[28,28,972,497],24,fill=(11,18,34,240),outline=LINE,w=2)
    d.text((58,52),"AMANAH",font=font(54,True),fill=TXT)
    d.text((60,118),"agent foundation",font=font(30,True),fill=TEAL)
    shown=min(len(term),1+f//5)
    window(d,[430,60,940,400],"terminal")
    for i,(l,c) in enumerate(term[:shown]): d.text((462,140+i*30),l,font=mono(17),fill=c)
    for i,lab in enumerate(labels):
        x=58+i*148; active=(f//8)%6==i
        rr(d,[x,420,x+132,472],14,fill=(45,212,191,60) if active else PANEL,
           outline=TEAL if active else LINE,w=2)
        d.text((x+14,434),lab,font=font(20,True),fill=TXT if active else MUT)
    sx=28+int((f/47)*944); d.line([sx,28,sx,497],fill=TEAL+(90,),width=3)
    frames.append(im)
frames[0].save(os.path.join(ROOT,"demo.gif"),save_all=True,append_images=frames[1:],duration=90,loop=0)
print("assets ok", os.listdir(ASSETS))
