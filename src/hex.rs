//! Hex parsing and formatting.

use crate::ColorInfo;
use crate::rgb::{RGB, RGBA};
use std::fmt;
use std::str::FromStr;

/// Error returned when a hex color string cannot be parsed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseHexError {
   /// The digit count (after an optional `#`) is not 3, 4, 6 or 8.
   InvalidLength(usize),
   /// The string contains a character that is not a hex digit.
   InvalidDigit(char),
}

impl fmt::Display for ParseHexError {
   fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
      match self {
         ParseHexError::InvalidLength(n) => write!(
            f,
            "hex color must have 3, 4, 6 or 8 digits (optionally prefixed with '#'), got {n}"
         ),
         ParseHexError::InvalidDigit(c) => write!(f, "invalid hex digit {c:?} in color"),
      }
   }
}

impl std::error::Error for ParseHexError {}

/// Parse `#RGB`, `#RGBA`, `#RRGGBB` or `#RRGGBBAA` (the `#` is optional).
/// Surrounding whitespace is ignored.
fn parse(hex: &str) -> Result<[u8; 4], ParseHexError> {
   let hex = hex.trim();
   let hex = hex.strip_prefix('#').unwrap_or(hex);
   // Validate every character up front: this rejects signs that
   // `from_str_radix` would accept ("+fffff") and keeps the byte slicing
   // below on char boundaries.
   if let Some(c) = hex.chars().find(|c| !c.is_ascii_hexdigit()) {
      return Err(ParseHexError::InvalidDigit(c));
   }
   let digits = hex.as_bytes();
   let nibble = |i: usize| (digits[i] as char).to_digit(16).unwrap_or(0) as u8;
   let byte = |i: usize| nibble(i) << 4 | nibble(i + 1);
   match digits.len() {
      3 => Ok([nibble(0) * 17, nibble(1) * 17, nibble(2) * 17, 255]),
      4 => Ok([
         nibble(0) * 17,
         nibble(1) * 17,
         nibble(2) * 17,
         nibble(3) * 17,
      ]),
      6 => Ok([byte(0), byte(2), byte(4), 255]),
      8 => Ok([byte(0), byte(2), byte(4), byte(6)]),
      n => Err(ParseHexError::InvalidLength(n)),
   }
}

impl RGBA {
   /// Parse a hex color: `#RGB`, `#RGBA`, `#RRGGBB` or `#RRGGBBAA`.
   ///
   /// The `#` is optional and surrounding whitespace is ignored. Formats
   /// without alpha are opaque.
   ///
   /// ```
   /// use kolor::RGBA;
   /// assert_eq!(RGBA::from_hex("#f80").unwrap(), RGBA::from_bytes(255, 136, 0, 255));
   /// assert_eq!(RGBA::from_hex("ff880080").unwrap().to_bytes_array(), [255, 136, 0, 128]);
   /// assert!(RGBA::from_hex("#12345").is_err());
   /// ```
   pub fn from_hex(hex: &str) -> Result<Self, ParseHexError> {
      let [r, g, b, a] = parse(hex)?;
      Ok(RGBA::from_bytes(r, g, b, a))
   }
}

impl RGB {
   /// Parse a hex color. Accepts the same formats as [`RGBA::from_hex`];
   /// an alpha component, if present, is discarded.
   pub fn from_hex(hex: &str) -> Result<Self, ParseHexError> {
      RGBA::from_hex(hex).map(RGBA::to_rgb)
   }
}

impl FromStr for RGBA {
   type Err = ParseHexError;
   fn from_str(s: &str) -> Result<Self, Self::Err> {
      RGBA::from_hex(s)
   }
}

impl FromStr for RGB {
   type Err = ParseHexError;
   fn from_str(s: &str) -> Result<Self, Self::Err> {
      RGB::from_hex(s)
   }
}

/// Formats as `#rrggbb`, or `#rrggbbaa` when not fully opaque.
impl fmt::Display for RGBA {
   fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
      f.write_str(&self.to_hex())
   }
}

/// Formats as `#rrggbb`.
impl fmt::Display for RGB {
   fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
      f.write_str(&self.to_hex())
   }
}
