// Runs both engines on the same random cubes and simulated photos. They must agree with each
// other, and an unrelated cube library (cubejs) must agree that the turns solve the cube.
//   cd tests && npm install && node engines.mjs
import fs from 'node:fs'
import Cube from 'cubejs'
import { loadEngine } from '../web/engine.js'

const load = n => loadEngine(n, fs.readFileSync(new URL(`../web/cube-${n}.wasm`, import.meta.url)))
const rust = await load('rust'), blood = await load('blood')
const LETTERS = 'URFDLB'
const NAMES = Array.from({ length: 18 }, (_, m) => LETTERS[m / 3 | 0] + ['', '2', "'"][m % 3])

let seed = 7, failed = false
const random = () => ((seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648)
const pick = n => random() * n | 0
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b)
const scramble = n => {
  const c = new Cube()
  c.move(Array.from({ length: n }, () => NAMES[pick(18)]).join(' '))
  return c
}
const stickers = c => Uint8Array.from(c.asString(), x => LETTERS.indexOf(x))

// ── Solving ───────────────────────────────────────────────────────────────────
{
  const N = 3000, counts = []
  let differ = 0
  for (let i = 0; i < N; i++) {
    const c = scramble(i < 200 ? i % 6 : 30), s = stickers(c)
    const a = rust.solve(s), b = blood.solve(s)
    if (!same(a, b)) differ++
    const moves = a.flatMap(x => x.moves)
    if (moves.length) c.move(moves.map(m => NAMES[m]).join(' '))
    if (!c.isSolved()) throw new Error(`Not solved: ${LETTERS} ${[...s]}`)
    if (i >= 200) counts.push(moves.length)
  }
  failed ||= differ > 0
  counts.sort((x, y) => x - y)
  console.log(`solve: ${N} cubes solved, engines differ on ${differ}. Turns: median ${counts[counts.length / 2 | 0]}, range ${counts[0]} to ${counts.at(-1)}`)
}

// ── Reading colours ───────────────────────────────────────────────────────────
// Each photo gets its own brightness and warmth, each sticker its own noise. Photos come in any
// order. `turn` says whether they are also at random angles.
const PAINT = [[250, 210, 20], [245, 120, 20], [10, 155, 75], [240, 240, 235], [190, 20, 40], [10, 80, 175]]
const spin = (i, t) => { for (; t; t--) i = (2 - i % 3) * 3 + (i / 3 | 0); return i }

function simulate(s, turn, noise) {
  const order = [0, 1, 2, 3, 4, 5].sort(() => random() - 0.5), rgb = new Uint8Array(162)
  order.forEach((face, p) => {
    const t = turn ? pick(4) : 0, light = 0.55 + random() * 0.5, warm = random() * 0.25
    for (let i = 0; i < 9; i++) {
      const paint = PAINT[s[face * 9 + spin(i, t)]]
      const cast = [light, light * (1 - warm * 0.4), light * (1 - warm)]
      paint.forEach((v, c) => { rgb[(p * 9 + i) * 3 + c] = Math.max(0, Math.min(255, (v + 8) * cast[c] + (random() - 0.5) * noise)) })
    }
  })
  return rgb
}

for (const [label, length, turn, noise, N] of [
  ['scrambled, photos upright', 30, false, 30, 500],
  ['scrambled, photos at any angle', 30, true, 30, 500],
  ['scrambled, any angle, very noisy', 30, true, 70, 300],
  ['3 turns from solved, upright', 3, false, 30, 300],
  ['3 turns from solved, any angle', 3, true, 30, 300],
]) {
  const loose = new Uint8Array(54).fill(255)
  let first = 0, listed = 0, unsure = 0, none = 0, differ = 0, slow = 0
  for (let i = 0; i < N; i++) {
    const s = stickers(scramble(length)), rgb = simulate(s, turn, noise)
    const t = performance.now()
    const a = rust.read(rgb, loose)
    slow = Math.max(slow, performance.now() - t)
    const b = blood.read(rgb, loose)
    if (!same(a, b)) differ++
    const at = a.cubes.findIndex(c => same([...c.stickers], [...s]))
    if (at === 0) first++
    if (at >= 0) listed++
    if (a.cubes.length > 1) unsure++
    if (!a.cubes.length) none++
  }
  failed ||= differ > 0
  const pc = n => (n / N * 100).toFixed(1) + '%'
  console.log(`read (${label}): right first ${pc(first)}, right in list ${pc(listed)}, several fit ${pc(unsure)}, none fit ${pc(none)}, engines differ on ${differ}, slowest ${slow.toFixed(0)} ms`)
}

if (failed) { console.error('The engines disagree'); process.exit(1) }
