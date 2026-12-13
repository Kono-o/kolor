//! kolor integration tests.
use kolor::*;

fn close(a: RGBA, b: RGBA, eps: f32) -> bool {
   (a.0 - b.0).abs() < eps
      && (a.1 - b.1).abs() < eps
      && (a.2 - b.2).abs() < eps
      && (a.3 - b.3).abs() < eps
}

#[test]
fn hex_formats() {
   assert_eq!(RGBA::from_hex("#fff").unwrap(), WHITE);
   assert_eq!(RGBA::from_hex("000").unwrap(), BLACK);
   assert_eq!(
      RGBA::from_hex("#f80c").unwrap().to_bytes_array(),
      [255, 136, 0, 204]
   );
   assert_eq!(
      RGBA::from_hex(" #FF8800 ").unwrap().to_bytes_array(),
      [255, 136, 0, 255]
   );
   assert_eq!(RGBA::from_hex("#ff880080").unwrap().to_hex(), "#ff880080");
   assert_eq!(RGB::from_hex("#ff880080").unwrap().to_hex(), "#ff8800");
}

#[test]
fn hex_rejects_garbage_without_panicking() {
   assert_eq!(
      RGBA::from_hex("+fffff"),
      Err(ParseHexError::InvalidDigit('+'))
   );
   assert_eq!(RGBA::from_hex("éab"), Err(ParseHexError::InvalidDigit('é')));
   assert_eq!(
      RGBA::from_hex("#12345"),
      Err(ParseHexError::InvalidLength(5))
   );
   assert_eq!(RGBA::from_hex(""), Err(ParseHexError::InvalidLength(0)));
   assert!("#zzzzzz".parse::<RGB>().is_err());
}

#[test]
fn hex_roundtrip_and_u32() {
   for c in palette::ALL.iter().map(|(_, c)| *c) {
      let back = RGBA::from_hex(&c.to_hex()).unwrap();
      assert!(close(back, c, 0.5 / 255.0 + 1e-6), "{c:?}");
   }
   assert_eq!(RGBA::from_hex_u32(0xff8800ff).to_hex_u32(), 0xff8800ff);
   assert_eq!(RGB::from_hex_u32(0x12ff8800).to_hex_u32(), 0xff8800);
}

#[test]
fn hsv_hsl_wrap_and_roundtrip() {
   assert_eq!(
      HSV::new(-30.0, 2.0, -1.0),
      HSV {
         h: 330.0,
         s: 1.0,
         v: 0.0
      }
   );
   assert_eq!(HSV::new(360.0, 0.5, 0.5).h, 0.0);
   assert_eq!(HSV::new(f32::NAN, 0.5, 0.5).h, 0.0);
   assert!(close(
      HSV::new(720.0 + 120.0, 1.0, 1.0).to_rgba(),
      GREEN,
      1e-5
   ));
   for c in [RED, CRIMSON, TEAL, PLUM, GRAY, WHITE, BLACK, SKY] {
      let hsv: HSV = c.into();
      let hsl: HSL = c.into();
      assert!(close(hsv.to_rgba(), c, 1e-5), "hsv {c:?}");
      assert!(close(hsl.to_rgba(), c, 1e-5), "hsl {c:?}");
   }
}

#[test]
fn oklab_roundtrip_and_reference() {
   let w = OKLAB::from(WHITE);
   assert!((w.l - 1.0).abs() < 1e-3 && w.a.abs() < 1e-3 && w.b.abs() < 1e-3);
   // Reference: sRGB red is about L=0.628, a=0.225, b=0.126.
   let r = OKLAB::from(RED);
   assert!((r.l - 0.628).abs() < 1e-3 && (r.a - 0.225).abs() < 1e-3 && (r.b - 0.126).abs() < 1e-3);
   for c in [RED, CRIMSON, TEAL, PLUM, GRAY, SKY] {
      assert!(close(OKLAB::from(c).to_rgba(), c, 1e-4), "{c:?}");
   }
}

#[test]
fn luminance_is_linear_and_contrast_is_wcag() {
   assert!((WHITE.contrast_ratio(BLACK) - 21.0).abs() < 1e-3);
   // Mid sRGB grey is ~21% luminance, not 50%.
   assert!((GRAY.luminance() - 0.214).abs() < 0.01);
   assert!(WHITE.is_light() && !BLACK.is_light());
}

#[test]
fn perceptual_modifiers() {
   assert!(close(RED.dimmed(0.0), RED, 1e-4));
   assert!((RED.dimmed(1.0).luma() - 0.2).abs() < 0.02);
   assert!(BLACK.contrasty().is_light());
   assert!(!WHITE.contrasty().is_light());
   assert!(WHITE.contrast_ratio(WHITE.contrasty()) > 4.5);
   assert!(BLACK.contrast_ratio(BLACK.contrasty()) > 4.5);
   assert_eq!(WHITE.invert(), BLACK);
   assert!((GRAY.invert_perceptual().luma() - (1.0 - GRAY.luma())).abs() < 0.01);
   let c = RGBA(0.2, 0.4, 0.6, 0.3);
   assert_eq!(c.lighten(0.1).3, 0.3);
   assert_eq!(c.dimmed(0.5).3, 0.3);
   assert!(close(c.to_linear().to_srgb(), c, 1e-5));
   // Out-of-gamut input must not produce NaN.
   let weird = RGB(-0.5, 1.5, f32::NAN).dimmed(0.5);
   assert!(!weird.0.is_nan() && !weird.1.is_nan() && !weird.2.is_nan());
}

#[test]
fn channel_math() {
   assert_eq!(RGB(0.2, 0.4, 0.6) * 2.0, RGB(0.4, 0.8, 1.2));
   assert_eq!(RGB(0.2, 0.4, 0.6) / 0.0, RGB(0.2, 0.4, 0.6));
   assert_eq!(channel_lerp(BLACK, WHITE, f32::NAN), BLACK);
   assert_eq!(channel_lerp(BLACK, WHITE, 2.0), WHITE);
   assert_eq!(RGB(1.0, 0.5, 0.2).clamped(), RGB(1.0, 0.5, 0.2));
   assert_eq!(
      RGBA(0.0, 0.0, 0.0, 0.5).over(RGB::WHITE),
      RGB(0.5, 0.5, 0.5)
   );
}

#[test]
fn gradient_edges() {
   assert_eq!(Gradient::new().sample(0.5), RGBA::TRANSPARENT);
   assert_eq!(Gradient::from_colors(&[RED]).sample(0.7), RED);
   let g = Gradient::two_color(BLACK, WHITE);
   assert_eq!(g.sample(-5.0), BLACK);
   assert_eq!(g.sample(5.0), WHITE);
   assert_eq!(g.sample(f32::NAN), BLACK);
   assert_eq!(g.sample(f32::INFINITY), WHITE);
   assert_eq!(g.sample_n(0), vec![]);
   assert_eq!(g.sample_n(1), vec![BLACK]); // was NaN-indexed before
   assert_eq!(g.sample_n(3)[1], RGBA(0.5, 0.5, 0.5, 1.0));

   let pp = g.clone().with_wrap(GradientWrap::PingPong);
   assert!(close(pp.sample(1.25), pp.sample(0.75), 1e-6));
   assert!(close(pp.sample(-0.25), pp.sample(0.25), 1e-6));
   let rep = g.clone().with_wrap(GradientWrap::Repeat);
   assert!(close(rep.sample(1.25), rep.sample(0.25), 1e-6));
   assert!(close(rep.sample(-0.75), rep.sample(0.25), 1e-6));
}

#[test]
fn gradient_hard_edges_and_order() {
   let mut g = Gradient::new();
   g.add_stop(0.5, RED)
      .add_stop(0.0, BLACK)
      .add_stop(0.5, BLUE)
      .add_stop(f32::NAN, GREEN);
   assert_eq!(g.len(), 3);
   assert_eq!(g.stops()[1].color, RED);
   assert_eq!(g.stops()[2].color, BLUE); // equal position inserts after
   assert_eq!(g.sample(0.5), BLUE);
   g.reverse();
   assert_eq!(
      g.stops().iter().map(|s| s.position).collect::<Vec<_>>(),
      vec![0.5, 0.5, 1.0]
   );
   assert!(g.remove_stop(9).is_none());
}

#[test]
fn rainbow_actually_sweeps() {
   let g = Gradient::rainbow();
   let hues: Vec<f32> = g.sample_n(7).into_iter().map(|c| HSV::from(c).h).collect();
   for (i, h) in hues.iter().take(6).enumerate() {
      assert!((h - i as f32 * 60.0).abs() < 0.5, "{hues:?}");
   }
   assert!(close(g.sample(1.0 / 3.0), GREEN, 1e-4));
}

#[test]
fn hsv_gradient_from_grey_keeps_hue() {
   let g = Gradient::two_color(WHITE, BLUE).with_color_space(GradientColorSpace::Hsv);
   let mid = HSV::from(g.sample(0.5));
   assert!((mid.h - 240.0).abs() < 0.5, "{mid:?}");
}

#[test]
fn palette_lookup() {
   assert_eq!(RGB::CRIMSON.to_rgba(1.0), CRIMSON);
   assert_eq!(RGBA::LIGHT_GRAY, palette::by_name("light-grey").unwrap());
   assert!(palette::ALL.len() > 70);
   let mut names: Vec<_> = palette::ALL.iter().map(|(n, _)| *n).collect();
   names.sort_unstable();
   names.dedup();
   assert_eq!(names.len(), palette::ALL.len());
}

#[cfg(feature = "serde")]
#[test]
fn serde_hex_names_and_arrays() {
   #[derive(serde::Deserialize, serde::Serialize)]
   struct Theme {
      a: RGB,
      b: RGBA,
      c: RGBA,
   }
   let t: Theme = toml::from_str("a = \"#ff8800\"\nb = \"crimson\"\nc = [0.1, 0.2, 0.3]").unwrap();
   assert_eq!(t.a.to_hex(), "#ff8800");
   assert_eq!(t.b, CRIMSON);
   assert_eq!(t.c, RGBA(0.1, 0.2, 0.3, 1.0));
   assert!(toml::from_str::<Theme>("a = \"#ff88\"\nb = \"x\"\nc = [1.0]").is_err());
   let out = toml::to_string(&t).unwrap();
   assert!(out.contains("a = \"#ff8800\""), "{out}");
}
