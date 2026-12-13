//! The [`RGB`] and [`RGBA`] types.

/// An opaque color with three sRGB-encoded channels in `0.0..=1.0`.
///
/// Fields are public: `.0` red, `.1` green, `.2` blue. Accessors
/// ([`r`](RGB::r), [`set_r`](RGB::set_r), ...) exist for call sites that
/// prefer names.
///
/// `RGB` supports channel arithmetic (`+`, `-`, `*`, `/`), converts to and
/// from every other color type, and shares all of [`RGBA`]'s modifiers.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct RGB(pub f32, pub f32, pub f32);

/// A color with three sRGB-encoded channels and a straight (non
/// premultiplied) alpha channel, all in `0.0..=1.0`.
///
/// Fields are public: `.0` red, `.1` green, `.2` blue, `.3` alpha
/// (`0.0` transparent, `1.0` opaque).
///
/// `RGBA` is the interchange type of the crate: every other color type
/// converts through it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct RGBA(pub f32, pub f32, pub f32, pub f32);

impl Default for RGBA {
   /// Opaque black.
   fn default() -> Self {
      RGBA(0.0, 0.0, 0.0, 1.0)
   }
}

impl RGB {
   /// Construct from three channels.
   pub const fn new(r: f32, g: f32, b: f32) -> Self {
      RGB(r, g, b)
   }

   /// A grey with every channel set to `lum`.
   pub const fn grey(lum: f32) -> Self {
      RGB(lum, lum, lum)
   }

   /// Construct from 8-bit channels.
   pub fn from_bytes(r: u8, g: u8, b: u8) -> Self {
      RGB(byte_to_unit(r), byte_to_unit(g), byte_to_unit(b))
   }

   /// Drop the alpha channel of an [`RGBA`].
   pub const fn from_rgba(rgba: RGBA) -> Self {
      RGB(rgba.0, rgba.1, rgba.2)
   }

   /// Attach an alpha channel.
   pub const fn to_rgba(self, alpha: f32) -> RGBA {
      RGBA(self.0, self.1, self.2, alpha)
   }

   /// Alias of [`to_rgba`](RGB::to_rgba).
   pub const fn with_alpha(self, alpha: f32) -> RGBA {
      self.to_rgba(alpha)
   }

   /// Construct from a packed `0xRRGGBB` integer (the top byte is ignored).
   pub fn from_hex_u32(hex: u32) -> Self {
      let [_, r, g, b] = hex.to_be_bytes();
      RGB::from_bytes(r, g, b)
   }

   /// Encode as a packed `0xRRGGBB` integer.
   pub fn to_hex_u32(self) -> u32 {
      let [r, g, b, _] = self.to_rgba(1.0).to_bytes_array();
      u32::from_be_bytes([0, r, g, b])
   }

   /// Red channel.
   pub const fn r(&self) -> f32 {
      self.0
   }
   /// Green channel.
   pub const fn g(&self) -> f32 {
      self.1
   }
   /// Blue channel.
   pub const fn b(&self) -> f32 {
      self.2
   }
   /// Set the red channel.
   pub fn set_r(&mut self, v: f32) {
      self.0 = v;
   }
   /// Set the green channel.
   pub fn set_g(&mut self, v: f32) {
      self.1 = v;
   }
   /// Set the blue channel.
   pub fn set_b(&mut self, v: f32) {
      self.2 = v;
   }

   /// Clamp every channel to `0.0..=1.0`. `NaN` becomes `0.0`.
   pub fn clamped(self) -> Self {
      RGB(unit(self.0), unit(self.1), unit(self.2))
   }
}

impl RGBA {
   /// Construct from four channels.
   pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
      RGBA(r, g, b, a)
   }

   /// An opaque grey with every color channel set to `lum`.
   pub const fn grey(lum: f32) -> Self {
      RGBA(lum, lum, lum, 1.0)
   }

   /// Fully transparent black.
   pub const TRANSPARENT: RGBA = RGBA(0.0, 0.0, 0.0, 0.0);

   /// Construct from an [`RGB`] and an alpha value.
   pub const fn from_rgb(rgb: RGB, alpha: f32) -> Self {
      RGBA(rgb.0, rgb.1, rgb.2, alpha)
   }

   /// Drop the alpha channel.
   pub const fn to_rgb(self) -> RGB {
      RGB(self.0, self.1, self.2)
   }

   /// Replace the alpha channel.
   pub const fn with_alpha(self, a: f32) -> Self {
      RGBA(self.0, self.1, self.2, a)
   }

   /// Construct from 8-bit channels.
   pub fn from_bytes(r: u8, g: u8, b: u8, a: u8) -> Self {
      RGBA(
         byte_to_unit(r),
         byte_to_unit(g),
         byte_to_unit(b),
         byte_to_unit(a),
      )
   }

   /// Encode as 8-bit channels `[r, g, b, a]`, clamping and rounding.
   pub fn to_bytes_array(self) -> [u8; 4] {
      [
         unit_to_byte(self.0),
         unit_to_byte(self.1),
         unit_to_byte(self.2),
         unit_to_byte(self.3),
      ]
   }

   /// Construct from a packed `0xRRGGBBAA` integer.
   pub fn from_hex_u32(hex: u32) -> Self {
      let [r, g, b, a] = hex.to_be_bytes();
      RGBA::from_bytes(r, g, b, a)
   }

   /// Encode as a packed `0xRRGGBBAA` integer.
   pub fn to_hex_u32(self) -> u32 {
      u32::from_be_bytes(self.to_bytes_array())
   }

   /// Red channel.
   pub const fn r(&self) -> f32 {
      self.0
   }
   /// Green channel.
   pub const fn g(&self) -> f32 {
      self.1
   }
   /// Blue channel.
   pub const fn b(&self) -> f32 {
      self.2
   }
   /// Alpha channel.
   pub const fn a(&self) -> f32 {
      self.3
   }
   /// Set the red channel.
   pub fn set_r(&mut self, v: f32) {
      self.0 = v;
   }
   /// Set the green channel.
   pub fn set_g(&mut self, v: f32) {
      self.1 = v;
   }
   /// Set the blue channel.
   pub fn set_b(&mut self, v: f32) {
      self.2 = v;
   }
   /// Set the alpha channel.
   pub fn set_a(&mut self, v: f32) {
      self.3 = v;
   }

   /// Clamp every channel to `0.0..=1.0`. `NaN` becomes `0.0`.
   pub fn clamped(self) -> Self {
      RGBA(unit(self.0), unit(self.1), unit(self.2), unit(self.3))
   }

   /// Composite `self` over an opaque `background` ("source over"),
   /// returning the opaque result.
   pub fn over(self, background: RGB) -> RGB {
      let a = unit(self.3);
      RGB(
         background.0 + (self.0 - background.0) * a,
         background.1 + (self.1 - background.1) * a,
         background.2 + (self.2 - background.2) * a,
      )
   }
}

/// Clamp to `0.0..=1.0`, mapping `NaN` to `0.0`.
pub(crate) fn unit(v: f32) -> f32 {
   if v.is_nan() { 0.0 } else { v.clamp(0.0, 1.0) }
}

pub(crate) fn byte_to_unit(b: u8) -> f32 {
   f32::from(b) / 255.0
}

pub(crate) fn unit_to_byte(v: f32) -> u8 {
   // `unit` guarantees 0..=255 after scaling, so the cast cannot truncate.
   (unit(v) * 255.0).round() as u8
}
