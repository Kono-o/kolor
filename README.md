# kolor

Zero-dependency color utilities.

* Types: `RGB`, `RGBA`, `HSV`, `HSL`, `OKLAB` — every one converts to every other (`ToRgba` / `FromRgba` / `From`).
* Hex: `"#f80".parse::<RGB>()`, `RGBA::from_hex("#ff880080")`, `color.to_hex()`, packed `u32`s.
* Channel math on `RGB`/`RGBA`: `+ - * /`, `lerp`, `clamped`, alpha compositing (`over`).
* HSV modifiers: `lighten`, `darken`, `saturate`, `desaturate`, `rotate_hue`, `invert`.
* Perceptual (Oklab) modifiers: `dimmed`, `contrasty`, `invert_perceptual`, `grayscale`, `mix`.
* Measurements: WCAG `luminance` and `contrast_ratio`, Oklab `luma`, `is_light`.
* `Gradient`: sorted stops; Linear / Step / SmoothStep; RGB / linear RGB / HSV / Oklab blending; Clamp / Repeat / PingPong; `rainbow`, `fire`, `grayscale` presets.
* Palette: ~80 named colors as `kolor::CRIMSON`, `RGB::CRIMSON`, `RGBA::CRIMSON`, or `palette::by_name("crimson")`.
* `serde` feature: colors (de)serialize as hex strings; also accepts palette names and `[r, g, b(, a)]` arrays.

Channels are sRGB-encoded floats in `0..=1`; operations that need linear light decode internally.

```rust
use kolor::*;

let bg: RGB = "#1e1e2e".parse()?;
let fg = bg.contrasty();
assert!(bg.contrast_ratio(fg) > 4.5);

let ramp = Gradient::from_colors(&[RED, BLUE]).with_color_space(GradientColorSpace::Oklab);
let mid = ramp.sample(0.5);
# Ok::<(), kolor::ParseHexError>(())
```
