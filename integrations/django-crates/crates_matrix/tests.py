import json
from io import BytesIO
from tempfile import mkdtemp

from django.test import TestCase, override_settings
from django.urls import include, path
from PIL import Image

from crates.history import revisions_of
from crates.models import Crate, Item, Location, Tag
from members.models import Member

urlpatterns = [path('matrix/', include('crates_matrix.urls'))]


@override_settings(
    ROOT_URLCONF=__name__, CRATES_MATRIX_TOKEN='secret', CRATES_MATRIX_DOMAIN='c-base.org', MEDIA_ROOT=mkdtemp(),
)
class BridgeTest(TestCase):
    def setUp(self):
        self.member = Member.objects.create_user('smile', password='x')
        self.crate = Crate.objects.create(code='0001', name='Audio', location=Location.objects.create(name='Keller'))
        self.item = Item.objects.create(crate=self.crate, name='Kabel', quantity=2)
        self.auth = {'Authorization': 'Bearer secret'}

    def read(self, **query):
        return self.client.get('/matrix/crates', query, headers=self.auth)

    def change(self, id, do='set', by='@smile:c-base.org', **fields):
        body = json.dumps({'changes': [{'id': id, 'do': do, 'by': by, 'set': fields}]})
        answer = self.client.post('/matrix/changes', body, content_type='application/json', headers=self.auth)
        self.assertEqual(answer.status_code, 200)
        return answer.json()['answers'][0]

    def last(self, code='0001'):
        return revisions_of(Crate.objects.get(code=code)).first()

    def test_only_with_the_token(self):
        for headers in ({}, {'Authorization': 'Bearer wrong'}):
            self.assertEqual(self.client.get('/matrix/crates', headers=headers).status_code, 403)
            self.assertEqual(self.client.post('/matrix/changes', '{}', content_type='text/plain', headers=headers).status_code, 403)
        with override_settings(CRATES_MATRIX_TOKEN=''):
            self.assertEqual(self.client.get('/matrix/crates', headers={'Authorization': 'Bearer '}).status_code, 403)

    def test_reading(self):
        data = self.read().json()
        self.assertEqual(data['records']['0001'], {'name': 'Audio', 'note': '', 'place': 'Keller', 'tags': ''})
        self.assertEqual(data['records'][f'0001.dj{self.item.pk}'], {'name': 'Kabel', 'qty': '2', 'note': ''})
        self.assertNotIn('0000', data['records'])
        self.assertEqual(self.read(known=data['version']).status_code, 204)
        self.change('0001', place='Lkw')
        self.assertEqual(self.read(known=data['version']).status_code, 200)

    def test_moving_is_in_the_history_with_the_member(self):
        self.assertEqual(self.change('0001', place='Lkw 1'), {'id': '0001'})
        self.crate.refresh_from_db()
        self.assertEqual(self.crate.location.name, 'Lkw 1')
        self.assertEqual(self.last().user, self.member)
        self.assertIn('Keller → Lkw 1', self.last().comment)

    def test_a_foreign_server_is_nobody_here(self):
        self.change('0001', by='@smile:evil.example', place='Lkw')
        self.assertIsNone(self.last().user)
        self.assertIn('@smile:evil.example', self.last().comment)

    def test_places_can_be_limited(self):
        with override_settings(CRATES_MATRIX_NEW_LOCATIONS=False):
            self.assertIn('error', self.change('0001', place='Mond'))
            self.assertEqual(self.change('0001', place='keller'), {'id': '0001'})

    def test_items(self):
        new = self.change('0001.abc', 'create', name='Mikro', qty='4')['id']
        item = Item.objects.get(name='Mikro')
        self.assertEqual((new, item.quantity), (f'0001.dj{item.pk}', 4))
        self.change(new, qty='5')
        item.refresh_from_db()
        self.assertEqual(item.quantity, 5)
        for bad in ('-1', 'x', '99999999999'):
            self.assertIn('error', self.change(new, qty=bad))
        self.change(new, 'delete')
        self.assertFalse(Item.objects.filter(pk=item.pk).exists())
        self.assertIn('error', self.change('0001.odd', name='x'))

    def test_new_crates(self):
        self.assertIn('error', self.change('F000', 'create', name='Far'))
        self.assertIn('error', self.change('0001', 'create', name='Twice'))
        self.assertIn('error', self.change('0002', 'create', name='Bad tag', tags='no:such'))
        self.assertFalse(Crate.objects.filter(code='0002').exists())
        self.assertEqual(self.change('0002', 'create', name='Licht', place='Keller'), {'id': '0002'})
        self.assertEqual(list(Crate.objects.get(code='0002').responsible.all()), [self.member])

    def test_tags(self):
        tag = Tag.objects.create(scope='eva', value='camp')
        self.change('0001', tags='eva:camp')
        self.assertEqual(list(self.crate.tags.all()), [tag])
        self.assertIn('error', self.change('0001', tags='eva:nope'))
        self.assertEqual(list(self.crate.tags.all()), [tag])

    def test_crates_are_not_deleted_from_matrix(self):
        self.assertIn('error', self.change('0001', 'delete'))
        self.assertTrue(Crate.objects.filter(code='0001').exists())

    def test_photos(self):
        def send(data):
            return self.client.post('/matrix/photo/for/0001?by=@smile:c-base.org', data, content_type='image/jpeg', headers=self.auth)

        self.assertIn('error', send(b'no picture').json())
        file = BytesIO()
        Image.new('RGB', (40, 30), 'red').save(file, 'JPEG')
        id = send(file.getvalue()).json()['id']
        photo = self.crate.photos.get()
        self.assertEqual((id, photo.uploaded_by), (f'0001.djp{photo.pk}', self.member))
        self.assertEqual(self.client.get(f'/matrix/photo/{photo.pk}').status_code, 403)
        self.assertEqual(self.client.get(f'/matrix/photo/{photo.pk}', headers=self.auth).status_code, 200)
        self.change(id, 'delete')
        self.assertFalse(self.crate.photos.exists())
