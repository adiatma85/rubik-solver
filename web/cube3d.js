// Draws the cube with CSS 3D. x points right, y up, z towards you.
export const PAINT = ['#ffd500', '#ff5800', '#00a24b', '#ffffff', '#c41230', '#1272e8']

// Where sticker `i` sits: which small cube, and which way it faces.
function place(i) {
  const f = i / 9 | 0, r = (i % 9) / 3 | 0, c = i % 3
  return [
    { at: [c - 1, 1, r - 1], side: 0 }, { at: [1, 1 - r, 1 - c], side: 1 }, { at: [c - 1, 1 - r, 1], side: 2 },
    { at: [c - 1, -1, 1 - r], side: 3 }, { at: [-1, 1 - r, c - 1], side: 4 }, { at: [1 - c, 1 - r, -1], side: 5 },
  ][f]
}

const OUT = ['rotateX(90deg)', 'rotateY(90deg)', '', 'rotateX(-90deg)', 'rotateY(-90deg)', 'rotateY(180deg)']
// For each face: the axis it turns about, which layer it is, and the CSS direction of clockwise.
const AXIS = [['Y', 1, 1, -1], ['X', 0, 1, 1], ['Z', 2, 1, 1], ['Y', 1, -1, 1], ['X', 0, -1, -1], ['Z', 2, -1, -1]]

export class Cube3D {
  constructor(scene, root) {
    this.root = root
    this.stickers = []
    this.cubies = []
    const byPlace = new Map()
    for (let x = -1; x <= 1; x++) for (let y = -1; y <= 1; y++) for (let z = -1; z <= 1; z++) {
      const el = document.createElement('div')
      el.className = 'cubie'
      const faces = OUT.map(turn => {
        const b = document.createElement('b')
        b.style.transform = `${turn} translateZ(calc(var(--s) / 2))`
        return el.appendChild(b)
      })
      root.append(el)
      const cubie = { at: [x, y, z], el, faces, home: `translate3d(calc(var(--s) * ${x}), calc(var(--s) * ${-y}), calc(var(--s) * ${z}))` }
      this.cubies.push(cubie)
      byPlace.set(cubie.at.join(), cubie)
    }
    for (let i = 0; i < 54; i++) {
      const { at, side } = place(i)
      this.stickers.push(byPlace.get(at.join()).faces[side].appendChild(document.createElement('i')))
    }
    this.look(-28, -36)
    this.rest()

    let from = null
    scene.addEventListener('pointerdown', e => { from = [e.clientX, e.clientY, this.tilt, this.pan]; scene.setPointerCapture(e.pointerId) })
    scene.addEventListener('pointermove', e => {
      if (from) this.look(Math.max(-80, Math.min(80, from[2] - (e.clientY - from[1]) * 0.5)), from[3] + (e.clientX - from[0]) * 0.5)
    })
    for (const end of ['pointerup', 'pointercancel']) scene.addEventListener(end, () => { from = null })
  }

  look(tilt, pan) {
    this.tilt = tilt
    this.pan = pan
    this.root.style.transform = `rotateX(${tilt}deg) rotateY(${pan}deg)`
  }

  paint(colours) {
    this.stickers.forEach((s, i) => { s.style.background = PAINT[colours[i]] })
  }

  rest() {
    for (const c of this.cubies) c.el.style.transform = c.home
  }

  // Shows turn `m` part way through: `t` runs from 0 to 1.
  pose(m, t) {
    const [axis, n, layer, way] = AXIS[m / 3 | 0]
    const angle = way * [90, 180, -90][m % 3] * t
    for (const c of this.cubies) if (c.at[n] === layer) c.el.style.transform = `rotate${axis}(${angle}deg) ${c.home}`
  }
}
