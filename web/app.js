import { ENGINES, loadEngine } from './engine.js'
import { Cube3D, PAINT } from './cube3d.js'

const $ = id => document.getElementById(id)
const COLOURS = ['yellow', 'orange', 'green', 'white', 'red', 'blue']
const LETTERS = 'URFDLB'
const SIDE_NAMES = ['Top', 'Right side', 'Front', 'Bottom', 'Left side', 'Back']
const LOOSE = 255

// The order to photograph the sides in. Followed exactly, every photo is already the right way up.
const SHOTS = [
  [2, 'Yellow on top'], [1, 'Yellow on top'], [5, 'Yellow on top'],
  [4, 'Yellow on top'], [0, 'Green at the bottom'], [3, 'Green at the top'],
]

const STAGES = [
  ['White cross', 'Bring the four white edges to the bottom, each matching the side it touches.'],
  ['White corners', 'Drop the four white corners in. That finishes the whole bottom layer.'],
  ['Middle layer', 'Slot in the four edges that have no yellow. Two layers are now done.'],
  ['Yellow cross', 'Flip the top edges until yellow makes a cross.'],
  ['Match the cross', 'Move the cross edges round until each matches its side.'],
  ['Place the corners', 'Move the yellow corners to where they belong, even if twisted.'],
  ['Twist the corners', 'Twist each corner in place until the cube is solved.'],
]

// What each kind of step is doing. `a` and `b` are the colours of the sides involved.
const EXPLAIN = {
  1: a => `Bring the white and ${a} edge to the bottom, next to the ${a} centre. There is no recipe here: find the edge, then steer it home without disturbing the white edges already placed.`,
  2: (a, b) => `This white corner also has ${a} and ${b}, so it belongs between those two sides. Turn the top until it is above that gap, then repeat R U R' U' with ${a} as the front until it drops in.`,
  3: (a, b) => `No white corner is left on top, but one is stuck in the wrong place at the bottom. One R U R' between ${a} and ${b} lifts it out.`,
  4: (a, b) => `Turn the top until this edge matches the ${a} centre. Its other colour is ${b}, to the right, so send it right: U R U' R' U' F' U F with ${a} as the front.`,
  5: (a, b) => `Turn the top until this edge matches the ${a} centre. Its other colour is ${b}, to the left, so send it left: U' L' U L U F U' F' with ${a} as the front.`,
  6: (a, b) => `Every edge on top has yellow, but one in the middle layer is still wrong. Use the same recipe between ${a} and ${b} to push it out to the top.`,
  7: () => `Only the yellow centre is showing, with no yellow edges. F R U R' U' F' turns two of them up.`,
  8: a => `The yellow edges make an L. Hold it at the back and left, so ${a} is the front, and do F R U R' U' F'.`,
  9: a => `The yellow edges make a line. Hold it left to right, so ${a} is the front, and do F R U R' U' F'. That completes the cross.`,
  10: a => `The cross edges are in the wrong order. With ${a} as the front, R U R' U R U2 R' moves three of them round and leaves the fourth alone.`,
  11: () => 'The edges are now in the right order. Turn the top until they all match their sides.',
  12: (a, b) => `The corner between ${a} and ${b} is already in its place. Keep it at the front right and move the other three round with U R U' L' U R' U' L.`,
  13: () => `No yellow corner is in its place yet. U R U' L' U R' U' L from any side puts one right.`,
  14: (a, b) => `Bring a twisted corner to the gap between ${a} and ${b} by turning only the top. Then repeat R' D' R D until its yellow faces up. The rest will look broken, but it comes back.`,
  15: () => 'Every corner is the right way up. One last turn of the top.',
}

// A cube to play with before any photos arrive.
const SAMPLE = [6, 13, 1, 9, 5, 16, 3, 10, 8, 12, 2, 15, 7, 17, 4, 0, 11, 5, 14, 6]

const cube = new Cube3D($('scene'), $('cube'))
const photos = Array(6).fill(null)
let engine, fixed = new Uint8Array(54).fill(LOOSE)
let reading = null, choice = 0

// ── Player ────────────────────────────────────────────────────────────────────
let states = [], turns = [], steps = [], at = 0, playing = false, motion = null

const turnName = m => LETTERS[m / 3 | 0] + ['', '2', "'"][m % 3]
const spoken = m => `${SIDE_NAMES[m / 3 | 0]}, ${['clockwise', 'half turn', 'anticlockwise'][m % 3]}`

// Turns made with CSS geometry in mind: sticker `i` of `s` moves to `dest`.
const RINGS = [
  [18, 19, 20, 36, 37, 38, 45, 46, 47, 9, 10, 11], [20, 23, 26, 2, 5, 8, 51, 48, 45, 29, 32, 35],
  [6, 7, 8, 9, 12, 15, 29, 28, 27, 44, 41, 38], [24, 25, 26, 15, 16, 17, 51, 52, 53, 42, 43, 44],
  [18, 21, 24, 27, 30, 33, 53, 50, 47, 0, 3, 6], [2, 1, 0, 36, 39, 42, 33, 34, 35, 17, 14, 11],
]
function turned(s, m) {
  const f = m / 3 | 0
  for (let n = 0; n <= m % 3; n++) {
    const next = s.slice()
    for (let i = 0; i < 9; i++) next[f * 9 + [2, 5, 8, 1, 4, 7, 0, 3, 6][i]] = s[f * 9 + i]
    RINGS[f].forEach((from, i) => { next[RINGS[f][(i + 3) % 12]] = s[from] })
    s = next
  }
  return s
}

function load(stickers, source) {
  stop()
  steps = engine.solve(stickers)
  states = [stickers]
  turns = []
  steps.forEach((step, n) => {
    step.start = turns.length
    for (const m of step.moves) {
      turns.push({ m, step: n })
      states.push(turned(states.at(-1), m))
    }
  })
  $('source').textContent = `${source}: ${turns.length} turns`
  $('scrub').max = turns.length
  $('stage-list').replaceChildren(...STAGES.map(([name, goal], i) => {
    const mine = steps.filter(s => s.stage === i + 1)
    const count = mine.reduce((n, s) => n + s.moves.length, 0)
    const b = Object.assign(document.createElement('button'), { disabled: !count })
    b.append(
      Object.assign(document.createElement('strong'), { textContent: `${i + 1}. ${name}` }),
      Object.assign(document.createElement('span'), { textContent: goal }),
      Object.assign(document.createElement('em'), { textContent: count ? `${count} turns` : 'Already done' }))
    b.onclick = () => { stop(); show(mine[0].start); $('player').scrollIntoView({ block: 'nearest', behavior: 'smooth' }) }
    const li = document.createElement('li')
    li.append(b)
    return li
  }))
  show(0)
}

// Shows the cube after `n` turns, and explains the turn that comes next.
function show(n) {
  n = Math.min(n, turns.length)
  at = n
  cube.rest()
  cube.paint(states[n])
  $('scrub').value = n
  $('back').disabled = n === 0
  $('next').disabled = n === turns.length
  const turn = turns[n]
  $('play').disabled = !turns.length
  $('play').textContent = playing ? 'Pause' : turn || !turns.length ? 'Play' : 'Play again'
  const step = turn && steps[turn.step]
  ;[...$('stage-list').querySelectorAll('button')].forEach((b, i) => b.toggleAttribute('aria-current', step?.stage === i + 1))
  if (!step) {
    $('stage-title').textContent = turns.length ? 'Solved' : 'This cube is already solved'
    $('explain').textContent = turns.length ? 'Every side is one colour.' : 'There is nothing to do.'
    $('recipe').replaceChildren()
    $('spoken').textContent = ''
    return
  }
  $('stage-title').textContent = `${step.stage}. ${STAGES[step.stage - 1][0]}`
  $('explain').textContent = EXPLAIN[step.kind](COLOURS[step.a], COLOURS[step.b])
  $('recipe').replaceChildren(...step.moves.map((m, i) => {
    const b = Object.assign(document.createElement('button'), { textContent: turnName(m), title: spoken(m) })
    b.className = step.start + i < n ? 'past' : step.start + i === n ? 'on' : ''
    b.onclick = () => { stop(); show(step.start + i) }
    return b
  }))
  $('spoken').textContent = `Next: ${spoken(turn.m)}`
}

// Animates one turn. `way` is 1 for forwards, -1 for backwards.
function go(way) {
  if (motion) finish()
  const i = way > 0 ? at : at - 1
  if (!turns[i]) return stop()
  const time = matchMedia('(prefers-reduced-motion: reduce)').matches ? 0 : +$('speed').value * (turns[i].m % 3 === 1 ? 1.3 : 1) * 0.75
  const start = performance.now()
  motion = { target: at + way }
  if (way < 0) cube.paint(states[i])
  const frame = now => {
    const t = time ? Math.min(1, (now - start) / time) : 1
    const eased = t * t * (3 - 2 * t)
    cube.pose(turns[i].m, way > 0 ? eased : 1 - eased)
    if (t < 1) motion.frame = requestAnimationFrame(frame)
    else {
      finish()
      if (playing) {
        if (at === turns.length) stop()
        else motion = { target: at, timer: setTimeout(() => { motion = null; go(1) }, +$('speed').value * 0.35) }
      }
    }
  }
  motion.frame = requestAnimationFrame(frame)
}

function finish() {
  if (!motion) return
  cancelAnimationFrame(motion.frame)
  clearTimeout(motion.timer)
  const { target, done } = motion
  motion = null
  if (done) done()
  else show(target)
}

function stop() {
  playing = false
  if (motion) finish()
  else if (states.length) show(at)
}

// Scrambles a solved cube on screen, then plays the solution. Any control skips the scrambling.
let shuffled = null
$('shuffle').onclick = () => {
  stop()
  let s = Uint8Array.from({ length: 54 }, (_, i) => i / 9 | 0)
  const moves = []
  while (moves.length < 25) {
    const m = Math.random() * 18 | 0
    // Turning the same side twice running would waste a turn.
    if (!moves.length || (m / 3 | 0) !== (moves.at(-1) / 3 | 0)) moves.push(m)
  }
  const path = [s]
  for (const m of moves) path.push(s = turned(s, m))
  motion = { done: () => { shuffled = s; load(s, 'Shuffled cube') } }
  if (matchMedia('(prefers-reduced-motion: reduce)').matches) return finish()

  $('source').textContent = 'Shuffling…'
  $('stage-title').textContent = 'Shuffling'
  $('explain').textContent = `${moves.length} random turns.`
  $('recipe').replaceChildren()
  $('spoken').textContent = ''
  $('scrub').value = 0
  $('play').textContent = 'Play'
  for (const id of ['play', 'next']) $(id).disabled = false
  const start = performance.now(), time = 120
  let drawn = -1
  const frame = now => {
    const n = Math.floor(Math.max(0, now - start) / time)
    if (n >= moves.length) {
      finish()
      playing = true
      $('play').textContent = 'Pause'
      return go(1)
    }
    if (n !== drawn) {
      cube.rest()
      cube.paint(path[n])
      drawn = n
    }
    cube.pose(moves[n], (now - start) / time % 1)
    motion.frame = requestAnimationFrame(frame)
  }
  motion.frame = requestAnimationFrame(frame)
}

$('play').onclick = () => {
  if (playing) return stop()
  if (motion) finish()
  if (at === turns.length) show(0)
  playing = true
  $('play').textContent = 'Pause'
  go(1)
}
$('next').onclick = () => { const was = playing; playing = false; if (was) stop(); else go(1) }
$('back').onclick = () => { playing = false; go(-1) }
$('scrub').oninput = e => { const n = +e.target.value; stop(); show(n) }
$('flip').onclick = () => {
  const back = $('flip').textContent === 'See the back'
  cube.look(back ? 28 : -28, back ? 144 : -36)
  $('flip').textContent = back ? 'See the front' : 'See the back'
}
addEventListener('keydown', e => {
  if ($('editor').open || /INPUT|SELECT/.test(e.target.tagName)) return
  if (e.key === 'ArrowRight') $('next').click()
  else if (e.key === 'ArrowLeft') $('back').click()
})

// ── Photos ────────────────────────────────────────────────────────────────────
function shrink(image, longest) {
  const k = Math.min(1, longest / Math.max(image.width, image.height))
  const c = document.createElement('canvas')
  c.width = Math.round(image.width * k)
  c.height = Math.round(image.height * k)
  const g = c.getContext('2d', { willReadFrequently: true })
  g.imageSmoothingQuality = 'high'
  g.drawImage(image, 0, 0, c.width, c.height)
  return c
}

async function addPhoto(slot, file) {
  const image = await createImageBitmap(file)
  // Halving first keeps a large photo from turning to noise when it is made small.
  const big = shrink(image, 1280)
  const small = shrink(shrink(big, 640), 320)
  const pixels = small.getContext('2d').getImageData(0, 0, small.width, small.height)
  const { found, corners } = engine.detect(pixels)
  const w = small.width, h = small.height, r = Math.min(w, h) * 0.3
  photos[slot] = {
    big, pixels, found: found > 0,
    corners: found ? corners : [w / 2 - r, h / 2 - r, w / 2 + r, h / 2 - r, w / 2 + r, h / 2 + r, w / 2 - r, h / 2 + r],
  }
  fixed.fill(LOOSE, slot * 9, slot * 9 + 9)
}

async function addFiles(files, slot) {
  const free = slot === undefined ? photos.flatMap((p, i) => p ? [] : [i]) : [slot]
  const list = [...files].slice(0, free.length)
  const failed = []
  say(list.length ? 'Looking for the cube…' : 'All six photos are in. Choose one to replace it, or start over.')
  for (const [n, file] of list.entries()) {
    try { await addPhoto(free[n], file) } catch { failed.push(file.name ?? 'A photo') }
  }
  if (list.length) refresh()
  if (failed.length) say(`This browser could not open ${failed.join(', ')}. Try saving it as a JPEG.`)
}

function say(text) { $('status').textContent = text }

// Works out the cube again after any change to the photos.
function refresh() {
  reading = null
  $('choices').hidden = true
  $('clear').hidden = !photos.some(Boolean)
  const missing = photos.filter(p => !p).length
  if (missing) {
    say(missing < 6 ? `${6 - missing} of 6 photos added.` : '')
  } else {
    const rgb = new Uint8Array(162)
    photos.forEach((p, i) => rgb.set(engine.sample(p.pixels, p.corners), i * 27))
    reading = engine.read(rgb, fixed)
    choice = 0
    explainReading()
  }
  drawSlots()
}

// A cube with one twisted corner needs one twisted back, and any corner will do: take the top one
// at the front right. Returns the cube after that, and which way the corner has to go.
function untwist(stickers) {
  const [top, right, front] = [8, 9, 20]
  const way = (word, a, b, c) => {
    const s = stickers.slice()
    s[top] = stickers[a]; s[right] = stickers[b]; s[front] = stickers[c]
    return { word, stickers: s, shows: [s[top], s[right], s[front]].map(c => COLOURS[c]) }
  }
  return [way('clockwise', front, top, right), way('anticlockwise', right, front, top)].find(w => !engine.fault(w.stickers))
}

// Plays the solution of the chosen cube, once its corner is twisted back if it has to be.
function loadReading() {
  const { stickers } = reading.cubes[choice]
  if (reading.status !== 3) return load(stickers, 'Your cube')
  const { word, stickers: mended, shows: [top, right, front] } = untwist(stickers)
  say(`${reading.cubes.length > 1 ? 'Choose the cube that matches yours. ' : ''}One corner of your cube is twisted in its place, so no turns can solve it. `
    + `Hold it with yellow on top and green at the front. Twist the top corner at the front right a third of a turn ${word}, by hand, `
    + `until it shows ${top} on top, ${front} at the front and ${right} on the right. Then press Play.`)
  load(mended, 'Your cube, corner twisted back')
}

function explainReading() {
  shuffled = null
  const lost = photos.filter(p => !p.found).length
  const several = reading.cubes.length > 1
  if (several) drawChoices()
  $('choices').hidden = !several
  if (reading.status === 3) return loadReading()
  if (reading.status === 0) {
    say(several
      ? `These photos fit ${reading.cubes.length} different cubes. Choose the one that matches yours: yellow is the top square, green the one below it.`
      : reading.changed ? `Solved. ${reading.changed} stickers were hard to tell apart, so check that the cube matches yours.` : 'Got it. Check that the cube matches yours, then press Play.')
    loadReading()
    return
  }
  const count = Array(6).fill(0)
  reading.colours.forEach(c => count[c]++)
  const off = count.flatMap((n, c) => n === 9 ? [] : [`${n} ${COLOURS[c]}`])
  say(lost ? `The cube was not found in ${lost === 1 ? 'one photo' : `${lost} photos`}. Open it and drag the corners into place.`
    : off.length ? `Each colour should appear 9 times, but there are ${off.join(' and ')}. Open a photo to fix its colours.`
    : reading.status === 2 ? 'Two photos seem to show the same side. Replace one of them.'
    : 'No real cube has these stickers, so at least one colour is wrong. Open each photo and compare it with your cube.')
}

function drawChoices() {
  $('choices').replaceChildren(...reading.cubes.map((c, n) => {
    const b = document.createElement('button')
    b.setAttribute('aria-pressed', n === choice)
    b.setAttribute('aria-label', `Possible cube ${n + 1}`)
    const net = document.createElement('div')
    net.className = 'net'
    // An unfolded cube: left, front, right and back in a row, top and bottom around the front.
    const origin = [[3, 0], [6, 3], [3, 3], [3, 6], [0, 3], [9, 3]]
    c.stickers.forEach((colour, i) => {
      const [x, y] = origin[i / 9 | 0], s = document.createElement('i')
      s.style.cssText = `background:${PAINT[colour]};grid-column:${x + i % 3 + 1};grid-row:${y + ((i % 9) / 3 | 0) + 1}`
      net.append(s)
    })
    b.append(net)
    b.onclick = () => { choice = n; drawChoices(); loadReading() }
    return b
  }))
}

// The point (u, v) of a face, from 0 to 3 each way, in a photo with these corners.
function project(c, u, v) {
  const [x0, y0, x1, y1, x2, y2, x3, y3] = c
  const dx1 = x1 - x2, dx2 = x3 - x2, dx3 = x0 - x1 + x2 - x3, dy1 = y1 - y2, dy2 = y3 - y2, dy3 = y0 - y1 + y2 - y3
  const d = dx1 * dy2 - dx2 * dy1, g = (dx3 * dy2 - dx2 * dy3) / d, h = (dx1 * dy3 - dx3 * dy1) / d
  const s = u / 3, t = v / 3, w = g * s + h * t + 1
  return [((x1 - x0 + g * x1) * s + (x3 - x0 + h * x3) * t + x0) / w, ((y1 - y0 + g * y1) * s + (y3 - y0 + h * y3) * t + y0) / w]
}
const cell = (c, i, pad) => {
  const u = i % 3, v = i / 3 | 0
  return [[u + pad, v + pad], [u + 1 - pad, v + pad], [u + 1 - pad, v + 1 - pad], [u + pad, v + 1 - pad]].map(([a, b]) => project(c, a, b))
}

function drawSlots() {
  $('slots').replaceChildren(...SHOTS.map(([face, hint], n) => {
    const p = photos[n], b = document.createElement('button')
    if (p) {
      // Crop to the cube, and mark each sticker with the colour it was read as.
      const c = document.createElement('canvas'), g = c.getContext('2d')
      c.width = c.height = 300
      const xs = p.corners.filter((_, i) => i % 2 === 0), ys = p.corners.filter((_, i) => i % 2)
      const k = p.big.width / p.pixels.width
      const mx = (Math.min(...xs) + Math.max(...xs)) / 2, my = (Math.min(...ys) + Math.max(...ys)) / 2
      const r = Math.max(Math.max(...xs) - Math.min(...xs), Math.max(...ys) - Math.min(...ys)) * 0.6
      g.drawImage(p.big, (mx - r) * k, (my - r) * k, r * 2 * k, r * 2 * k, 0, 0, 300, 300)
      if (reading) for (let i = 0; i < 9; i++) {
        const [x, y] = project(p.corners, i % 3 + 0.5, (i / 3 | 0) + 0.5)
        g.beginPath()
        g.arc((x - mx + r) / r * 150, (y - my + r) / r * 150, 17, 0, 7)
        g.fillStyle = PAINT[reading.colours[n * 9 + i]]
        g.fill()
        g.lineWidth = 5
        g.strokeStyle = '#10131a'
        g.stroke()
      }
      b.append(c)
      b.classList.toggle('bad', !p.found)
      b.setAttribute('aria-label', `Photo ${n + 1}${reading ? `, ${COLOURS[reading.faces[n]]} side` : ''}. Check or replace`)
      b.onclick = () => openEditor(n)
    } else {
      const chip = document.createElement('i')
      chip.style.background = PAINT[face]
      b.append(chip, `${COLOURS[face][0].toUpperCase()}${COLOURS[face].slice(1)} centre`, Object.assign(document.createElement('small'), { textContent: hint }))
      b.onclick = () => $('files').click()
    }
    const li = document.createElement('li')
    li.append(b)
    return li
  }))
}

$('files').onchange = e => { addFiles(e.target.files); e.target.value = '' }
$('example').onclick = async () => {
  photos.fill(null)
  fixed.fill(LOOSE)
  try {
    addFiles(await Promise.all([1, 2, 3, 4, 5, 6].map(async n => (await fetch(`example/${n}.jpg`)).blob())))
  } catch { say('The example photos could not be loaded.') }
}
$('clear').onclick = () => { shuffled = null; photos.fill(null); fixed.fill(LOOSE); refresh(); sample() }
for (const type of ['dragover', 'dragleave', 'drop']) addEventListener(type, e => {
  e.preventDefault()
  $('photos').classList.toggle('over', type === 'dragover')
  if (type === 'drop' && e.dataTransfer.files.length) addFiles(e.dataTransfer.files)
})

// ── Photo editor ──────────────────────────────────────────────────────────────
let editing = 0, chosen = -1

function openEditor(n) {
  editing = n
  chosen = -1
  const { big } = photos[n], c = $('photo')
  c.width = big.width
  c.height = big.height
  c.getContext('2d').drawImage(big, 0, 0)
  $('overlay').setAttribute('viewBox', `0 0 ${photos[n].pixels.width} ${photos[n].pixels.height}`)
  drawEditor()
  if (!$('editor').open) $('editor').showModal()
}

function drawEditor() {
  const p = photos[editing], unit = Math.max(p.pixels.width, p.pixels.height) / 320
  const svg = (tag, attrs) => {
    const el = document.createElementNS('http://www.w3.org/2000/svg', tag)
    for (const [k, v] of Object.entries(attrs)) el.setAttribute(k, v)
    return el
  }
  const parts = [svg('polygon', { class: 'edge', points: p.corners.join(' '), 'stroke-width': 1.5 * unit })]
  for (let i = 0; i < 9; i++) {
    const colour = reading ? PAINT[reading.colours[editing * 9 + i]] : 'transparent'
    const el = svg('polygon', { class: `cell${i === chosen ? ' on' : ''}`, points: cell(p.corners, i, 0.3).join(' '), fill: colour, 'stroke-width': (i === chosen ? 3 : 1.2) * unit })
    el.onclick = () => { chosen = i; drawEditor() }
    parts.push(el)
  }
  for (let k = 0; k < 4; k++) parts.push(svg('circle', { class: 'corner', 'data-k': k, cx: p.corners[k * 2], cy: p.corners[k * 2 + 1], r: 9 * unit, 'stroke-width': 1.5 * unit }))
  $('overlay').replaceChildren(...parts)
  $('palette').replaceChildren(...COLOURS.map((name, c) => {
    const b = Object.assign(document.createElement('button'), { textContent: name, disabled: chosen < 0 || !reading })
    b.style.background = PAINT[c]
    b.onclick = () => { fixed[editing * 9 + chosen] = c; refresh(); drawEditor() }
    return b
  }))
}

let drag = null
$('overlay').addEventListener('pointerdown', e => {
  if (e.target.dataset.k === undefined) return
  drag = +e.target.dataset.k
  $('overlay').setPointerCapture(e.pointerId)
})
$('overlay').addEventListener('pointermove', e => {
  if (drag === null) return
  const p = photos[editing], m = $('overlay').getScreenCTM().inverse(), q = new DOMPoint(e.clientX, e.clientY).matrixTransform(m)
  p.corners[drag * 2] = Math.max(0, Math.min(p.pixels.width, q.x))
  p.corners[drag * 2 + 1] = Math.max(0, Math.min(p.pixels.height, q.y))
  drawEditor()
})
for (const end of ['pointerup', 'pointercancel']) $('overlay').addEventListener(end, () => {
  if (drag === null) return
  drag = null
  photos[editing].found = true
  refresh()
  drawEditor()
})
$('done').onclick = () => $('editor').close()
$('replace').onchange = async e => {
  const { files } = e.target
  await addFiles(files, editing)
  e.target.value = ''
  openEditor(editing)
}

// ── Start ─────────────────────────────────────────────────────────────────────
function sample() {
  let s = Uint8Array.from({ length: 54 }, (_, i) => i / 9 | 0)
  for (const m of SAMPLE) s = turned(s, m)
  load(s, 'Sample cube')
}

async function useEngine(name) {
  engine = await loadEngine(name)
  document.querySelector(`#engines [value=${name}]`).checked = true
  try { localStorage.engine = name } catch {}
  if (motion) finish()
  if (shuffled) load(shuffled, 'Shuffled cube')
  else if (photos.some(Boolean)) refresh()
  else sample()
}
$('engines').onchange = e => useEngine(e.target.value).catch(() => say(`The ${ENGINES[e.target.value]} engine could not be loaded.`))

drawSlots()
let first = 'rust'
try { if (localStorage.engine in ENGINES) first = localStorage.engine } catch {}
useEngine(first).catch(() => say('The solver could not be loaded. Check your connection and reload.'))
