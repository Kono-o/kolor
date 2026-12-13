//! Conversion traits and color-space conversion math.

use crate::hsv::wrap_hue;
use crate::oklab::srgb_to_linear;
use crate::rgb::unit;
use crate::{HSL, HSV, OKLAB, RGB, RGBA};

/// Types that convert to [`RGBA`].
///
/// This is the "any color" trait: take `impl ToRgba` to accept every color
/// type in the crate.
///
/// ```
/// use kolor::*;
/// fn paint(c: impl ToRgba) -> RGBA { c.to_rgba() }
/// paint(RED);
/// paint(RGB::grey(0.5));
/// paint(HSV::new(200.0, 0.8, 0.9));
/// ```
pub trait ToRgba: Copy {
   /// Convert to [`RGBA`].
   fn to_rgba(self) -> RGBA;
}

/// Types that can be built from an [`RGBA`].
pub trait FromRgba: Sized {
   /// Build from an [`RGBA`]. Types without alpha drop it.
   fn from_rgba(rgba: RGBA) -> Self;
}

impl ToRgba for RGBA {
   fn to_rgba(self) -> RGBA {
      self
   }
}
impl FromRgba for RGBA {
   fn from_rgba(rgba: RGBA) -> Self {
      rgba
   }
}

impl ToRgba for RGB {
   fn to_rgba(self) -> RGBA {
      RGBA(self.0, self.1, self.2, 1.0)
   }
}
impl FromRgba for RGB {
   fn from_rgba(rgba: RGBA) -> Self {
      RGB(rgba.0, rgba.1, rgba.2)
   }
}

impl ToRgba for HSV {
   fn to_rgba(self) -> RGBA {
      hsv_to_rgba(self)
   }
}
impl FromRgba for HSV {
   fn from_rgba(rgba: RGBA) -> Self {
      rgba_to_hsv(rgba)
   }
}

impl ToRgba for HSL {
   fn to_rgba(self) -> RGBA {
      hsl_to_rgba(self)
   }
}
impl FromRgba for HSL {
   fn from_rgba(rgba: RGBA) -> Self {
      rgba_to_hsl(rgba)
   }
}

impl ToRgba for OKLAB {
   fn to_rgba(self) -> RGBA {
      self.to_rgb().to_rgba(1.0)
   }
}
impl FromRgba for OKLAB {
   fn from_rgba(rgba: RGBA) -> Self {
      OKLAB::from_rgb(rgba.to_rgb())
   }
}

impl From<RGB> for RGBA {
   fn from(c: RGB) -> Self {
      c.to_rgba(1.0)
   }
}
impl From<HSV> for RGBA {
   fn from(c: HSV) -> Self {
      c.to_rgba()
   }
}
impl From<HSL> for RGBA {
   fn from(c: HSL) -> Self {
      c.to_rgba()
   }
}
impl From<RGBA> for RGB {
   fn from(c: RGBA) -> Self {
      c.to_rgb()
   }
}
impl From<HSV> for RGB {
   fn from(c: HSV) -> Self {
      c.to_rgba().to_rgb()
   }
}
impl From<HSL> for RGB {
   fn from(c: HSL) -> Self {
      c.to_rgba().to_rgb()
   }
}
impl From<RGBA> for HSV {
   fn from(c: RGBA) -> Self {
      HSV::from_rgba(c)
   }
}
impl From<RGB> for HSV {
   fn from(c: RGB) -> Self {
      HSV::from_rgba(c.to_rgba(1.0))
   }
}
impl From<RGBA> for HSL {
   fn from(c: RGBA) -> Self {
      HSL::from_rgba(c)
   }
}
impl From<RGB> for HSL {
   fn from(c: RGB) -> Self {
      HSL::from_rgba(c.to_rgba(1.0))
   }
}

/// Hue (degrees) of the RGB triple with the given max/min, or `0` for greys.
fn hue(r: f32, g: f32, b: f32, max: f32, delta: f32) -> f32 {
   if delta <= 0.0 {
      return 0.0;
   }
   let h = if max == r {
      ((g - b) / delta).rem_euclid(6.0)
   } else if max == g {
      (b - r) / delta + 2.0
   } else {
      (r - g) / delta + 4.0
   };
   wrap_hue(h * 60.0)
}

pub(crate) fn hsv_to_rgba(hsv: HSV) -> RGBA {
   let h = wrap_hue(hsv.h) / 60.0;
   let s = unit(hsv.s);
   let v = unit(hsv.v);
   let sector = h.floor();
   let f = h - sector;
   let p = v * (1.0 - s);
   let q = v * (1.0 - s * f);
   let t = v * (1.0 - s * (1.0 - f));
   // `wrap_hue` keeps h in 0..6, so the sector is 0..=5.
   let (r, g, b) = match sector as u8 {
      0 => (v, t, p),
      1 => (q, v, p),
      2 => (p, v, t),
      3 => (p, q, v),
      4 => (t, p, v),
      _ => (v, p, q),
   };
   RGBA(r, g, b, 1.0)
}

pub(crate) fn rgba_to_hsv(rgba: RGBA) -> HSV {
   let RGB(r, g, b) = rgba.to_rgb().clamped();
   let max = r.max(g).max(b);
   let min = r.min(g).min(b);
   let delta = max - min;
   HSV {
      h: hue(r, g, b, max, delta),
      s: if max <= 0.0 { 0.0 } else { unit(delta / max) },
      v: max,
   }
}

pub(crate) fn hsl_to_rgba(hsl: HSL) -> RGBA {
   let h = wrap_hue(hsl.h) / 360.0;
   let s = unit(hsl.s);
   let l = unit(hsl.l);
   if s == 0.0 {
      return RGBA(l, l, l, 1.0);
   }
   fn channel(p: f32, q: f32, t: f32) -> f32 {
      let t = t.rem_euclid(1.0);
      if t < 1.0 / 6.0 {
         p + (q - p) * 6.0 * t
      } else if t < 0.5 {
         q
      } else if t < 2.0 / 3.0 {
         p + (q - p) * (2.0 / 3.0 - t) * 6.0
      } else {
         p
      }
   }
   let q = if l < 0.5 {
      l * (1.0 + s)
   } else {
      l + s - l * s
   };
   let p = 2.0 * l - q;
   RGBA(
      unit(channel(p, q, h + 1.0 / 3.0)),
      unit(channel(p, q, h)),
      unit(channel(p, q, h - 1.0 / 3.0)),
      1.0,
   )
}

pub(crate) fn rgba_to_hsl(rgba: RGBA) -> HSL {
   let RGB(r, g, b) = rgba.to_rgb().clamped();
   let max = r.max(g).max(b);
   let min = r.min(g).min(b);
   let delta = max - min;
   let l = (max + min) / 2.0;
   let denom = 1.0 - (2.0 * l - 1.0).abs();
   HSL {
      h: hue(r, g, b, max, delta),
      s: if delta <= 0.0 || denom <= 0.0 {
         0.0
      } else {
         unit(delta / denom)
      },
      l,
   }
}

/// Measurements and serialization shared by every color type.
///
/// Blanket-implemented for all [`ToRgba`] types.
pub trait ColorInfo: ToRgba {
   /// WCAG relative luminance in `0..=1`, computed from linear light with
   /// the BT.709 coefficients.
   fn luminance(self) -> f32 {
      let RGB(r, g, b) = self.to_rgba().to_rgb().clamped();
      0.2126 * srgb_to_linear(r) + 0.7152 * srgb_to_linear(g) + 0.0722 * srgb_to_linear(b)
   }

   /// Perceived lightness: Oklab `L`, in `0..=1`.
   fn luma(self) -> f32 {
      OKLAB::from_rgb(self.to_rgba().to_rgb()).l
   }

   /// `true` when the color is perceptually light (Oklab `L` above `0.6`),
   /// which is where dark text starts to read better than light text.
   fn is_light(self) -> bool {
      self.luma() > 0.6
   }

   /// WCAG contrast ratio against another color, in `1..=21`. WCAG AA asks
   /// for 4.5 for body text, AAA for 7.
   fn contrast_ratio(self, other: impl ToRgba) -> f32 {
      let (l1, l2) = (self.luminance(), other.luminance());
      let (hi, lo) = if l1 > l2 { (l1, l2) } else { (l2, l1) };
      (hi + 0.05) / (lo + 0.05)
   }

   /// Near black: every channel at or below `0.05`.
   fn is_black(self) -> bool {
      let c = self.to_rgba();
      c.0 <= 0.05 && c.1 <= 0.05 && c.2 <= 0.05
   }

   /// Near white: every channel at or above `0.95`.
   fn is_white(self) -> bool {
      let c = self.to_rgba();
      c.0 >= 0.95 && c.1 >= 0.95 && c.2 >= 0.95
   }

   /// 8-bit channels `(r, g, b, a)`, clamped and rounded.
   fn to_bytes(self) -> (u8, u8, u8, u8) {
      let [r, g, b, a] = self.to_rgba().to_bytes_array();
      (r, g, b, a)
   }

   /// Hex string: `#rrggbb` when opaque, `#rrggbbaa` otherwise. Round-trips
   /// through [`RGBA::from_hex`].
   fn to_hex(self) -> String {
      let (r, g, b, a) = self.to_bytes();
      if a == 255 {
         format!("#{r:02x}{g:02x}{b:02x}")
      } else {
         format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
      }
   }

   /// Hex string that always includes alpha: `#rrggbbaa`.
   fn to_hex_rgba(self) -> String {
      let (r, g, b, a) = self.to_bytes();
      format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
   }
}

impl<T: ToRgba> ColorInfo for T {}
