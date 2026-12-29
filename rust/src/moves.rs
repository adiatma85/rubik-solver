//! The cube as 54 stickers, and the 18 face turns.
//!
//! Stickers are numbered face by face in the order U R F D L B, each face read left to right,
//! top to bottom, as it looks when you unfold the cube. Sticker `f * 9 + 4` is the centre of
//! face `f`, and a sticker's value is the face it belongs to when solved (0..=5).

pub const U: u8 = 0;
pub const R: u8 = 1;
pub const F: u8 = 2;
pub const D: u8 = 3;
pub const L: u8 = 4;
pub const B: u8 = 5;

pub type Stickers = [u8; 54];

/// For each face, the twelve stickers around it, in the order a clockwise turn pushes them:
/// each group of three moves onto the next group.
const RINGS: [[usize; 12]; 6] = [
    [18, 19, 20, 36, 37, 38, 45, 46, 47, 9, 10, 11],
    [20, 23, 26, 2, 5, 8, 51, 48, 45, 29, 32, 35],
    [6, 7, 8, 9, 12, 15, 29, 28, 27, 44, 41, 38],
    [24, 25, 26, 15, 16, 17, 51, 52, 53, 42, 43, 44],
    [18, 21, 24, 27, 30, 33, 53, 50, 47, 0, 3, 6],
    [2, 1, 0, 36, 39, 42, 33, 34, 35, 17, 14, 11],
];

/// Where each sticker of a face lands on that face after a clockwise turn.
const SPIN: [usize; 9] = [2, 5, 8, 1, 4, 7, 0, 3, 6];

/// A turn is `face * 3 + kind`: kind 0 is clockwise, 1 a half turn, 2 anticlockwise.
pub fn turn(face: u8, kind: u8) -> u8 {
    face * 3 + kind
}

/// Where sticker `at` lands after one clockwise turn of `face`.
fn quarter(face: usize, at: usize) -> usize {
    if at / 9 == face {
        return face * 9 + SPIN[at % 9];
    }
    match RINGS[face].iter().position(|&s| s == at) {
        Some(i) => RINGS[face][(i + 3) % 12],
        None => at,
    }
}

/// Where sticker `at` lands after turn `m`.
pub fn dest(m: u8, at: usize) -> usize {
    (0..=m % 3).fold(at, |at, _| quarter(m as usize / 3, at))
}

pub fn apply(s: &mut Stickers, m: u8) {
    let old = *s;
    for (i, &colour) in old.iter().enumerate() {
        s[dest(m, i)] = colour;
    }
}

pub fn solved() -> Stickers {
    std::array::from_fn(|i| (i / 9) as u8)
}

pub fn is_solved(s: &Stickers) -> bool {
    *s == solved()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_quarter_turns_change_nothing() {
        for face in 0..6 {
            let mut s = solved();
            for _ in 0..4 {
                apply(&mut s, turn(face, 0));
            }
            assert!(is_solved(&s));
            apply(&mut s, turn(face, 0));
            assert!(!is_solved(&s));
            apply(&mut s, turn(face, 2));
            assert!(is_solved(&s));
        }
    }

    #[test]
    fn right_up_trigger_has_order_six() {
        let mut s = solved();
        for i in 1..=6 {
            for m in [turn(R, 0), turn(U, 0), turn(R, 2), turn(U, 2)] {
                apply(&mut s, m);
            }
            assert_eq!(is_solved(&s), i == 6);
        }
    }
}
