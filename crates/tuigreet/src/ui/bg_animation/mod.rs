//! Background animations rendered behind the login UI.

pub mod doom;
mod dragon;
mod eyes;
mod japan_fish;
pub mod matrix;
mod new_year;
pub mod video;

use std::str::FromStr;

use tui::{buffer::Buffer, layout::Rect, style::Color};

/// A background animation drawn beneath the login UI.
pub trait Animation: Send + Sync {
  #[cfg(feature = "graphics")]
  fn native(&self) -> Option<&crate::graphics::video::Native> { None }

  /// React to the current terminal size.
  fn resize(&mut self, area: Rect);

  /// Physical glyph cell height/width ratio, not a change to the terminal font.
  fn set_cell_aspect(&mut self, _aspect: f32) {}

  /// Restrict effects that need to avoid the login UI to the free space.
  fn set_layout(&mut self, _main: Rect, _protected: Rect) {}

  /// Whether this animation requests terminal mouse reports.
  fn wants_mouse(&self) -> bool {
    false
  }

  /// Receive a terminal mouse position in character cells.
  fn mouse_move(&mut self, _column: u16, _row: u16) {}

  /// Left click outside interactive widgets.
  fn mouse_click(&mut self, _column: u16, _row: u16) {}

  /// Advance the animation by one frame.
  fn step(&mut self);

  /// Paint the current frame.
  fn render(&self, area: Rect, buf: &mut Buffer);
}

/// Which animation to run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
  Doom,
  Matrix,
  Video,
  JapanFish,
  Eyes,
  Dragon,
  NewYear,
}

/// Catalog entry for a registered animation kind.
#[allow(dead_code)]
pub struct KindInfo {
  pub kind:  Kind,
  pub name:  &'static str,
  pub label: &'static str,
}

/// Every registered animation kind, in menu display order.
pub const KINDS: &[KindInfo] = &[
  KindInfo {
    kind:  Kind::Doom,
    name:  "doom",
    label: "DOOM Fire",
  },
  KindInfo {
    kind:  Kind::Matrix,
    name:  "matrix",
    label: "Matrix",
  },
  KindInfo {
    kind:  Kind::Video,
    name:  "video",
    label: "GIF Background",
  },
  KindInfo {
    kind:  Kind::JapanFish,
    name:  "japan-fish",
    label: "Japan Fish",
  },
  KindInfo {
    kind:  Kind::Eyes,
    name:  "eyes",
    label: "Eyes",
  },
  KindInfo {
    kind:  Kind::Dragon,
    name:  "dragon",
    label: "Dragon",
  },
  KindInfo {
    kind:  Kind::NewYear,
    name:  "new-year",
    label: "New Year 2027",
  },
];

impl Kind {
  /// Resolve a config string to a [`Kind`], or `None` for unknown / disabled.
  pub fn from_name(name: &str) -> Option<Self> {
    match name.trim().to_ascii_lowercase().as_str() {
      "doom" | "fire" => Some(Self::Doom),
      "matrix" | "cmatrix" => Some(Self::Matrix),
      "video" | "gif" => Some(Self::Video),
      "japan-fish" => Some(Self::JapanFish),
      "eyes" | "eye" => Some(Self::Eyes),
      "new-year" | "2027" => Some(Self::NewYear),
      "dragon" => Some(Self::Dragon),
      _ => None,
    }
  }
}

/// Fully-resolved configuration for one animation.
#[derive(Debug, Clone)]
pub enum AnimationSpec {
  Doom(doom::Options),
  Matrix(matrix::Options),
  Video(video::Options),
  JapanFish,
  Eyes,
  Dragon,
  NewYear,
}

/// Construct an animation matching `spec`'s variant.
pub fn build(spec: &AnimationSpec) -> Box<dyn Animation> {
  match spec {
    AnimationSpec::Doom(opts) => Box::new(doom::Doom::new(opts.clone())),
    AnimationSpec::Matrix(opts) => Box::new(matrix::Matrix::new(opts.clone())),
    AnimationSpec::Video(opts) => Box::new(video::Video::new(opts.clone())),
    AnimationSpec::JapanFish => Box::new(japan_fish::JapanFish::new()),
    AnimationSpec::Eyes => Box::new(eyes::Eyes::new()),
    AnimationSpec::NewYear => Box::new(new_year::NewYear::new()),
    AnimationSpec::Dragon => Box::new(dragon::Dragon::new()),
  }
}

impl Kind {
  /// Build a spec for this kind using its `Options::default()`.
  #[must_use]
  pub fn default_spec(self) -> AnimationSpec {
    match self {
      Self::Doom => AnimationSpec::Doom(doom::Options::default()),
      Self::Matrix => AnimationSpec::Matrix(matrix::Options::default()),
      Self::Video => AnimationSpec::Video(video::Options::default()),
      Self::JapanFish => AnimationSpec::JapanFish,
      Self::Eyes => AnimationSpec::Eyes,
      Self::NewYear => AnimationSpec::NewYear,
      Self::Dragon => AnimationSpec::Dragon,
    }
  }
}

/// Build an animation of the given kind using its default options.
#[cfg(test)]
pub fn build_default(kind: Kind) -> Box<dyn Animation> {
  build(&kind.default_spec())
}

/// Parse a color from `#RRGGBB`, `0xRRGGBB`, or any string accepted by
/// ratatui's [`Color::from_str`].
pub fn parse_color(s: &str) -> Option<Color> {
  let trimmed = s.trim();
  let hex = trimmed
    .strip_prefix('#')
    .or_else(|| trimmed.strip_prefix("0x"))
    .or_else(|| trimmed.strip_prefix("0X"));
  if let Some(hex) = hex
    && hex.len() == 6
    && hex.is_ascii()
    && let Ok(r) = u8::from_str_radix(&hex[0..2], 16)
    && let Ok(g) = u8::from_str_radix(&hex[2..4], 16)
    && let Ok(b) = u8::from_str_radix(&hex[4..6], 16)
  {
    return Some(Color::Rgb(r, g, b));
  }
  Color::from_str(trimmed).ok()
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn parses_hex_colors() {
    assert_eq!(parse_color("#9F2707"), Some(Color::Rgb(0x9F, 0x27, 0x07)));
    assert_eq!(parse_color("0xFFFFFF"), Some(Color::Rgb(255, 255, 255)));
    assert_eq!(parse_color("0X000000"), Some(Color::Rgb(0, 0, 0)));
  }

  #[test]
  fn falls_back_to_named_colors() {
    assert!(parse_color("red").is_some());
  }

  #[test]
  fn rejects_garbage() {
    assert_eq!(parse_color("not-a-color"), None);
    assert_eq!(parse_color("#ZZZZZZ"), None);
  }

  #[test]
  fn kind_from_name() {
    assert_eq!(Kind::from_name("doom"), Some(Kind::Doom));
    assert_eq!(Kind::from_name("DOOM"), Some(Kind::Doom));
    assert_eq!(Kind::from_name("fire"), Some(Kind::Doom));
    assert_eq!(Kind::from_name("none"), None);
    assert_eq!(Kind::from_name(""), None);
    assert_eq!(Kind::from_name("matrix"), Some(Kind::Matrix));
    assert_eq!(Kind::from_name("CMATRIX"), Some(Kind::Matrix));
    assert_eq!(Kind::from_name("video"), Some(Kind::Video));
    assert_eq!(Kind::from_name("gif"), Some(Kind::Video));
    assert_eq!(Kind::from_name("japan-fish"), Some(Kind::JapanFish));
    assert_eq!(Kind::from_name("eyes"), Some(Kind::Eyes));
    assert_eq!(Kind::from_name("DRAGON"), Some(Kind::Dragon));
    assert_eq!(Kind::from_name("eye"), Some(Kind::Eyes));
  }
}
