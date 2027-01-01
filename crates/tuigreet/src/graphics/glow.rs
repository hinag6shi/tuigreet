//! Cache blurred glyph coverage separately from the sharp terminal pixels.
//! Recompose on presentation so moving glyphs never leave light trails.
use std::{collections::HashMap, sync::Arc};

use fontdue::Metrics;
use image::{GrayImage, imageops};
use tui::layout::Rect;
use tuigreet_config::GlowConfig;

type Geometry = (usize, usize, usize, usize);

#[derive(Clone)]
struct Source {
  mask:  Arc<[u8]>,
  color: u32,
}

#[derive(Default)]
pub(super) struct Glow {
  config: GlowConfig,
  size:   Geometry,
  radius: usize,
  cache:  HashMap<char, Arc<[u8]>>,
  cells:  Vec<Option<Source>>,
}

impl Glow {
  pub fn configure(&mut self, config: GlowConfig, size: Geometry) {
    self.config = config;
    self.resize(size);
  }

  pub fn resize(&mut self, size: Geometry) {
    let (w, h, cw, ch) = size;
    self.size = size;
    self.cache.clear();
    self.cells.clear();
    if self.config.ui.unwrap_or(0) == 0
      && self.config.background.unwrap_or(0) == 0
    {
      return;
    }
    self.radius = (usize::from(self.config.radius.unwrap_or(7)) * cw)
      .div_ceil(10)
      .clamp(1, 48);
    self.cells.resize((w / cw) * (h / ch), None);
  }

  pub fn clear(&mut self) {
    self.cells.fill(None);
  }

  fn index(&self, x: usize, y: usize) -> usize {
    let (w, _, cw, ch) = self.size;
    y / ch * (w / cw) + x / cw
  }

  pub fn erase(&mut self, x: usize, y: usize) {
    if !self.cells.is_empty() {
      let i = self.index(x, y);
      self.cells[i] = None;
    }
  }

  pub fn record(
    &mut self,
    (x, y): (usize, usize),
    c: char,
    fg: u32,
    bg: u32,
    m: Metrics,
    alpha: &[u8],
  ) {
    if self.cells.is_empty() || alpha.is_empty() {
      return;
    }
    // Dark lettering on a bright keycap should stay dark.
    let channel =
      |shift: u32| ((fg >> shift) & 255).saturating_sub((bg >> shift) & 255);
    let color = (channel(16) << 16) | (channel(8) << 8) | channel(0);
    if color == 0 {
      return;
    }
    let (_, _, cw, ch) = self.size;
    let r = self.radius;
    let i = self.index(x, y);
    if self.cache.len() >= 512 && !self.cache.contains_key(&c) {
      return;
    }
    let mask = self.cache.entry(c).or_insert_with(|| {
      let mut image = GrayImage::new((cw + 2 * r) as u32, (ch + 2 * r) as u32);
      let top = (ch * 4 / 5) as i32 - m.height as i32 - m.ymin;
      for (j, &a) in alpha.iter().enumerate() {
        let dx = m.xmin + (j % m.width) as i32;
        let dy = top + (j / m.width) as i32;
        if (0..cw as i32).contains(&dx) && (0..ch as i32).contains(&dy) {
          image[(dx as u32 + r as u32, dy as u32 + r as u32)].0[0] = a;
        }
      }
      let wide = imageops::blur(&image, r as f32 * 0.49);
      let near = imageops::blur(&image, r as f32 * 0.21);
      wide
        .into_raw()
        .into_iter()
        .zip(near.into_raw())
        .map(|(a, b)| a.saturating_add(b / 2))
        .collect()
    });
    self.cells[i] = Some(Source {
      mask: mask.clone(),
      color,
    });
  }

  pub fn render(&self, out: &mut [u32], (main, panel): (Rect, Rect)) {
    if self.cells.is_empty() {
      return;
    }
    let (w, h, cw, ch) = self.size;
    let cols = w / cw;
    let r = self.radius;
    for (i, source) in self.cells.iter().enumerate() {
      let Some(source) = source else { continue };
      let (x, y) = (i % cols, i / cols);
      let pos = (x as u16, y as u16).into();
      let ui = panel.contains(pos) || !main.contains(pos);
      let strength = if ui {
        self.config.ui
      } else {
        self.config.background
      }
      .unwrap_or(0);
      if strength == 0 {
        continue;
      }
      let stride = cw + 2 * r;
      let x0 = (x * cw).saturating_sub(r);
      let x1 = ((x + 1) * cw + r).min(w);
      for row in (y * ch).saturating_sub(r)..((y + 1) * ch + r).min(h) {
        let (mut x0, mut x1) = (x0, x1);
        if !ui {
          let line = (row / ch) as u16;
          if !(main.top()..main.bottom()).contains(&line) {
            continue;
          }
          if (panel.top()..panel.bottom()).contains(&line) {
            if x < usize::from(panel.left()) {
              x1 = x1.min(usize::from(panel.left()) * cw);
            } else if x >= usize::from(panel.right()) {
              x0 = x0.max(usize::from(panel.right()) * cw);
            } else {
              continue;
            }
          }
        }
        let start = (row + r - y * ch) * stride + x0 + r - x * cw;
        let dst = &mut out[row * w + x0..row * w + x1];
        for (pixel, &a) in
          dst.iter_mut().zip(&source.mask[start..start + x1 - x0])
        {
          if a < 2 {
            continue;
          }
          let power = u32::from(a) * u32::from(strength) / 100;
          let channel = |shift: u32| {
            let base = (*pixel >> shift) & 255;
            let light = (source.color >> shift) & 255;
            (base + (((255 - base) * light * power) >> 16)) << shift
          };
          *pixel = channel(16) | channel(8) | channel(0);
        }
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn background_halo_stops_at_panel_and_disappears_on_erase() {
    let mut glow = Glow::default();
    let size = (30, 20, 10, 20);
    glow.resize(size);
    assert!(glow.cells.is_empty());
    glow.configure(
      GlowConfig {
        background: Some(100),
        ..Default::default()
      },
      size,
    );
    let metrics = Metrics {
      width: 10,
      height: 10,
      ..Default::default()
    };
    glow.record((10, 0), '*', 0x00FFFF, 0, metrics, &[255; 100]);
    let main = Rect::new(0, 0, 3, 1);
    let mut pixels = [0; 600];
    glow.render(&mut pixels, (main, Rect::new(2, 0, 1, 1)));
    assert!(pixels[309] > 0);
    assert_eq!(pixels[320], 0);
    pixels.fill(0);
    glow.render(&mut pixels, (main, main));
    assert_eq!(pixels, [0; 600]);
    glow.erase(10, 0);
    glow.render(&mut pixels, (main, Rect::default()));
    assert_eq!(pixels, [0; 600]);
  }
}
