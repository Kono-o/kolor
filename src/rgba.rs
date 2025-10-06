use palette::convert::FromColorUnclamped;
use palette::{LinSrgb, Mix, Oklab};

pub trait COLOR {}

#[derive(Copy, Clone)]
pub struct RGBA(f32, f32, f32, f32);
#[derive(Copy, Clone)]
pub struct RGB(f32, f32, f32);

impl COLOR for RGBA {}
impl COLOR for RGB {}

impl RGBA {
   pub fn grey(lum: f32) -> Self {
      Self(lum, lum, lum, 1.0)
   }

   pub fn from_rgb(rgb: RGB, alpha: f32) -> Self {
      Self(rgb.0, rgb.1, rgb.2, alpha)
   }

   pub fn to_rgb(&self) -> RGB {
      RGB(self.0, self.1, self.2)
   }

   pub fn r(&self) -> f32 {
      self.0
   }
   pub fn g(&self) -> f32 {
      self.1
   }
   pub fn b(&self) -> f32 {
      self.2
   }
   pub fn a(&self) -> f32 {
      self.3
   }

   pub fn set_r(&mut self, v: f32) {
      self.0 = v;
   }
   pub fn set_g(&mut self, v: f32) {
      self.1 = v;
   }
   pub fn set_b(&mut self, v: f32) {
      self.2 = v;
   }
   pub fn set_a(&mut self, v: f32) {
      self.3 = v;
   }
}

impl RGB {
   pub fn grey(lum: f32) -> Self {
      Self(lum, lum, lum)
   }

   pub fn from_rgba(rgba: RGBA) -> Self {
      Self(rgba.0, rgba.1, rgba.2)
   }

   pub fn to_rgba(&self, alpha: f32) -> RGBA {
      RGBA(self.0, self.1, self.2, alpha)
   }

   pub fn r(&self) -> f32 {
      self.0
   }
   pub fn g(&self) -> f32 {
      self.1
   }
   pub fn b(&self) -> f32 {
      self.2
   }

   pub fn set_r(&mut self, v: f32) {
      self.0 = v;
   }
   pub fn set_g(&mut self, v: f32) {
      self.1 = v;
   }
   pub fn set_b(&mut self, v: f32) {
      self.2 = v;
   }
}

#[derive(Clone)]
pub struct Gradient<T: COLOR> {
   pub colors: Vec<T>,
}

impl<T: COLOR> Gradient<T> {
   pub fn from(colors: Vec<T>) -> Self {
      Self { colors }
   }
   pub fn colors(&self) -> &Vec<T> {
      &self.colors
   }
   pub fn colors_mut(&mut self) -> &mut Vec<T> {
      &mut self.colors
   }
   pub fn add_color(&mut self, color: T) {
      self.colors.push(color);
   }
   pub fn len(&self) -> usize {
      self.colors.len()
   }
   pub fn is_empty(&self) -> bool {
      self.colors.is_empty()
   }
   pub fn clean(&mut self) {
      self.colors.clear();
   }
}
fn ease_smooth_step(t: f32) -> f32 {
   t * t * (3.0 - 2.0 * t)
}

impl Gradient<RGB> {
   pub fn sample(&self, t: f32) -> RGB {
      self.sample_internal(t)
   }

   pub fn sample_eased(&self, t: f32) -> RGB {
      self.sample_internal(ease_smooth_step(t))
   }

   fn sample_internal(&self, t: f32) -> RGB {
      let n = self.colors.len();
      if n == 0 {
         return RGB(0.0, 0.0, 0.0);
      }
      if n == 1 {
         return self.colors[0];
      }

      let t = t.clamp(0.0, 1.0);
      let scaled = t * (n - 1) as f32;
      let i = scaled.floor() as usize;
      let frac = scaled - i as f32;

      if i >= n - 1 {
         return self.colors[n - 1];
      }

      let c1 = self.colors[i];
      let c2 = self.colors[i + 1];

      let c1_lab = Oklab::from_color_unclamped(LinSrgb::new(c1.0, c1.1, c1.2));
      let c2_lab = Oklab::from_color_unclamped(LinSrgb::new(c2.0, c2.1, c2.2));
      let mixed = c1_lab.mix(c2_lab, frac);
      let lin = LinSrgb::from_color_unclamped(mixed);
      RGB(lin.red, lin.green, lin.blue)
   }
}

impl Gradient<RGBA> {
   pub fn sample(&self, t: f32) -> RGBA {
      self.sample_internal(t)
   }

   pub fn sample_eased(&self, t: f32) -> RGBA {
      self.sample_internal(ease_smooth_step(t))
   }

   fn sample_internal(&self, t: f32) -> RGBA {
      let n = self.colors.len();
      if n == 0 {
         return RGBA(0.0, 0.0, 0.0, 1.0);
      }
      if n == 1 {
         return self.colors[0];
      }

      let t = t.clamp(0.0, 1.0);
      let scaled = t * (n - 1) as f32;
      let i = scaled.floor() as usize;
      let frac = scaled - i as f32;

      if i >= n - 1 {
         return self.colors[n - 1];
      }

      let c1 = self.colors[i];
      let c2 = self.colors[i + 1];

      let c1_lab = Oklab::from_color_unclamped(LinSrgb::new(c1.0, c1.1, c1.2));
      let c2_lab = Oklab::from_color_unclamped(LinSrgb::new(c2.0, c2.1, c2.2));
      let mixed = c1_lab.mix(c2_lab, frac);
      let lin = LinSrgb::from_color_unclamped(mixed);
      RGBA(lin.red, lin.green, lin.blue, c1.3 + (c2.3 - c1.3) * frac)
   }
}

impl RGB {
   pub fn dimmed(&self, dim: f32) -> Self {
      let dim = dim.clamp(0.0, 1.0);
      let lab = Oklab::from_color_unclamped(LinSrgb::new(self.0, self.1, self.2));
      let target_l = 0.2;
      let l_dimmed = lab.l + (target_l - lab.l) * (1.0 - dim);

      let dimmed_lab = Oklab {
         l: l_dimmed,
         a: lab.a,
         b: lab.b,
      };

      let lin = LinSrgb::from_color_unclamped(dimmed_lab);
      RGB(lin.red, lin.green, lin.blue)
   }

   pub fn is_black(&self) -> bool {
      self.0 <= 0.05 && self.1 <= 0.05 && self.2 <= 0.05
   }
   pub fn is_white(&self) -> bool {
      self.0 >= 0.95 && self.1 >= 0.95 && self.2 >= 0.95
   }

   pub fn inverted(&self) -> Self {
      let lab = Oklab::from_color_unclamped(LinSrgb::new(self.0, self.1, self.2));
      let inv_lab = Oklab {
         l: 1.0 - lab.l,
         a: -lab.a,
         b: -lab.b,
      };
      let lin = LinSrgb::from_color_unclamped(inv_lab);
      RGB(lin.red, lin.green, lin.blue)
   }

   pub fn contrasty(&self) -> Self {
      let lab = Oklab::from_color_unclamped(LinSrgb::new(self.0, self.1, self.2));
      let l = lab.l;

      // perceptually tuned thresholding for dark backgrounds
      let l_contrast = if l < 0.25 {
         0.97 // only near-black goes full white
      } else if l < 0.5 {
         0.85 - (l * 0.6) // darker midtones → slightly dimmer whites
      } else if l < 0.75 {
         0.35 - (l - 0.5) * 0.8 // mid-brights -> medium-dark greys
      } else {
         0.05 // pure bright -> full black
      };

      let grey_lab = Oklab {
         l: l_contrast,
         a: 0.0,
         b: 0.0,
      };
      let lin = LinSrgb::from_color_unclamped(grey_lab);
      RGB(lin.red, lin.green, lin.blue)
   }

   pub fn from_hex(hex: &str) -> Self {
      let hex = hex.trim_start_matches('#');
      if hex.len() != 6 {
         return Self(0.0, 0.0, 0.0);
      }
      let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
      let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
      let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
      Self(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
   }
}

impl RGBA {
   pub fn dim(&self, dim: f32) -> Self {
      let rgb = self.to_rgb();
      let dimmed = rgb.dimmed(dim);
      dimmed.to_rgba(self.3)
   }

   pub fn inverted(&self) -> Self {
      let rgb = self.to_rgb();
      let inv = rgb.inverted();
      inv.to_rgba(self.3)
   }

   pub fn is_black(&self) -> bool {
      self.0 <= 0.05 && self.1 <= 0.05 && self.2 <= 0.05
   }
   pub fn is_white(&self) -> bool {
      self.0 >= 0.95 && self.1 >= 0.95 && self.2 >= 0.95
   }

   pub fn contrasty(&self) -> Self {
      let rgb = self.to_rgb();
      let contrast = rgb.contrasty();
      contrast.to_rgba(self.3)
   }

   pub fn from_hex(hex: &str) -> Self {
      let hex = hex.trim_start_matches('#');
      match hex.len() {
         6 => {
            let rgb = RGB::from_hex(hex);
            Self(rgb.0, rgb.1, rgb.2, 1.0)
         }
         8 => {
            let r = u8::from_str_radix(&hex[0..2], 16).unwrap_or(0);
            let g = u8::from_str_radix(&hex[2..4], 16).unwrap_or(0);
            let b = u8::from_str_radix(&hex[4..6], 16).unwrap_or(0);
            let a = u8::from_str_radix(&hex[6..8], 16).unwrap_or(255);
            Self(
               r as f32 / 255.0,
               g as f32 / 255.0,
               b as f32 / 255.0,
               a as f32 / 255.0,
            )
         }
         _ => Self(0.0, 0.0, 0.0, 1.0),
      }
   }
}
