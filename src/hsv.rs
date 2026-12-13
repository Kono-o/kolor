//! The [`HSV`] type.

use crate::{RGBA, ToRgba};

/// Hue, saturation, value.
///
/// | Field | Range     | Meaning                     |
/// |-------|-----------|-----------------------------|
/// | `h`   | `0..360`  | hue angle in degrees        |
/// | `s`   | `0..=1`   | saturation                  |
/// | `v`   | `0..=1`   | value (brightness)          |
///
/// `HSV` deliberately has no arithmetic: hue is an angle, so naive
/// component math takes the long way around the color wheel. Convert to
/// [`RGBA`], or use a [`Gradient`](crate::Gradient) in
/// [`Hsv`](crate::GradientColorSpace::Hsv) space for hue-aware blending.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct HSV {
   /// Hue in degrees, `0..360`.
   pub h: f32,
   /// Saturation, `0..=1`.
   pub s: f32,
   /// Value, `0..=1`.
   pub v: f32,
}

impl HSV {
   /// Construct an HSV color. The hue wraps into `0..360` (so `-30` is
   /// `330` and `360` is `0`); saturation and value are clamped to `0..=1`.
   pub fn new(h: f32, s: f32, v: f32) -> Self {
      HSV {
         h: wrap_hue(h),
         s: crate::rgb::unit(s),
         v: crate::rgb::unit(v),
      }
   }

   /// Convert to [`RGBA`] with the given alpha.
   pub fn to_rgba_alpha(self, alpha: f32) -> RGBA {
      self.to_rgba().with_alpha(alpha)
   }
}

/// Wrap a hue angle into `0..360`. Non-finite hues become `0`.
pub(crate) fn wrap_hue(h: f32) -> f32 {
   if !h.is_finite() {
      return 0.0;
   }
   let h = h.rem_euclid(360.0);
   // rem_euclid can round up to exactly 360.0 for tiny negative inputs.
   if h >= 360.0 { 0.0 } else { h }
}
