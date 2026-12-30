use std::str::FromStr;

use tui::{
  style::{Color, Modifier, Style},
  symbols::border,
  widgets::{Block, Borders},
};
use unicode_width::UnicodeWidthChar;

/// Color component (foreground or background)
#[derive(Clone)]
enum Component {
  Bg,
  Fg,
}

/// UI element that can be themed
pub enum Themed {
  Container,
  Time,
  Text,
  Border,
  Title,
  Greet,
  Prompt,
  Input,
  Action,
  ActionButton,
}

/// Color theme for all UI elements
#[derive(Default)]
pub struct Theme {
  pub(crate) keys:        std::collections::BTreeMap<String, Color>,
  pub(crate) frame:       Option<String>,
  pub(crate) frame_chars: Option<String>,
  button_text:            Option<Color>,
  action_bg:              Option<Color>,
  active:                 Style,
  selection:              Style,
  container:              Option<(Component, Color)>,
  time:                   Option<(Component, Color)>,
  text:                   Option<(Component, Color)>,
  border:                 Option<(Component, Color)>,
  title:                  Option<(Component, Color)>,
  greet:                  Option<(Component, Color)>,
  prompt:                 Option<(Component, Color)>,
  input:                  Option<(Component, Color)>,
  action:                 Option<(Component, Color)>,
  button:                 Option<(Component, Color)>,
}

impl Theme {
  /// Parse theme from CLI format string.
  ///
  /// # Format
  ///
  /// Semicolon-separated key=value pairs:
  /// "container=black;text=white;border=blue"
  ///
  /// # Arguments
  ///
  /// * `spec` - Theme specification string
  ///
  /// # Returns
  ///
  /// Theme with parsed colors, using fallbacks for unspecified elements
  #[must_use]
  pub fn parse(spec: &str) -> Self {
    use Component::{Bg, Fg};

    let directives = spec
      .split(';')
      .filter_map(|directive| directive.split_once('='));
    let mut style = Self::default();

    for (key, value) in directives {
      if let Ok(color) = Color::from_str(value) {
        match key {
          "button_text" => style.button_text = Some(color),
          "action_bg" => style.action_bg = Some(color),
          "active" => style.active = style.active.fg(color),
          "active_bg" => style.active = style.active.bg(color),
          "selection" => style.selection = style.selection.fg(color),
          "selection_bg" => style.selection = style.selection.bg(color),
          "container" => style.container = Some((Bg, color)),
          "time" => style.time = Some((Fg, color)),
          "text" => style.text = Some((Fg, color)),
          "border" => style.border = Some((Fg, color)),
          "title" => style.title = Some((Fg, color)),
          "greet" => style.greet = Some((Fg, color)),
          "prompt" => style.prompt = Some((Fg, color)),
          "input" => style.input = Some((Fg, color)),
          "action" => style.action = Some((Fg, color)),
          "button" => style.button = Some((Fg, color)),
          _ => {},
        }
      }
    }

    if style.time.is_none() {
      style.time.clone_from(&style.text);
    }
    if style.greet.is_none() {
      style.greet.clone_from(&style.text);
    }
    if style.title.is_none() {
      style.title.clone_from(&style.border);
    }
    if style.button.is_none() {
      style.button.clone_from(&style.action);
    }

    style
  }

  /// Builds a style by applying each target's configured color in order.
  ///
  /// Later targets override earlier targets when they affect the same style
  /// property.
  #[must_use]
  pub fn of(&self, targets: &[Themed]) -> Style {
    targets
      .iter()
      .fold(Style::default(), |style, target| self.apply(style, target))
  }

  pub fn panel(&self) -> Block<'_> {
    let set = match self.frame.as_deref() {
      Some("rounded") => border::ROUNDED,
      Some("double") => border::DOUBLE,
      Some("thick") => border::THICK,
      Some("corners") => {
        border::Set {
          horizontal_top: " ",
          horizontal_bottom: " ",
          vertical_left: " ",
          vertical_right: " ",
          ..border::THICK
        }
      },
      Some("ascii") => custom_border("++++-|").unwrap(),
      Some("dashed") => custom_border("╭╮╰╯┄┆").unwrap(),
      Some("custom") => {
        self
          .frame_chars
          .as_deref()
          .and_then(custom_border)
          .unwrap_or_default()
      },
      _ => border::PLAIN,
    };
    let borders = match self.frame.as_deref() {
      Some("none") => Borders::NONE,
      Some("horizontal") => Borders::TOP | Borders::BOTTOM,
      Some("vertical") => Borders::LEFT | Borders::RIGHT,
      _ => Borders::ALL,
    };
    Block::default()
      .borders(borders)
      .border_set(set)
      .title_style(self.of(&[Themed::Title]))
      .style(self.of(&[Themed::Container, Themed::Text]))
      .border_style(self.of(&[Themed::Border]))
  }

  pub fn key_color(&self, name: &str) -> Style {
    let Some(&accent) = self.keys.get(name) else {
      return self.keycap();
    };
    match self.button_text {
      Some(text) => Style::default().fg(text).bg(accent),
      None => Style::default().fg(accent).add_modifier(Modifier::REVERSED),
    }
  }

  pub fn keycap(&self) -> Style {
    let style = self.of(&[Themed::ActionButton]);
    match self.button_text {
      Some(text) => {
        Style::default()
          .fg(text)
          .bg(style.fg.unwrap_or(Color::Reset))
      },
      None => style.add_modifier(Modifier::REVERSED),
    }
  }

  pub fn action(&self, active: bool) -> Style {
    if active {
      return if self.active == Style::default() {
        self.keycap()
      } else {
        self.action(false).patch(self.active)
      };
    }
    let style = self.of(&[Themed::Action]);
    self.action_bg.map_or(style, |bg| style.bg(bg))
  }

  pub fn selected(&self) -> Style {
    if self.selection == Style::default() {
      Style::default().add_modifier(Modifier::REVERSED)
    } else {
      self.selection
    }
  }

  const fn apply(&self, style: Style, target: &Themed) -> Style {
    use Themed::{
      Action,
      ActionButton,
      Border,
      Container,
      Greet,
      Input,
      Prompt,
      Text,
      Time,
      Title,
    };

    let color = match target {
      Container => &self.container,
      Time => &self.time,
      Text => &self.text,
      Border => &self.border,
      Title => &self.title,
      Greet => &self.greet,
      Prompt => &self.prompt,
      Input => &self.input,
      Action => &self.action,
      ActionButton => &self.button,
    };

    match color {
      Some((component, color)) => {
        match component {
          Component::Fg => style.fg(*color),
          Component::Bg => style.bg(*color),
        }
      },

      None => style,
    }
  }
}

fn custom_border(mut chars: &str) -> Option<border::Set<'_>> {
  let mut glyphs = [""; 6];
  for glyph in &mut glyphs {
    let ch = chars.chars().next()?;
    if ch.width() != Some(1) {
      return None;
    }
    (*glyph, chars) = chars.split_at(ch.len_utf8());
  }
  let [top_left, top_right, bottom_left, bottom_right, h, v] = glyphs;
  chars.is_empty().then_some(border::Set {
    top_left,
    top_right,
    bottom_left,
    bottom_right,
    horizontal_top: h,
    horizontal_bottom: h,
    vertical_left: v,
    vertical_right: v,
  })
}
