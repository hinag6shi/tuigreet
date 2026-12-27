//! Playback of the character frames extracted from m2-res_476p.mp4.

use std::time::{Duration, Instant};

use miniz_oxide::inflate::decompress_to_vec_zlib_with_limit;
use tui::{
  buffer::Buffer,
  layout::{Position, Rect},
  style::Color,
};

use super::Animation;

const COLS: usize = 90;
const ROWS: usize = 38;
const FRAME_SIZE: usize = COLS * ROWS;
const FRAME_COUNT: usize = 1172;
const FPS: u128 = 30;

// The source is 854×476. A terminal cell is approximately twice as tall as
// it is wide, so the fitted rectangle needs twice as many columns per row.
const SOURCE_ASPECT: f32 = 854.0 / 476.0;

// Zlib-compressed row-major frames. The low nibble selects the glyph, with
// zero for a transparent cell. Bits 4–6 select brightness and bit 7 marks red.
const DATA: &[u8] = include_bytes!("japan_fish.zlib");
const GLYPHS: &[u8; 16] = b" @8%E*-A#:Z+0.OX";

pub struct JapanFish {
  frames:      Vec<u8>,
  start:       Instant,
  frame:       usize,
  cell_aspect: f32,
}

impl JapanFish {
  pub fn new() -> Self {
    let size = FRAME_SIZE * FRAME_COUNT;
    let frames = match decompress_to_vec_zlib_with_limit(DATA, size) {
      Ok(frames) if frames.len() == size => frames,
      _ => {
        tracing::error!("could not decode the embedded Japan Fish frames");
        Vec::new()
      },
    };
    Self {
      frames,
      start: Instant::now(),
      frame: 0,
      cell_aspect: 2.0,
    }
  }

  fn frame_at(elapsed: Duration) -> usize {
    (elapsed.as_nanos() * FPS / 1_000_000_000 % FRAME_COUNT as u128) as usize
  }
}

impl Animation for JapanFish {
  fn resize(&mut self, _area: Rect) {}

  fn set_cell_aspect(&mut self, aspect: f32) {
    self.cell_aspect = aspect;
  }

  fn step(&mut self) {
    self.frame = Self::frame_at(self.start.elapsed());
  }

  fn render(&self, area: Rect, buf: &mut Buffer) {
    let offset = self.frame * FRAME_SIZE;
    let Some(frame) = self.frames.get(offset..offset + FRAME_SIZE) else {
      return;
    };
    if area.is_empty() {
      return;
    }

    let aspect = SOURCE_ASPECT * self.cell_aspect;
    let width = (f32::from(area.height) * aspect)
      .floor()
      .clamp(1.0, f32::from(area.width)) as u16;
    let height = (f32::from(width) / aspect)
      .ceil()
      .clamp(1.0, f32::from(area.height)) as u16;
    let x = area.x + (area.width - width) / 2;
    let y = area.y + (area.height - height) / 2;

    for row in 0..height {
      let source_row =
        (2 * usize::from(row) + 1) * ROWS / (2 * usize::from(height));
      for col in 0..width {
        let source_col =
          (2 * usize::from(col) + 1) * COLS / (2 * usize::from(width));
        let cell = frame[source_row * COLS + source_col];
        let glyph = GLYPHS[usize::from(cell & 0x0F)];
        if glyph == b' ' {
          continue;
        }

        let intensity = 31 + 32 * ((cell >> 4) & 7);
        let color = if cell & 0x80 == 0 {
          Color::Rgb(intensity, intensity, intensity)
        } else {
          Color::Rgb(intensity, 0, 0)
        };
        if let Some(out) = buf.cell_mut(Position::new(x + col, y + row)) {
          out.set_char(char::from(glyph)).set_fg(color);
        }
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn embedded_frames_loop_and_render_in_a_smaller_terminal() {
    let mut fish = JapanFish::new();
    assert_eq!(fish.frames.len(), FRAME_COUNT * FRAME_SIZE);
    assert_eq!(JapanFish::frame_at(Duration::from_millis(39_066)), 1171);
    assert_eq!(JapanFish::frame_at(Duration::from_millis(39_067)), 0);

    let area = Rect::new(4, 3, 80, 24);
    let mut buffer = Buffer::empty(area);
    fish.frame = JapanFish::frame_at(Duration::from_secs(14));
    fish.render(area, &mut buffer);

    assert!(buffer.content.iter().any(|cell| {
      cell.symbol() != " " && matches!(cell.fg, Color::Rgb(1..=255, 0, 0))
    }));
    assert!(buffer.content.iter().any(|cell| {
      cell.symbol() != " "
        && matches!(cell.fg, Color::Rgb(r, g, b) if r > 0 && r == g && g == b)
    }));
  }
}
