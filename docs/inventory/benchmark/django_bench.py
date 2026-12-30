"""Times the search page of the crates app over HTTP, as a browser would call it."""
import json,re,statistics as st,sys,time
from concurrent.futures import ThreadPoolExecutor
import requests
B=sys.argv[1];s=requests.Session();s.trust_env=False
r=s.get(B+'/accounts/login/');tok=re.search(r'csrfmiddlewaretoken" value="([^"]+)',r.text)[1]
r=s.post(B+'/accounts/login/',data=dict(username='alice',password='test',csrfmiddlewaretoken=tok),headers={'Referer':B+'/accounts/login/'});assert '/login' not in r.url,r.url
def ms(u):
    t=time.perf_counter();r=s.get(B+u);d=(time.perf_counter()-t)*1e3;assert r.status_code==200,(u,r.status_code);return d,r
def med(u,n=25):
    a=sorted(ms(u)[0] for _ in range(n));return round(a[n//2],2),round(a[int(n*.95)],2)
out={'search':{}}
for q in ["hdmi","Lötkolben","Kamera schwarz","Sommerfest","transport","kabel","00FF","gibtesnicht"]:
    u='/?q='+requests.utils.quote(q);m,p=med(u)
    codes=set();n=1
    while True:
        d,r=ms(f'{u}&page={n}');codes|=set(re.findall(r'name="c"[^>]*value="([0-9A-F]{4})"|value="([0-9A-F]{4})"[^>]*name="c"',r.text) and [a or b for a,b in re.findall(r'name="c"[^>]*value="([0-9A-F]{4})"|value="([0-9A-F]{4})"[^>]*name="c"',r.text)])
        n+=1
        if f'page={n}"' not in r.text and f'page={n}&' not in r.text:break
    out['search'][q]=dict(ms=m,p95=p,crates=sorted(codes))
out['list_ms'],_=med('/')
out['detail_ms'],_=med('/0100')
h=ms('/')[1].text;th=list(dict.fromkeys(re.findall(r'src="(/[0-9A-F]{4}/pic/\d+-thumb\.jpg)',h)))
t=time.perf_counter()
with ThreadPoolExecutor(6) as x:list(x.map(ms,th))
out['previews']=len(th);out['previews_ms']=round((time.perf_counter()-t)*1e3,1)
ph=re.findall(r'(/0100/pic/\d+\.jpg)',ms('/0100')[1].text);out['photo_ms']=med(ph[0])[0]
print(json.dumps(out,indent=1,ensure_ascii=False))
