# Synthetic data: 500 crates, 20 items each, 2 photos each. Same input for both systems.
import json,random,io
from multiprocessing import Pool
import numpy as np
from PIL import Image,ImageDraw,ImageFilter
R=random.Random(40)
N="HDMI-Kabel,XLR-Kabel,Mischpult,Beamer,Traverse,Klemme,Router,Switch,Glasfaser,Adapter,Lampe,Stativ,Gaffa-Tape,Akkuschrauber,Lötkolben,Kamera,Objektiv,Lautsprecher,Funkgerät,Verlängerung,Netzteil,Mikrofon,Kopfhörer,Schraubendreher,Multimeter,LED-Streifen,Banner,Zurrgurt,Werkzeugkoffer,Patchkabel".split(',')
A="schwarz,grau,klein,groß,defekt,neu,geprüft,lang,kurz,outdoor,Reserve,Bühne,Bar,Werkstatt,Assembly".split(',')
P="Regal A1,Regal A2,Regal B1,Regal B2,Keller,Werkstatt,Hauptraum,Lkw 1,Lkw 2,Halle".split(',')
S="Gehört zur Veranstaltungstechnik.;Bitte nach dem Congress wieder vollständig zurückbringen.;Deckel klemmt, vorsichtig öffnen.;Inhalt zuletzt beim Sommerfest geprüft.;Für den Aufbau der Assembly.;Schwere Teile liegen unten.".split(';')
def crates():
    for i in range(1,501):
        yield dict(code=f'{i:04X}',name=f'{R.choice(N)} {R.choice(A)} {i}',description=' '.join(R.sample(S,3)),place=R.choice(P),tags=[f'eva:{R.choice(["40c3","camp","sommerfest"])}',f'transport:{R.randint(1,6)}'],
          items=[dict(name=f'{R.choice(N)} {R.choice(A)} {R.randint(1,999)}',quantity=R.randint(1,20),note=' '.join(R.sample(A,2))) for _ in range(20)],photos=[f'{i:04X}-{k}.jpg' for k in (1,2)])
def photo(n):
    r=random.Random(n);g=np.random.default_rng(abs(hash(n))%2**32)
    im=Image.new('RGB',(2000,1500),tuple(r.randint(60,140) for _ in 'rgb'));d=ImageDraw.Draw(im)
    for _ in range(90):
        x,y=r.randint(-100,1900),r.randint(-100,1400);c=tuple(r.randint(10,240) for _ in 'rgb');w,h=r.randint(40,420),r.randint(30,320)
        r.choice([d.rectangle,d.ellipse])([x,y,x+w,y+h],fill=c,outline=(20,20,20),width=4)
        d.line([(r.randint(0,2000),r.randint(0,1500)) for _ in range(4)],fill=c,width=r.randint(4,16))
    a=np.asarray(im.filter(ImageFilter.GaussianBlur(1.2))).astype(np.int16)+g.normal(0,7,(1500,2000,1)).astype(np.int16)
    Image.fromarray(a.clip(0,255).astype(np.uint8)).save('photos/'+n,quality=92)
if __name__=='__main__':
    c=list(crates());json.dump(c,open('crates.json','w'),ensure_ascii=False)
    with Pool(2) as p:p.map(photo,[f for x in c for f in x['photos']],chunksize=20)
