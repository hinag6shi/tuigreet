//! Bake head.svg with rsvg-convert -w 576 -h 480, convert the PNG to
//! 8-bit RGBA with ImageMagick, then compress the raw bytes with zlib.
//! Runtime uses the already-present deflate decoder and no image parser.

use std::sync::OnceLock;

use miniz_oxide::inflate::decompress_to_vec_zlib_with_limit;

use super::{Ink, Point, color};

const WIDTH: usize = 576;
const HEIGHT: usize = 480;
const PIXELS: usize = WIDTH * HEIGHT * 4;
const DATA: &[u8] = include_bytes!("head.rgba.zlib");
const LEFT: f32 = -11.0;
const TOP: f32 = -15.0;
const ART_W: f32 = 36.0;
const ART_H: f32 = 30.0;
static RGBA: OnceLock<Vec<u8>> = OnceLock::new();

fn pixels() -> &'static [u8] {
  RGBA.get_or_init(|| {
    decompress_to_vec_zlib_with_limit(DATA, PIXELS)
      .ok()
      .filter(|p| p.len() == PIXELS)
      .unwrap_or_default()
  })
}

fn sample(p: Point) -> [f32; 4] {
  let x = (p.x - LEFT) / ART_W * WIDTH as f32;
  let y = (p.y - TOP) / ART_H * HEIGHT as f32;
  if x < 0.0 || y < 0.0 || x >= WIDTH as f32 || y >= HEIGHT as f32 {
    return [0.0; 4];
  }
  let i = (y as usize * WIDTH + x as usize) * 4;
  let Some(pixel) = pixels().get(i..i + 4) else {
    return [0.0; 4];
  };
  let a = f32::from(pixel[3]) / 255.0;
  [
    f32::from(pixel[0]) * a,
    f32::from(pixel[1]) * a,
    f32::from(pixel[2]) * a,
    a,
  ]
}

/// Supersample in screen-cell axes, rotated into the local head coordinates.
/// Opacity controls printable glyph density; RGB comes from the source art.
pub(super) fn shade(local: Point, dx: Point, dy: Point) -> Option<Ink> {
  let margin = dx.norm().max(dy.norm());
  if local.x < LEFT - margin
    || local.x > LEFT + ART_W + margin
    || local.y < TOP - margin
    || local.y > TOP + ART_H + margin
  {
    return None;
  }
  // Preserve the eye as a distinct glyph even at mini scale. The inverse
  // cell basis selects exactly one cell, regardless of tilt or aspect.
  let within_cell = |point: Point| {
    let d = point.sub(local);
    (d.dot(dx) / dx.dot(dx).max(0.001)).abs() <= 0.5
      && (d.dot(dy) / dy.dot(dy).max(0.001)).abs() <= 0.5
  };
  if within_cell(Point::new(6.0, -3.2)) {
    return Some(color(255, 242, 151, '@'));
  }
  if within_cell(Point::new(21.0, -2.2)) {
    return Some(color(255, 174, 76, 'o'));
  }
  // Keep the fangs, eyebrow and mouth readable below the texture resolution.
  if within_cell(Point::new(9.0, 5.2)) || within_cell(Point::new(16.5, 3.2)) {
    let tooth = if dy.y.abs() >= dx.y.abs() {
      if dy.y > 0.0 { 'v' } else { '^' }
    } else if dx.y > 0.0 {
      '>'
    } else {
      '<'
    };
    return Some(color(255, 243, 193, tooth));
  }
  if within_cell(Point::new(12.5, 4.4)) {
    return Some(color(164, 46, 47, '.'));
  }
  if within_cell(Point::new(3.0, -5.2)) {
    return Some(color(255, 181, 56, '*'));
  }
  let mut total = [0.0; 4];
  // 3x3 sampling preserves the strong jaw and antler silhouette on coarse
  // grids; the center sample is weighted for eye/nostril/teeth details.
  for y in [-0.32, 0.0, 0.32] {
    for x in [-0.32, 0.0, 0.32] {
      let p = local.add(dx.mul(x)).add(dy.mul(y));
      let rgba = sample(p);
      let weight = if x == 0.0 && y == 0.0 { 2.0 } else { 1.0 };
      for i in 0..4 {
        total[i] += rgba[i] * weight;
      }
    }
  }
  let opacity = total[3] / 10.0;
  if opacity < 0.13 {
    return None;
  }
  let mut rgb = [0u8; 3];
  for i in 0..3 {
    rgb[i] = (total[i] / total[3]).round().clamp(0.0, 255.0) as u8;
  }
  // Boost the actual ASCII portrait's contrast, not the source illustration:
  // pale antlers/teeth, warm gold planes, deep mouth and red mane remain
  // distinguishable even with the gaps in a regular monospace glyph.
  let lum = (0.2126 * f32::from(rgb[0])
    + 0.7152 * f32::from(rgb[1])
    + 0.0722 * f32::from(rgb[2]))
    / 255.0;
  let red = rgb[0] > 100
    && f32::from(rgb[0]) > f32::from(rgb[1]) * 1.4
    && f32::from(rgb[0]) > f32::from(rgb[2]) * 1.25;
  let gamma = |c: u8, g: f32| {
    (255.0 * (f32::from(c) / 255.0).powf(g))
      .round()
      .clamp(0.0, 255.0) as u8
  };
  let weight = if red {
    rgb[0] = (f32::from(rgb[0]) * 1.24 + 12.0).min(255.0) as u8;
    rgb[1] = (f32::from(rgb[1]) * 1.22 + 5.0).min(255.0) as u8;
    rgb[2] = (f32::from(rgb[2]) * 1.14).min(255.0) as u8;
    opacity * (0.50 + 0.52 * lum)
  } else if lum > 0.36 {
    rgb = rgb.map(|c| gamma(c, 0.60));
    opacity * (0.82 + 0.18 * lum)
  } else if lum > 0.18 {
    rgb = rgb.map(|c| gamma(c, 0.74));
    opacity * 0.68
  } else {
    opacity * 0.34
  };
  let ramp = b".:;=+*#%";
  let ch = ramp
    [(weight.clamp(0.0, 1.0) * (ramp.len() - 1) as f32).round() as usize]
    as char;
  Some(color(rgb[0].max(40), rgb[1].max(25), rgb[2].max(22), ch))
}

#[cfg(test)]
mod tests {
  use super::*;
  #[test]
  fn original_sprite_has_transparency_and_opaque_color() {
    let p = pixels();
    assert_eq!(p.len(), PIXELS);
    assert!(p.chunks_exact(4).any(|p| p[3] == 0));
    assert!(
      p.chunks_exact(4)
        .any(|p| p[3] == 255 && p[0] > 180 && p[1] > 100)
    );
    assert!(
      shade(
        Point::new(6.0, -3.0),
        Point::new(0.7, 0.0),
        Point::new(0.0, 1.4)
      )
      .is_some()
    );
    assert!(
      shade(
        Point::new(-99.0, 99.0),
        Point::new(0.7, 0.0),
        Point::new(0.0, 1.4)
      )
      .is_none()
    );
  }
}
