//! From 54 measured colours to a cube.
//!
//! No colour is judged alone. The six centres say what each colour looks like on this cube in
//! this light, every colour must appear nine times, and only one way of turning the photos
//! usually gives pieces that exist. Those rules settle most stickers a camera gets wrong.

use crate::moves::{B, D, F, L, R, Stickers, U};
use crate::pieces::{CORNERS, EDGES, Fault, check, corner, edge};

/// In `fixed`, a sticker nobody has set by hand.
pub const LOOSE: u8 = 255;
const MAX_FITS: usize = 8;

/// A colour in Lab space, where distance roughly matches how different two colours look.
#[derive(Clone, Copy, Default)]
struct Lab {
    l: f32,
    a: f32,
    b: f32,
}

impl Lab {
    fn from_linear([r, g, b]: [f32; 3]) -> Lab {
        let x = ((0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.9505).cbrt();
        let y = (0.2126 * r + 0.7152 * g + 0.0722 * b).cbrt();
        let z = ((0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.089).cbrt();
        Lab { l: 116.0 * y - 16.0, a: 500.0 * (x - y), b: 200.0 * (y - z) }
    }

    /// The colour as if fully lit, so a shadow across one photo does not look like another colour.
    fn from_rgb(rgb: &[u8; 3]) -> Lab {
        let lin = rgb.map(|c| {
            let x = c as f32 / 255.0;
            (if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }) + 0.002
        });
        let most = lin[0].max(lin[1]).max(lin[2]);
        let full = Lab::from_linear(lin.map(|c| c / most));
        Lab { l: full.l * 0.6 + Lab::from_linear(lin).l * 0.3, ..full }
    }

    fn gap(self, o: Lab) -> f32 {
        ((self.l - o.l).powi(2) + (self.a - o.a).powi(2) + (self.b - o.b).powi(2)).sqrt()
    }
}

/// How little the colour resembles that of `face`, from 0 to about 2. A colour with hardly any hue
/// of its own, such as yellow in a glaring photo, is nearly as far from every hue, so it stays
/// undecided instead of being pinned to a hue that is mostly noise.
fn mismatch(c: Lab, face: usize) -> f32 {
    /// The usual hue of each face in degrees. White has none.
    const HUES: [Option<f32>; 6] = [Some(98.0), Some(55.0), Some(150.0), None, Some(32.0), Some(275.0)];
    let strength = (c.a * c.a + c.b * c.b).sqrt() + 10.0;
    let (x, y) = HUES[face].map_or((0.0, 0.0), |h| (h.to_radians().cos(), h.to_radians().sin()));
    ((c.a / strength - x).powi(2) + (c.b / strength - y).powi(2)).sqrt()
}

/// Every way to say which face each photo shows, the most believable first.
fn rank_namings(centres: &[Lab; 6]) -> Vec<[u8; 6]> {
    fn extend(names: &mut Vec<u8>, all: &mut Vec<[u8; 6]>) {
        if let Ok(full) = names.as_slice().try_into() {
            all.push(full);
            return;
        }
        for face in 0..6 {
            if !names.contains(&face) {
                names.push(face);
                extend(names, all);
                names.pop();
            }
        }
    }
    let mut all = Vec::with_capacity(720);
    extend(&mut Vec::new(), &mut all);
    let cost: [[f32; 6]; 6] = centres.map(|c| std::array::from_fn(|face| mismatch(c, face)));
    all.sort_by_key(|names| {
        let sum: f32 = names.iter().zip(cost).map(|(&face, cost)| cost[face as usize]).sum();
        (sum * 10000.0) as u32
    });
    all
}

/// Where sticker `i` of a photo comes from once it is turned `turns` quarter turns clockwise.
fn turned(i: usize, turns: u8) -> usize {
    (0..turns).fold(i, |p, _| (2 - p % 3) * 3 + p / 3)
}

/// A possible cube, and how far each photo had to be turned to make it.
#[derive(Clone, Copy)]
pub struct Fit {
    pub s: Stickers,
    pub turns: [u8; 6],
}

impl Fit {
    fn moved(&self) -> usize {
        self.turns.iter().filter(|&&t| t != 0).count()
    }
}

/// Faces in the order they are tried, so that each new one touches earlier ones.
const ORDER: [usize; 6] = [0, 2, 1, 5, 4, 3];
/// Where each face comes in `ORDER`.
const RANK: [usize; 6] = [0, 2, 1, 5, 4, 3];

/// Whether every piece on the faces placed so far exists and appears once.
fn fits_so_far(s: &Stickers, depth: usize) -> bool {
    let placed = |sticker: &usize| RANK[sticker / 9] <= depth;
    let (mut edges, mut corners) = (0u32, 0u32);
    // `insert` answers whether the piece was new.
    let insert = |seen: &mut u32, id: usize| {
        let new = *seen & (1 << id) == 0;
        *seen |= 1 << id;
        new
    };
    EDGES.iter().filter(|e| e.iter().all(placed)).all(|e| edge(s[e[0]], s[e[1]]).is_some_and(|p| insert(&mut edges, p.id)))
        && CORNERS
            .iter()
            .filter(|c| c.iter().all(placed))
            .all(|c| corner(s[c[0]], s[c[1]], s[c[2]]).is_some_and(|p| insert(&mut corners, p.id)))
}

/// Try the photo of each face at each of four angles, keeping in `fits` only real cubes, or only
/// those with the fault `want`.
fn assemble(colours: &Stickers, photo_of: &[usize; 6], want: Option<Fault>, now: &mut Fit, depth: usize, fits: &mut Vec<Fit>) {
    if depth == 6 {
        if check(&now.s).err() != want {
            return;
        }
        // Look up the index first: holding `&mut` to an entry would stop us from pushing.
        match fits.iter().position(|f| f.s == now.s) {
            Some(i) if now.moved() < fits[i].moved() => fits[i] = *now,
            None if fits.len() < 64 => fits.push(*now),
            _ => {}
        }
        return;
    }
    let face = ORDER[depth];
    let photo = photo_of[face];
    for turns in 0..4 {
        for i in 0..9 {
            now.s[face * 9 + i] = colours[photo * 9 + turned(i, turns)];
        }
        now.turns[photo] = turns;
        if fits_so_far(&now.s, depth) {
            assemble(colours, photo_of, want, now, depth + 1, fits);
        }
    }
    now.turns[photo] = 0;
}

/// How many namings to try, most believable first. A wrong naming asks for pieces that do not
/// exist, so the cube itself tells us which one is right. Repairs try fewer, as they are slower.
const NAMINGS: usize = 60;
const REPAIR_NAMINGS: usize = 4;

/// What the photos turned out to show.
#[derive(Clone)]
pub struct Reading {
    /// The colour of every sticker, as photographed.
    pub colours: Stickers,
    /// Which face each photo shows.
    pub names: [u8; 6],
    /// Every cube the photos could be, the one needing the fewest photos turned first.
    pub fits: Vec<Fit>,
    /// The cubes in `fits` have every piece, but one corner is twisted in its place.
    pub twisted: bool,
    /// How many stickers were changed to make a cube possible.
    pub changed: u8,
    /// Two centres have nearly the same colour, so a face may have been photographed twice.
    pub alike: bool,
}

impl Reading {
    /// The first of `namings` under which these colours make a cube, or one with the fault `want`.
    fn refit(&self, namings: &[[u8; 6]], fixed: &[u8], want: Option<Fault>) -> Option<Reading> {
        namings.iter().find_map(|&names| {
            // What each colour is called under the new naming.
            let mut renamed = [0; 6];
            for (old, new) in self.names.iter().zip(names) {
                renamed[*old as usize] = new;
            }
            let colours: Stickers = std::array::from_fn(|i| {
                if fixed[i] == LOOSE { renamed[self.colours[i] as usize] } else { self.colours[i] }
            });
            let mut fits = Vec::new();
            assemble(&colours, &photos(&names), want, &mut Fit { s: [0; 54], turns: [0; 6] }, 0, &mut fits);
            if fits.is_empty() { None } else { Some(Reading { colours, names, fits, twisted: want.is_some(), ..*self }) }
        })
    }

    /// The layout JavaScript reads: status, number of possible cubes, stickers changed, then 54
    /// colours as photographed, the face of each photo, and for each possible cube its 54
    /// stickers and how far each photo was turned. Status 0 is a cube, 1 none fits, 2 two
    /// centres look alike, 3 a cube with one corner twisted.
    pub fn write(&self, out: &mut [u8]) {
        let fits = &self.fits[..self.fits.len().min(MAX_FITS)];
        let status = match (fits.is_empty(), self.alike) {
            (false, _) => if self.twisted { 3 } else { 0 },
            (true, false) => 1,
            (true, true) => 2,
        };
        let mut bytes = vec![status, fits.len() as u8, self.changed];
        bytes.extend(self.colours);
        bytes.extend(self.names);
        for fit in fits {
            bytes.extend(fit.s);
            bytes.extend(fit.turns);
        }
        out[..bytes.len()].copy_from_slice(&bytes);
    }
}

/// The photo that shows each face.
fn photos(names: &[u8; 6]) -> [usize; 6] {
    let mut photo_of = [0; 6];
    for (photo, &face) in names.iter().enumerate() {
        photo_of[face as usize] = photo;
    }
    photo_of
}

/// Measured colours, what each face's colour looks like, and what a person has set by hand.
struct Judge<'a> {
    seen: Vec<Lab>,
    tone: [Lab; 6],
    fixed: &'a [u8],
}

impl Judge<'_> {
    fn can_swap(&self, colours: &Stickers, i: usize, j: usize) -> bool {
        let free = |i: usize| i % 9 != 4 && self.fixed[i] == LOOSE;
        colours[i] != colours[j] && free(i) && free(j)
    }

    /// How much further from their tones two stickers get by trading colours.
    fn swap_cost(&self, colours: &Stickers, i: usize, j: usize) -> f32 {
        let (p, q) = (self.tone[colours[i] as usize], self.tone[colours[j] as usize]);
        let (a, b) = (self.seen[i], self.seen[j]);
        a.gap(q) + b.gap(p) - a.gap(p) - b.gap(q)
    }

    /// Gives each sticker a colour, nine of each, as close to the tones as possible.
    fn assign(&self, names: &[u8; 6]) -> Stickers {
        let mut room = [9i32; 6];
        let mut colours: Stickers = std::array::from_fn(|i| if i % 9 == 4 { names[i / 9] } else { self.fixed[i] });
        for &c in colours.iter().filter(|&&c| c != LOOSE) {
            room[c as usize] -= 1;
        }
        // Nearest pairs first, then trade stickers while that brings them closer to their tones.
        loop {
            let mut least = f32::INFINITY;
            let mut pick = None;
            for i in (0..54).filter(|&i| colours[i] == LOOSE) {
                for f in 0..6 {
                    let d = self.seen[i].gap(self.tone[f]) + if room[f] > 0 { 0.0 } else { 1000.0 };
                    if d < least {
                        least = d;
                        pick = Some((i, f));
                    }
                }
            }
            let Some((i, f)) = pick else { break };
            colours[i] = f as u8;
            room[f] -= 1;
        }
        for _ in 0..20 {
            let mut better = false;
            for i in 0..54 {
                for j in 0..i {
                    if self.can_swap(&colours, i, j) && self.swap_cost(&colours, i, j) < -0.001 {
                        colours.swap(i, j);
                        better = true;
                    }
                }
            }
            if !better {
                break;
            }
        }
        colours
    }
}

/// `rgb` is 54 colours, photo by photo. `fixed` holds the stickers a person has set, else [`LOOSE`].
pub fn read(rgb: &[u8], fixed: &[u8]) -> Reading {
    let seen: Vec<Lab> = rgb.as_chunks().0.iter().map(Lab::from_rgb).collect();
    let centres: [Lab; 6] = std::array::from_fn(|p| seen[p * 9 + 4]);
    let mut namings = rank_namings(&centres);
    namings.retain(|names| (0..6).all(|p| fixed[p * 9 + 4] == LOOSE || fixed[p * 9 + 4] == names[p]));
    namings.truncate(NAMINGS);
    // Only empty if a person has given two centres the same colour.
    let names = namings.first().copied().unwrap_or([U, R, F, D, L, B]);

    // `tone[f]` is what colour f looks like, starting from its centre and then averaging the
    // stickers given that colour.
    let photo_of = photos(&names);
    let mut judge = Judge { seen, tone: photo_of.map(|p| centres[p]), fixed };
    let mut colours = [LOOSE; 54];
    for _ in 0..6 {
        colours = judge.assign(&names);
        for f in 0..6 {
            // The centre is certain, so it counts for more.
            let m = centres[photo_of[f]];
            let mut sum = Lab { l: m.l * 2.0, a: m.a * 2.0, b: m.b * 2.0 };
            let mut n = 2.0;
            for (c, _) in judge.seen.iter().zip(colours).filter(|&(_, colour)| colour as usize == f) {
                sum = Lab { l: sum.l + c.l, a: sum.a + c.a, b: sum.b + c.b };
                n += 1.0;
            }
            judge.tone[f] = Lab { l: sum.l / n, a: sum.a / n, b: sum.b / n };
        }
    }

    let alike = (0..6).any(|p| (0..p).any(|q| centres[p].gap(centres[q]) < 4.0));
    let plain = Reading { colours, names, fits: Vec::new(), twisted: false, changed: 0, alike };
    // Misread colours rarely leave twenty real pieces with one twisted, so believe that before
    // trying to repair anything.
    let mut reading = plain
        .refit(&namings, fixed, None)
        .or_else(|| plain.refit(&namings, fixed, Some(Fault::TwistedCorner)))
        .or_else(|| repair(&plain, &judge, &namings))
        .unwrap_or(plain);
    reading.fits.sort_by_key(Fit::moved);
    reading
}

/// No cube has these stickers, so some pair was read the wrong way round. Try the least certain
/// pairs, then two pairs at once.
fn repair(plain: &Reading, judge: &Judge, namings: &[[u8; 6]]) -> Option<Reading> {
    let mut swaps: Vec<(usize, usize)> = (0..54).flat_map(|i| (0..i).map(move |j| (i, j))).collect();
    swaps.retain(|&(i, j)| judge.can_swap(&plain.colours, i, j));
    swaps.sort_by(|&(a, b), &(c, d)| {
        judge.swap_cost(&plain.colours, a, b).total_cmp(&judge.swap_cost(&plain.colours, c, d))
    });
    let attempt = |pairs: &[(usize, usize)]| {
        let mut trial = Reading { changed: pairs.len() as u8 * 2, ..plain.clone() };
        for &(i, j) in pairs {
            trial.colours.swap(i, j);
        }
        trial.refit(&namings[..namings.len().min(REPAIR_NAMINGS)], judge.fixed, None)
    };
    let single = swaps.iter().take(400).find_map(|&a| attempt(&[a]));
    single.or_else(|| {
        let few = &swaps[..swaps.len().min(60)];
        few.iter().enumerate().find_map(|(n, &a)| few[..n].iter().find_map(|&b| attempt(&[a, b])))
    })
}
