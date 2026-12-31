//! A snowy forest, gilded numerals and fireworks timed independently of FPS.
use std::{f32::consts::TAU, time::Instant};

use tui::{buffer::Buffer, layout::Rect, style::Color};

use super::Animation;

const TWO: [u8; 7] = [14, 17, 1, 2, 4, 8, 31];
const YEAR: [[u8; 7]; 4] = [TWO, [14, 17, 17, 17, 17, 17, 14], TWO, [
  31, 1, 2, 4, 8, 8, 8,
]];
const LIGHTS: [Color; 5] = [
  Color::Rgb(255, 100, 124),
  Color::Rgb(94, 235, 220),
  Color::Rgb(255, 206, 94),
  Color::Rgb(185, 147, 255),
  Color::Rgb(111, 185, 255),
];
const ICE: Color = Color::Rgb(191, 228, 255);
const GOLD: Color = Color::Rgb(255, 205, 98);

pub struct NewYear {
  start:  Instant,
  time:   f32,
  main:   Rect,
  panel:  Rect,
  clicks: [Option<(f32, u16, u16)>; 4],
  next:   usize,
}

impl NewYear {
  pub fn new() -> Self {
    Self {
      start:  Instant::now(),
      time:   0.,
      main:   Rect::default(),
      panel:  Rect::default(),
      clicks: [None; 4],
      next:   0,
    }
  }
}

fn hash(mut n: u32) -> u32 {
  n = n.wrapping_mul(0x9E3779B9);
  n ^= n >> 16;
  n = n.wrapping_mul(0x85EBCA6B);
  n ^ (n >> 13)
}

impl Animation for NewYear {
  fn resize(&mut self, area: Rect) {
    self.main = area;
  }
  fn set_layout(&mut self, main: Rect, panel: Rect) {
    self.main = main;
    self.panel = panel;
  }
  fn wants_mouse(&self) -> bool {
    true
  }
  fn mouse_click(&mut self, x: u16, y: u16) {
    self.clicks[self.next] = Some((self.time, x, y));
    self.next = (self.next + 1) % self.clicks.len();
  }
  fn step(&mut self) {
    self.time = self.start.elapsed().as_secs_f32();
  }
  fn render(&self, area: Rect, buf: &mut Buffer) {
    let main = self.main.intersection(area).intersection(buf.area);
    let (w, h) = (i32::from(main.width), i32::from(main.height));
    if w == 0 || h == 0 {
      return;
    }
    let t = self.time;
    let mut put = |x: i32, y: i32, c: char, color: Color| {
      if x < 0 || y < 0 || x >= w || y >= h {
        return;
      }
      let pos = (main.x + x as u16, main.y + y as u16);
      if !self.panel.contains(pos.into()) {
        buf[pos].set_char(c).set_fg(color);
      }
    };
    // Three distances of windblown snow.
    for i in 0..(u32::from(main.width) * u32::from(main.height) / 20).min(1600)
    {
      let seed = hash(i + 37);
      let layer = seed % 10;
      let phase = (seed % 628) as f32 / 100.;
      let x = ((seed >> 16) as f32 + 3. * (phase + t * 0.65).sin() + t * 0.6)
        .rem_euclid(w as f32);
      let y =
        ((seed & 65535) as f32 + t * (0.6 + layer as f32 * 0.23)) % h as f32;
      let (c, col) = match layer {
        0..=5 => ('.', Color::Rgb(58, 87, 126)),
        6..=8 => ('.', Color::Rgb(132, 172, 212)),
        _ => ('*', ICE),
      };
      put(x as i32, y as i32, c, col);
    }
    // Short-lived sparks with drag, gravity and fading trails.
    let mut burst = |x: i32, y: i32, age: f32, seed: usize| {
      if !(0.0..1.55).contains(&age) {
        return;
      }
      let color = LIGHTS[seed % LIGHTS.len()];
      for ray in 0..22 {
        let angle = TAU * (ray as f32 / 22. + (seed % 13) as f32 * 0.031);
        let (s, c) = angle.sin_cos();
        for k in (0..3).rev() {
          let a = age - k as f32 * 0.06;
          if a < 0. {
            continue;
          }
          let r = (1. - (-2. * a).exp()) * if ray % 2 == 0 { 7. } else { 4.5 };
          let glyph = if k > 0 || a > 1.1 {
            '.'
          } else if a < 0.24 {
            '*'
          } else {
            '+'
          };
          let Color::Rgb(red, green, blue) = color else {
            continue;
          };
          let fade = (1. - a / 1.55).sqrt() * (1. - k as f32 * 0.34);
          let tint = |v: u8| (v as f32 * fade) as u8;
          put(
            x + (2. * r * c).round() as i32,
            y + (r * s + 2.7 * a * a).round() as i32,
            glyph,
            Color::Rgb(tint(red), tint(green), tint(blue)),
          );
        }
      }
    };
    for side in 0..2 {
      let clock = t + 0.45 + side as f32 * 0.95;
      let cycle = (clock / 1.9) as u32;
      let seed = hash(cycle.wrapping_add(side * 97 + 1));
      let x = w / 8 + (seed % 7) as i32 - 3;
      burst(
        if side == 0 { x } else { w - 1 - x },
        h / 5 + (seed % 5) as i32,
        clock % 1.9,
        seed as usize,
      );
    }
    for (i, click) in self.clicks.iter().enumerate() {
      if let Some((at, x, y)) = click {
        burst(
          i32::from(*x) - i32::from(main.x),
          i32::from(*y) - i32::from(main.y),
          t - at,
          i,
        );
      }
    }
    // Staggered tiers of pine boughs, with snow and twinkling ornaments.
    for layer in 0..2 {
      let stride = if layer == 0 { 9 } else { 17 };
      for n in 0..=w / stride + 1 {
        let x = n * stride + if layer == 0 { 2 } else { 7 };
        let seed = hash((x + layer) as u32);
        let size = if layer == 0 {
          3 + (seed % 4) as i32
        } else {
          6 + (seed % 6) as i32
        };
        let size = size.min(h / 3);
        if size < 3 {
          continue;
        }
        let base = h - 1;
        for j in 0..size {
          let half = if j == 0 {
            0
          } else {
            j * 2 / 3 + 1 - i32::from(j % 3 == 0)
          };
          for dx in -half..=half {
            let edge = dx.abs() == half;
            let id = hash(seed.wrapping_add((j * 40 + dx) as u32));
            let (symbol, color) = if j == 0 && layer == 1 {
              ('*', GOLD)
            } else if layer == 0 {
              ('^', Color::Rgb(31, 67, 86))
            } else if edge {
              (
                if dx < 0 { '/' } else { '\\' },
                if j % 3 == 0 {
                  ICE
                } else {
                  Color::Rgb(66, 163, 156)
                },
              )
            } else if id.is_multiple_of(7) {
              (
                if (t * 2. + (id % 10) as f32).sin() > 0. {
                  'o'
                } else {
                  '.'
                },
                LIGHTS[id as usize % 5],
              )
            } else {
              ('^', Color::Rgb(27, 100, 99))
            };
            put(x + dx, base - size + j, symbol, color);
          }
        }
        put(x, base, '|', Color::Rgb(116, 84, 66));
      }
    }
    let top = if self.panel.is_empty() {
      h
    } else {
      i32::from(self.panel.y.saturating_sub(main.y)).min(h)
    };
    let scale = if w >= 56 { 2 } else { 1 };
    let width = 23 * scale;
    if top >= 8 && w >= width + 2 {
      let x0 = (w - width) / 2;
      let y0 = (top - 7) / 2;
      for y in 0..7 {
        for x in 0..width {
          let col = x / scale;
          let on =
            YEAR[(col / 6) as usize][y as usize] & (32 >> (col % 6 + 1)) != 0;
          let (glyph, color) = if !on {
            (' ', Color::Reset)
          } else if (x + y * 2 - (t * 15.) as i32).rem_euclid(80) < 3 {
            ('*', Color::White)
          } else if y == 0 {
            ('#', Color::Rgb(255, 242, 196))
          } else if y >= 5 {
            ('#', Color::Rgb(255, 155, 63))
          } else {
            ('#', GOLD)
          };
          put(x0 + x, y0 + y, glyph, color);
        }
      }
    } else if top > 0 && w >= 4 {
      for (i, c) in "2027".chars().enumerate() {
        put((w - 4) / 2 + i as i32, top / 2, c, GOLD);
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::ui::bg_animation::Kind;

  #[test]
  fn compact_year_and_protected_area() {
    assert_eq!(Kind::from_name("2027"), Kind::from_name("new-year"));
    let area = Rect::new(1, 2, 40, 12);
    let panel = Rect::new(9, 6, 24, 4);
    let mut scene = NewYear::new();
    scene.set_layout(area, panel);
    let mut buf = Buffer::empty(area);
    scene.render(area, &mut buf);
    let text: String = (19..23).map(|x| buf[(x, 4)].symbol()).collect();
    assert_eq!(text, "2027");
    for y in 6..10 {
      for x in 9..33 {
        assert_eq!(buf[(x, y)].symbol(), " ");
      }
    }
  }

  #[test]
  fn click_adds_sparks_and_resize_clips_them() {
    let area = Rect::new(0, 0, 120, 36);
    let mut scene = NewYear::new();
    scene.resize(area);
    let mut a = Buffer::empty(area);
    let mut b = a.clone();
    scene.time = 0.4;
    scene.render(area, &mut a);
    scene.time = 0.;
    scene.mouse_click(48, 20);
    scene.time = 0.4;
    scene.render(area, &mut b);
    assert_ne!(a, b);
    for width in 0..55 {
      let small = Rect::new(0, 0, width, 12);
      scene.resize(small);
      scene.render(small, &mut Buffer::empty(small));
    }
  }
}
