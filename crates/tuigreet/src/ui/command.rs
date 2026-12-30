use std::error::Error;

use tui::{
  layout::{Constraint, Direction, Layout, Rect},
  text::Span,
  widgets::{Clear, Paragraph},
};

use super::common::style::Themed;
use crate::{
  Greeter,
  ui::{
    Frame,
    prompt_value,
    util::{get_cursor_offset, get_input_width, get_rect_bounds, titleize},
  },
};

pub fn draw_with_area(
  greeter: &mut Greeter,
  f: &mut Frame,
  area: Rect,
) -> Result<(u16, u16), Box<dyn Error>> {
  let theme = &greeter.theme;

  let size = area;
  let (x, y, width, height) = get_rect_bounds(greeter, size, 0);

  let container_padding = greeter.container_padding();

  let container = Rect::new(x, y, width, height);
  let frame = Rect::new(
    x.saturating_add(container_padding),
    y.saturating_add(container_padding),
    width.saturating_sub(container_padding),
    height.saturating_sub(container_padding),
  );

  if greeter.animation.is_some() {
    f.render_widget(Clear, container);
  }

  let block = theme.panel().title(titleize(&fl!("title_command")));

  f.render_widget(block, container);

  let constraints = [
    Constraint::Length(1), // Username
  ];

  let chunks = Layout::default()
    .direction(Direction::Vertical)
    .constraints(constraints.as_ref())
    .split(frame);
  let cursor = chunks[0];

  let command_label_text = prompt_value(theme, Some(fl!("new_command")));
  let command_label =
    Paragraph::new(command_label_text).style(theme.of(&[Themed::Prompt]));
  let command_value_text = Span::from(&greeter.buffer);
  let command_value =
    Paragraph::new(command_value_text).style(theme.of(&[Themed::Input]));

  f.render_widget(command_label, chunks[0]);
  f.render_widget(
    command_value,
    Rect::new(
      1 + chunks[0].x + fl!("new_command").chars().count() as u16,
      chunks[0].y,
      get_input_width(greeter, width, &Some(fl!("new_command"))),
      1,
    ),
  );

  let new_command = greeter.buffer.clone();
  let offset = get_cursor_offset(greeter, new_command.chars().count());

  Ok((
    2 + cursor.x + fl!("new_command").chars().count() as u16 + offset as u16,
    cursor.y + 1,
  ))
}
