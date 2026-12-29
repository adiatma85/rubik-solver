//! What JavaScript can call. A slice arrives as a pointer and a length, which is the one place
//! this crate needs `unsafe`: everything behind these functions is ordinary safe Rust.

pub mod colours;
pub mod detect;
pub mod moves;
pub mod pieces;
pub mod solver;
pub mod warp;

use std::alloc::{Layout, alloc, dealloc};
use std::slice::{from_raw_parts, from_raw_parts_mut};

use moves::{Stickers, is_solved};

/// Memory for JavaScript to put its inputs in. Returns null if there is none.
#[unsafe(no_mangle)]
pub extern "C" fn cube_alloc(size: usize, align: usize) -> *mut u8 {
    match Layout::from_size_align(size, align) {
        // SAFETY: the layout is valid and not empty.
        Ok(layout) if size > 0 => unsafe { alloc(layout) },
        _ => std::ptr::null_mut(),
    }
}

/// # Safety
/// `ptr` must come from `cube_alloc(size, 16)` and not have been freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cube_free(ptr: *mut u8, size: usize) {
    if let Ok(layout) = Layout::from_size_align(size, 16) {
        unsafe { dealloc(ptr, layout) }
    }
}

/// Finds the face in an RGBA photo. Writes its four corners and returns how many stickers it saw.
///
/// # Safety
/// The pointers must be valid for their lengths, and `corners` must not overlap `img`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cube_detect(
    img: *const u8, len: usize, w: u32, h: u32, corners: *mut f32, corners_len: usize,
) -> u32 {
    let (img, corners) = unsafe { (from_raw_parts(img, len), from_raw_parts_mut(corners, corners_len)) };
    match detect::detect(img, w as usize, h as usize) {
        Some(grid) => {
            corners.copy_from_slice(&grid.corners);
            grid.found
        }
        None => 0,
    }
}

/// Reads nine colours from the face with these corners.
///
/// # Safety
/// The pointers must be valid for their lengths, and `rgb` must not overlap the others.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cube_sample(
    img: *const u8, len: usize, w: u32, h: u32, corners: *const f32, corners_len: usize, rgb: *mut u8, rgb_len: usize,
) -> u32 {
    let (img, corners) = unsafe { (from_raw_parts(img, len), from_raw_parts(corners, corners_len)) };
    let rgb = unsafe { from_raw_parts_mut(rgb, rgb_len) };
    detect::sample(img, w as usize, h as usize, corners, rgb);
    0
}

/// Works out the cube from 54 colours; see [`colours::Reading::write`] for the layout of `out`.
///
/// # Safety
/// The pointers must be valid for their lengths, and `out` must not overlap the others.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cube_read(
    rgb: *const u8, rgb_len: usize, fixed: *const u8, fixed_len: usize, out: *mut u8, out_len: usize,
) -> u32 {
    let (rgb, fixed) = unsafe { (from_raw_parts(rgb, rgb_len), from_raw_parts(fixed, fixed_len)) };
    let out = unsafe { from_raw_parts_mut(out, out_len) };
    colours::read(rgb, fixed).write(out);
    out[0] as u32
}

/// # Safety
/// `ptr` must be valid for `len` bytes.
unsafe fn load(ptr: *const u8, len: usize) -> Option<Stickers> {
    unsafe { from_raw_parts(ptr, len) }.try_into().ok()
}

/// Why the cube is impossible, or 0; see [`pieces::Fault`].
///
/// # Safety
/// `stickers` must be valid for `len` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cube_fault(stickers: *const u8, len: usize) -> u32 {
    match unsafe { load(stickers, len) }.map(|s| pieces::check(&s)) {
        Some(Ok(())) => 0,
        Some(Err(fault)) => fault as u32,
        None => pieces::Fault::ColourCount as u32,
    }
}

/// Solves the cube into `out` and returns how many bytes it wrote, or 0 if it could not.
///
/// # Safety
/// The pointers must be valid for their lengths and must not overlap.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cube_solve(stickers: *const u8, len: usize, out: *mut u8, out_len: usize) -> u32 {
    let Some(s) = (unsafe { load(stickers, len) }) else { return 0 };
    let out = unsafe { from_raw_parts_mut(out, out_len) };
    if pieces::check(&s).is_err() {
        return 0;
    }
    let run = solver::solve(s);
    if run.out.len() > out.len() || !is_solved(&run.s) {
        return 0;
    }
    out[..run.out.len()].copy_from_slice(&run.out);
    run.out.len() as u32
}
