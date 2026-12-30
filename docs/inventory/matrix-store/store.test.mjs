import test from 'node:test'
import assert from 'node:assert/strict'
import { Store, seal, open, index, search } from './store.mjs'
const op = (dev, seq, at, id, set, level = 50) => ({ dev, seq, at, id, set, level })
const mix = a => a.map(x => [Math.random(), x]).sort((x, y) => x[0] - y[0]).map(x => x[1])
const all = ops => { const s = new Store(); ops.forEach(o => s.apply(o)); return s }
const random = n => { const q = {}; return Array.from({ length: n }, () => { const d = 'd' + (Math.random() * 5 | 0); q[d] = (q[d] || 0) + 1
  return op(d, q[d], Math.random() * 40 | 0, 'c' + (Math.random() * 9 | 0), { [['place', 'name', 'deleted'][Math.random() * 3 | 0]]: Math.random() < .3 ? '' : 'v' + (Math.random() * 99 | 0) }) }) }
test('any order and duplicates give the same result', () => { for (let i = 0; i < 300; i++) { const o = random(60); assert.deepEqual(all(mix([...o, ...mix(o).slice(0, 20)])).view(), all(o).view()) } })
test('snapshot plus late and repeated changes equals the full log', () => { for (let i = 0; i < 300; i++) { const o = mix(random(60)); const { file, info } = seal(all(o.slice(0, 35)).save()); const s = Store.load(open(file, info)); mix([...o.slice(35), ...o.slice(10, 20)]).forEach(x => s.apply(x)); assert.deepEqual(s.view(), all(o).view()) } })
test('two offline moves: the later scan wins', () => assert.equal(all([op('b', 1, 20, 'c', { place: 'Truck' }), op('a', 1, 10, 'c', { place: 'Shelf' })]).view().c.place, 'Truck'))
test('a member can move but not rename or delete', () => assert.deepEqual(all([op('a', 1, 1, 'c', { name: 'Sound' }), op('m', 1, 2, 'c', { name: 'x', deleted: true, place: 'Hall' }, 0)]).view(), { c: { name: 'Sound', place: 'Hall' } }))
test('a missing change is noticed', () => { const s = all([op('a', 1, 1, 'c', { place: 'x' }), op('a', 3, 3, 'c', { place: 'z' })]); assert.deepEqual(s.gaps(), ['a']); s.apply(op('a', 2, 2, 'c', { place: 'y' })); assert.deepEqual(s.gaps(), []) })
test('an altered snapshot is refused', () => { const { file, info } = seal(new Store().save()); file[3] ^= 1; assert.throws(() => open(file, info)) })
test('search finds an item by its own and its crate name', () => { const s = all([op('a', 1, 1, 'c', { name: 'Video crate' }), op('a', 2, 2, 'i', { name: 'HDMI cable', crate: 'c' })]); assert.equal(search(index(s), 'hdmi video')[0].id, 'i') })
