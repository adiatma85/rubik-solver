//! The beginner method: seven stages, each one a short recipe repeated until its goal is met.
//! The cube never turns in your hands: yellow stays on top (U), green in front (F).
//!
//! The answer is a list of bytes. A byte under 18 is a turn. [`STEP`] starts a new step and is
//! followed by four bytes: stage, what the step does, and the two faces it is about.

use std::collections::VecDeque;

use crate::moves::{B, D, F, L, R, Stickers, U, apply, dest, turn};
use crate::pieces::EDGES;

pub const STEP: u8 = 250;

/// The four side faces, in the order you meet them turning the cube to the left.
const SIDES: [u8; 4] = [F, R, B, L];
/// For side `k`: the top sticker of its top edge, and of its top right corner.
const TOP_EDGE: [usize; 4] = [7, 5, 1, 3];
const TOP_CORNER: [usize; 4] = [8, 2, 0, 6];
/// The same on the bottom face.
const LOW_EDGE: [usize; 4] = [28, 32, 34, 30];
const LOW_CORNER: [usize; 4] = [29, 35, 33, 27];

// Recipes are written for the front face; `Run::recipe` turns them to face any side.
/// R U R' U'
const TRIGGER: [u8; 4] = [3, 0, 5, 2];
/// U R U' R' U' F' U F
const TO_RIGHT: [u8; 8] = [0, 3, 2, 5, 2, 8, 0, 6];
/// U' L' U L U F U' F'
const TO_LEFT: [u8; 8] = [2, 14, 0, 12, 0, 6, 2, 8];
/// F R U R' U' F'
const CROSS: [u8; 6] = [6, 3, 0, 5, 2, 8];
/// R U R' U R U2 R'
const SUNE: [u8; 7] = [3, 0, 5, 0, 3, 1, 5];
/// U R U' L' U R' U' L
const CYCLE: [u8; 8] = [0, 3, 2, 14, 0, 5, 2, 12];
/// R' D' R D
const TWIST: [u8; 4] = [5, 11, 3, 9];

fn side(k: usize) -> u8 {
    SIDES[k % 4]
}

/// Sticker `i` of side `k`.
fn on_side(k: usize, i: usize) -> usize {
    side(k) as usize * 9 + i
}

/// Turn `m`, written for the front face, as it is when side `k` is the front.
fn facing(m: u8, k: usize) -> u8 {
    let face = match m / 3 {
        F => side(k),
        R => side(k + 1),
        B => side(k + 2),
        L => side(k + 3),
        top_or_bottom => top_or_bottom,
    };
    turn(face, m % 3)
}

pub struct Run {
    pub s: Stickers,
    pub out: Vec<u8>,
}

pub fn solve(s: Stickers) -> Run {
    let mut run = Run { s, out: Vec::new() };
    run.white_cross();
    run.white_corners();
    run.middle_layer();
    run.yellow_cross();
    run.match_cross();
    run.place_corners();
    run.twist_corners();
    run
}

impl Run {
    fn step(&mut self, stage: u8, kind: u8, a: u8, b: u8) {
        self.out.extend([STEP, stage, kind, a, b]);
    }

    fn go(&mut self, m: u8) {
        apply(&mut self.s, m);
        self.out.push(m);
    }

    /// Turn the top layer `n` quarter turns clockwise, as one turn.
    fn spin_top(&mut self, n: usize) {
        if n > 0 {
            self.go(n as u8 - 1);
        }
    }

    fn recipe(&mut self, moves: &[u8], k: usize) {
        for &m in moves {
            self.go(facing(m, k));
        }
    }

    fn yellow_up(&self, k: usize) -> bool {
        self.s[TOP_EDGE[k % 4]] == U
    }

    // ── 1. White cross ──────────────────────────────────────────────────────────────────────

    fn white_cross(&mut self) {
        let table = edge_table();
        let mut done: Vec<usize> = Vec::new();
        while done.len() < 4 {
            // Whichever edge is quickest to place goes next.
            let (k, path) = (0..4)
                .filter(|k| !done.contains(k))
                .map(|k| (k, bring_home(&self.s, &[done.as_slice(), &[k]].concat(), &table)))
                .min_by_key(|(_, path)| path.len())
                .expect("fewer than four edges are done");
            if !path.is_empty() {
                self.step(1, 1, side(k), D);
                path.into_iter().for_each(|m| self.go(m));
            }
            done.push(k);
        }
    }

    // ── 2. White corners ────────────────────────────────────────────────────────────────────

    fn white_corners(&mut self) {
        loop {
            // For each white corner on top: how far to spin it, and how many triggers drop it in.
            let best = (0..4)
                .filter(|&k| top_corner(&self.s, k).contains(&D))
                .filter_map(|k| {
                    let slot = corner_slot(&self.s, k)?;
                    let spin = (k + 4 - slot) % 4;
                    let mut s = self.s;
                    if spin > 0 {
                        apply(&mut s, spin as u8 - 1);
                    }
                    let times = trigger_count(s, slot)?;
                    Some((times * 4 + usize::from(spin > 0), slot, spin, times))
                })
                .min_by_key(|&(cost, ..)| cost);
            let (kind, slot, spin, times) = match best {
                Some((_, slot, spin, times)) => (2, slot, spin, times),
                // No white corner on top: lift a misplaced one out of the bottom layer.
                None => match (0..4).find(|&k| !low_corner_ok(&self.s, k)) {
                    Some(slot) => (3, slot, 0, 1),
                    None => return,
                },
            };
            self.step(2, kind, side(slot), side(slot + 1));
            self.spin_top(spin);
            for _ in 1..times {
                self.recipe(&TRIGGER, slot);
            }
            // The last U' only matters when the trigger repeats.
            self.recipe(&TRIGGER[..3], slot);
        }
    }

    // ── 3. Middle layer ─────────────────────────────────────────────────────────────────────

    fn middle_layer(&mut self) {
        loop {
            let best = (0..4)
                .filter_map(|k| {
                    let (a, b) = (self.s[on_side(k, 1)], self.s[TOP_EDGE[k]]);
                    if a == U || b == U {
                        return None;
                    }
                    let front = SIDES.iter().position(|&c| c == a)?;
                    Some(((k + 4 - front) % 4, front, side(front + 1) == b))
                })
                .min_by_key(|&(spin, ..)| spin);
            match best {
                Some((spin, front, true)) => {
                    self.step(3, 4, side(front), side(front + 1));
                    self.spin_top(spin);
                    self.recipe(&TO_RIGHT, front);
                }
                Some((spin, front, false)) => {
                    self.step(3, 5, side(front), side(front + 3));
                    self.spin_top(spin);
                    self.recipe(&TO_LEFT, front);
                }
                // Every top edge has yellow: push a wrong one out of the middle layer.
                None => {
                    let Some(front) = (0..4).find(|&k| !middle_ok(&self.s, k)) else { return };
                    self.step(3, 6, side(front), side(front + 1));
                    self.recipe(&TO_RIGHT, front);
                }
            }
        }
    }

    // ── 4. Yellow cross ─────────────────────────────────────────────────────────────────────

    fn yellow_cross(&mut self) {
        while !(0..4).all(|k| self.yellow_up(k)) {
            let corner = (0..4).rev().find(|&k| self.yellow_up(k + 3) && self.yellow_up(k + 2));
            let line = (0..4).find(|&k| self.yellow_up(k + 3) && self.yellow_up(k + 1));
            let (kind, front) = match (corner, line) {
                (Some(k), _) => (8, k),
                (None, Some(k)) => (9, k),
                (None, None) => (7, 0),
            };
            self.step(4, kind, side(front), U);
            self.recipe(&CROSS, front);
        }
    }

    // ── 5. Match the cross to the sides ─────────────────────────────────────────────────────

    fn match_cross(&mut self) {
        loop {
            if let Some(n) = edges_offset(&self.s) {
                if n > 0 {
                    self.step(5, 11, U, U);
                    self.spin_top(n);
                }
                return;
            }
            let works = |&k: &usize| {
                let mut s = self.s;
                SUNE.iter().for_each(|&m| apply(&mut s, facing(m, k)));
                edges_offset(&s).is_some()
            };
            let front = (0..4).rev().find(works).unwrap_or(0);
            self.step(5, 10, side(front), U);
            self.recipe(&SUNE, front);
        }
    }

    // ── 6. Yellow corners to their places ───────────────────────────────────────────────────

    fn place_corners(&mut self) {
        loop {
            let placed: Vec<usize> = (0..4).filter(|&k| corner_slot(&self.s, k) == Some(k)).collect();
            if placed.len() == 4 {
                return;
            }
            let (kind, front) = placed.last().map_or((13, 0), |&k| (12, k));
            self.step(6, kind, side(front), side(front + 1));
            self.recipe(&CYCLE, front);
        }
    }

    // ── 7. Twist the yellow corners ─────────────────────────────────────────────────────────

    fn twist_corners(&mut self) {
        let Some(front) = (0..4).find(|&k| self.s[TOP_CORNER[k]] != U) else { return };
        // The next unfinished corner comes to the same spot; the front never changes.
        while let Some(n) = (0..4).find(|n| self.s[TOP_CORNER[(front + n) % 4]] != U) {
            self.step(7, 14, side(front), side(front + 1));
            self.spin_top(n);
            while self.s[TOP_CORNER[front]] != U {
                self.recipe(&TWIST, front);
                self.recipe(&TWIST, front);
            }
        }
        if let Some(n @ 1..) = edges_offset(&self.s) {
            self.step(7, 15, U, U);
            self.spin_top(n);
        }
    }
}

/// The edge sticker at `n` (0..24), two for each edge place.
fn edge_sticker(n: usize) -> usize {
    EDGES[n / 2][n % 2]
}

fn edge_number(sticker: usize) -> usize {
    (0..24).find(|&n| edge_sticker(n) == sticker).expect("turns move edge stickers to edge places")
}

/// For each turn, where each of the 24 edge stickers goes.
fn edge_table() -> [[usize; 24]; 18] {
    std::array::from_fn(|m| std::array::from_fn(|n| edge_number(dest(m as u8, edge_sticker(n)))))
}

/// Where the white sticker of the white edge with side colour `c` is now.
fn find_white_edge(s: &Stickers, c: u8) -> usize {
    (0..24)
        .find(|&n| s[edge_sticker(n)] == D && s[edge_sticker(n ^ 1)] == c)
        .expect("a checked cube has every edge")
}

/// The shortest turns that bring the edges of `sides` home, by breadth-first search over where
/// their white stickers are.
fn bring_home(s: &Stickers, sides: &[usize], table: &[[usize; 24]; 18]) -> Vec<u8> {
    // Read a list of places as one number in base 24.
    let pack = |places: &mut dyn DoubleEndedIterator<Item = usize>| places.rev().fold(0, |n, p| n * 24 + p);
    let start = pack(&mut sides.iter().map(|&k| find_white_edge(s, side(k))));
    let goal = pack(&mut sides.iter().map(|&k| edge_number(LOW_EDGE[k])));

    // For each state reached: the state before it and the turn between them.
    let mut from: Vec<Option<(usize, u8)>> = vec![None; 24usize.pow(sides.len() as u32)];
    let mut queue = VecDeque::from([start]);
    while from[goal].is_none() && start != goal {
        let here = queue.pop_front().expect("every state can be reached");
        for (m, moved) in table.iter().enumerate() {
            let (mut next, mut rest, mut scale) = (0, here, 1);
            for _ in sides {
                next += moved[rest % 24] * scale;
                rest /= 24;
                scale *= 24;
            }
            if next != start && from[next].is_none() {
                from[next] = Some((here, m as u8));
                queue.push_back(next);
            }
        }
    }
    let mut path = Vec::new();
    let mut at = goal;
    while let Some((before, m)) = from[at] {
        path.push(m);
        at = before;
    }
    path.reverse();
    path
}

fn low_corner_ok(s: &Stickers, k: usize) -> bool {
    s[LOW_CORNER[k]] == D && s[on_side(k, 8)] == side(k)
}

/// The colours of the corner at the top right of side `k`.
fn top_corner(s: &Stickers, k: usize) -> [u8; 3] {
    [s[TOP_CORNER[k]], s[on_side(k, 2)], s[on_side(k + 1, 0)]]
}

/// The slot whose two sides match the corner at the top right of side `k`.
fn corner_slot(s: &Stickers, k: usize) -> Option<usize> {
    let colours = top_corner(s, k);
    (0..4).find(|&t| colours.contains(&side(t)) && colours.contains(&side(t + 1)))
}

/// How many times R U R' U' must run to drop the corner above slot `k` into it, if it ever does.
fn trigger_count(mut s: Stickers, k: usize) -> Option<usize> {
    (1..6).find(|_| {
        TRIGGER.iter().for_each(|&m| apply(&mut s, facing(m, k)));
        low_corner_ok(&s, k)
    })
}

fn middle_ok(s: &Stickers, k: usize) -> bool {
    s[on_side(k, 5)] == side(k) && s[on_side(k + 1, 3)] == side(k + 1)
}

/// How far to turn the top so that all four edges match their sides, if any turn does it.
fn edges_offset(s: &Stickers) -> Option<usize> {
    (0..4).find(|&n| (0..4).all(|k| s[on_side(k + n, 1)] == side(k)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::moves::{is_solved, solved};
    use crate::pieces::check;

    #[test]
    fn a_solved_cube_needs_no_turns() {
        assert!(solve(solved()).out.is_empty());
    }

    #[test]
    fn random_cubes_come_out_solved() {
        let mut x: u64 = 12345;
        for _ in 0..200 {
            let mut s = solved();
            for _ in 0..40 {
                x = (x * 1103515245 + 12345) % 2147483648;
                apply(&mut s, (x / 65536 % 18) as u8);
            }
            assert_eq!(check(&s), Ok(()));
            assert!(is_solved(&solve(s).s));
        }
    }
}
