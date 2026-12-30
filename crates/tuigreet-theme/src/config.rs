use tuigreet_config::ThemeConfig;

use crate::Theme;

/// Parse theme from TOML configuration.
///
/// # Arguments
///
/// * `theme_config` - Theme configuration from TOML file
///
/// # Returns
///
/// Theme with colors specified in config, defaulting unspecified elements
#[must_use]
pub fn theme_from_config(theme_config: &ThemeConfig) -> Theme {
  let palette = match theme_config.preset.as_deref() {
    Some("sakura") => {
      Some(["#201923", "#ff9fc2", "#fff0f6", "#e5b7f4", "#45283f"])
    },
    Some("lagoon") => {
      Some(["#0b222b", "#50e4cc", "#e2ffff", "#8acaff", "#173947"])
    },
    Some("ember") => {
      Some(["#261819", "#ff8059", "#ffeed5", "#ffd080", "#492721"])
    },
    Some("iris") => {
      Some(["#19182c", "#b7a3ff", "#f4efff", "#82dfff", "#352c54"])
    },
    Some("paper") => {
      Some(["#f3eee1", "#813c27", "#241e1b", "#265d62", "#e1d7c6"])
    },
    _ => None,
  };

  // Build theme spec string from config
  let mut spec_parts = Vec::new();
  if let Some([panel, accent, text, secondary, bar]) = palette {
    spec_parts.push(format!(
      "container={panel};border={accent};text={text};prompt={secondary};\
       input={text};action={text};action_bg={bar};button={accent};\
       button_text={panel};active={panel};active_bg={secondary};\
       selection={panel};selection_bg={secondary}"
    ));
  }
  for (name, value) in [
    ("button_text", &theme_config.button_text),
    ("action_bg", &theme_config.action_bg),
    ("active", &theme_config.active),
    ("active_bg", &theme_config.active_bg),
    ("selection", &theme_config.selection),
    ("selection_bg", &theme_config.selection_bg),
    ("border", &theme_config.border),
    ("text", &theme_config.text),
    ("time", &theme_config.time),
    ("container", &theme_config.container),
    ("title", &theme_config.title),
    ("greet", &theme_config.greet),
    ("prompt", &theme_config.prompt),
    ("input", &theme_config.input),
    ("action", &theme_config.action),
    ("button", &theme_config.button),
  ] {
    if let Some(color) = value {
      spec_parts.push(format!("{name}={color}"));
    }
  }
  let mut theme = Theme::parse(&spec_parts.join(";"));
  theme.keys = theme_config
    .keys
    .iter()
    .filter_map(|(name, color)| Some((name.clone(), color.parse().ok()?)))
    .collect();
  theme.frame.clone_from(&theme_config.frame);
  theme.frame_chars.clone_from(&theme_config.frame_chars);

  theme
}

/// Apply CLI theme string over config theme.
///
/// CLI theme completely overrides config theme if present.
///
/// # Arguments
///
/// * `base_theme` - Theme from config file
/// * `cli_theme_spec` - Optional theme string from CLI (e.g., "--theme
///   border=blue;text=white")
///
/// # Returns
///
/// CLI theme if specified, otherwise base theme
#[must_use]
pub fn apply_cli_theme(
  mut base_theme: Theme,
  cli_theme_spec: Option<&str>,
) -> Theme {
  if let Some(spec) = cli_theme_spec {
    // CLI theme completely overrides config theme
    base_theme = Theme::parse(spec);
  }
  base_theme
}

#[cfg(test)]
mod tests {
  use tui::{buffer::Buffer, layout::Rect, style::Color, widgets::Widget};

  use super::*;

  #[test]
  fn frames_and_palette_overrides() {
    for (frame, corner, side, top) in [
      ("plain", "┌", "│", "─"),
      ("rounded", "╭", "│", "─"),
      ("double", "╔", "║", "═"),
      ("thick", "┏", "┃", "━"),
      ("corners", "┏", " ", " "),
      ("dashed", "╭", "┆", "┄"),
      ("ascii", "+", "|", "-"),
      ("horizontal", "─", " ", "─"),
      ("vertical", "│", "│", " "),
      ("none", " ", " ", " "),
      ("custom", "◆", "!", "~"),
    ] {
      let cfg = ThemeConfig {
        preset: Some("iris".into()),
        frame: Some(frame.into()),
        frame_chars: Some("◆◆◆◆~!".into()),
        border: Some("#012345".into()),
        ..Default::default()
      };
      let theme = theme_from_config(&cfg);
      let area = Rect::new(1, 1, 6, 4);
      let mut buf = Buffer::empty(Rect::new(0, 0, 8, 6));
      theme.panel().render(area, &mut buf);
      assert_eq!(buf[(1, 1)].symbol(), corner, "{frame}");
      assert_eq!(buf[(1, 2)].symbol(), side);
      assert_eq!(buf[(2, 1)].symbol(), top);
      if frame != "none" {
        assert_eq!(buf[(1, 1)].fg, Color::Rgb(1, 35, 69));
      }
      assert_eq!(buf[(2, 2)].bg, Color::Rgb(25, 24, 44));
      assert_eq!(buf[(0, 0)].bg, Color::Reset);
    }
  }

  #[test]
  fn custom_buttons_and_menu() {
    let cfg = ThemeConfig {
      preset: Some("sakura".into()),
      keys: [("power".into(), "red".into())].into(),
      selection_bg: Some("blue".into()),
      ..Default::default()
    };
    let theme = theme_from_config(&cfg);
    assert_eq!(theme.key_color("power").bg, Some(Color::Red));
    assert_ne!(theme.key_color("reset").bg, Some(Color::Red));
    assert_ne!(theme.action(false), theme.action(true));
    assert_eq!(theme.selected().bg, Some(Color::Blue));
  }
}
