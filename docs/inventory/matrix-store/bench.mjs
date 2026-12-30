import { Store, seal, open, index, search } from './store.mjs'
const W = 'hdmi cable projector mixer truss clamp router switch fibre adapter lamp stand tape drill solder camera lens tripod speaker radio'.split(' '), pick = () => W[Math.random() * W.length | 0]
const med = f => { const t = []; for (let i = 0; i < 7; i++) { const a = performance.now(); f(); t.push(performance.now() - a) } return t.sort((a, b) => a - b)[3].toFixed(1) + ' ms' }
for (const n of [500, 5000, 20000]) {
  const s = new Store(); let q = 0; const put = (id, set) => s.apply({ dev: 'DEVICE' + q % 30, seq: (q / 30 | 0) + 1, at: 1798600000000 + q++ * 997, level: 50, id, set })
  for (let c = 0; c < n; c++) { const id = c.toString(16).padStart(4, '0'); put(id, { name: `${pick()} ${pick()} ${c}`, place: 'Shelf ' + c % 60, tags: 'eva:40c3' }); for (let i = 0; i < 10; i++) put(`${id}.${i}`, { name: `${pick()} ${pick()} ${Math.random() * 1e4 | 0}`, qty: 1 + i, crate: id }) }
  const { file, info } = seal(s.save()); let t, d
  console.log(JSON.stringify({ crates: n, items: n * 10, snapshotKB: Math.round(file.length / 1024), as64KBevents: Math.ceil(file.length * 4 / 3 / 45000), decryptAndLoad: med(() => t = Store.load(open(file, info))), buildIndex: med(() => d = index(t)), search: med(() => search(d, 'hdmi truss')) }))
}
