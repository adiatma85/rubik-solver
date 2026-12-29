//! A perspective map from the cube face (cells one unit apart, centre at 0,0) to photo pixels.

/// The outer corners of the face: top left, top right, bottom right, bottom left.
pub const OUTLINE: [(f64, f64); 4] = [(-1.5, -1.5), (1.5, -1.5), (1.5, 1.5), (-1.5, 1.5)];

/// "The point (u, v) of the face is at (x, y) in the photo."
#[derive(Clone, Copy)]
pub struct Pin {
    pub u: f64,
    pub v: f64,
    pub x: f64,
    pub y: f64,
}

pub struct Warp([f64; 8]);

impl Warp {
    pub fn at(&self, u: f64, v: f64) -> (f64, f64) {
        let h = &self.0;
        let depth = h[6] * u + h[7] * v + 1.0;
        ((h[0] * u + h[1] * v + h[2]) / depth, (h[3] * u + h[4] * v + h[5]) / depth)
    }

    /// The least-squares map through `pins`. `stiff` discourages perspective, which matters
    /// when only a few stickers were found.
    pub fn fit(pins: &[Pin], stiff: f64) -> Warp {
        // Normal equations for the eight unknowns, with the right-hand side in column 8.
        let mut a = [[0.0; 9]; 8];
        for &Pin { u, v, x, y } in pins {
            let one = [u, v, 1.0, 0.0, 0.0, 0.0, -u * x, -v * x, x];
            let two = [0.0, 0.0, 0.0, u, v, 1.0, -u * y, -v * y, y];
            for i in 0..8 {
                for j in 0..9 {
                    a[i][j] += one[i] * one[j] + two[i] * two[j];
                }
            }
        }
        a[6][6] += stiff;
        a[7][7] += stiff;

        for c in 0..8 {
            let best = (c..8).fold(c, |best, i| if a[i][c].abs() > a[best][c].abs() { i } else { best });
            a.swap(c, best);
            let d = a[c][c];
            if d.abs() > 1e-9 {
                let row = a[c].map(|x| x / d);
                a[c] = row;
                for (i, other) in a.iter_mut().enumerate() {
                    if i != c {
                        let f = other[c];
                        other.iter_mut().zip(row).for_each(|(x, r)| *x -= f * r);
                    }
                }
            }
        }
        Warp(a.map(|row| row[8]))
    }

    /// The map whose outline is `corners`, as x, y pairs.
    pub fn from_corners(corners: &[f32]) -> Warp {
        let pins: Vec<Pin> = OUTLINE
            .iter()
            .zip(corners.as_chunks::<2>().0)
            .map(|(&(u, v), c)| Pin { u, v, x: c[0] as f64, y: c[1] as f64 })
            .collect();
        Warp::fit(&pins, 0.0)
    }
}
