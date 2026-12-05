import sys
from PIL import Image, ImageChops
a=Image.open(sys.argv[1]).convert('RGB'); b=Image.open(sys.argv[2]).convert('RGB'); out=sys.argv[3]
def content_h(im):
    W,H=im.size; bg=im.getpixel((5,H-5))
    for y in range(H-1,0,-20):
        row=im.crop((0,y,W,y+1))
        if ImageChops.difference(row, Image.new('RGB',(W,1),bg)).getbbox(): return min(H,y+40)
    return H
ha,hb=content_h(a),content_h(b); print(ha,hb)
H=max(ha,hb); step=1800; n=0
for y0 in range(0,H,step):
    c=Image.new('RGB',(2900,step),'red')
    c.paste(a.crop((0,y0,1440,y0+step)),(0,0)); c.paste(b.crop((0,y0,1440,y0+step)),(1460,0))
    c.resize((1160,720)).save(f'{out}{n}.png'); n+=1
print(n)
