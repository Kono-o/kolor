//! A stop-based color gradient.

use crate::oklab::{linear_to_srgb, srgb_to_linear};
use crate::{FromRgba, HSV, OKLAB, RGBA, ToRgba, channel_lerp};

/// A control point: a position on the `0..=1` axis and its color.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct GradientStop {
   /// Position in `0..=1`.
   pub position: f32,
   /// Color at this position.
   pub color: RGBA,
}

/// How to move between two stops.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum GradientInterp {
   /// Straight blend.
   #[default]
   Linear,
   /// No blending: hold the left stop's color until the next stop.
   Step,
   /// Smooth Hermite easing (`t²(3 − 2t)`), soft at both ends.
   SmoothStep,
}

/// Which color space blending happens in.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum GradientColorSpace {
   /// Blend sRGB channels directly. Cheapest; midpoints can look muddy.
   #[default]
   Rgb,
   /// Blend in linear light. Physically correct mixing of light.
   LinearRgb,
   /// Blend in HSV along the shorter way around the hue wheel. Good for
   /// rainbow-like ramps.
   Hsv,
   /// Blend in Oklab. Perceptually even; usually the nicest-looking choice.
   Oklab,
}

/// What happens to positions outside `0..=1`.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum GradientWrap {
   /// Clamp to the ends.
   #[default]
   Clamp,
   /// Start over: `1.25` samples like `0.25`.
   Repeat,
   /// Bounce back and forth: `1.25` samples like `0.75`.
   PingPong,
}

/// Maps a position to a color by blending between sorted stops.
///
/// ```
/// use kolor::*;
///
/// let g = Gradient::from_colors(&[BLACK, WHITE]);
/// assert_eq!(g.sample(0.0), BLACK);
/// assert_eq!(g.sample(1.0), WHITE);
///
/// let fancy = Gradient::from_colors(&[RED, BLUE])
///    .with_color_space(GradientColorSpace::Oklab)
///    .with_interp(GradientInterp::SmoothStep)
///    .with_wrap(GradientWrap::PingPong);
/// let five = fancy.sample_n(5);
/// assert_eq!(five.len(), 5);
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Gradient {
   stops: Vec<GradientStop>,
   interp: GradientInterp,
   color_space: GradientColorSpace,
   wrap: GradientWrap,
}

impl Gradient {
   /// An empty gradient: linear RGB blending, clamped. Sampling an empty
   /// gradient returns [`RGBA::TRANSPARENT`].
   pub fn new() -> Self {
      Self::default()
   }

   /// Evenly spaced stops, one per color. A single color gives a flat
   /// gradient; an empty slice an empty one.
   pub fn from_colors(colors: &[impl ToRgba]) -> Self {
      let mut g = Gradient::new();
      let last = colors.len().saturating_sub(1).max(1) as f32;
      for (i, c) in colors.iter().enumerate() {
         g.add_stop(i as f32 / last, *c);
      }
      g
   }

   /// A two-stop gradient from `a` to `b`.
   pub fn two_color(a: impl ToRgba, b: impl ToRgba) -> Self {
      let mut g = Gradient::new();
      g.add_stop(0.0, a).add_stop(1.0, b);
      g
   }

   /// A full trip around the hue wheel (red → yellow → green → cyan → blue
   /// → magenta → red), blended in HSV.
   pub fn rainbow() -> Self {
      let mut g = Gradient::new().with_color_space(GradientColorSpace::Hsv);
      for i in 0..=6 {
         let hue = i as f32 * 60.0;
         g.add_stop(hue / 360.0, HSV::new(hue, 1.0, 1.0));
      }
      g
   }

   /// Black → red → orange → yellow → white.
   pub fn fire() -> Self {
      let mut g = Gradient::new();
      g.add_stop(0.0, crate::BLACK)
         .add_stop(0.25, crate::RED)
         .add_stop(0.5, crate::ORANGE)
         .add_stop(0.75, crate::YELLOW)
         .add_stop(1.0, crate::WHITE);
      g
   }

   /// Black → white.
   pub fn grayscale() -> Self {
      Gradient::two_color(crate::BLACK, crate::WHITE)
   }

   /// Add a stop. `position` is clamped to `0..=1`; a `NaN` position is
   /// ignored. Stops stay sorted, and a stop added at an existing position
   /// goes after the stops already there, which makes a hard edge.
   pub fn add_stop(&mut self, position: f32, color: impl ToRgba) -> &mut Self {
      if position.is_nan() {
         return self;
      }
      let position = position.clamp(0.0, 1.0);
      let idx = self.stops.partition_point(|s| s.position <= position);
      self.stops.insert(
         idx,
         GradientStop {
            position,
            color: color.to_rgba(),
         },
      );
      self
   }

   /// Builder form of [`add_stop`](Gradient::add_stop).
   pub fn with_stop(mut self, position: f32, color: impl ToRgba) -> Self {
      self.add_stop(position, color);
      self
   }

   /// Remove and return the stop at `index`, if it exists.
   pub fn remove_stop(&mut self, index: usize) -> Option<GradientStop> {
      (index < self.stops.len()).then(|| self.stops.remove(index))
   }

   /// The stops, sorted by position.
   pub fn stops(&self) -> &[GradientStop] {
      &self.stops
   }

   /// Remove every stop.
   pub fn clear(&mut self) {
      self.stops.clear();
   }

   /// Number of stops.
   pub fn len(&self) -> usize {
      self.stops.len()
   }

   /// `true` when there are no stops.
   pub fn is_empty(&self) -> bool {
      self.stops.is_empty()
   }

   /// The first stop.
   pub fn first(&self) -> Option<&GradientStop> {
      self.stops.first()
   }

   /// The last stop.
   pub fn last(&self) -> Option<&GradientStop> {
      self.stops.last()
   }

   /// Current interpolation mode.
   pub fn interp(&self) -> GradientInterp {
      self.interp
   }

   /// Current blending color space.
   pub fn color_space(&self) -> GradientColorSpace {
      self.color_space
   }

   /// Current wrap mode.
   pub fn wrap(&self) -> GradientWrap {
      self.wrap
   }

   /// Set the interpolation mode.
   pub fn set_interp(&mut self, mode: GradientInterp) -> &mut Self {
      self.interp = mode;
      self
   }

   /// Set the blending color space.
   pub fn set_color_space(&mut self, space: GradientColorSpace) -> &mut Self {
      self.color_space = space;
      self
   }

   /// Set the wrap mode.
   pub fn set_wrap(&mut self, wrap: GradientWrap) -> &mut Self {
      self.wrap = wrap;
      self
   }

   /// Builder form of [`set_interp`](Gradient::set_interp).
   pub fn with_interp(mut self, mode: GradientInterp) -> Self {
      self.interp = mode;
      self
   }

   /// Builder form of [`set_color_space`](Gradient::set_color_space).
   pub fn with_color_space(mut self, space: GradientColorSpace) -> Self {
      self.color_space = space;
      self
   }

   /// Builder form of [`set_wrap`](Gradient::set_wrap).
   pub fn with_wrap(mut self, wrap: GradientWrap) -> Self {
      self.wrap = wrap;
      self
   }

   /// Mirror the gradient: the color at `t` moves to `1 - t`.
   pub fn reverse(&mut self) -> &mut Self {
      self.stops.reverse();
      for s in &mut self.stops {
         s.position = 1.0 - s.position;
      }
      self
   }

   /// Map `t` into `0..=1` according to the wrap mode. `NaN` maps to `0`.
   fn wrap_t(&self, t: f32) -> f32 {
      if t.is_nan() {
         return 0.0;
      }
      if !t.is_finite() {
         return t.clamp(0.0, 1.0);
      }
      match self.wrap {
         GradientWrap::Clamp => t.clamp(0.0, 1.0),
         GradientWrap::Repeat => t.rem_euclid(1.0),
         GradientWrap::PingPong => {
            let m = t.rem_euclid(2.0);
            if m > 1.0 { 2.0 - m } else { m }
         }
      }
   }

   /// The color at position `t`.
   ///
   /// An empty gradient returns [`RGBA::TRANSPARENT`]; one stop returns its
   /// color everywhere. Before the first stop or after the last, the
   /// nearest stop's color is returned.
   pub fn sample(&self, t: f32) -> RGBA {
      let (first, last) = match (self.stops.first(), self.stops.last()) {
         (Some(f), Some(l)) => (f, l),
         _ => return RGBA::TRANSPARENT,
      };
      let t = self.wrap_t(t);
      // Index of the first stop strictly after `t`.
      let idx = self.stops.partition_point(|s| s.position <= t);
      if idx == 0 {
         return first.color;
      }
      if idx == self.stops.len() {
         return last.color;
      }
      let (a, b) = (self.stops[idx - 1], self.stops[idx]);
      // `a.position <= t < b.position`, so the span is never zero.
      let local = (t - a.position) / (b.position - a.position);
      let local = match self.interp {
         GradientInterp::Linear => local,
         GradientInterp::Step => 0.0,
         GradientInterp::SmoothStep => local * local * (3.0 - 2.0 * local),
      };
      blend(a.color, b.color, local, self.color_space)
   }

   /// `count` colors evenly spaced from `t = 0` to `t = 1`. One color
   /// samples `t = 0`; zero returns an empty vec.
   pub fn sample_n(&self, count: usize) -> Vec<RGBA> {
      let last = count.saturating_sub(1).max(1) as f32;
      (0..count).map(|i| self.sample(i as f32 / last)).collect()
   }
}

fn blend(a: RGBA, b: RGBA, t: f32, space: GradientColorSpace) -> RGBA {
   // Exact endpoints: avoid round-trip error from the non-RGB spaces.
   if t <= 0.0 {
      return a;
   }
   if t >= 1.0 {
      return b;
   }
   let alpha = a.3 + (b.3 - a.3) * t;
   match space {
      GradientColorSpace::Rgb => channel_lerp(a, b, t),
      GradientColorSpace::LinearRgb => {
         let mix = |x: f32, y: f32| {
            let (x, y) = (srgb_to_linear(x), srgb_to_linear(y));
            linear_to_srgb(x + (y - x) * t)
         };
         RGBA(mix(a.0, b.0), mix(a.1, b.1), mix(a.2, b.2), alpha)
      }
      GradientColorSpace::Oklab => OKLAB::from(a)
         .lerp(OKLAB::from(b), t)
         .to_rgb()
         .to_rgba(alpha),
      GradientColorSpace::Hsv => {
         let (ha, hb) = (HSV::from_rgba(a), HSV::from_rgba(b));
         // A grey has no meaningful hue; borrow the other side's so that
         // e.g. white → blue does not swing through magenta.
         let (from_h, to_h) = match (ha.s > 0.0, hb.s > 0.0) {
            (false, true) => (hb.h, hb.h),
            (true, false) => (ha.h, ha.h),
            _ => (ha.h, hb.h),
         };
         HSV::new(
            hue_lerp(from_h, to_h, t),
            ha.s + (hb.s - ha.s) * t,
            ha.v + (hb.v - ha.v) * t,
         )
         .to_rgba()
         .with_alpha(alpha)
      }
   }
}

/// Interpolate two hue angles along the shorter arc.
fn hue_lerp(a: f32, b: f32, t: f32) -> f32 {
   let mut diff = (b - a).rem_euclid(360.0);
   if diff > 180.0 {
      diff -= 360.0;
   }
   a + diff * t // HSV::new wraps the result
}
