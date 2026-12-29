//! The twenty movable pieces, and whether a set of stickers could be a real cube.

use crate::moves::Stickers;

/// Edge places: the U/D sticker first, or the F/B one for the middle layer.
pub const EDGES: [[usize; 2]; 12] = [
    [5, 10], [7, 19], [3, 37], [1, 46], [32, 16], [28, 25],
    [30, 43], [34, 52], [23, 12], [21, 41], [50, 39], [48, 14],
];

/// Corner places: the U/D sticker first, then clockwise.
pub const CORNERS: [[usize; 3]; 8] = [
    [8, 9, 20], [6, 18, 38], [0, 36, 47], [2, 45, 11],
    [29, 26, 15], [27, 44, 24], [33, 53, 42], [35, 17, 51],
];

/// Which piece it is, and how many steps it is turned from its solved way up.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Piece {
    pub id: usize,
    pub turned: usize,
}

/// Why some stickers cannot be a cube.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fault {
    ColourCount = 1,
    Centres = 2,
    NoSuchEdge = 3,
    NoSuchCorner = 4,
    Duplicate = 5,
    FlippedEdge = 6,
    TwistedCorner = 7,
    SwappedPieces = 8,
}

/// The edge with these two colours, if there is one.
pub fn edge(a: u8, b: u8) -> Option<Piece> {
    EDGES.iter().enumerate().find_map(|(id, place)| {
        let [x, y] = place.map(|s| (s / 9) as u8);
        match (a, b) {
            _ if (a, b) == (x, y) => Some(Piece { id, turned: 0 }),
            _ if (a, b) == (y, x) => Some(Piece { id, turned: 1 }),
            _ => None,
        }
    })
}

/// The corner with these three colours, read clockwise, if there is one.
pub fn corner(a: u8, b: u8, c: u8) -> Option<Piece> {
    CORNERS.iter().enumerate().find_map(|(id, place)| {
        let [x, y, z] = place.map(|s| (s / 9) as u8);
        let turned = [[x, y, z], [y, z, x], [z, x, y]].iter().position(|&way| way == [a, b, c])?;
        Some(Piece { id, turned })
    })
}

/// How many pairs are out of order, or `None` if a piece appears twice.
fn swaps(ids: &[usize]) -> Option<usize> {
    let mut count = 0;
    for (i, a) in ids.iter().enumerate() {
        for b in &ids[..i] {
            if a == b {
                return None;
            }
            count += usize::from(a < b);
        }
    }
    Some(count)
}

pub fn check(s: &Stickers) -> Result<(), Fault> {
    for colour in 0..6 {
        if s.iter().filter(|&&c| c == colour).count() != 9 {
            return Err(Fault::ColourCount);
        }
    }
    if (0..6).any(|f| s[f * 9 + 4] != f as u8) {
        return Err(Fault::Centres);
    }

    // Collecting `Option`s stops at the first missing piece.
    let edges: Vec<Piece> =
        EDGES.iter().map(|e| edge(s[e[0]], s[e[1]])).collect::<Option<_>>().ok_or(Fault::NoSuchEdge)?;
    let corners: Vec<Piece> =
        CORNERS.iter().map(|c| corner(s[c[0]], s[c[1]], s[c[2]])).collect::<Option<_>>().ok_or(Fault::NoSuchCorner)?;

    let ids = |pieces: &[Piece]| pieces.iter().map(|p| p.id).collect::<Vec<_>>();
    let turned = |pieces: &[Piece]| pieces.iter().map(|p| p.turned).sum::<usize>();
    let edge_swaps = swaps(&ids(&edges)).ok_or(Fault::Duplicate)?;
    let corner_swaps = swaps(&ids(&corners)).ok_or(Fault::Duplicate)?;

    if turned(&edges) % 2 != 0 {
        Err(Fault::FlippedEdge)
    } else if turned(&corners) % 3 != 0 {
        Err(Fault::TwistedCorner)
    } else if (edge_swaps + corner_swaps) % 2 != 0 {
        Err(Fault::SwappedPieces)
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::moves::{D, F, R, U, solved};

    #[test]
    fn impossible_cubes_are_named() {
        assert_eq!(check(&solved()), Ok(()));
        let with = |changes: &[(usize, u8)]| {
            let mut s = solved();
            changes.iter().for_each(|&(i, c)| s[i] = c);
            check(&s)
        };
        assert_eq!(with(&[(7, F), (19, U)]), Err(Fault::FlippedEdge));
        assert_eq!(with(&[(8, R), (9, F), (20, U)]), Err(Fault::TwistedCorner));
        assert_eq!(with(&[(19, R), (10, F)]), Err(Fault::SwappedPieces));
        assert_eq!(with(&[(0, D)]), Err(Fault::ColourCount));
    }
}
