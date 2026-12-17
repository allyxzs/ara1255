#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, deterministic)."""
from PIL import Image, ImageDraw, ImageFont
import os
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
ACC="#10d98a"; ACC2="#0ea5a4"; BG="#04120d"; MOTIF="river"; N="1255"; NAME="Cash Flow Manager"
def font(s,bold=False):
    for p in ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]:
        try:return ImageFont.truetype(p,s)
        except Exception:pass
    return ImageFont.load_default()
def frame(t=0.0):
    im=Image.new("RGB",(1200,675),BG);d=ImageDraw.Draw(im,"RGBA")
    for i in range(9):d.ellipse([-220+i*30,-260+i*18,520,360],fill=(255,255,255,5))
    d.rounded_rectangle([48,42,1152,633],34,fill=(255,255,255,16),outline=(255,255,255,55),width=2)
    d.rounded_rectangle([78,72,250,116],22,fill=ACC);d.text((98,82),"ARA "+N,fill="#06121a",font=font(26,True))
    for i,lab in enumerate(["EN","PT","ES"]):
        x=930+i*66;d.rounded_rectangle([x,72,x+56,116],22,fill=ACC if i==0 else (255,255,255,28));d.text((x+13,84),lab,fill="#06121a" if i==0 else "#fff",font=font(20,True))
    d.text((78,140),NAME,fill="#ffffff",font=font(52,True))
    d.text((78,205),"Local · private · 127.0.0.1",fill="#c7d2e0",font=font(26))
    # hero motif
    if MOTIF=="river":
        for k,col in enumerate([ACC,ACC2]):
            pts=[(78+x,330+k*62+int(34*__import__("math").sin((x/150)+t*6+k))) for x in range(0,1045,20)]
            d.line(pts,fill=col,width=16,joint="curve")
    elif MOTIF=="leak":
        d.rounded_rectangle([90,300,1110,362],31,outline=ACC,width=10)
        for x in [300,620,900]:d.ellipse([x-18,313,x+18,349],fill=ACC)
        y=380+int(55*t);d.polygon([(620,372),(640,405),(620,432),(600,405)],fill=ACC2);d.ellipse([600,y,640,y+40],fill=(56,189,248,160))
    elif MOTIF=="wave":
        import math
        pts=[(78+x,360+int(70*math.sin(x/140+t*6))) for x in range(0,1045,16)]
        d.polygon(pts+[(1122,500),(78,500)],fill=ACC);d.line(pts,fill="#dbeafe",width=6,joint="curve")
    else:
        import math
        cx,cy=600,375
        for k in range(10):
            a0=t*6.28+k*0.628;d.arc([cx-95,cy-95,cx+95,cy+95],start=a0*57.3,end=a0*57.3+24,fill=ACC if k%2 else ACC2,width=18)
        d.ellipse([cx-34,cy-34,cx+34,cy+34],fill=ACC2)
        for x in [150,900]:d.rounded_rectangle([x,315,x+170,435],24,fill=(255,255,255,24),outline=(255,255,255,60))
    vals=["12,480","8,920","3,560","92%"]
    for i,v in enumerate(vals):
        x=78+i*268;d.rounded_rectangle([x,510,x+240,600],22,fill=(0,0,0,90),outline=(255,255,255,45))
        d.text((x+22,528),v,fill=ACC,font=font(38,True));d.text((x+22,572),"indicator",fill="#c7d2e0",font=font(19))
    return im
os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
frame(0.25).save(os.path.join(ROOT,"assets","print.png"))
frames=[frame(i/12) for i in range(12)]
frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=140,loop=0)
print("assets ok")
