import os,sys,time,django
sys.path.insert(0,os.environ['CRATES_SRC']);os.environ['DJANGO_SETTINGS_MODULE']='config.settings';django.setup()
from django.test import RequestFactory
from django.db import connection,reset_queries
from django.db.models import Q,Exists,OuterRef
from django.contrib.auth import get_user_model
from crates.models import *;from crates.views import filtered_crates
def alt(q):
    return Crate.objects.filter(Q(name__icontains=q)|Q(code=q.upper())|Q(description__icontains=q)|Q(attention_note__icontains=q)
      |Exists(Item.objects.filter(crate=OuterRef('pk'),name__icontains=q))|Exists(Crate.tags.through.objects.filter(crate=OuterRef('pk')).filter(Q(tag__scope__icontains=q)|Q(tag__value__icontains=q)))
      |Exists(Crate.responsible.through.objects.filter(crate=OuterRef('pk')).filter(Q(member__username__icontains=q)|Q(member__first_name__icontains=q)|Q(member__last_name__icontains=q)))).order_by('code')
def T(f,n=5):
    a=[]
    for _ in range(n):
        t=time.perf_counter();r=f();a.append((time.perf_counter()-t)*1e3)
    return round(sorted(a)[n//2],1),r
for q in ["hdmi","Sommerfest","transport","gibtesnicht"]:
    qs=filtered_crates(RequestFactory().get('/',{'q':q}))
    c,_=T(qs.count);p,_=T(lambda:list(qs.all()[:50]));a,x=T(lambda:list(alt(q).values_list('code',flat=True)));b=list(qs.values_list('code',flat=True))
    print(q,'| now: count',c,'ms, first page',p,'ms | without the big join:',a,'ms, same result',x==b)
for q in ["Keller","outdoor"]:print(q,'found by crates:',filtered_crates(RequestFactory().get('/',{'q':q})).count(),'| crates stored there',Crate.objects.filter(location__name=q).count(),'| crates with it in an item note',Crate.objects.filter(items__note__icontains=q).distinct().count())
