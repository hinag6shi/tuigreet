//! UI rendering and component modules

pub mod background;
pub mod bg_animation;
mod command;
pub mod common;
mod i18n;
pub mod power;
mod processing;
mod prompt;
pub mod sessions;
#[cfg(test)] mod tests;
pub mod users;
mod util;

use std::{
  borrow::Cow,
  error::Error,
  io::{self, Write},
  sync::Arc,
};

use chrono::prelude::*;
use crossterm::event::{KeyCode, MouseButton, MouseEvent, MouseEventKind};
use sessions::SessionSource;
use tokio::sync::RwLock;
use tui::{
  Frame as CrosstermFrame,
  Terminal,
  layout::{Constraint, Direction, Layout, Rect},
  style::Modifier,
  text::{Line, Span},
  widgets::Paragraph,
};
use tuigreet_config::{BatteryPosition, MouseCursor, WidgetPosition};
use tuigreet_types::Mode;
use util::buttonize;

use self::common::style::{Theme, Themed};
pub use self::i18n::MESSAGES;
use crate::{
  Greeter,
  info::{capslock_status, get_battery_info},
  ui::util::should_hide_cursor,
};

const INFOBAR_CONTENT_INDEX: usize = 1;
const STATUSBAR_LEFT_INDEX: usize = 1;
const STATUSBAR_RIGHT_INDEX: usize = 3;

pub type Frame<'a> = CrosstermFrame<'a>;

#[derive(Default)]
pub struct MouseTargets {
  pub console:    bool,
  bottom_padding: Rect,
  pub pointer:    Option<(u16, u16, std::time::Instant)>,
  mode:           Mode,
  buttons:        Vec<(Rect, KeyCode)>,
  rows:           Rect,
}

impl MouseTargets {
  pub fn preview(&self, g: &Greeter) -> bool {
    g.mock
      && matches!(g.loaded_config.as_ref().and_then(|cfg| cfg.terminal.mouse_cursor), Some(style) if style != MouseCursor::Off)
  }

  fn paint(&self, g: &Greeter, f: &mut Frame) {
    let Some((x, y, last)) = self.pointer else {
      return;
    };
    let config = g.loaded_config.as_ref().map(|cfg| &cfg.terminal);
    let timeout = config.and_then(|t| t.mouse_hide_ms).unwrap_or(2500);
    if timeout != 0 && last.elapsed().as_millis() >= u128::from(timeout) {
      return;
    }
    let style = config.and_then(|t| t.mouse_cursor).unwrap_or_default();
    let buf = f.buffer_mut();
    let symbol = match style {
      MouseCursor::Diamond | MouseCursor::Custom => {
        let custom = config.and_then(|t| t.mouse_art.as_deref());
        if style == MouseCursor::Custom
          && let Some(rows) = custom
        {
          Self::paint_art(buf, x, y, rows);
        } else {
          Self::paint_art(buf, x, y, &[r" /-\ ", "< * >", r" \-/ "]);
        }
        return;
      },
      MouseCursor::Off => return,
      MouseCursor::Invert => {
        if let Some(cell) = buf.cell_mut((x, y)) {
          cell.modifier.toggle(Modifier::REVERSED);
        }
        return;
      },
      MouseCursor::Circle => "○",
      MouseCursor::Square => "■",
      MouseCursor::Cross => "+",
      MouseCursor::Arrow => "↖",
    };
    if let Some(cell) = buf.cell_mut((x, y)) {
      Self::mark(cell, symbol, false);
    }
  }

  fn paint_art(
    buf: &mut tui::buffer::Buffer,
    x: u16,
    y: u16,
    rows: &[impl AsRef<str>],
  ) {
    for (j, row) in rows.iter().enumerate() {
      let row = row.as_ref();
      let dy = j as i32 - rows.len() as i32 / 2;
      let center = row.chars().count().saturating_sub(1) / 2;
      for (column, (i, c)) in row.char_indices().enumerate() {
        if c == ' ' {
          continue;
        }
        let dx = column as i32 - center as i32;
        if let (Ok(col), Ok(line)) = (
          u16::try_from(i32::from(x) + dx),
          u16::try_from(i32::from(y) + dy),
        ) && let Some(cell) = buf.cell_mut((col, line))
        {
          Self::mark(cell, &row[i..i + c.len_utf8()], dx == 0 && dy == 0);
        }
      }
    }
  }

  fn mark(cell: &mut tui::buffer::Cell, symbol: &str, center: bool) {
    use tui::style::Color;
    // Preserve the visible background, including reversed menu rows.
    let reversed = cell.modifier.contains(Modifier::REVERSED);
    let background = if reversed { cell.fg } else { cell.bg };
    let dark_pointer = matches!(
      background,
      Color::White
        | Color::Gray
        | Color::Cyan
        | Color::LightCyan
        | Color::Yellow
        | Color::LightYellow
    ) || (reversed && background == Color::Reset);
    let color = if dark_pointer {
      Color::Black
    } else if center {
      Color::LightYellow
    } else {
      Color::LightCyan
    };
    cell.modifier = if reversed {
      Modifier::REVERSED
    } else {
      Modifier::empty()
    };
    cell.set_symbol(symbol);
    if reversed {
      cell.set_bg(color);
    } else {
      cell.set_fg(color);
    }
  }
}

pub fn mouse_key(g: &mut Greeter, mut event: MouseEvent) -> Option<KeyCode> {
  // Snap only empty padding below a button. Painting, gaze and clicks
  // must all use the same coordinates.
  if g.mouse.console
    && g
      .mouse
      .bottom_padding
      .contains((event.column, event.row).into())
    && let Some((button, _)) = g.mouse.buttons.iter().find(|(rect, _)| {
      !rect.is_empty()
        && rect.bottom() == g.mouse.bottom_padding.y
        && (rect.left()..rect.right()).contains(&event.column)
    })
  {
    event.row = button.y;
  }
  if g.mouse.console || g.mouse.preview(g) {
    g.mouse.pointer =
      Some((event.column, event.row, std::time::Instant::now()));
  }
  let pos = (event.column, event.row).into();
  if let Some(anim) = g.animation.as_mut().filter(|a| a.wants_mouse()) {
    anim.mouse_move(event.column, event.row);
  }
  if g.working || g.mode != g.mouse.mode {
    return None;
  }
  let menu = matches!(
    g.mode,
    Mode::Sessions | Mode::Users | Mode::Power | Mode::Background
  );
  match event.kind {
    MouseEventKind::Down(MouseButton::Right)
      if menu || g.mode == Mode::Command =>
    {
      Some(KeyCode::Esc)
    },
    MouseEventKind::ScrollUp if menu => Some(KeyCode::Up),
    MouseEventKind::ScrollDown if menu => Some(KeyCode::Down),
    MouseEventKind::Down(MouseButton::Left) => {
      if g.mouse.rows.contains(pos) {
        let index = usize::from(event.row - g.mouse.rows.y);
        match g.mode {
          Mode::Sessions if index < g.sessions.options.len() => {
            g.sessions.selected = index
          },
          Mode::Users if index < g.users.options.len() => {
            g.users.selected = index
          },
          Mode::Background if index < g.backgrounds.options.len() => {
            g.backgrounds.selected = index
          },
          Mode::Power if index < g.powers.options.len() => {
            g.powers.selected = index;
            // Keep power actions keyboard-confirmed.
            return Some(KeyCode::Null);
          },
          Mode::Username if g.user_menu && g.username.value.is_empty() => {},
          _ => return None,
        }
        return Some(KeyCode::Enter);
      }
      let key = g
        .mouse
        .buttons
        .iter()
        .find(|(rect, _)| rect.contains(pos))
        .map(|(_, key)| *key);
      if key.is_none()
        && let Some(animation) = g.animation.as_mut()
      {
        animation.mouse_click(event.column, event.row);
      }
      key
    },
    _ => None,
  }
}

enum Button {
  Command,
  Session,
  Power,
  Background,
  Other,
}

/// Get widget position from config
fn get_widget_position(greeter: &Greeter, widget_name: &str) -> WidgetPosition {
  if let Some(ref config) = greeter.loaded_config {
    match widget_name {
      "time" => config.layout.widgets.time_position.clone(),
      "status" => config.layout.widgets.status_position.clone(),
      _ => WidgetPosition::Default,
    }
  } else {
    WidgetPosition::Default
  }
}

pub async fn draw<B>(
  greeter: Arc<RwLock<Greeter>>,
  terminal: &mut Terminal<B>,
  advance_animation: bool,
) -> Result<(), Box<dyn Error>>
where
  B: tui::backend::Backend,
  B::Error: 'static,
{
  let mut greeter = greeter.write().await;
  let hide_cursor = should_hide_cursor(&greeter);

  terminal.draw(|f| {
    greeter.mouse.mode = greeter.mode;
    let mut buttons = std::mem::take(&mut greeter.mouse.buttons);
    buttons.clear();
    greeter.mouse.rows = Rect::default();
    let area = f.area();
    let size = area;
    let time_position = get_widget_position(&greeter, "time");
    let status_position = get_widget_position(&greeter, "status");

    let time_at_top = greeter.time
      && !matches!(
        time_position,
        WidgetPosition::Hidden | WidgetPosition::Bottom
      );
    let time_at_bottom =
      greeter.time && matches!(time_position, WidgetPosition::Bottom);

    // Dynamic layout
    let mut constraints = vec![];
    let mut info_top_slot = None;
    let mut time_bottom_slot = None;
    let mut status_slot = None;

    // Top padding
    constraints.push(Constraint::Length(greeter.window_padding()));

    // Top info row: time centered, battery overlaid on left or right.
    if greeter.battery || time_at_top {
      info_top_slot = Some(constraints.len());
      constraints.push(Constraint::Length(1));
    }

    // Status at top (if configured)
    if matches!(status_position, WidgetPosition::Top) {
      status_slot = Some(constraints.len());
      constraints.push(Constraint::Length(1));
    }

    // Main content area
    let main_slot = constraints.len();
    constraints.push(Constraint::Min(1));

    // Status at bottom (default behavior)
    if matches!(
      status_position,
      WidgetPosition::Default | WidgetPosition::Bottom
    ) {
      status_slot = Some(constraints.len());
      constraints.push(Constraint::Length(1));
    }

    // Time at bottom (if configured)
    if time_at_bottom {
      time_bottom_slot = Some(constraints.len());
      constraints.push(Constraint::Length(1));
    }

    // Bottom padding
    constraints.push(Constraint::Length(greeter.window_padding()));

    let chunks = Layout::default().constraints(constraints).split(size);
    let main_area = chunks[main_slot];
    greeter.mouse.bottom_padding = chunks[chunks.len() - 1];

    if greeter.animation.is_some() {
      let items = match greeter.mode {
        Mode::Sessions => greeter.sessions.options.len(),
        Mode::Users => greeter.users.options.len(),
        Mode::Power => greeter.powers.options.len(),
        Mode::Background => greeter.backgrounds.options.len(),
        Mode::Processing => 1,
        _ => 0,
      };
      let (x, y, width, height) =
        util::get_rect_bounds(&greeter, main_area, items);
      let (_, message_height) =
        util::get_message_height(&greeter, greeter.container_padding(), 1);
      // Match the exact region cleared by the login/menu widgets, including
      // the message beneath the form. Keep top/bottom widget rows free too.
      let protected =
        Rect::new(x, y, width, height.saturating_add(message_height));
      let aspect = greeter
        .loaded_config
        .as_ref()
        .map_or(2.0, |cfg| cfg.terminal.cell_aspect());
      if let Some(anim) = greeter.animation.as_mut() {
        anim.set_cell_aspect(aspect);
        anim.resize(area);
        anim.set_layout(main_area, protected);
        if advance_animation {
          anim.step();
        }
        anim.render(area, f.buffer_mut());
      }
    }
    let theme = &greeter.theme;

    // Render top info row: time centered, battery overlaid
    if let Some(slot) = info_top_slot {
      let top_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(
          [
            Constraint::Length(greeter.window_padding()),
            Constraint::Fill(1),
            Constraint::Length(greeter.window_padding()),
          ]
          .as_ref(),
        )
        .split(chunks[slot]);

      if time_at_top {
        let time_text = get_time(&greeter);

        let center_chunks = Layout::default()
          .direction(Direction::Horizontal)
          .constraints(
            [
              Constraint::Fill(1),
              Constraint::Length(time_text.chars().count() as u16),
              Constraint::Fill(1),
            ]
            .as_ref(),
          )
          .split(top_chunks[INFOBAR_CONTENT_INDEX]);

        f.render_widget(
          Paragraph::new(Span::from(time_text))
            .style(theme.of(&[Themed::Time])),
          center_chunks[1],
        );
      }

      if greeter.battery
        && let Some(info) = get_battery_info()
      {
        let battery_text = if info.charging {
          format!("{}%+", info.percentage)
        } else {
          format!("{}%", info.percentage)
        };

        let battery_pos = greeter
          .loaded_config
          .as_ref()
          .map(|c| c.layout.widgets.battery_position.clone())
          .unwrap_or_default();

        let (bat_slot, cons) = match battery_pos {
          BatteryPosition::Left => {
            (0, vec![
              Constraint::Length(battery_text.chars().count() as u16),
              Constraint::Fill(1),
            ])
          },
          BatteryPosition::Right => {
            (1, vec![
              Constraint::Fill(1),
              Constraint::Length(battery_text.chars().count() as u16),
            ])
          },
        };

        let center_chunks = Layout::default()
          .direction(Direction::Horizontal)
          .constraints(cons)
          .split(top_chunks[INFOBAR_CONTENT_INDEX]);

        f.render_widget(
          Paragraph::new(Span::from(battery_text))
            .style(theme.of(&[Themed::Time])),
          center_chunks[bat_slot],
        );
      }
    }

    // Render time at bottom
    if let Some(slot) = time_bottom_slot {
      let time_text = get_time(&greeter);

      let time_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(
          [
            Constraint::Length(greeter.window_padding()),
            Constraint::Fill(1),
            Constraint::Length(time_text.chars().count() as u16),
            Constraint::Fill(1),
            Constraint::Length(greeter.window_padding()),
          ]
          .as_ref(),
        )
        .split(chunks[slot]);

      f.render_widget(
        Paragraph::new(Span::from(time_text)).style(theme.of(&[Themed::Time])),
        time_chunks[2],
      );
    }

    // Render status bar if not hidden
    if let Some(slot) = status_slot {
      let status_block_size_right = fl!("status_caps").chars().count() as u16;

      let status_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(
          [
            Constraint::Length(greeter.window_padding()),
            Constraint::Min(1),
            Constraint::Length(1),
            Constraint::Length(status_block_size_right),
            Constraint::Length(greeter.window_padding()),
          ]
          .as_ref(),
        )
        .split(chunks[slot]);

      let session_source_label = match greeter.session_source {
        SessionSource::Session(_) => fl!("status_session"),
        _ => fl!("status_command"),
      };

      let session_source =
        greeter.session_source.label(&greeter).unwrap_or("-");

      let mut status_spans: Vec<Span> = vec![];

      let bar = status_chunks[STATUSBAR_LEFT_INDEX];
      let mut x = bar.x;
      let mut add_button = |key: KeyCode, button, text: String| {
        let label = status_label(theme, match key {
          KeyCode::F(n) => format!("F{n}"),
          _ => "ESC".to_owned(),
        });
        let value = status_value(&greeter, theme, button, text);
        let width = (label.width() + value.width()) as u16;
        buttons.push((Rect::new(x, bar.y, width, 1).intersection(bar), key));
        x = x.saturating_add(width).saturating_add(1);
        status_spans.extend([label, value, Span::from(" ")]);
      };
      if greeter.status_show_reset {
        add_button(KeyCode::Esc, Button::Other, fl!("action_reset"));
      }
      if greeter.status_show_command {
        add_button(
          KeyCode::F(greeter.kb_command),
          Button::Command,
          fl!("action_command"),
        );
      }
      if greeter.status_show_session {
        add_button(
          KeyCode::F(greeter.kb_sessions),
          Button::Session,
          fl!("action_session"),
        );
      }
      if greeter.status_show_power {
        add_button(
          KeyCode::F(greeter.kb_power),
          Button::Power,
          fl!("action_power"),
        );
      }
      if greeter.status_show_background {
        add_button(
          KeyCode::F(greeter.kb_background),
          Button::Background,
          fl!("action_background"),
        );
      }
      if greeter.status_show_session_status {
        status_spans.push(status_label(theme, session_source_label));
        status_spans.push(status_value(
          &greeter,
          theme,
          Button::Other,
          session_source,
        ));
      }

      let status_left_text = Line::from(status_spans);
      let status_left = Paragraph::new(status_left_text);

      f.render_widget(status_left, status_chunks[STATUSBAR_LEFT_INDEX]);

      if greeter.status_show_caps_lock && capslock_status() {
        let status_right_text = status_label(theme, fl!("status_caps"));
        let status_right = Paragraph::new(status_right_text);

        f.render_widget(status_right, status_chunks[STATUSBAR_RIGHT_INDEX]);
      }
    }
    greeter.mouse.buttons = buttons;

    // Get the main content area and create a sub-frame for content drawing
    let mut rows = Rect::default();
    let cursor = match greeter.mode {
      Mode::Command => {
        self::command::draw_with_area(&mut greeter, f, main_area).ok()
      },
      Mode::Sessions => {
        greeter
          .sessions
          .draw_with_area(&greeter, f, main_area, &mut rows)
          .ok()
      },
      Mode::Power => {
        greeter
          .powers
          .draw_with_area(&greeter, f, main_area, &mut rows)
          .ok()
      },
      Mode::Background => {
        greeter
          .backgrounds
          .draw_with_area(&greeter, f, main_area, &mut rows)
          .ok()
      },
      Mode::Users => {
        greeter
          .users
          .draw_with_area(&greeter, f, main_area, &mut rows)
          .ok()
      },
      Mode::Processing => {
        self::processing::draw_with_area(&mut greeter, f, main_area).ok()
      },
      _ => {
        self::prompt::draw_with_area(&mut greeter, f, main_area, &mut rows).ok()
      },
    };

    if !rows.is_empty() {
      greeter.mouse.rows = rows;
    }
    greeter.mouse.paint(&greeter, f);
    if !hide_cursor && let Some(cursor) = cursor {
      f.set_cursor_position((cursor.0 - 1, cursor.1 - 1));
    }
  })?;

  io::stdout().flush()?;

  Ok(())
}

fn get_time(greeter: &Greeter) -> String {
  let format = match &greeter.time_format {
    Some(format) => Cow::Borrowed(format),
    None => Cow::Owned(fl!("date")),
  };

  Local::now()
    .format_localized(&format, greeter.locale)
    .to_string()
}

fn status_label<'s, S>(theme: &Theme, text: S) -> Span<'s>
where
  S: Into<String>,
{
  Span::styled(
    text.into(),
    theme
      .of(&[Themed::ActionButton])
      .add_modifier(Modifier::REVERSED),
  )
}

fn status_value<'s, S>(
  greeter: &Greeter,
  theme: &Theme,
  button: Button,
  text: S,
) -> Span<'s>
where
  S: Into<String>,
{
  let relevant_mode = match button {
    Button::Command => Mode::Command,
    Button::Session => Mode::Sessions,
    Button::Power => Mode::Power,
    Button::Background => Mode::Background,

    _ => {
      return Span::from(buttonize(&text.into()))
        .style(theme.of(&[Themed::Action]));
    },
  };

  let style = if greeter.mode == relevant_mode {
    theme
      .of(&[Themed::ActionButton])
      .add_modifier(Modifier::REVERSED)
  } else {
    theme.of(&[Themed::Action])
  };

  Span::from(buttonize(&text.into())).style(style)
}

fn prompt_value<'s, S>(theme: &Theme, text: Option<S>) -> Span<'s>
where
  S: Into<String>,
{
  match text {
    Some(text) => {
      Span::styled(
        text.into(),
        theme.of(&[Themed::Prompt]).add_modifier(Modifier::BOLD),
      )
    },
    None => Span::from(""),
  }
}
