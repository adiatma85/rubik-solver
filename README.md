# Rubik's cube from photos

Take six photos of a 3x3 cube and follow an animated, beginner-friendly solution. Everything runs in the browser; photos are never uploaded.

The work is done by one of two engines, written separately in **Rust** and **Blood** and compiled to WebAssembly. Both have the same functions and must give the same answers, so each one checks the other. Switch between them at the top of the page.

## Run it

    cd web && python3 -m http.server 8000

Then open http://localhost:8000.

## How it works

Each step has a file of the same name in `rust/src` and `blood/src`.

| File | What it does |
| --- | --- |
| `detect` | Finds the 3x3 grid of stickers in a photo |
| `warp` | Corrects for a photo taken at an angle |
| `colours` | Names all 54 colours together, and works out how each photo was turned |
| `pieces` | Knows the 20 pieces of a cube, and spots impossible cubes, such as one with a twisted corner |
| `moves` | Turns the faces |
| `solver` | The seven-stage beginner method |

The page is in `web/`: `app.js` runs it, `engine.js` talks to WebAssembly and `cube3d.js` draws the cube.

## Change it

    ./rust/build.sh                              # needs: rustup target add wasm32-unknown-unknown
    ./blood/build.sh                             # needs: Blood 0.0.26
    (cd rust && cargo test)
    (cd blood && blood test)
    (cd tests && npm install && node engines.mjs)  # compares the engines with each other and with cubejs

Commit the rebuilt `web/cube-*.wasm` files: GitHub Pages serves them as they are. Blood is pre-alpha and changes often, so expect its engine to need fixes when you update the compiler.
