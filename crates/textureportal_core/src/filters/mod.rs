// Path: crates/textureportal_core/src/filters/mod.rs
// Description: Filter module exports.

pub mod backend_report;
pub mod gaussian_backend;
pub mod gaussian_wrap;
pub mod physical_blur;
pub mod scale_space;
pub mod scharr_backend;
pub mod scharr_wrap;
pub mod wrapped_moments;

pub(crate) fn wrap_index(value: isize, max: usize) -> usize {
    let max = max as isize;
    let mut v = value % max;
    if v < 0 {
        v += max;
    }
    v as usize
}
