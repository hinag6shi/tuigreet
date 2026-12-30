//! Procedural, printable ASCII eyes. The geometry is expressed in units of
//! the half-width of each eye, corrected for terminal cell proportions.
//! No raster assets or external decoder are needed.

use std::time::Instant;

use rand::{RngExt, SeedableRng, prelude::StdRng};
use tui::{
  buffer::Buffer,
  layout::{Position, Rect},
  style::Color,
};

use super::Animation;

const MIN_HEIGHT: u16 = 5;
const MAX_HEIGHT: u16 = 12;
const OPENING_MS: u64 = 180;
const CLOSING_MS: u64 = 160;
const MIN_LIFE_MS: u64 = 8_000;
const MAX_LIFE_MS: u64 = 16_000;
const MAX_EYES: usize = 12;
const GLYPHS: &[u8] = b".,:;irsXA#%@";

#[derive(Clone, Debug)]
struct Eye {
  bounds:  Rect,
  gaze:    (f32, f32),
  pupil:   f32,
  aspect:  f32,
  born_ms: u64,
  life_ms: u64,
  seed:    f32,
  clicked: Option<(u64, f32)>,
}

impl Eye {
  fn new(
    bounds: Rect,
    aspect: f32,
    born_ms: u64,
    life_ms: u64,
    seed: f32,
  ) -> Self {
    Self {
      bounds,
      gaze: (0.0, 0.0),
      pupil: 0.27,
      aspect,
      born_ms,
      life_ms,
      seed,
      clicked: None,
    }
  }

  fn coordinates(&self, x: f32, y: f32) -> (f32, f32) {
    let scale = self.bounds.width as f32 * 0.5;
    (
      (x + 0.5 - self.bounds.x as f32 - scale) / scale,
      (y + 0.5 - self.bounds.y as f32 - self.bounds.height as f32 * 0.5)
        * self.aspect
        / scale,
    )
  }

  fn update(&mut self, mouse: Option<(u16, u16)>, time: f32, ease: f32) {
    let (dx, dy) = mouse.map_or_else(
      || {
        (
          (time * 0.83 + self.seed).sin() * 0.75,
          (time * 0.55 + self.seed).cos() * 0.27,
        )
      },
      |(x, y)| self.coordinates(x as f32, y as f32),
    );
    let distance = dx.hypot(dy);
    let scale = distance.max(0.7);
    let target = (0.43 * dx / scale, 0.16 * dy / scale);
    // Continuous falloff: every eye converges on a larger pupil as the
    // mouse approaches it, rather than snapping at a hover boundary.
    let near = if mouse.is_some() {
      (1.0 - distance / 3.2).clamp(0.0, 1.0)
    } else {
      0.0
    };
    let pupil = 0.27 + 0.49 * near * near;
    self.gaze.0 += (target.0 - self.gaze.0) * ease;
    self.gaze.1 += (target.1 - self.gaze.1) * ease;
    self.pupil += (pupil - self.pupil) * ease;
  }

  fn expired(&self, now: u64) -> bool {
    self
      .clicked
      .is_some_and(|(start, _)| now.saturating_sub(start) >= CLOSING_MS)
      || now.saturating_sub(self.born_ms)
        >= OPENING_MS + self.life_ms + CLOSING_MS
  }

  fn openness(&self, now: u64) -> f32 {
    let age = now.saturating_sub(self.born_ms);
    let end = OPENING_MS + self.life_ms + CLOSING_MS;
    let open = (age as f32 / OPENING_MS as f32).min(1.0);
    let close = (end.saturating_sub(age) as f32 / CLOSING_MS as f32).min(1.0);
    let amount = open.min(close);
    let natural = amount * amount * (3.0 - 2.0 * amount);
    if let Some((start, initial)) = self.clicked {
      let t = (now.saturating_sub(start) as f32 / CLOSING_MS as f32).min(1.0);
      return natural.min(initial * (1.0 - t * t * (3.0 - 2.0 * t)));
    }
    natural
  }

  fn render(&self, buffer: &mut Buffer, now: u64) {
    let openness = self.openness(now);
    if openness <= 0.0 {
      return;
    }
    let vertical_sample = self.aspect / self.bounds.width as f32;

    for row in self.bounds.top()..self.bounds.bottom() {
      for col in self.bounds.left()..self.bounds.right() {
        let (x, y) = self.coordinates(col as f32, row as f32);
        if let Some((glyph, color)) =
          self.shade(x, y, openness, vertical_sample)
          && let Some(cell) = buffer.cell_mut(Position::new(col, row))
        {
          cell.set_char(glyph).set_fg(color);
        }
      }
    }
  }

  fn shade(
    &self,
    x: f32,
    y: f32,
    openness: f32,
    sample: f32,
  ) -> Option<(char, Color)> {
    let seed = self.seed;
    if x.abs() >= 0.99 {
      return None;
    }
    let limit = eyelid(x) * openness;
    // The upper lid is more curved than the lower, with a soft reddish rim.
    let center = -0.07 * (1.0 - x * x);
    let yy = y - center;
    let edge = limit - yy.abs();
    // A soft lid threshold prevents thin eyelids from vanishing between rows.
    if edge < -sample * 0.45 {
      return None;
    }
    if openness < 0.16 || edge < sample * 0.55 {
      let mark = if openness < 0.16 {
        '-'
      } else if yy < 0.0 {
        '^'
      } else {
        '_'
      };
      return Some((mark, Color::Rgb(188, 132, 144)));
    }

    let ix = x - self.gaze.0;
    let iy = y - self.gaze.1 - center;
    let r = ix.hypot(iy) / 0.40;
    if r < 1.0 {
      // Fixed specular reflections, moving with the moist corneal surface.
      if (ix + 0.11).hypot(iy + 0.14) < sample.max(0.065)
        || (ix + 0.03).hypot(iy + 0.22) < 0.035
      {
        return Some(('*', Color::Rgb(245, 255, 255)));
      }
      if r < self.pupil {
        return Some(('.', Color::Rgb(38, 57, 64)));
      }
      if r > 0.89 {
        return Some(('#', Color::Rgb(31, 83, 91)));
      }
      let theta = iy.atan2(ix);
      let fibres =
        (theta * 39.0 + 1.7 * (r * 13.0 + seed).sin()).sin() * 0.5 + 0.5;
      let flecks = (theta * 23.0 - r * 24.0 + seed).cos() * 0.5 + 0.5;
      let inner_ring = (1.0 - ((r - self.pupil) / 0.19).abs()).max(0.0);
      let brightness =
        (0.24 + 0.45 * fibres + 0.20 * flecks + 0.1 * inner_ring)
          .clamp(0.0, 1.0);
      return Some((
        glyph(brightness),
        Color::Rgb(
          (31.0 + 70.0 * brightness) as u8,
          (85.0 + 133.0 * brightness) as u8,
          (100.0 + 132.0 * brightness) as u8,
        ),
      ));
    }

    // Sclera: bright in the center, softly shaded under lids and at corners.
    let shade = (0.32
      + 0.68 * (edge * 2.3).clamp(0.0, 1.0) * (1.0 - 0.35 * x.abs()))
    .clamp(0.0, 1.0);
    let marbling = (x * 41.0 + y * 17.0 + seed).sin() * 0.025;
    let luminance = (shade + marbling).clamp(0.0, 1.0);
    Some((
      glyph(luminance),
      Color::Rgb(
        (83.0 + 143.0 * luminance) as u8,
        (69.0 + 153.0 * luminance) as u8,
        (87.0 + 145.0 * luminance) as u8,
      ),
    ))
  }
}

fn eyelid(x: f32) -> f32 {
  0.48 * (1.0 - x.abs().powf(1.7)).max(0.0).powf(0.78)
}

fn glyph(brightness: f32) -> char {
  GLYPHS
    [(brightness.clamp(0.0, 1.0) * (GLYPHS.len() - 1) as f32).round() as usize]
    as char
}

// Keep a one-cell breathing space around the prompt and between eyes.
fn separated(a: Rect, b: Rect) -> bool {
  a.right() < b.x || b.right() < a.x || a.bottom() < b.y || b.bottom() < a.y
}

pub struct Eyes {
  layout:  Option<(Rect, Rect)>,
  eyes:    Vec<Eye>,
  mouse:   Option<(u16, u16)>,
  start:   Instant,
  last:    Instant,
  now_ms:  u64,
  aspect:  f32,
  rng:     StdRng,
  pending: Vec<Rect>,
}

impl Eyes {
  pub fn new() -> Self {
    Self::with_rng(StdRng::from_rng(&mut rand::rng()))
  }

  fn with_rng(rng: StdRng) -> Self {
    let now = Instant::now();
    Self {
      layout: None,
      eyes: Vec::new(),
      mouse: None,
      start: now,
      last: now,
      now_ms: 0,
      aspect: 2.0,
      rng,
      pending: Vec::new(),
    }
  }

  fn count(&self) -> usize {
    let Some((main, protected)) = self.layout else {
      return 0;
    };
    let free = main
      .area()
      .saturating_sub(main.intersection(protected).area())
      as usize;
    (free / 430).clamp(1, MAX_EYES)
  }

  fn fits(&self, bounds: Rect) -> bool {
    let Some((main, protected)) = self.layout else {
      return false;
    };
    bounds.intersection(main) == bounds
      && (protected.is_empty() || separated(bounds, protected))
      && self
        .eyes
        .iter()
        .all(|other| separated(bounds, other.bounds))
  }

  fn dimensions(&self, height: u16) -> (u16, u16) {
    let width = (height as f32 * self.aspect * 1.9)
      .round()
      .clamp(12.0, 64.0) as u16;
    (width, height)
  }

  fn spawn(&mut self, now: u64, old: Option<Rect>) -> bool {
    let Some((main, _)) = self.layout else {
      return false;
    };
    let largest = (main.height / 6 + 2).clamp(MIN_HEIGHT, MAX_HEIGHT);
    // First try random sizes/positions across every usable part of the screen.
    // Prefer a completely different location from a recently closed eye.
    let mut found = None;
    for _ in 0..160 {
      let h = self.rng.random_range(MIN_HEIGHT..=largest);
      let (w, h) = self.dimensions(h);
      if w > main.width || h > main.height {
        continue;
      }
      let bounds = Rect::new(
        self.rng.random_range(main.x..=main.right() - w),
        self.rng.random_range(main.y..=main.bottom() - h),
        w,
        h,
      );
      if self.fits(bounds) && old.is_none_or(|old| separated(bounds, old)) {
        found = Some(bounds);
        break;
      }
    }
    // On cramped terminals, fall back to the smallest size and a bounded
    // scan, still requiring a different anchor for a replacement.
    if found.is_none() {
      let (w, h) = self.dimensions(MIN_HEIGHT);
      if w <= main.width && h <= main.height {
        let cols = u32::from(main.width - w + 1);
        let rows = u32::from(main.height - h + 1);
        let slots = u64::from(cols) * u64::from(rows);
        let start = self.rng.random_range(0..slots);
        for i in 0..slots.min(65_536) {
          let slot = (start + i) % slots;
          let bounds = Rect::new(
            main.x + (slot % u64::from(cols)) as u16,
            main.y + (slot / u64::from(cols)) as u16,
            w,
            h,
          );
          if self.fits(bounds)
            && old.is_none_or(|old| old.x != bounds.x || old.y != bounds.y)
          {
            found = Some(bounds);
            break;
          }
        }
      }
    }
    let Some(bounds) = found else {
      return false;
    };
    let life = self.rng.random_range(MIN_LIFE_MS..=MAX_LIFE_MS);
    let seed = self.rng.random_range(0.0..100.0);
    self
      .eyes
      .push(Eye::new(bounds, self.aspect, now, life, seed));
    true
  }

  fn fill(&mut self, now: u64) {
    while self.eyes.len() < self.count() {
      if !self.spawn(now, None) {
        break;
      }
    }
  }

  fn tick(&mut self, now: u64, ease: f32) {
    self.now_ms = now;
    let mut expired = Vec::new();
    self.eyes.retain(|eye| {
      if eye.expired(now) {
        expired.push(eye.bounds);
        false
      } else {
        true
      }
    });
    if !expired.is_empty() {
      expired.append(&mut self.pending);
      for old in expired {
        if self.eyes.len() < self.count() && !self.spawn(now, Some(old)) {
          self.pending.push(old);
        }
      }
    }
    // Do not continuously retry failed placements on every frame. Keep the
    // last position for any pending eye and retry when another eye closes.
    let time = now as f32 / 1000.0;
    for eye in &mut self.eyes {
      eye.update(self.mouse, time, ease);
    }
  }
}

impl Animation for Eyes {
  fn resize(&mut self, _area: Rect) {}

  fn set_cell_aspect(&mut self, aspect: f32) {
    if self.aspect != aspect {
      self.aspect = aspect;
      self.layout = None;
      self.eyes.clear();
      self.pending.clear();
    }
  }

  fn set_layout(&mut self, main: Rect, protected: Rect) {
    if self.layout == Some((main, protected)) {
      return;
    }
    self.layout = Some((main, protected));
    self.eyes.retain(|eye| {
      eye.bounds.intersection(main) == eye.bounds
        && (protected.is_empty() || separated(eye.bounds, protected))
    });
    self.eyes.truncate(self.count());
    self.pending.clear();
    self.fill(self.now_ms);
  }

  fn wants_mouse(&self) -> bool {
    true
  }

  fn mouse_move(&mut self, column: u16, row: u16) {
    self.mouse = Some((column, row));
  }

  fn mouse_click(&mut self, column: u16, row: u16) {
    for eye in &mut self.eyes {
      if eye.clicked.is_some() || !eye.bounds.contains((column, row).into()) {
        continue;
      }
      // Match the visible eyelids, including a partially open eye.
      let open = eye.openness(self.now_ms);
      let (x, y) = eye.coordinates(column as f32, row as f32);
      if open > 0.0
        && eye
          .shade(x, y, open, eye.aspect / eye.bounds.width as f32)
          .is_some()
      {
        eye.clicked = Some((self.now_ms, open));
        break;
      }
    }
  }

  fn step(&mut self) {
    let now = Instant::now();
    let dt = now.duration_since(self.last).as_secs_f32().min(0.2);
    self.last = now;
    let ease = 1.0 - (-dt * 17.0).exp();
    self.tick(now.duration_since(self.start).as_millis() as u64, ease);
  }

  fn render(&self, _area: Rect, buffer: &mut Buffer) {
    for eye in &self.eyes {
      eye.render(buffer, self.now_ms);
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  fn layout() -> Eyes {
    let mut eyes = Eyes::with_rng(StdRng::seed_from_u64(42));
    eyes.set_layout(Rect::new(0, 1, 120, 38), Rect::new(20, 16, 80, 8));
    eyes
  }

  #[test]
  fn click_closes_only_the_visible_eye_without_restarting() {
    let mut eyes = layout();
    eyes.tick(500, 1.0);
    let bounds = eyes.eyes[0].bounds;
    eyes.mouse_click(bounds.x, bounds.y);
    assert!(eyes.eyes.iter().all(|eye| eye.clicked.is_none()));
    let (x, y) = (bounds.x + bounds.width / 2, bounds.y + bounds.height / 2);
    eyes.mouse_click(x, y);
    eyes.tick(500 + CLOSING_MS / 2, 1.0);
    assert_eq!(eyes.eyes[0].openness(eyes.now_ms), 0.5);
    assert!(eyes.eyes[1..].iter().all(|eye| eye.clicked.is_none()));
    eyes.mouse_click(x, y);
    eyes.tick(500 + CLOSING_MS, 1.0);
    assert!(eyes.eyes.iter().all(|eye| eye.bounds != bounds));
  }

  #[test]
  fn eyes_avoid_widgets_and_adapt_on_resize() {
    let mut eyes = layout();
    let area = Rect::new(0, 1, 120, 38);
    let form = Rect::new(20, 16, 80, 8);
    assert!(eyes.eyes.len() >= 5);
    for (i, eye) in eyes.eyes.iter().enumerate() {
      assert!(separated(eye.bounds, form));
      assert_eq!(eye.bounds.intersection(area), eye.bounds);
      assert!(eye.bounds.width <= 34);
      assert!(
        eyes.eyes[..i]
          .iter()
          .all(|other| separated(eye.bounds, other.bounds))
      );
    }
    eyes.tick(500, 1.0);
    let mut buf = Buffer::empty(area);
    eyes.render(area, &mut buf);
    assert!(buf.content.iter().any(|cell| cell.symbol() != " "));
    assert!(buf.content.iter().all(|cell| cell.symbol().is_ascii()));
    eyes.set_layout(Rect::new(0, 0, 20, 6), Rect::new(0, 1, 20, 4));
    assert!(eyes.eyes.is_empty());
  }

  #[test]
  fn independent_millisecond_lifecycles_and_replacement() {
    let mut eyes = layout();
    let original_count = eyes.eyes.len();
    let first = eyes
      .eyes
      .iter()
      .min_by_key(|eye| eye.life_ms)
      .unwrap()
      .clone();
    assert!(
      eyes
        .eyes
        .iter()
        .all(|eye| (MIN_LIFE_MS..=MAX_LIFE_MS).contains(&eye.life_ms))
    );
    assert!(eyes.eyes.iter().any(|eye| eye.life_ms != first.life_ms));
    assert_eq!(first.openness(0), 0.0);
    assert_eq!(first.openness(OPENING_MS), 1.0);
    assert_eq!(first.openness(OPENING_MS + first.life_ms), 1.0);
    let end = OPENING_MS + first.life_ms + CLOSING_MS;
    assert!(first.openness(end - 80) < 1.0);
    assert_eq!(first.openness(end), 0.0);
    eyes.tick(end, 1.0);
    assert_eq!(eyes.eyes.len(), original_count);
    assert!(
      !eyes
        .eyes
        .iter()
        .any(|eye| eye.born_ms == 0 && eye.bounds == first.bounds)
    );
    assert!(eyes.eyes.iter().any(|eye| {
      eye.born_ms == end
        && (eye.bounds.x != first.bounds.x || eye.bounds.y != first.bounds.y)
    }));
    assert!(eyes.eyes.iter().any(|eye| eye.born_ms == 0));
  }

  #[test]
  fn repeated_lifecycles_keep_a_population_without_overlaps() {
    let mut eyes = layout();
    let target = eyes.eyes.len();
    for now in (200..60_000).step_by(200) {
      eyes.tick(now, 1.0);
      assert_eq!(eyes.eyes.len(), target);
      for (i, eye) in eyes.eyes.iter().enumerate() {
        assert!(!eye.expired(now));
        assert!(
          eyes.eyes[..i]
            .iter()
            .all(|other| separated(eye.bounds, other.bounds))
        );
      }
    }
  }

  #[test]
  fn gaze_follows_mouse_and_pupil_changes_continuously_with_distance() {
    let mut eye = Eye::new(Rect::new(0, 0, 40, 10), 2.0, 0, 5000, 1.0);
    eye.update(Some((80, 40)), 0.0, 1.0);
    assert!(eye.gaze.0 > 0.2 && eye.gaze.1 > 0.0);
    let far = eye.pupil;
    eye.update(Some((0, 0)), 0.0, 1.0);
    assert!(eye.gaze.0 < -0.2 && eye.gaze.1 < 0.0);
    let middle = eye.pupil;
    eye.update(Some((20, 5)), 0.0, 1.0);
    assert!(eye.pupil > middle && middle > far);
    eye.update(Some((80, 40)), 0.0, 1.0);
    assert_eq!(eye.pupil, far);
  }
}
