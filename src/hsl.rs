//! The [`HSL`] type.

use crate::hsv::wrap_hue;
use crate::{RGBA, ToRgba};

/// Hue, saturation, lightness.
///
/// | Field | Range     | Meaning              |
/// |-------|-----------|----------------------|
/// | `h`   | `0..360`  | hue angle in degrees |
/// | `s`   | `0..=1`   | saturation           |
/// | `l`   | `0..=1`   | lightness            |
///
/// Like [`HSV`](crate::HSV), `HSL` has no arithmetic; convert to [`RGBA`]
/// to do math.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct HSL {
   /// Hue in degrees, `0..360`.
   pub h: f32,
   /// Saturation, `0..=1`.
   pub s: f32,
   /// Lightness, `0..=1`.
   pub l: f32,
}

impl HSL {
   /// Construct an HSL color. The hue wraps into `0..360`; saturation and
   /// lightness are clamped to `0..=1`.
   pub fn new(h: f32, s: f32, l: f32) -> Self {
      HSL {
         h: wrap_hue(h),
         s: crate::rgb::unit(s),
         l: crate::rgb::unit(l),
      }
   }

   /// Convert to [`RGBA`] with the given alpha.
   pub fn to_rgba_alpha(self, alpha: f32) -> RGBA {
      self.to_rgba().with_alpha(alpha)
   }
}
