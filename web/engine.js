// Loads one of the two engines. Both are WebAssembly with the same functions, so the page does
// not care which language did the work.
export const ENGINES = { rust: 'Rust', blood: 'Blood' }

export async function loadEngine(name, bytes) {
  const { instance } = await WebAssembly.instantiate(bytes ?? await (await fetch(`cube-${name}.wasm`)).arrayBuffer(), {})
  const x = instance.exports
  x.__wasm_call_ctors?.()
  const alloc = x.cube_alloc ?? x.blood_alloc
  const free = x.cube_free ?? x.blood_free

  // Copies the inputs into the engine's memory, runs `fn`, and copies the last buffer back out.
  function call(fn, inputs, outBytes, args) {
    const sizes = [...inputs.map(a => a.byteLength), outBytes].filter((n, i) => i < inputs.length || n > 0)
    const at = sizes.map(n => {
      const p = alloc(n, 16) >>> 0
      if (!p) throw new Error('The engine ran out of memory')
      return p
    })
    inputs.forEach((a, i) => new Uint8Array(x.memory.buffer).set(new Uint8Array(a.buffer, a.byteOffset, a.byteLength), at[i]))
    try {
      const value = x[fn](...args(at)) >>> 0
      const out = outBytes ? new Uint8Array(x.memory.buffer).slice(at.at(-1), at.at(-1) + outBytes) : null
      return { value, out }
    } finally {
      at.forEach((p, i) => free(p, sizes[i]))
    }
  }

  return {
    name,
    // Four corners (x, y from top left, clockwise) of the cube face, and how many stickers were seen.
    detect(img) {
      const { value, out } = call('cube_detect', [img.data], 32, ([p, o]) => [p, img.data.length, img.width, img.height, o, 8])
      return { found: value, corners: [...new Float32Array(out.buffer)] }
    },
    sample(img, corners) {
      const c = new Float32Array(corners)
      return call('cube_sample', [img.data, c], 27, ([p, q, o]) => [p, img.data.length, img.width, img.height, q, 8, o, 27]).out
    },
    read(rgb, fixed) {
      const { out } = call('cube_read', [rgb, fixed], 543, ([p, q, o]) => [p, 162, q, 54, o, 543])
      const cubes = []
      for (let n = 0; n < out[1]; n++) {
        const s = 63 + n * 60
        cubes.push({ stickers: out.slice(s, s + 54), turns: [...out.slice(s + 54, s + 60)] })
      }
      return { status: out[0], changed: out[2], colours: out.slice(3, 57), faces: [...out.slice(57, 63)], cubes }
    },
    fault: stickers => call('cube_fault', [stickers], 0, ([p]) => [p, 54]).value,
    // A list of steps: { stage, kind, a, b, moves }.
    solve(stickers) {
      const { value, out } = call('cube_solve', [stickers], 4096, ([p, o]) => [p, 54, o, 4096])
      const steps = []
      for (let i = 0; i < value; i++) {
        if (out[i] === 250) { steps.push({ stage: out[i + 1], kind: out[i + 2], a: out[i + 3], b: out[i + 4], moves: [] }); i += 4 }
        else steps.at(-1).moves.push(out[i])
      }
      return steps
    },
  }
}
