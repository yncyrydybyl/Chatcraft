import os,sys,json,time,django
sys.path.insert(0,os.environ['CRATES_SRC']);os.environ['DJANGO_SETTINGS_MODULE']='config.settings';django.setup()
from django.db import connection
from django.contrib.auth import get_user_model
from django.core.files.uploadedfile import SimpleUploadedFile
from crates.models import *
U=get_user_model();u=U.objects.filter(username='alice').first() or U.objects.create_user('alice',password='test')
part,parts=int(sys.argv[1]),int(sys.argv[2]);C=json.load(open('crates.json'))
if part<0:
    t=time.time()
    ty=CrateType.objects.first()
    for c in C:
        k=Crate(code=c['code'],name=c['name'],description=c['description'],crate_type=ty,location=Location.objects.get_or_create(name=c['place'])[0]);k.save();k.responsible.add(u)
        for g in c['tags']:
            s,v=g.split(':');k.tags.add(Tag.objects.get_or_create(scope=s,value=v)[0])
        Item.objects.bulk_create([Item(crate=k,**i) for i in c['items']])
    print('rows',time.time()-t,Crate.objects.count(),Item.objects.count())
else:
    for c in C[part::parts]:
        k=Crate.objects.get(code=c['code'])
        for f in c['photos']:Photo.create_from_upload(k,SimpleUploadedFile(f,open('photos/'+f,'rb').read()),u)
