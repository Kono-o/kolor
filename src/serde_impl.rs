//! `serde` support: colors serialize as hex strings and deserialize from a
//! hex string, a palette name, or a `[r, g, b(, a)]` array of floats.

use crate::{ColorInfo, RGB, RGBA, palette};
use serde::de::{self, Deserializer, SeqAccess, Visitor};
use serde::{Deserialize, Serialize, Serializer};
use std::fmt;

impl Serialize for RGBA {
   fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
      s.serialize_str(&self.to_hex())
   }
}

impl Serialize for RGB {
   fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
      s.serialize_str(&self.to_hex())
   }
}

struct ColorVisitor;

impl<'de> Visitor<'de> for ColorVisitor {
   type Value = RGBA;

   fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
      f.write_str("a hex color (\"#rrggbb\"), a palette name, or an [r, g, b, a] float array")
   }

   fn visit_str<E: de::Error>(self, v: &str) -> Result<RGBA, E> {
      if let Some(c) = palette::by_name(v) {
         return Ok(c);
      }
      RGBA::from_hex(v).map_err(E::custom)
   }

   fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<RGBA, A::Error> {
      let mut ch = [0.0f32, 0.0, 0.0, 1.0];
      let mut n = 0;
      while let Some(v) = seq.next_element::<f32>()? {
         if n == 4 {
            return Err(de::Error::invalid_length(5, &"3 or 4 channels"));
         }
         ch[n] = v;
         n += 1;
      }
      if n < 3 {
         return Err(de::Error::invalid_length(n, &"3 or 4 channels"));
      }
      Ok(RGBA(ch[0], ch[1], ch[2], ch[3]))
   }
}

impl<'de> Deserialize<'de> for RGBA {
   fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
      d.deserialize_any(ColorVisitor)
   }
}

impl<'de> Deserialize<'de> for RGB {
   fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
      RGBA::deserialize(d).map(RGBA::to_rgb)
   }
}
