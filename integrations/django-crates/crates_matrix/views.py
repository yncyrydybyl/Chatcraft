"""The interface for chatcraft-bridge: read all crates, apply single changes.

Only the bridge uses it, with the token from CRATES_MATRIX_TOKEN. Every change
goes through the history of the crates app, so it can be looked up and undone
there like any other.

Records are named as in Matrix: "00A3" is a crate, "00A3.dj12" its item 12 and
"00A3.djp7" its photo 7.
"""
import json
import logging
import re
from functools import wraps

from django.conf import settings
from django.core.exceptions import ValidationError
from django.core.files.uploadedfile import SimpleUploadedFile
from django.db import DatabaseError, transaction
from django.db.models import Count, Max
from django.http import FileResponse, Http404, HttpResponse, JsonResponse
from django.shortcuts import get_object_or_404
from django.utils.crypto import constant_time_compare
from django.views.decorators.csrf import csrf_exempt
from django.views.decorators.http import require_GET, require_POST
from reversion.models import Version

from crates.history import recording
from crates.models import DEV_NULL_CODE, Crate, Item, Location, Photo, Tag
from crates.photos import PhotoError
from members.models import Member

logger = logging.getLogger(__name__)

# The largest number of an item that fits every database.
MAX_QUANTITY = 2**31 - 1


class Refused(Exception):
    """The change is not possible. The text is shown in the Matrix room."""


def bridge_only(view):
    @csrf_exempt
    @wraps(view)
    def wrapped(request, *args, **kwargs):
        token = getattr(settings, 'CRATES_MATRIX_TOKEN', '')
        given = request.headers.get('Authorization', '')
        if not token or not constant_time_compare(given, f'Bearer {token}'):
            return HttpResponse('Token missing or wrong', status=403)
        return view(request, *args, **kwargs)

    return wrapped


def member_for(matrix_id):
    """The member behind @nick:domain, if CRATES_MATRIX_DOMAIN says that this server is ours."""
    domain = getattr(settings, 'CRATES_MATRIX_DOMAIN', '')
    match = re.fullmatch(r'@([^:]+):(.+)', matrix_id)
    if not match or not domain or match[2] != domain:
        return None
    return Member.objects.filter(username=match[1], is_active=True).first()


# ------------------------------------------------------------------- reading

def fingerprint():
    """Changes with (nearly) every change. The bridge reads everything once a minute anyway."""
    crates = Crate.objects.aggregate(n=Count('pk'), at=Max('updated_at'))
    others = [model.objects.aggregate(n=Count('pk'), last=Max('pk')) for model in (Item, Photo, Crate.tags.through)]
    parts = [Version.objects.aggregate(last=Max('pk'))['last'], *crates.values()]
    for other in others:
        parts += other.values()
    return '-'.join(str(part) for part in parts)


@require_GET
@bridge_only
def export(request):
    version = fingerprint()
    if request.GET.get('known') == version:
        return HttpResponse(status=204)
    records = {}
    crates = Crate.objects.exclude(code=DEV_NULL_CODE).select_related('location')
    for crate in crates.prefetch_related('tags', 'items', 'photos'):
        records[crate.code] = {
            'name': crate.name,
            'note': crate.description,
            'place': crate.location.name if crate.location else '',
            'tags': '\n'.join(sorted(str(tag) for tag in crate.tags.all())),
        }
        for item in crate.items.all():
            records[f'{crate.code}.dj{item.pk}'] = {'name': item.name, 'qty': str(item.quantity), 'note': item.note}
        for photo in crate.photos.all():
            records[f'{crate.code}.djp{photo.pk}'] = {'photo': '1'}
    return JsonResponse({'version': version, 'records': records})


@require_GET
@bridge_only
def photo(request, pk):
    try:
        return FileResponse(get_object_or_404(Photo, pk=pk).image.open('rb'), content_type='image/jpeg')
    except FileNotFoundError:
        raise Http404('The file is missing')


# ------------------------------------------------------------------- writing

@require_POST
@bridge_only
def changes(request):
    """Each change is applied or refused on its own. Answers in the same order."""
    answers = []
    for change in json.loads(request.body)['changes']:
        try:
            with transaction.atomic():
                answers.append({'id': apply(change)})
        except (Refused, ValidationError) as error:
            answers.append({'error': ' '.join(getattr(error, 'messages', None) or [str(error)])})
        except (ValueError, DatabaseError):
            # One odd change must not hold up all others.
            logger.exception('Change from Matrix failed: %s', change.get('id'))
            answers.append({'error': 'crates konnte das nicht speichern.'})
    return JsonResponse({'answers': answers})


def apply(change):
    """Returns the id of the record, which is a new one for a new item."""
    code, _, part = change['id'].partition('.')
    by, fields = change.get('by', ''), change.get('set', {})
    who = {'by': by, 'member': member_for(by)}
    if not part and change['do'] == 'create':
        return create_crate(code, fields, **who)
    crate = Crate.objects.exclude(code=DEV_NULL_CODE).filter(code=code).first()
    if crate is None:
        raise Refused(f'Es gibt keine Crate {code}.')
    if not part:
        if change['do'] == 'delete':
            raise Refused('Crates werden nur in crates selbst gelöscht.')
        set_crate(crate, fields, **who)
    elif part.startswith('djp'):
        if change['do'] == 'delete':
            with recording(who['member'], f'Foto über Matrix entfernt ({by})', crate):
                crate.photos.filter(pk=part[3:]).delete()
    elif change['do'] == 'create':
        item = Item(crate=crate, quantity=1)
        write_item(item, fields, 'hinzugefügt', **who)
        return f'{code}.dj{item.pk}'
    else:
        item = crate.items.filter(pk=part[2:]).first()
        if change['do'] == 'delete' and item:
            with recording(who['member'], f'Position über Matrix entfernt: {item} ({by})', crate):
                item.delete()
        elif change['do'] == 'set':
            if item is None:
                raise Refused('Diese Position gibt es nicht mehr.')
            write_item(item, fields, 'geändert', **who)
    return change['id']


def write_item(item, fields, what, by, member):
    for name, field in {'name': 'name', 'note': 'note'}.items():
        if name in fields:
            setattr(item, field, fields[name])
    if 'qty' in fields:
        if not re.fullmatch(r'\d{1,10}', fields['qty']) or int(fields['qty']) > MAX_QUANTITY:
            raise Refused(f'„{fields["qty"]}“ ist keine Menge.')
        item.quantity = int(fields['qty'])
    item.full_clean()
    with recording(member, f'Position über Matrix {what}: {item} ({by})', item.crate):
        item.save()


def create_crate(code, fields, by, member):
    # A number far ahead would leave no numbers after it: crates counts up from the highest.
    if not re.fullmatch(r'[0-9A-F]{4}', code) or code == DEV_NULL_CODE or code > Crate.next_code():
        raise Refused(f'{code} ist nicht die nächste freie Nummer.')
    if Crate.objects.filter(code=code).exists():
        raise Refused(f'Die Nummer {code} ist schon vergeben.')
    crate = Crate(code=code, name=fields.get('name', ''))
    crate.full_clean(exclude=['crate_type'])
    crate.save()
    crate.responsible.add(member or Member.unknown())
    set_crate(crate, fields, by, member, what='angelegt')
    return code


def set_crate(crate, fields, by, member, what='bearbeitet'):
    """Everything is checked before anything is written."""
    if 'place' in fields:
        name = fields['place']
        old, crate.location = crate.location, find_location(name) if name else None
        if what == 'bearbeitet':
            what = f'verschoben: {old or "kein Lagerort"} → {name or "kein Lagerort"}'
    if fields.get('holder'):
        what = f'mitgenommen von {fields["holder"]}'
    crate.name = fields.get('name', crate.name)
    crate.description = fields.get('note', crate.description)
    crate.full_clean()
    tags = None
    if 'tags' in fields:
        words = fields['tags'].split('\n') if fields['tags'] else []
        tags = [Tag.find(word) for word in words]
        if None in tags:
            raise Refused(f'Den Tag „{words[tags.index(None)]}“ gibt es nicht. Manager legen Tags in crates an.')
        if Tag.clashing(tags):
            raise Refused('Pro Bereich geht nur ein Tag.')
    with recording(member, f'Über Matrix {what} ({by})', crate):
        crate.save()
        if tags is not None:
            crate.tags.set(tags)


def find_location(name):
    location = Location.objects.filter(name__iexact=name).first()
    if location:
        return location
    if not getattr(settings, 'CRATES_MATRIX_NEW_LOCATIONS', True):
        raise Refused(f'Den Lagerort „{name}“ gibt es nicht. Manager legen Lagerorte in crates an.')
    location = Location(name=name)
    location.full_clean()
    location.save()
    return location


@require_POST
@bridge_only
def add_photo(request, code):
    crate = get_object_or_404(Crate.objects.exclude(code=DEV_NULL_CODE), code=code)
    by = request.GET.get('by', '')
    upload = SimpleUploadedFile('matrix.jpg', request.body, 'image/jpeg')
    try:
        with recording(member_for(by), f'Foto über Matrix hinzugefügt ({by})', crate):
            new = Photo.create_from_upload(crate, upload, member_for(by))
    except PhotoError as error:
        return JsonResponse({'error': str(error)})
    return JsonResponse({'id': f'{code}.djp{new.pk}'})
