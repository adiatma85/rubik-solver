//! Finding the nine stickers of a cube face in a photo.
//!
//! 1. Mark every pixel where the colour changes sharply. In some tries also mark faint dark lines:
//!    between two stickers of one colour there may be little more.
//! 2. The calm areas between the marks are blobs; keep the ones shaped like a square.
//! 3. Look for blobs that sit on a 3x3 lattice. A few may be missing: glare and logos hide them.

use crate::warp::{OUTLINE, Pin, Warp};

#[derive(Clone, Copy)]
struct Blob {
    x: f64,
    y: f64,
    area: f64,
}

pub struct Grid {
    pub corners: [f32; 8],
    pub found: u32,
}

/// How sharp a change counts as an edge. A dim photo needs a low bar, a noisy one a high bar.
const BARS: [u8; 5] = [12, 20, 32, 48, 72];
const MAX_BLOBS: usize = 120;
/// How much darker than both its sides a faint line is, added up along `2 * ALONG + 1` pixels and
/// over the three channels.
const FAINT: [i32; 3] = [20, 40, 80];
const ALONG: usize = 4;
/// The bar for sharp changes that goes with the faint lines.
const FAINT_BAR: u8 = 8;
/// What a slanted face costs, against stickers found. The rows of a keyboard are staggered, so its
/// keys make a slanted face; a cube held up to the camera does not.
const SLANT_COSTS: f64 = 6.0;

fn is_edge(img: &[u8], w: usize, i: usize, bar: u8) -> bool {
    (0..3).any(|c| {
        img[(i + 1) * 4 + c].abs_diff(img[(i - 1) * 4 + c]) > bar
            || img[(i + w) * 4 + c].abs_diff(img[(i - w) * 4 + c]) > bar
    })
}

/// Where the colour changes by more than `bar`, and the border of the photo.
fn sharp_marks(img: &[u8], w: usize, h: usize, bar: u8) -> Vec<bool> {
    let mut marks = vec![true; w * h];
    for y in 1..h - 1 {
        for x in 1..w - 1 {
            marks[y * w + x] = is_edge(img, w, y * w + x, bar);
        }
    }
    marks
}

/// Whether pixel `i` is on a dark line, across or down. Adding up the pixels along the line tells
/// it from noise, which does not continue.
fn is_line(light: &[i32], w: usize, i: usize, faint: i32) -> bool {
    let along = |i: usize, step: usize| (0..=2 * ALONG).map(|k| light[i + k * step - ALONG * step]).sum::<i32>();
    along(i - 2, w).min(along(i + 2, w)) > along(i, w) + faint
        || along(i - 2 * w, 1).min(along(i + 2 * w, 1)) > along(i, 1) + faint
}

/// Sharp changes and faint lines together, made thicker to close the holes in them.
fn faint_marks(img: &[u8], w: usize, h: usize, faint: i32) -> Vec<bool> {
    let light: Vec<i32> = img.as_chunks::<4>().0.iter().map(|p| p[..3].iter().map(|&c| c as i32).sum()).collect();
    let mut marks = sharp_marks(img, w, h, FAINT_BAR);
    for y in ALONG..h.saturating_sub(ALONG) {
        for x in ALONG..w.saturating_sub(ALONG) {
            let i = y * w + x;
            marks[i] = marks[i] || is_line(&light, w, i, faint);
        }
    }
    for _ in 0..2 {
        let thin = marks.clone();
        for i in w..w * (h - 1) {
            marks[i] = thin[i] || thin[i - 1] || thin[i + 1] || thin[i - w] || thin[i + w];
        }
    }
    marks
}

/// The square areas between the marks.
fn square_blobs(mut seen: Vec<bool>, w: usize, h: usize) -> Vec<Blob> {
    let total = (w * h) as f64;
    let mut blobs = Vec::new();
    let mut todo: Vec<usize> = Vec::new();
    for start in 0..w * h {
        if seen[start] {
            continue;
        }
        todo.clear();
        todo.push(start);
        seen[start] = true;
        let [mut sx, mut sy, mut sxx, mut syy, mut sxy] = [0.0; 5];
        let mut head = 0;
        while head < todo.len() {
            let i = todo[head];
            head += 1;
            let (x, y) = ((i % w) as f64, (i / w) as f64);
            sx += x;
            sy += y;
            sxx += x * x;
            syy += y * y;
            sxy += x * y;
            for near in [i - 1, i + 1, i - w, i + w] {
                if !seen[near] {
                    seen[near] = true;
                    todo.push(near);
                }
            }
        }
        let area = todo.len() as f64;
        if area <= total * 0.0007 || area >= total * 0.1 {
            continue;
        }
        let (x, y) = (sx / area, sy / area);
        let (xx, yy, xy) = (sxx / area - x * x, syy / area - y * y, sxy / area - x * y);
        // A filled square of this area has spread area / 6, however it is turned.
        let spread = (xx + yy) * 6.0 / area;
        let round = 4.0 * (xx * yy - xy * xy) / ((xx + yy) * (xx + yy));
        if spread < 1.4 && round > 0.55 {
            blobs.push(Blob { x, y, area });
        }
    }
    blobs.truncate(MAX_BLOBS);
    blobs
}

/// The blob nearest to (x, y) within `reach` and of similar size, with its distance.
fn blob_near(blobs: &[Blob], x: f64, y: f64, reach: f64, area: f64) -> Option<(Blob, f64)> {
    let mut best = None;
    let mut least = reach * reach;
    for b in blobs {
        let d = (b.x - x) * (b.x - x) + (b.y - y) * (b.y - y);
        if d < least && b.area < area * 2.6 && b.area * 2.6 > area {
            least = d;
            best = Some((*b, d.sqrt()));
        }
    }
    best
}

pub fn detect(img: &[u8], w: usize, h: usize) -> Option<Grid> {
    let sharp = BARS.into_iter().map(|bar| sharp_marks(img, w, h, bar));
    let faint = FAINT.into_iter().map(|faint| faint_marks(img, w, h, faint));
    let mut best: Option<(f64, Grid)> = None;
    for marks in sharp.chain(faint) {
        let found = find_face(&square_blobs(marks, w, h), w.min(h) as f64);
        if found.as_ref().map(|f| f.0) > best.as_ref().map(|f| f.0) {
            best = found;
        }
    }
    best.map(|f| f.1)
}

/// The most convincing 3x3 lattice among the blobs, and how convincing it is.
fn find_face(blobs: &[Blob], short: f64) -> Option<(f64, Grid)> {
    let mut top = 0.0;
    let mut best = None;
    for o in blobs {
        let size = o.area.sqrt();
        // A whole row or column may be missing, so `right` and `down` can also be two steps away.
        for (right, across) in blobs.iter().flat_map(|b| [(b, 1.0), (b, 2.0)]) {
            // `u` is the step to the next column, `v` to the next row.
            let (ux, uy) = ((right.x - o.x) / across, (right.y - o.y) / across);
            let ul = (ux * ux + uy * uy).sqrt();
            if ux <= 0.0 || uy.abs() > ux || ul <= size * 0.9 || ul >= size * 2.2 {
                continue;
            }
            for (down, along) in blobs.iter().flat_map(|b| [(b, 1.0), (b, 2.0)]) {
                let (vx, vy) = ((down.x - o.x) / along, (down.y - o.y) / along);
                let vl = (vx * vx + vy * vy).sqrt();
                let lean = (ux * vx + uy * vy).abs();
                if vy <= 0.0 || vl <= ul * 0.6 || vl >= ul * 1.6 || lean >= ul * vl * 0.45 {
                    continue;
                }
                for cell in 0..9 {
                    // Suppose blob `o` is this cell of the face; are the others there?
                    let mut miss = 0.0;
                    let mut pins = Vec::with_capacity(9);
                    for k in 0..9 {
                        let i = (k % 3) as f64 - (cell % 3) as f64;
                        let j = (k / 3) as f64 - (cell / 3) as f64;
                        let (x, y) = (o.x + ux * i + vx * j, o.y + uy * i + vy * j);
                        if let Some((b, off)) = blob_near(blobs, x, y, ul * 0.3, o.area) {
                            miss += off / ul;
                            pins.push(Pin { u: (k % 3) as f64 - 1.0, v: (k / 3) as f64 - 1.0, x: b.x, y: b.y });
                        }
                    }
                    let n = pins.len() as f64;
                    let score = n - 2.0 * miss / n + ul / short - SLANT_COSTS * lean / (ul * vl);
                    if n >= 6.0 && score > top {
                        top = score;
                        best = Some((score, Grid { corners: outline(&pins), found: pins.len() as u32 }));
                    }
                }
            }
        }
    }
    best
}

/// The outer corners of the face whose sticker centres are `pins`.
fn outline(pins: &[Pin]) -> [f32; 8] {
    let warp = Warp::fit(pins, 20000.0);
    let mut corners = [0.0; 8];
    for (i, (u, v)) in OUTLINE.into_iter().enumerate() {
        let (x, y) = warp.at(u, v);
        corners[i * 2] = x as f32;
        corners[i * 2 + 1] = y as f32;
    }
    corners
}

/// The median colour of each sticker, nine red-green-blue triples, given the face's corners.
pub fn sample(img: &[u8], w: usize, h: usize, corners: &[f32], out: &mut [u8]) {
    let warp = Warp::from_corners(corners);
    for (cell, rgb) in out.as_chunks_mut::<3>().0.iter_mut().take(9).enumerate() {
        let mut seen: [Vec<u8>; 3] = Default::default();
        for i in 0..169 {
            let u = (cell % 3) as f64 - 1.0 + ((i % 13) as f64 - 6.0) * 0.045;
            let v = (cell / 3) as f64 - 1.0 + ((i / 13) as f64 - 6.0) * 0.045;
            // `as usize` turns anything left of or above the photo into 0.
            let (x, y) = warp.at(u, v);
            let at = ((y as usize).min(h - 1) * w + (x as usize).min(w - 1)) * 4;
            seen.iter_mut().zip(&img[at..]).for_each(|(s, &c)| s.push(c));
        }
        for (c, values) in rgb.iter_mut().zip(&mut seen) {
            values.sort_unstable();
            *c = values[values.len() / 2];
        }
    }
}
