//! Sample GIFs off the UI thread. Cached RGBA grids can be reused across
//! styles.
use std::{
  fs,
  io::{BufReader, BufWriter, Write},
  path::PathBuf,
  time::{Duration, Instant, UNIX_EPOCH},
};

use image::{
  AnimationDecoder,
  ImageDecoder,
  RgbaImage,
  codecs::gif::GifDecoder,
  imageops::{self, FilterType},
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tokio::sync::oneshot;
use tui::{buffer::Buffer, layout::Rect, style::Color};
use tuigreet_config::VideoConfig;
use unicode_width::UnicodeWidthChar;

use super::{Animation, parse_color};

const DEFAULT_CHARSET: &str = " .:-=+*#%@";
const MAX_BYTES: usize = 64 * 1024 * 1024;

#[derive(Debug, Clone, Copy)]
enum Scale {
  Fit,
  Fill,
  Stretch,
}

#[derive(Debug, Clone, Copy)]
enum Palette {
  Original,
  Gray,
  Tint(Color),
}

#[derive(Debug, Clone)]
pub struct Options {
  path:        PathBuf,
  scale:       Scale,
  palette:     Palette,
  ramp:        Vec<char>,
  speed:       u16,
  cell_aspect: f32,
}

impl Default for Options {
  fn default() -> Self {
    Self::from(&VideoConfig::default())
  }
}

impl From<&VideoConfig> for Options {
  fn from(cfg: &VideoConfig) -> Self {
    let scale = match cfg
      .scale_mode
      .as_deref()
      .unwrap_or("fit")
      .trim()
      .to_ascii_lowercase()
      .as_str()
    {
      "fill" => Scale::Fill,
      "stretch" => Scale::Stretch,
      _ => Scale::Fit,
    };
    let palette = match cfg
      .color
      .as_deref()
      .unwrap_or("original")
      .trim()
      .to_ascii_lowercase()
      .as_str()
    {
      "gray" | "grey" => Palette::Gray,
      "original" => Palette::Original,
      name => {
        parse_color(name)
          .map(Palette::Tint)
          .unwrap_or(Palette::Original)
      },
    };
    let mut chars: Vec<_> = cfg
      .charset
      .as_deref()
      .unwrap_or(DEFAULT_CHARSET)
      .chars()
      .filter(|ch| ch.width() == Some(1))
      .collect();
    if chars.is_empty() {
      chars.extend(DEFAULT_CHARSET.chars());
    }
    if cfg.invert.unwrap_or(false) {
      chars.reverse();
    }
    let contrast = f32::from(cfg.contrast.unwrap_or(100).min(300)) / 100.;
    let offset = f32::from(cfg.brightness.unwrap_or(0).clamp(-100, 100)) / 100.;
    let ramp = (0..256)
      .map(|i| {
        let level =
          ((i as f32 / 255. - 0.5) * contrast + 0.5 + offset).clamp(0., 1.);
        chars[(level * (chars.len() - 1) as f32).round() as usize]
      })
      .collect();
    Self {
      path: cfg.path.as_deref().unwrap_or_default().into(),
      scale,
      palette,
      ramp,
      speed: cfg.speed.unwrap_or(100).clamp(10, 400),
      cell_aspect: 2.0,
    }
  }
}

#[derive(Serialize, Deserialize)]
struct Clip {
  pixels: Vec<[u8; 4]>,
  ends:   Vec<u64>,
}

impl Clip {
  fn valid(&self, size: usize) -> bool {
    !self.ends.is_empty()
      && self.ends[0] > 0
      && self.ends.windows(2).all(|pair| pair[0] < pair[1])
      && self.ends.len().checked_mul(size) == Some(self.pixels.len())
  }

  fn index(&self, elapsed: Duration, speed: u16) -> usize {
    let time = elapsed.as_micros() * u128::from(speed) / 100_000
      % u128::from(self.ends[self.ends.len() - 1]);
    self.ends.partition_point(|&end| end <= time as u64)
  }
}

impl Options {
  fn cache_path(&self, w: u16, h: u16) -> Option<PathBuf> {
    let meta = fs::metadata(&self.path).ok()?;
    let modified = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    let mut hash = Sha256::new();
    hash.update(b"gif-rgba-v2");
    hash.update(self.cell_aspect.to_bits().to_le_bytes());
    hash.update(self.path.as_os_str().as_encoded_bytes());
    hash.update(modified.as_nanos().to_le_bytes());
    hash.update(meta.len().to_le_bytes());
    hash.update(w.to_le_bytes());
    hash.update(h.to_le_bytes());
    hash.update([self.scale as u8]);
    let key: String =
      hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    Some(
      dirs::cache_dir()?
        .join("tuigreet/video")
        .join(format!("{key}.bin")),
    )
  }

  fn load(
    &self,
    w: u16,
    h: u16,
    sender: &oneshot::Sender<Clip>,
  ) -> Result<Clip, Box<dyn std::error::Error>> {
    use bincode::Options as _;
    let size = usize::from(w) * usize::from(h);
    let path = self.cache_path(w, h);
    if let Some(ref path) = path
      && let Ok(file) = fs::File::open(path)
      && let Ok(clip) = bincode::options()
        .with_limit(MAX_BYTES as u64)
        .deserialize_from::<_, Clip>(BufReader::new(file))
      && clip.valid(size)
    {
      return Ok(clip);
    }
    let decoder = GifDecoder::new(BufReader::new(fs::File::open(&self.path)?))?;
    let (width, height) = decoder.dimensions();
    if u64::from(width) * u64::from(height) > 16_777_216 {
      return Err("GIF exceeds 16 megapixels".into());
    }
    let mut clip = Clip {
      pixels: Vec::new(),
      ends:   Vec::new(),
    };
    let mut end = 0;
    for frame in decoder.into_frames() {
      if sender.is_closed() {
        return Err("cancelled".into());
      }
      let frame = frame?;
      if (clip.ends.len() + 1) * (size * 4 + 10) > MAX_BYTES {
        return Err("GIF exceeds 64 MiB at this terminal size".into());
      }
      let (n, d) = frame.delay().numer_denom_ms();
      end += u64::from((n / d.max(1)).max(20));
      clip.ends.push(end);
      let grid = self.sample(frame.buffer(), w, h);
      clip.pixels.extend(grid.pixels().map(|pixel| pixel.0));
    }
    if !clip.valid(size) {
      return Err("empty GIF".into());
    }
    if let Some(ref path) = path
      && let Some(dir) = path.parent()
      && fs::create_dir_all(dir).is_ok()
      && let Ok(mut temp) = tempfile::NamedTempFile::new_in(dir)
    {
      let mut writer = BufWriter::new(&mut temp);
      if bincode::options()
        .serialize_into(&mut writer, &clip)
        .is_ok()
        && writer.flush().is_ok()
      {
        drop(writer);
        let _ = temp.persist(path);
      }
    }
    Ok(clip)
  }

  fn sample(&self, src: &RgbaImage, w: u16, h: u16) -> RgbaImage {
    let (w, h) = (u32::from(w), u32::from(h));
    let (sw, sh) = src.dimensions();
    let ratio = sw as f64 / sh as f64;
    let cell_aspect = f64::from(self.cell_aspect);
    let target = w as f64 / (cell_aspect * h as f64);
    let filter = FilterType::Triangle;
    match self.scale {
      Scale::Stretch => imageops::resize(src, w, h, filter),
      Scale::Fill => {
        // Crop before resizing to bound intermediate buffers on wide GIFs.
        let cw = ((sh as f64 * target).round() as u32).clamp(1, sw);
        let ch = ((sw as f64 / target).round() as u32).clamp(1, sh);
        let crop =
          imageops::crop_imm(src, (sw - cw) / 2, (sh - ch) / 2, cw, ch);
        imageops::resize(&*crop, w, h, filter)
      },
      Scale::Fit => {
        let rw = ((cell_aspect * h as f64 * ratio).round() as u32).clamp(1, w);
        let rh =
          ((w as f64 / (cell_aspect * ratio)).round() as u32).clamp(1, h);
        let mut grid = RgbaImage::new(w, h);
        let resized = imageops::resize(src, rw, rh, filter);
        imageops::replace(
          &mut grid,
          &resized,
          ((w - rw) / 2).into(),
          ((h - rh) / 2).into(),
        );
        grid
      },
    }
  }
}

pub struct Video {
  opts:    Options,
  size:    (u16, u16),
  load_at: Option<Instant>,
  pending: Option<oneshot::Receiver<Clip>>,
  clip:    Option<Clip>,
  start:   Instant,
  frame:   usize,
}

impl Video {
  pub fn new(opts: Options) -> Self {
    Self {
      opts,
      size: (0, 0),
      pending: None,
      load_at: None,
      clip: None,
      start: Instant::now(),
      frame: 0,
    }
  }

  fn start_load(&mut self) {
    let size = self.size;
    let opts = self.opts.clone();
    let (tx, rx) = oneshot::channel();
    self.pending = Some(rx);
    if let Err(err) =
      std::thread::Builder::new()
        .name("gif".into())
        .spawn(move || {
          if tx.is_closed() {
            return;
          }
          match opts.load(size.0, size.1, &tx) {
            Ok(clip) => {
              let _ = tx.send(clip);
            },
            Err(err) if !tx.is_closed() => {
              tracing::warn!("GIF {}: {err}", opts.path.display())
            },
            Err(_) => (),
          }
        })
    {
      tracing::warn!("GIF worker: {err}");
    }
  }
}

impl Animation for Video {
  fn set_cell_aspect(&mut self, aspect: f32) {
    if aspect != self.opts.cell_aspect {
      self.opts.cell_aspect = aspect;
      // resize() will cancel any old sampler and load the aspect-correct grid.
      self.size = (0, 0);
    }
  }

  fn resize(&mut self, area: Rect) {
    let size = (area.width, area.height);
    if self.size == size {
      return;
    }
    self.size = size;
    self.clip = None;
    self.pending = None;
    self.load_at = None;
    if area.is_empty() || self.opts.path.as_os_str().is_empty() {
      return;
    }
    self.load_at = Some(Instant::now() + Duration::from_millis(100));
  }

  fn step(&mut self) {
    if self
      .load_at
      .is_some_and(|deadline| Instant::now() >= deadline)
    {
      self.load_at = None;
      self.start_load();
    }
    if let Some(rx) = &mut self.pending {
      match rx.try_recv() {
        Ok(clip) => {
          self.clip = Some(clip);
          self.pending = None;
        },
        Err(oneshot::error::TryRecvError::Empty) => return,
        Err(_) => self.pending = None,
      }
    }
    if let Some(clip) = &self.clip {
      self.frame = clip.index(self.start.elapsed(), self.opts.speed);
    }
  }

  fn render(&self, area: Rect, buf: &mut Buffer) {
    let Some(clip) = &self.clip else {
      return;
    };
    let width = usize::from(self.size.0);
    let size = width * usize::from(self.size.1);
    let offset = self.frame * size;
    for (i, &[r, g, b, a]) in
      clip.pixels[offset..offset + size].iter().enumerate()
    {
      if a < 16 {
        continue;
      }
      let luma =
        ((54 * u32::from(r) + 183 * u32::from(g) + 19 * u32::from(b) + 128)
          >> 8) as u8;
      let ch = self.opts.ramp[usize::from(luma)];
      if ch == ' ' {
        continue;
      }
      let color = match self.opts.palette {
        Palette::Original => Color::Rgb(r, g, b),
        Palette::Gray => Color::Rgb(luma, luma, luma),
        Palette::Tint(color) => color,
      };
      let pos = (area.x + (i % width) as u16, area.y + (i / width) as u16);
      if let Some(cell) = buf.cell_mut(pos) {
        cell.set_char(ch).set_fg(color);
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn sample_uses_physical_cell_aspect() {
    let source = RgbaImage::from_pixel(8, 8, image::Rgba([255, 255, 255, 255]));
    let mut options = Options::default();
    let tall_cells = options.sample(&source, 16, 16);
    options.cell_aspect = 1.0;
    let square_cells = options.sample(&source, 16, 16);
    assert_eq!(tall_cells.pixels().filter(|p| p[3] != 0).count(), 128);
    assert_eq!(square_cells.pixels().filter(|p| p[3] != 0).count(), 256);
  }

  #[test]
  fn gif_delays_scale_and_loop() {
    let clip = Clip {
      pixels: vec![],
      ends:   vec![100, 400],
    };
    assert_eq!(clip.index(Duration::from_millis(49), 200), 0);
    assert_eq!(clip.index(Duration::from_millis(50), 200), 1);
    assert_eq!(clip.index(Duration::from_millis(200), 200), 0);
  }

  #[test]
  fn inverted_tint_respects_transparency_and_cell_width() {
    let mut video = Video::new(Options::from(&VideoConfig {
      charset: Some(" 界#".into()),
      invert: Some(true),
      color: Some("#123456".into()),
      ..Default::default()
    }));
    video.size = (3, 1);
    video.clip = Some(Clip {
      pixels: vec![[0, 0, 0, 255], [255; 4], [0; 4]],
      ends:   vec![100],
    });
    let area = Rect::new(0, 0, 3, 1);
    let mut buf = Buffer::empty(area);
    video.render(area, &mut buf);
    assert_eq!(buf[(0, 0)].symbol(), "#");
    assert_eq!(buf[(0, 0)].fg, Color::Rgb(18, 52, 86));
    assert_eq!(buf[(1, 0)].symbol(), " ");
    assert_eq!(buf[(2, 0)].symbol(), " ");
  }
}
