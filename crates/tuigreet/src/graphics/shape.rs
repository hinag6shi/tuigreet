//! Closed free-form outlines around the content area. Cache the rasterized
//! path, preserving the original pixels beneath all transparent regions.
use tiny_skia::{
  FillRule,
  LineJoin,
  Paint,
  PathBuilder,
  Pixmap,
  Stroke,
  Transform,
};
use tui::layout::Rect;
use tuigreet_config::PanelShape;
use tuigreet_theme::{Theme, Themed};

use super::raster::{PALETTE, Raster, rgb};

#[derive(PartialEq)]
struct Geometry {
  width:  usize,
  height: usize,
  fill:   u32,
  border: u32,
  stroke: usize,
}

fn rasterize(shape: &PanelShape, g: &Geometry) -> Option<Pixmap> {
  let mut builder = PathBuilder::new();
  let [x, y] = *shape.path.first()?.as_slice() else {
    return None;
  };
  builder.move_to(x.into(), y.into());
  for segment in shape.path.iter().skip(1) {
    match *segment.as_slice() {
      [x, y] => builder.line_to(x.into(), y.into()),
      [a, b, x, y] => builder.quad_to(a.into(), b.into(), x.into(), y.into()),
      [a, b, c, d, x, y] => {
        builder.cubic_to(
          a.into(),
          b.into(),
          c.into(),
          d.into(),
          x.into(),
          y.into(),
        )
      },
      _ => return None,
    }
  }
  builder.close();
  let inset = g.stroke as f32 / 2.;
  let transform = Transform::from_row(
    g.width.checked_sub(g.stroke)? as f32 / 1000.,
    0.,
    0.,
    g.height.checked_sub(g.stroke)? as f32 / 1000.,
    inset,
    inset,
  );
  let path = builder.finish()?.transform(transform)?;
  let mut image = Pixmap::new(g.width as u32, g.height as u32)?;
  let paint = |color: u32| {
    let mut p = Paint::default();
    let [_, r, g, b] = color.to_be_bytes();
    p.set_color_rgba8(r, g, b, 255);
    p
  };
  image.fill_path(
    &path,
    &paint(g.fill),
    FillRule::EvenOdd,
    Transform::identity(),
    None,
  );
  if g.stroke > 0 {
    let stroke = Stroke {
      width: g.stroke as f32,
      line_join: LineJoin::Round,
      ..Default::default()
    };
    image.stroke_path(
      &path,
      &paint(g.border),
      &stroke,
      Transform::identity(),
      None,
    );
  }
  Some(image)
}

#[derive(Default)]
pub(super) struct Outline {
  cached: Option<(PanelShape, Geometry, Option<Pixmap>)>,
}

impl Outline {
  pub(super) fn draw(
    &mut self,
    out: &mut [u32],
    raster: &Raster,
    shape: &PanelShape,
    bounds: (Rect, Rect),
    theme: &Theme,
  ) {
    let (width, height, cw, ch) = raster.geometry();
    let (rect, available) = bounds;
    if rect.is_empty() || !available.contains((rect.x, rect.y).into()) {
      return;
    }
    let [dx, dy] = shape.margins(available.width, available.height);
    let left = rect.x.saturating_sub(dx).max(available.x);
    let top = rect.y.saturating_sub(dy).max(available.y);
    let right = rect.right().saturating_add(dx).min(available.right());
    let bottom = rect.bottom().saturating_add(dy).min(available.bottom());
    if right < rect.right()
      || bottom < rect.bottom()
      || right as usize * cw > width
      || bottom as usize * ch > height
    {
      return;
    }
    let style = theme.of(&[Themed::Container, Themed::Text, Themed::Border]);
    let g = Geometry {
      width:  usize::from(right - left) * cw,
      height: usize::from(bottom - top) * ch,
      fill:   style.bg.map_or(PALETTE[0], |c| rgb(c, PALETTE[0])),
      border: style.fg.map_or(PALETTE[7], |c| rgb(c, PALETTE[7])),
      stroke: (usize::from(shape.stroke.unwrap_or(2)) * cw).div_ceil(10),
    };
    if !self
      .cached
      .as_ref()
      .is_some_and(|(s, old, _)| s == shape && old == &g)
    {
      let image = rasterize(shape, &g);
      self.cached = Some((shape.clone(), g, image));
    }
    let Some((_, g, Some(image))) = &self.cached else {
      return;
    };
    let x = usize::from(left) * cw;
    let y = usize::from(top) * ch;
    let content_x =
      usize::from(rect.x) * cw - x..usize::from(rect.right()) * cw - x;
    let content_y =
      usize::from(rect.y) * ch - y..usize::from(rect.bottom()) * ch - y;
    for (row, src) in image.pixels().chunks_exact(g.width).enumerate() {
      let base = (y + row) * width + x;
      let dst = &mut out[base..base + g.width];
      // The title, form, selection and cursor remain readable even when a
      // user draws a path through the middle of the text area.
      if content_y.contains(&row) {
        composite(&mut dst[..content_x.start], &src[..content_x.start]);
        composite(&mut dst[content_x.end..], &src[content_x.end..]);
      } else {
        composite(dst, src);
      }
    }
  }
}

fn composite(dst: &mut [u32], src: &[tiny_skia::PremultipliedColorU8]) {
  for (out, p) in dst.iter_mut().zip(src) {
    if p.alpha() == 0 {
      continue;
    }
    let mut rgb = u32::from_be_bytes([0, p.red(), p.green(), p.blue()]);
    if p.alpha() != 255 {
      let inv = u32::from(255 - p.alpha());
      for shift in [0, 8, 16] {
        rgb += (((*out >> shift) & 255) * inv / 255) << shift;
      }
    }
    *out = rgb;
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn path_preserves_background_and_fills_the_interior() {
    let shape = PanelShape {
      path: vec![
        vec![100, 100],
        vec![900, 100],
        vec![1000, 500, 900, 900],
        vec![100, 900],
        vec![0, 900, 0, 100, 100, 100],
      ],
      ..Default::default()
    };
    let g = Geometry {
      width:  100,
      height: 100,
      fill:   0x224466,
      border: 0xFFFFFF,
      stroke: 2,
    };
    let path = rasterize(&shape, &g).unwrap();
    let mut out = vec![0xABCDEF; 10000];
    composite(&mut out, path.pixels());
    assert_eq!(out[0], 0xABCDEF);
    assert_eq!(out[5050], g.fill);
    assert!(out.contains(&g.border));
  }
}
