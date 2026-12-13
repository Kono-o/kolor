//! The named palette.
//!
//! Every color is available three ways:
//!
//! * as a free `RGBA` constant: `kolor::CRIMSON`
//! * as an associated constant: `RGBA::CRIMSON`, `RGB::CRIMSON`
//! * by name at runtime: [`by_name("crimson")`](by_name)
//!
//! All palette colors are opaque.

use crate::{RGB, RGBA};

macro_rules! palette {
   ($( $(#[$doc:meta])* $name:ident = ($r:expr, $g:expr, $b:expr); )*) => {
      $( $(#[$doc])* pub const $name: RGBA = RGBA($r, $g, $b, 1.0); )*

      #[allow(missing_docs)]
      impl RGBA {
         $( pub const $name: RGBA = RGBA($r, $g, $b, 1.0); )*
      }

      #[allow(missing_docs)]
      impl RGB {
         $( pub const $name: RGB = RGB($r, $g, $b); )*
      }

      /// Every palette entry as `(UPPER_SNAKE_NAME, color)`, in palette order.
      pub const ALL: &[(&str, RGBA)] = &[ $( (stringify!($name), $name) ),* ];
   };
}

palette! {
   // Reds
   /// `(1.0, 0.0, 0.0)`
   RED = (1.0, 0.0, 0.0);
   /// `(0.86, 0.08, 0.24)`
   CRIMSON = (0.86, 0.08, 0.24);
   /// `(1.0, 0.75, 0.8)`
   PINK = (1.0, 0.75, 0.8);
   /// `(1.0, 0.4, 0.5)`
   BLUSH = (1.0, 0.4, 0.5);
   /// `(1.0, 0.5, 0.31)`
   CORAL = (1.0, 0.5, 0.31);
   /// `(1.0, 0.14, 0.0)`
   SCARLET = (1.0, 0.14, 0.0);
   /// `(0.89, 0.26, 0.2)`
   VERMILION = (0.89, 0.26, 0.2);
   /// `(0.89, 0.06, 0.37)`
   RASPBERRY = (0.89, 0.06, 0.37);
   /// `(0.5, 0.0, 0.0)`
   MAROON = (0.5, 0.0, 0.0);
   /// `(0.6, 0.0, 0.13)`
   BURGUNDY = (0.6, 0.0, 0.13);
   /// `(0.98, 0.5, 0.45)`
   SALMON = (0.98, 0.5, 0.45);
   /// `(0.4, 0.0, 0.04)`
   ROSEWOOD = (0.4, 0.0, 0.04);
   /// `(0.65, 0.16, 0.16)`
   MAHOGANY = (0.65, 0.16, 0.16);

   // Oranges
   /// `(1.0, 0.65, 0.0)`
   ORANGE = (1.0, 0.65, 0.0);
   /// `(1.0, 0.75, 0.0)`
   AMBER = (1.0, 0.75, 0.0);
   /// `(1.0, 0.84, 0.0)`
   GOLD = (1.0, 0.84, 0.0);
   /// `(1.0, 0.58, 0.0)`
   TANGERINE = (1.0, 0.58, 0.0);
   /// `(1.0, 0.78, 0.35)`
   TOPAZ = (1.0, 0.78, 0.35);

   // Yellows
   /// `(1.0, 1.0, 0.0)`
   YELLOW = (1.0, 1.0, 0.0);
   /// `(1.0, 0.97, 0.44)`
   LEMON = (1.0, 0.97, 0.44);
   /// `(1.0, 0.75, 0.2)`
   MANGO = (1.0, 0.75, 0.2);
   /// `(1.0, 0.86, 0.35)`
   MUSTARD = (1.0, 0.86, 0.35);

   // Greens
   /// `(0.75, 1.0, 0.0)`
   LIME = (0.75, 1.0, 0.0);
   /// `(0.0, 1.0, 0.5)`
   SPRING = (0.0, 1.0, 0.5);
   /// `(0.18, 0.55, 0.34)`
   SEA = (0.18, 0.55, 0.34);
   /// `(0.13, 0.55, 0.13)`
   FOREST = (0.13, 0.55, 0.13);
   /// `(0.0, 1.0, 0.0)`
   GREEN = (0.0, 1.0, 0.0);
   /// `(0.31, 0.78, 0.47)`
   EMERALD = (0.31, 0.78, 0.47);
   /// `(0.0, 0.66, 0.42)`
   JADE = (0.0, 0.66, 0.42);
   /// `(0.42, 0.74, 0.42)`
   FERN = (0.42, 0.74, 0.42);
   /// `(0.5, 0.5, 0.0)`
   OLIVE = (0.5, 0.5, 0.0);
   /// `(0.67, 0.88, 0.69)`
   CELADON = (0.67, 0.88, 0.69);
   /// `(0.74, 1.0, 0.85)`
   MINT = (0.74, 1.0, 0.85);

   // Cyans & blues
   /// `(0.0, 0.5, 0.5)`
   TEAL = (0.0, 0.5, 0.5);
   /// `(0.25, 0.88, 0.82)`
   AQUA = (0.25, 0.88, 0.82);
   /// `(0.25, 0.88, 0.82)`
   TURQUOISE = (0.25, 0.88, 0.82);
   /// `(0.53, 0.81, 0.92)`
   SKY = (0.53, 0.81, 0.92);
   /// `(0.0, 1.0, 1.0)`
   CYAN = (0.0, 1.0, 1.0);
   /// `(0.0, 0.48, 0.65)`
   CERULEAN = (0.0, 0.48, 0.65);
   /// `(0.0, 0.0, 1.0)`
   BLUE = (0.0, 0.0, 1.0);
   /// `(0.06, 0.32, 0.73)`
   SAPPHIRE = (0.06, 0.32, 0.73);
   /// `(0.1, 0.1, 0.44)`
   MIDNIGHT = (0.1, 0.1, 0.44);
   /// `(0.29, 0.0, 0.51)`
   INDIGO = (0.29, 0.0, 0.51);
   /// `(0.0, 0.28, 0.67)`
   COBALT = (0.0, 0.28, 0.67);
   /// `(0.0, 0.0, 0.5)`
   NAVY = (0.0, 0.0, 0.5);
   /// `(0.15, 0.38, 0.61)`
   LAPIS = (0.15, 0.38, 0.61);

   // Purples & magentas
   /// `(0.5, 0.0, 0.5)`
   PURPLE = (0.5, 0.0, 0.5);
   /// `(0.87, 0.63, 0.87)`
   PLUM = (0.87, 0.63, 0.87);
   /// `(0.25, 0.22, 0.45)`
   DUSK = (0.25, 0.22, 0.45);
   /// `(1.0, 0.0, 1.0)`
   MAGENTA = (1.0, 0.0, 1.0);
   /// `(1.0, 0.0, 1.0)`
   FUCHSIA = (1.0, 0.0, 1.0);
   /// `(0.9, 0.9, 0.98)`
   LAVENDER = (0.9, 0.9, 0.98);
   /// `(0.56, 0.0, 1.0)`
   VIOLET = (0.56, 0.0, 1.0);
   /// `(0.79, 0.63, 0.86)`
   WISTERIA = (0.79, 0.63, 0.86);
   /// `(0.77, 0.29, 0.55)`
   MULBERRY = (0.77, 0.29, 0.55);

   // Neutrals
   /// `(1.0, 1.0, 1.0)`
   WHITE = (1.0, 1.0, 1.0);
   /// `(0.8, 0.8, 0.8)`
   LIGHT_GRAY = (0.8, 0.8, 0.8);
   /// `(0.75, 0.75, 0.75)`
   SILVER = (0.75, 0.75, 0.75);
   /// `(0.5, 0.5, 0.5)`
   GRAY = (0.5, 0.5, 0.5);
   /// `(0.44, 0.5, 0.56)`
   SLATE = (0.44, 0.5, 0.56);
   /// `(0.25, 0.25, 0.25)`
   DARK_GRAY = (0.25, 0.25, 0.25);
   /// `(0.21, 0.27, 0.31)`
   CHARCOAL = (0.21, 0.27, 0.31);
   /// `(0.05, 0.05, 0.08)`
   OBSIDIAN = (0.05, 0.05, 0.08);
   /// `(0.06, 0.05, 0.07)`
   ONYX = (0.06, 0.05, 0.07);
   /// `(0.0, 0.0, 0.0)`
   BLACK = (0.0, 0.0, 0.0);

   // Warm neutrals & earth tones
   /// `(1.0, 1.0, 0.94)`
   IVORY = (1.0, 1.0, 0.94);
   /// `(0.94, 0.92, 0.84)`
   ALABASTER = (0.94, 0.92, 0.84);
   /// `(1.0, 0.98, 0.98)`
   SNOW = (1.0, 0.98, 0.98);
   /// `(1.0, 0.85, 0.73)`
   PEACH = (1.0, 0.85, 0.73);
   /// `(0.98, 0.81, 0.69)`
   APRICOT = (0.98, 0.81, 0.69);
   /// `(0.6, 0.3, 0.0)`
   BROWN = (0.6, 0.3, 0.0);
   /// `(0.76, 0.69, 0.57)`
   KHAKI = (0.76, 0.69, 0.57);
   /// `(0.96, 0.96, 0.86)`
   BEIGE = (0.96, 0.96, 0.86);
   /// `(0.76, 0.7, 0.5)`
   SAND = (0.76, 0.7, 0.5);
   /// `(0.72, 0.45, 0.2)`
   COPPER = (0.72, 0.45, 0.2);
   /// `(0.8, 0.5, 0.2)`
   BRONZE = (0.8, 0.5, 0.2);
}

/// `GREY` spellings for the grey entries.
pub const GREY: RGBA = GRAY;
/// See [`LIGHT_GRAY`].
pub const LIGHT_GREY: RGBA = LIGHT_GRAY;
/// See [`DARK_GRAY`].
pub const DARK_GREY: RGBA = DARK_GRAY;

/// Look up a palette color by name, ignoring case and treating `-`, `_`
/// and spaces alike: `"light gray"`, `"Light-Gray"` and `"LIGHT_GRAY"` all
/// match. `grey` spellings are accepted for `gray`.
///
/// ```
/// assert_eq!(kolor::palette::by_name("Crimson"), Some(kolor::CRIMSON));
/// assert_eq!(kolor::palette::by_name("dark grey"), Some(kolor::DARK_GRAY));
/// assert_eq!(kolor::palette::by_name("nope"), None);
/// ```
pub fn by_name(name: &str) -> Option<RGBA> {
   let wanted: String = name
      .trim()
      .chars()
      .filter(|c| !matches!(c, '-' | '_' | ' '))
      .map(|c| c.to_ascii_uppercase())
      .collect();
   let wanted = wanted.replace("GREY", "GRAY");
   ALL.iter()
      .find(|(n, _)| n.chars().filter(|&c| c != '_').eq(wanted.chars()))
      .map(|&(_, c)| c)
}
