// Proof of concept: an inventory kept only in an end-to-end encrypted Matrix room.
// Changes are small encrypted events ("ops"). A snapshot is one encrypted file attachment.
// No homeserver is involved here: Megolm and the network are left out, the rest is real.
import { createCipheriv, createDecipheriv, createHash, randomBytes } from 'node:crypto'
import { gzipSync, gunzipSync } from 'node:zlib'

// Level each field needs. Checked by every reader, because the server cannot see inside events.
export const NEED = { place: 0, holder: 0, name: 50, qty: 50, crate: 50, tags: 50, deleted: 50 }
const newer = (a, b) => a[0] !== b[0] ? a[0] > b[0] : a[1] > b[1]

export class Store {
  constructor() { this.rec = new Map(); this.seen = {} }
  // op: {dev, seq, at, level, id, set:{field:value}}. `level` stands for the sender's power level.
  apply(op) {
    const s = this.seen[op.dev] ??= { upto: 0, extra: [] }
    if (op.seq <= s.upto || s.extra.includes(op.seq)) return false
    s.extra.push(op.seq)
    while (s.extra.includes(s.upto + 1)) { s.upto++; s.extra.splice(s.extra.indexOf(s.upto), 1) }
    let r = this.rec.get(op.id)
    for (const [f, v] of Object.entries(op.set)) {
      if (!(f in NEED) || op.level < NEED[f]) continue
      if (!r) this.rec.set(op.id, r = {})
      const c = [op.at, `${op.dev}:${op.seq}`]
      if (!r[f] || newer(c, r[f][1])) r[f] = [v, c]
    }
    return true
  }
  // A sequence number that is still missing means a change has not arrived yet.
  gaps() { return Object.entries(this.seen).filter(([, s]) => s.extra.length).map(([d]) => d) }
  view() { return Object.fromEntries([...this.rec].sort(([a], [b]) => a < b ? -1 : 1).filter(([, r]) => !r.deleted?.[0]).map(([id, r]) => [id, Object.fromEntries(Object.keys(r).sort().map(f => [f, r[f][0]]))])) }
  save() { return gzipSync(JSON.stringify({ v: 1, seen: this.seen, rec: [...this.rec] })) }
  static load(buf) { const j = JSON.parse(gunzipSync(buf)), s = new Store(); s.seen = j.seen; s.rec = new Map(j.rec); return s }
}
// Same scheme as Matrix encrypted attachments: AES-256-CTR plus SHA-256 of the ciphertext.
export function seal(plain) {
  const key = randomBytes(32), iv = Buffer.concat([randomBytes(8), Buffer.alloc(8)])
  const c = createCipheriv('aes-256-ctr', key, iv), file = Buffer.concat([c.update(plain), c.final()])
  return { file, info: { key, iv, hash: createHash('sha256').update(file).digest('hex') } }
}
export function open(file, { key, iv, hash }) {
  if (createHash('sha256').update(file).digest('hex') !== hash) throw new Error('snapshot was altered')
  const d = createDecipheriv('aes-256-ctr', key, iv); return Buffer.concat([d.update(file), d.final()])
}
export const search = (docs, q) => { const w = q.toLowerCase().split(/\s+/); return docs.filter(d => w.every(x => d.t.includes(x))) }
export const index = s => { const v = s.view(); return Object.entries(v).map(([id, r]) => ({ id, r, t: [id, r.name, r.place, r.tags, v[r.crate]?.name].filter(Boolean).join(' ').toLowerCase() })) }
