//! Ratatui cell updates rasterized directly into a persistent RGB framebuffer.
use std::{collections::HashMap, io, path::Path};

use fontdue::{Font, FontSettings, Metrics};
use tui::{
  backend::{Backend, ClearType, WindowSize},
  buffer::Cell,
  layout::{Position, Size},
  style::{Color, Modifier},
};

const PALETTE: [u32; 16] = [
  0x0B0D12, 0xD95651, 0x88BE73, 0xD4AA59, 0x548FD5, 0xC578BA, 0x54B8BF,
  0xC6CAD4, 0x687185, 0xFF8079, 0xA7E891, 0xFFDA87, 0x85B9FF, 0xFCA9EF,
  0x8BF5ED, 0xFFFFFF,
];

fn rgb(c: Color, default: u32) -> u32 {
  use Color::*;
  let index = match c {
    Reset => return default,
    Rgb(r, g, b) => return u32::from_be_bytes([0, r, g, b]),
    Indexed(i @ 232..=255) => return (8 + 10 * u32::from(i - 232)) * 0x10101,
    Indexed(i @ 16..=231) => {
      let level = |n: u8| if n == 0 { 0 } else { 55 + 40 * u32::from(n) };
      let n = i - 16;
      return level(n / 36) << 16 | level(n / 6 % 6) << 8 | level(n % 6);
    },
    Indexed(i) => i,
    Black => 0,
    Red => 1,
    Green => 2,
    Yellow => 3,
    Blue => 4,
    Magenta => 5,
    Cyan => 6,
    Gray => 7,
    DarkGray => 8,
    LightRed => 9,
    LightGreen => 10,
    LightYellow => 11,
    LightBlue => 12,
    LightMagenta => 13,
    LightCyan => 14,
    White => 15,
  };
  PALETTE[index as usize]
}

fn blend(fg: u32, bg: u32, a: u8) -> u32 {
  let a = u32::from(a);
  let channel = |shift: u32| {
    (((fg >> shift & 255) * a + (bg >> shift & 255) * (255 - a)) / 255) << shift
  };
  channel(16) | channel(8) | channel(0)
}

pub struct Raster {
  font:    Font,
  cache:   HashMap<char, (Metrics, Vec<u8>)>,
  pixels:  Vec<u32>,
  width:   usize,
  height:  usize,
  cw:      usize,
  ch:      usize,
  cursor:  Position,
  visible: bool,
}

impl Raster {
  pub fn new() -> io::Result<Self> {
    let path = std::env::var_os("TUIGREET_FONT")
      .unwrap_or_else(|| "/usr/share/fonts/TTF/DejaVuSansMono.ttf".into());
    let data = std::fs::read(Path::new(&path)).map_err(|e| {
      io::Error::other(format!(
        "Cannot load {path:?}. Set TUIGREET_FONT to a monospace TTF. {e}"
      ))
    })?;
    let font = Font::from_bytes(data, FontSettings::default())
      .map_err(io::Error::other)?;
    Ok(Self {
      font,
      cache: HashMap::new(),
      pixels: vec![],
      width: 0,
      height: 0,
      cw: 10,
      ch: 20,
      cursor: Position::default(),
      visible: false,
    })
  }
  pub fn resize(&mut self, w: usize, h: usize, scale: f64) -> bool {
    let cw = (10.0 * scale).round().max(1.0) as usize;
    if (w, h, cw) == (self.width, self.height, self.cw) {
      return false;
    }
    if self.cw != cw {
      self.cache.clear();
    }
    self.cw = cw;
    self.ch = cw * 2;
    self.width = w;
    self.height = h;
    self.pixels.resize(w * h, PALETTE[0]);
    true
  }
  pub fn position(&self, x: f64, y: f64) -> (u16, u16) {
    ((x / self.cw as f64) as u16, (y / self.ch as f64) as u16)
  }
  pub fn copy_to(&self, out: &mut [u32]) {
    out.copy_from_slice(&self.pixels);
    if self.visible {
      let x = self.cursor.x as usize * self.cw;
      let y = self.cursor.y as usize * self.ch;
      if x + self.cw <= self.width && y + self.ch <= self.height {
        for line in y + self.ch - 2..y + self.ch {
          out[line * self.width + x..line * self.width + x + self.cw]
            .fill(PALETTE[14]);
        }
      }
    }
  }
  fn paint(&mut self, x: u16, y: u16, cell: &Cell) {
    let x = x as usize * self.cw;
    let y = y as usize * self.ch;
    if x + self.cw > self.width || y + self.ch > self.height {
      return;
    }
    let mut fg = rgb(cell.fg, PALETTE[7]);
    let mut bg = rgb(cell.bg, PALETTE[0]);
    if cell.modifier.contains(Modifier::REVERSED) {
      std::mem::swap(&mut fg, &mut bg);
    }
    if cell.modifier.contains(Modifier::DIM) {
      fg = blend(fg, bg, 140);
    }
    for row in y..y + self.ch {
      self.pixels[row * self.width + x..row * self.width + x + self.cw]
        .fill(bg);
    }
    if cell.modifier.contains(Modifier::HIDDEN) {
      return;
    }
    let Some(c) = cell.symbol().chars().next().filter(|c| *c != ' ') else {
      return;
    };
    let (m, alpha) = self
      .cache
      .entry(c)
      .or_insert_with(|| self.font.rasterize(c, self.ch as f32 * 0.83));
    let top = (self.ch * 4 / 5) as i32 - m.height as i32 - m.ymin;
    for j in 0..m.height {
      let dy = top + j as i32;
      if !(0..self.ch as i32).contains(&dy) {
        continue;
      }
      for i in 0..m.width {
        let dx = m.xmin + i as i32;
        if !(0..self.cw as i32).contains(&dx) {
          continue;
        }
        let idx = (y + dy as usize) * self.width + x + dx as usize;
        let a = alpha[j * m.width + i];
        let a = if cell.modifier.contains(Modifier::BOLD) && i > 0 {
          a.max(alpha[j * m.width + i - 1])
        } else {
          a
        };
        self.pixels[idx] = blend(fg, bg, a);
      }
    }
  }
}

impl Backend for Raster {
  type Error = io::Error;
  fn draw<'a, I: Iterator<Item = (u16, u16, &'a Cell)>>(
    &mut self,
    content: I,
  ) -> io::Result<()> {
    for (x, y, cell) in content {
      self.paint(x, y, cell);
    }
    Ok(())
  }
  fn hide_cursor(&mut self) -> io::Result<()> {
    self.visible = false;
    Ok(())
  }
  fn show_cursor(&mut self) -> io::Result<()> {
    self.visible = true;
    Ok(())
  }
  fn get_cursor_position(&mut self) -> io::Result<Position> {
    Ok(self.cursor)
  }
  fn set_cursor_position<P: Into<Position>>(
    &mut self,
    pos: P,
  ) -> io::Result<()> {
    self.cursor = pos.into();
    Ok(())
  }
  fn clear(&mut self) -> io::Result<()> {
    self.pixels.fill(PALETTE[0]);
    Ok(())
  }
  fn clear_region(&mut self, region: ClearType) -> io::Result<()> {
    if region == ClearType::All {
      self.clear()
    } else {
      Err(io::Error::other("Only fullscreen clearing is supported"))
    }
  }
  fn size(&self) -> io::Result<Size> {
    Ok(Size::new(
      (self.width / self.cw) as u16,
      (self.height / self.ch) as u16,
    ))
  }
  fn window_size(&mut self) -> io::Result<WindowSize> {
    Ok(WindowSize {
      columns_rows: self.size()?,
      pixels:       Size::new(self.width as u16, self.height as u16),
    })
  }
  fn flush(&mut self) -> io::Result<()> {
    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  #[test]
  fn colors_and_coverage() {
    assert_eq!(rgb(Color::Indexed(231), 0), 0xFFFFFF);
    assert_eq!(rgb(Color::Indexed(232), 0), 0x080808);
    assert_eq!(blend(0xFF0000, 0x0000FF, 255), 0xFF0000);
    assert_eq!(blend(0xFF0000, 0x0000FF, 0), 0x0000FF);
  }
}
