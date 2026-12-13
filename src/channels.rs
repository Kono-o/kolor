//! Channel-wise arithmetic and the [`ChannelArray`] trait.
//!
//! [`RGB`] and [`RGBA`] implement [`ChannelArray`] and get `+`, `-`, `*`
//! (by color or by scalar) and `/` (by scalar) from it. Results are not
//! clamped; call `.clamped()` when you need a displayable color.

use crate::{RGB, RGBA};
use std::array;

/// Colors whose channels can be viewed as a fixed-size float array.
pub trait ChannelArray<const N: usize>: Copy {
   /// The channels as an array.
   fn to_array(self) -> [f32; N];
   /// Build from an array of channels.
   fn from_array(arr: [f32; N]) -> Self;
}

impl ChannelArray<4> for RGBA {
   fn to_array(self) -> [f32; 4] {
      [self.0, self.1, self.2, self.3]
   }
   fn from_array([r, g, b, a]: [f32; 4]) -> Self {
      RGBA(r, g, b, a)
   }
}

impl ChannelArray<3> for RGB {
   fn to_array(self) -> [f32; 3] {
      [self.0, self.1, self.2]
   }
   fn from_array([r, g, b]: [f32; 3]) -> Self {
      RGB(r, g, b)
   }
}

fn zip<T: ChannelArray<N>, const N: usize>(a: T, b: T, f: impl Fn(f32, f32) -> f32) -> T {
   let (a, b) = (a.to_array(), b.to_array());
   T::from_array(array::from_fn(|i| f(a[i], b[i])))
}

fn map<T: ChannelArray<N>, const N: usize>(a: T, f: impl Fn(f32) -> f32) -> T {
   T::from_array(a.to_array().map(f))
}

/// Linear interpolation between two colors, channel by channel.
/// `t` is clamped to `0..=1`; `NaN` counts as `0`.
pub fn channel_lerp<T: ChannelArray<N>, const N: usize>(a: T, b: T, t: f32) -> T {
   let t = crate::rgb::unit(t);
   zip(a, b, |x, y| x + (y - x) * t)
}

/// Channel-wise addition.
pub fn channel_add<T: ChannelArray<N>, const N: usize>(a: T, b: T) -> T {
   zip(a, b, |x, y| x + y)
}

/// Channel-wise subtraction.
pub fn channel_sub<T: ChannelArray<N>, const N: usize>(a: T, b: T) -> T {
   zip(a, b, |x, y| x - y)
}

/// Channel-wise multiplication.
pub fn channel_mul<T: ChannelArray<N>, const N: usize>(a: T, b: T) -> T {
   zip(a, b, |x, y| x * y)
}

/// Multiply every channel by `s`.
pub fn channel_mul_scalar<T: ChannelArray<N>, const N: usize>(a: T, s: f32) -> T {
   map(a, |x| x * s)
}

/// Divide every channel by `s`.
///
/// Dividing by zero (or by a value too small to divide by safely) returns
/// `a` unchanged instead of producing infinities.
pub fn channel_div_scalar<T: ChannelArray<N>, const N: usize>(a: T, s: f32) -> T {
   if s.abs() < f32::EPSILON || s.is_nan() {
      return a;
   }
   map(a, |x| x / s)
}

macro_rules! impl_channel_ops {
   ($ty:ty, $n:literal) => {
      impl std::ops::Add for $ty {
         type Output = Self;
         fn add(self, rhs: Self) -> Self {
            channel_add(self, rhs)
         }
      }
      impl std::ops::Sub for $ty {
         type Output = Self;
         fn sub(self, rhs: Self) -> Self {
            channel_sub(self, rhs)
         }
      }
      impl std::ops::Mul for $ty {
         type Output = Self;
         fn mul(self, rhs: Self) -> Self {
            channel_mul(self, rhs)
         }
      }
      impl std::ops::Mul<f32> for $ty {
         type Output = Self;
         fn mul(self, rhs: f32) -> Self {
            channel_mul_scalar(self, rhs)
         }
      }
      impl std::ops::Div<f32> for $ty {
         type Output = Self;
         fn div(self, rhs: f32) -> Self {
            channel_div_scalar(self, rhs)
         }
      }
      impl std::ops::AddAssign for $ty {
         fn add_assign(&mut self, rhs: Self) {
            *self = *self + rhs;
         }
      }
      impl std::ops::SubAssign for $ty {
         fn sub_assign(&mut self, rhs: Self) {
            *self = *self - rhs;
         }
      }
      impl std::ops::MulAssign<f32> for $ty {
         fn mul_assign(&mut self, rhs: f32) {
            *self = *self * rhs;
         }
      }
      impl std::ops::DivAssign<f32> for $ty {
         fn div_assign(&mut self, rhs: f32) {
            *self = *self / rhs;
         }
      }
      impl From<[f32; $n]> for $ty {
         fn from(arr: [f32; $n]) -> Self {
            Self::from_array(arr)
         }
      }
      impl From<$ty> for [f32; $n] {
         fn from(c: $ty) -> Self {
            c.to_array()
         }
      }
   };
}

impl_channel_ops!(RGBA, 4);
impl_channel_ops!(RGB, 3);

impl From<(f32, f32, f32, f32)> for RGBA {
   fn from((r, g, b, a): (f32, f32, f32, f32)) -> Self {
      RGBA(r, g, b, a)
   }
}

impl From<(f32, f32, f32)> for RGB {
   fn from((r, g, b): (f32, f32, f32)) -> Self {
      RGB(r, g, b)
   }
}
