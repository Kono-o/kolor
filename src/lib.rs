//! Kono's color utilities.
//!
//! `kolor` is a small, dependency-free color crate. It brings together:
//!
//! * Color types: [`RGB`], [`RGBA`], [`HSV`], [`HSL`] and [`OKLAB`].
//! * Conversions between all of them. Every type implements [`ToRgba`] and
//!   [`FromRgba`], so `impl ToRgba` works as an "any color" argument.
//! * Channel arithmetic on [`RGB`] and [`RGBA`] (`+ - * /`) via [`ChannelArray`].
//! * HSV modifiers ([`RGBA::lighten`], [`RGBA::saturate`], ...) and perceptual,
//!   Oklab-based modifiers ([`RGBA::dimmed`], [`RGBA::contrasty`], ...).
//! * Hex parsing and formatting (`"#f80".parse::<RGB>()`, [`ColorInfo::to_hex`]).
//! * A stop-based [`Gradient`] with several interpolation modes, color
//!   spaces (RGB, linear RGB, HSV, Oklab) and wrap modes.
//! * A named palette ([`palette`]), available both as free `RGBA` constants
//!   (`kolor::RED`) and as associated constants (`RGB::RED`, `RGBA::RED`).
//!
//! # Encoding
//!
//! [`RGB`] and [`RGBA`] hold **sRGB-encoded** channels in `0.0..=1.0` — the
//! same values you would write in a hex code. Operations that need linear
//! light (Oklab, luminance, the linear gradient space) decode internally.
//!
//! ```
//! use kolor::*;
//!
//! let accent: RGB = "#ff8800".parse().unwrap();
//! let text = accent.contrasty();           // readable grey on top of `accent`
//! let ramp = Gradient::from_colors(&[RED, BLUE]).with_color_space(GradientColorSpace::Oklab);
//! assert_eq!(ramp.sample(0.0), RED);
//! assert!(accent.contrast_ratio(text) > 3.0);
//! ```
//!
//! # Features
//!
//! * `serde` — (de)serialize colors as hex strings, so config files can say
//!   `accent = "#ff8800"`.

mod adjust;
mod channels;
mod convert;
mod gradient;
mod hex;
mod hsl;
mod hsv;
mod oklab;
pub mod palette;
mod rgb;
#[cfg(feature = "serde")]
mod serde_impl;

pub use channels::*;
pub use convert::{ColorInfo, FromRgba, ToRgba};
pub use gradient::*;
pub use hex::ParseHexError;
pub use hsl::HSL;
pub use hsv::HSV;
pub use oklab::OKLAB;
pub use palette::*;
pub use rgb::{RGB, RGBA};
