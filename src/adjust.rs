//! Color modifiers: HSV tweaks, perceptual (Oklab) tweaks, blending and
//! sRGB transfer functions.

use crate::oklab::{linear_to_srgb, srgb_to_linear};
use crate::rgb::unit;
use crate::{FromRgba, HSV, OKLAB, RGB, RGBA, ToRgba, channel_lerp};

/// Lightness that [`RGBA::dimmed`] pulls towards at full strength.
const DIM_TARGET_L: f32 = 0.2;

impl RGBA {
   /// Add `amount` to the HSV value (brightness), clamped to `0..=1`.
   /// Negative amounts darken. Alpha is preserved.
   pub fn lighten(self, amount: f32) -> Self {
      let mut hsv = HSV::from_rgba(self);
      hsv.v = unit(hsv.v + amount);
      hsv.to_rgba().with_alpha(self.3)
   }

   /// Subtract `amount` from the HSV value. Same as `lighten(-amount)`.
   pub fn darken(self, amount: f32) -> Self {
      self.lighten(-amount)
   }

   /// Add `amount` to the HSV saturation, clamped to `0..=1`.
   /// Negative amounts desaturate. Alpha is preserved.
   pub fn saturate(self, amount: f32) -> Self {
      let mut hsv = HSV::from_rgba(self);
      hsv.s = unit(hsv.s + amount);
      hsv.to_rgba().with_alpha(self.3)
   }

   /// Subtract `amount` from the HSV saturation.
   pub fn desaturate(self, amount: f32) -> Self {
      self.saturate(-amount)
   }

   /// Rotate the hue by `degrees`. Alpha is preserved.
   pub fn rotate_hue(self, degrees: f32) -> Self {
      let hsv = HSV::from_rgba(self);
      HSV::new(hsv.h + degrees, hsv.s, hsv.v)
         .to_rgba()
         .with_alpha(self.3)
   }

   /// Invert each color channel (`1 - c`). Alpha is preserved.
   pub fn invert(self) -> Self {
      RGBA(1.0 - self.0, 1.0 - self.1, 1.0 - self.2, self.3)
   }

   /// Perceptual inversion: flips Oklab lightness and hue (`L → 1 - L`,
   /// `a → -a`, `b → -b`). Unlike [`invert`](RGBA::invert), mid-greys stay
   /// mid-grey and the result keeps similar perceived contrast.
   pub fn invert_perceptual(self) -> Self {
      let lab = OKLAB::from(self);
      OKLAB::new(1.0 - lab.l, -lab.a, -lab.b)
         .to_rgb()
         .to_rgba(self.3)
   }

   /// Dim towards a dark tone in Oklab, keeping the hue.
   ///
   /// `amount` is clamped to `0..=1`: `0` leaves the color unchanged, `1`
   /// pulls lightness all the way to `0.2`. Colors already darker than that
   /// are lifted slightly rather than crushed to black. Chroma shrinks in
   /// step with lightness so the result stays inside the sRGB gamut instead
   /// of being clipped (which would shift its hue and lightness).
   pub fn dimmed(self, amount: f32) -> Self {
      let t = unit(amount);
      let lab = OKLAB::from(self);
      let l = lab.l + (DIM_TARGET_L - lab.l) * t;
      let k = if lab.l > l && lab.l > 0.0 {
         l / lab.l
      } else {
         1.0
      };
      OKLAB::new(l, lab.a * k, lab.b * k).to_rgb().to_rgba(self.3)
   }

   /// A grey that reads well on top of this color, chosen by Oklab
   /// lightness. Tuned for terminal UIs: dark backgrounds get a soft white,
   /// light backgrounds a near black. Alpha is preserved.
   pub fn contrasty(self) -> Self {
      let l = OKLAB::from(self).l;
      let target = if l < 0.25 {
         0.97
      } else if l < 0.5 {
         0.85 - l * 0.6
      } else if l < 0.75 {
         0.35 - (l - 0.5) * 0.8
      } else {
         0.05
      };
      OKLAB::new(target, 0.0, 0.0).to_rgb().to_rgba(self.3)
   }

   /// Perceptual greyscale: keeps Oklab lightness, drops chroma.
   pub fn grayscale(self) -> Self {
      let lab = OKLAB::from(self);
      OKLAB::new(lab.l, 0.0, 0.0).to_rgb().to_rgba(self.3)
   }

   /// Channel-wise linear interpolation in sRGB space (fast; can look
   /// muddy). `t` is clamped to `0..=1`.
   pub fn lerp(self, other: impl ToRgba, t: f32) -> Self {
      channel_lerp(self, other.to_rgba(), t)
   }

   /// Perceptual blend in Oklab space. `t` is clamped to `0..=1`; alpha is
   /// interpolated linearly.
   pub fn mix(self, other: impl ToRgba, t: f32) -> Self {
      let other = other.to_rgba();
      let t = unit(t);
      let rgb = OKLAB::from(self).lerp(OKLAB::from(other), t).to_rgb();
      rgb.to_rgba(self.3 + (other.3 - self.3) * t)
   }

   /// Decode sRGB to linear light (the sRGB EOTF). Alpha is unchanged.
   pub fn to_linear(self) -> Self {
      RGBA(
         srgb_to_linear(self.0),
         srgb_to_linear(self.1),
         srgb_to_linear(self.2),
         self.3,
      )
   }

   /// Encode linear light as sRGB (the sRGB OETF). Alpha is unchanged.
   pub fn to_srgb(self) -> Self {
      RGBA(
         linear_to_srgb(self.0),
         linear_to_srgb(self.1),
         linear_to_srgb(self.2),
         self.3,
      )
   }
}

/// Mirror an `RGBA -> RGBA` modifier on `RGB`.
macro_rules! mirror_on_rgb {
   ($( $(#[$doc:meta])* $name:ident($($arg:ident: $ty:ty),*) );* $(;)?) => {
      impl RGB {
         $(
            $(#[$doc])*
            pub fn $name(self, $($arg: $ty),*) -> Self {
               self.to_rgba(1.0).$name($($arg),*).to_rgb()
            }
         )*
      }
   };
}

mirror_on_rgb! {
   /// See [`RGBA::lighten`].
   lighten(amount: f32);
   /// See [`RGBA::darken`].
   darken(amount: f32);
   /// See [`RGBA::saturate`].
   saturate(amount: f32);
   /// See [`RGBA::desaturate`].
   desaturate(amount: f32);
   /// See [`RGBA::rotate_hue`].
   rotate_hue(degrees: f32);
   /// See [`RGBA::invert`].
   invert();
   /// See [`RGBA::invert_perceptual`].
   invert_perceptual();
   /// See [`RGBA::dimmed`].
   dimmed(amount: f32);
   /// See [`RGBA::contrasty`].
   contrasty();
   /// See [`RGBA::grayscale`].
   grayscale();
   /// See [`RGBA::to_linear`].
   to_linear();
   /// See [`RGBA::to_srgb`].
   to_srgb();
}

impl RGB {
   /// See [`RGBA::lerp`].
   pub fn lerp(self, other: impl ToRgba, t: f32) -> Self {
      self.to_rgba(1.0).lerp(other, t).to_rgb()
   }

   /// See [`RGBA::mix`].
   pub fn mix(self, other: impl ToRgba, t: f32) -> Self {
      self.to_rgba(1.0).mix(other, t).to_rgb()
   }
}
