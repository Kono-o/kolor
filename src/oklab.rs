//! The [`OKLAB`] perceptual color space.

use crate::{RGB, RGBA, ToRgba};

/// A color in Björn Ottosson's Oklab space.
///
/// Oklab is perceptually uniform: equal distances look like equal
/// differences, and `l` tracks perceived lightness. That makes it the right
/// space for dimming, blending and contrast decisions.
///
/// | Field | Typical range   | Meaning                    |
/// |-------|-----------------|----------------------------|
/// | `l`   | `0..=1`         | perceived lightness        |
/// | `a`   | about `-0.4..0.4` | green (−) ↔ red (+)      |
/// | `b`   | about `-0.4..0.4` | blue (−) ↔ yellow (+)    |
///
/// Conversions from sRGB values decode to linear light first. Converting
/// back can produce out-of-gamut values; [`OKLAB::to_rgb`] clamps them.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct OKLAB {
   /// Perceived lightness.
   pub l: f32,
   /// Green–red axis.
   pub a: f32,
   /// Blue–yellow axis.
   pub b: f32,
}

impl OKLAB {
   /// Construct from components.
   pub const fn new(l: f32, a: f32, b: f32) -> Self {
      OKLAB { l, a, b }
   }

   /// Convert an sRGB-encoded color to Oklab.
   pub fn from_rgb(rgb: RGB) -> Self {
      let r = srgb_to_linear(rgb.0);
      let g = srgb_to_linear(rgb.1);
      let b = srgb_to_linear(rgb.2);

      let l = 0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b;
      let m = 0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b;
      let s = 0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b;

      let (l, m, s) = (l.cbrt(), m.cbrt(), s.cbrt());

      OKLAB {
         l: 0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
         a: 1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
         b: 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
      }
   }

   /// Convert to an sRGB-encoded color, clamped into gamut.
   pub fn to_rgb(self) -> RGB {
      self.to_rgb_unclamped().clamped()
   }

   /// Convert to an sRGB-encoded color without clamping. Channels may fall
   /// outside `0..=1` for colors outside the sRGB gamut.
   pub fn to_rgb_unclamped(self) -> RGB {
      let l = self.l + 0.396_337_78 * self.a + 0.215_803_76 * self.b;
      let m = self.l - 0.105_561_346 * self.a - 0.063_854_17 * self.b;
      let s = self.l - 0.089_484_18 * self.a - 1.291_485_5 * self.b;

      let (l, m, s) = (l * l * l, m * m * m, s * s * s);

      RGB(
         linear_to_srgb(4.076_741_7 * l - 3.307_711_6 * m + 0.230_969_94 * s),
         linear_to_srgb(-1.268_438 * l + 2.609_757_4 * m - 0.341_319_38 * s),
         linear_to_srgb(-0.004_196_086_3 * l - 0.703_418_6 * m + 1.707_614_7 * s),
      )
   }

   /// Linear interpolation in Oklab space.
   pub fn lerp(self, other: OKLAB, t: f32) -> OKLAB {
      OKLAB {
         l: self.l + (other.l - self.l) * t,
         a: self.a + (other.a - self.a) * t,
         b: self.b + (other.b - self.b) * t,
      }
   }

   /// Chroma (colorfulness): the distance from the grey axis.
   pub fn chroma(self) -> f32 {
      self.a.hypot(self.b)
   }

   /// Euclidean distance to another color (ΔE in Oklab, roughly 0..1).
   pub fn distance(self, other: OKLAB) -> f32 {
      let (dl, da, db) = (self.l - other.l, self.a - other.a, self.b - other.b);
      (dl * dl + da * da + db * db).sqrt()
   }
}

impl From<RGB> for OKLAB {
   fn from(rgb: RGB) -> Self {
      OKLAB::from_rgb(rgb)
   }
}

impl From<RGBA> for OKLAB {
   fn from(rgba: RGBA) -> Self {
      OKLAB::from_rgb(rgba.to_rgb())
   }
}

impl From<OKLAB> for RGB {
   fn from(lab: OKLAB) -> Self {
      lab.to_rgb()
   }
}

impl From<OKLAB> for RGBA {
   fn from(lab: OKLAB) -> Self {
      lab.to_rgba()
   }
}

/// sRGB EOTF: decode a display-encoded channel to linear light.
/// Sign-preserving, so out-of-gamut negatives do not become `NaN`.
pub(crate) fn srgb_to_linear(c: f32) -> f32 {
   let x = c.abs();
   let y = if x <= 0.040_45 {
      x / 12.92
   } else {
      ((x + 0.055) / 1.055).powf(2.4)
   };
   y.copysign(c)
}

/// sRGB OETF: encode a linear-light channel for display. Sign-preserving.
pub(crate) fn linear_to_srgb(c: f32) -> f32 {
   let x = c.abs();
   let y = if x <= 0.003_130_8 {
      x * 12.92
   } else {
      1.055 * x.powf(1.0 / 2.4) - 0.055
   };
   y.copysign(c)
}
