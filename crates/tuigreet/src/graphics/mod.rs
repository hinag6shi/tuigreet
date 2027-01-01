//! Native Wayland window. Cage owns the seat and draws the system pointer.
mod glow;
mod raster;
mod shape;
pub(crate) mod video;
use std::{
  error::Error,
  sync::Arc,
  time::{Duration, Instant},
};

use crossterm::event::{
  KeyCode,
  KeyEvent,
  KeyModifiers,
  MouseButton,
  MouseEvent,
  MouseEventKind,
};
use raster::Raster;
use softbuffer::{Context, Surface};
use tokio::{runtime::Handle, sync::RwLock};
use tui::Terminal;
use winit::{
  application::ApplicationHandler,
  event::{ElementState, MouseButton as Button, MouseScrollDelta, WindowEvent},
  event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
  keyboard::{Key, ModifiersState, NamedKey},
  platform::wayland::EventLoopBuilderExtWayland,
  window::{Window, WindowId},
};

use crate::{Events, Greeter, Ipc, event::Event, keyboard, ui};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn check_size(w: u32, h: u32) -> Result<()> {
  if w > 32768 || h > 32768 || u64::from(w) * u64::from(h) > 16_777_216 {
    return Err("Wayland surface exceeds the 16 megapixel limit".into());
  }
  Ok(())
}

struct View {
  window:   Arc<Window>,
  surface:  Surface<Arc<Window>, Arc<Window>>,
  terminal: Terminal<Raster>,
  video:    video::Player,
  outline:  shape::Outline,
}

impl View {
  fn open(el: &ActiveEventLoop) -> Result<Self> {
    let window = Arc::new(
      el.create_window(
        Window::default_attributes()
          .with_title("tuigreet")
          .with_decorations(false)
          .with_inner_size(winit::dpi::LogicalSize::new(1100, 720)),
      )?,
    );
    let context = Context::new(window.clone())?;
    let surface = Surface::new(&context, window.clone())?;
    let mut raster = Raster::new()?;
    let s = window.inner_size();
    check_size(s.width, s.height)?;
    raster.resize(s.width as usize, s.height as usize, window.scale_factor());
    Ok(Self {
      window,
      surface,
      terminal: Terminal::new(raster)?,
      video: video::Player::default(),
      outline: shape::Outline::default(),
    })
  }

  fn draw(
    &mut self,
    greeter: Arc<RwLock<Greeter>>,
    advance: bool,
  ) -> Result<()> {
    let s = self.window.inner_size();
    let (Ok(w), Ok(h)) = (s.width.try_into(), s.height.try_into()) else {
      return Ok(());
    };
    check_size(s.width, s.height)?;
    self.surface.resize(w, h)?;
    let scale = self.window.scale_factor();
    if self.terminal.backend_mut().resize(
      s.width as usize,
      s.height as usize,
      scale,
    ) {
      self.terminal.clear()?;
    }
    let mut frame = self.surface.buffer_mut()?;
    if s.width as f64 / scale < 400. || s.height as f64 / scale < 240. {
      frame.fill(0x0B0D12);
    } else {
      Handle::current().block_on(ui::draw(
        greeter.clone(),
        &mut self.terminal,
        advance,
      ))?;
      let state = Handle::current().block_on(greeter.read());
      let layer = if let Some(video) =
        state.animation.as_ref().and_then(|a| a.native())
      {
        self
          .video
          .update(
            &video.config,
            s.width,
            s.height,
            state.frame_rate().clamp(1., 120.) as u32,
            advance,
          )
          .map(|pixels| (pixels, video.main, video.panel))
      } else {
        self.video = video::Player::default();
        None
      };
      let raster = self.terminal.backend();
      raster.copy_to(&mut frame, layer);
      raster.glow.render(&mut frame, state.glow_regions);
      if let Some(shape) = &state.shape {
        self.outline.draw(
          &mut frame,
          raster,
          shape,
          state.panel_bounds,
          &state.theme,
        );
      }
    }
    frame.present()?;
    Ok(())
  }
}

struct App {
  mock:      bool,
  completed: bool,
  view:      Option<View>,
  greeter:   Arc<RwLock<Greeter>>,
  ipc:       Ipc,
  pointer:   Option<(u16, u16)>,
  modifiers: ModifiersState,
  wheel:     f64,
  next:      Instant,
  advance:   bool,
  error:     Option<Box<dyn Error>>,
}

fn key_code(key: &Key) -> Option<KeyCode> {
  use NamedKey::*;
  Some(match key {
    Key::Character(s) => KeyCode::Char(s.chars().next()?),
    Key::Named(named) => {
      match named {
        Escape => KeyCode::Esc,
        Enter => KeyCode::Enter,
        Tab => KeyCode::Tab,
        Space => KeyCode::Char(' '),
        Backspace => KeyCode::Backspace,
        Delete => KeyCode::Delete,
        Home => KeyCode::Home,
        End => KeyCode::End,
        ArrowLeft => KeyCode::Left,
        ArrowRight => KeyCode::Right,
        ArrowUp => KeyCode::Up,
        ArrowDown => KeyCode::Down,
        F1 => KeyCode::F(1),
        F2 => KeyCode::F(2),
        F3 => KeyCode::F(3),
        F4 => KeyCode::F(4),
        F5 => KeyCode::F(5),
        F6 => KeyCode::F(6),
        F7 => KeyCode::F(7),
        F8 => KeyCode::F(8),
        F9 => KeyCode::F(9),
        F10 => KeyCode::F(10),
        F11 => KeyCode::F(11),
        F12 => KeyCode::F(12),
        _ => return None,
      }
    },
    _ => return None,
  })
}

impl App {
  fn mouse(&self, kind: MouseEventKind) -> Result<()> {
    if let Some((column, row)) = self.pointer {
      let event = MouseEvent {
        column,
        row,
        kind,
        modifiers: KeyModifiers::empty(),
      };
      if Handle::current().block_on(keyboard::handle_mouse(
        self.greeter.clone(),
        event,
        self.ipc.clone(),
      ))? {
        self.redraw();
      }
    }
    Ok(())
  }
  fn redraw(&self) {
    if let Some(view) = &self.view {
      view.window.request_redraw();
    }
  }
  fn input(&mut self, el: &ActiveEventLoop, event: WindowEvent) -> Result<()> {
    match event {
      WindowEvent::CloseRequested => el.exit(),
      WindowEvent::ModifiersChanged(m) => self.modifiers = m.state(),
      WindowEvent::Focused(false) => {
        self.modifiers = ModifiersState::empty();
        self.pointer = None;
      },
      WindowEvent::KeyboardInput {
        event,
        is_synthetic: false,
        ..
      } if event.state.is_pressed() => {
        if self.mock
          && self.modifiers.control_key()
          && matches!(&event.logical_key, Key::Character(c) if c.eq_ignore_ascii_case("q"))
        {
          el.exit();
          return Ok(());
        }
        if let Some(code) = key_code(&event.logical_key) {
          let mut modifiers = KeyModifiers::empty();
          modifiers.set(KeyModifiers::CONTROL, self.modifiers.control_key());
          modifiers.set(KeyModifiers::ALT, self.modifiers.alt_key());
          modifiers.set(KeyModifiers::SHIFT, self.modifiers.shift_key());
          Handle::current().block_on(keyboard::handle(
            self.greeter.clone(),
            KeyEvent::new(code, modifiers),
            self.ipc.clone(),
          ))?;
          self.redraw();
        }
      },
      WindowEvent::CursorMoved { position, .. } => {
        if let Some(view) = &self.view {
          let cell = view.terminal.backend().position(position.x, position.y);
          if self.pointer != Some(cell) {
            self.pointer = Some(cell);
            self.mouse(MouseEventKind::Moved)?;
          }
        }
      },
      WindowEvent::CursorLeft { .. } => self.pointer = None,
      WindowEvent::MouseInput {
        button,
        state: ElementState::Pressed,
        ..
      } => {
        let button = match button {
          Button::Left => MouseButton::Left,
          Button::Right => MouseButton::Right,
          _ => return Ok(()),
        };
        self.mouse(MouseEventKind::Down(button))?;
      },
      WindowEvent::MouseWheel { delta, .. } => {
        self.wheel += match delta {
          MouseScrollDelta::LineDelta(_, y) => f64::from(y),
          MouseScrollDelta::PixelDelta(p) => p.y / 40.,
        };
        let steps = self.wheel.trunc().clamp(-8., 8.) as i32;
        self.wheel = self.wheel.fract();
        for _ in 0..steps.unsigned_abs() {
          self.mouse(if steps > 0 {
            MouseEventKind::ScrollUp
          } else {
            MouseEventKind::ScrollDown
          })?;
        }
      },
      WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
        self.redraw()
      },
      WindowEvent::RedrawRequested => {
        if let Some(view) = self.view.as_mut() {
          view.draw(self.greeter.clone(), std::mem::take(&mut self.advance))?;
        }
      },
      _ => {},
    }
    Ok(())
  }
}

impl ApplicationHandler<Event> for App {
  fn resumed(&mut self, el: &ActiveEventLoop) {
    if self.view.is_none() {
      match View::open(el) {
        Ok(mut view) => {
          if let Some(config) = &Handle::current()
            .block_on(self.greeter.read())
            .loaded_config
          {
            let raster = view.terminal.backend_mut();
            raster.glow.configure(config.theme.glow, raster.geometry());
          }
          self.view = Some(view);
        },
        Err(e) => {
          self.error = Some(e);
          el.exit();
        },
      }
    }
  }
  fn window_event(
    &mut self,
    el: &ActiveEventLoop,
    _: WindowId,
    event: WindowEvent,
  ) {
    if let Err(e) = self.input(el, event) {
      self.error = Some(e);
      el.exit();
    }
  }
  fn user_event(&mut self, el: &ActiveEventLoop, event: Event) {
    match event {
      Event::Exit(status) => {
        self.completed = matches!(status, crate::AuthStatus::Success);
        el.exit();
      },
      Event::PowerCommand(command) if !self.mock => {
        let greeter = self.greeter.clone();
        tokio::spawn(async move {
          if matches!(
            crate::power::run(&greeter, command).await,
            crate::power::PowerPostAction::ClearScreen
          ) && let Some(tx) = greeter.read().await.events.clone()
          {
            let _ = tx.send(Event::Exit(crate::AuthStatus::Cancel)).await;
          }
        });
      },
      Event::SetFrameRate(_) => self.next = Instant::now(),
      _ => self.redraw(),
    }
  }
  fn about_to_wait(&mut self, el: &ActiveEventLoop) {
    let now = Instant::now();
    if now >= self.next {
      let fps = Handle::current()
        .block_on(self.greeter.read())
        .frame_rate()
        .clamp(1., 120.);
      self.next = now + Duration::from_secs_f64(1. / fps);
      self.advance = true;
      self.redraw();
    }
    el.set_control_flow(ControlFlow::WaitUntil(self.next));
  }
}

pub async fn run(greeter: Greeter, mut events: Events) -> Result<()> {
  let mock = greeter.mock;
  if !mock && greeter.stream.is_none() {
    return Err("Wayland login requires greetd".into());
  }
  let mut builder = EventLoop::<Event>::with_user_event();
  builder.with_wayland();
  let el = builder.build()?;
  let proxy = el.create_proxy();
  let (greeter, ipc) = crate::start_session(greeter).await;
  let pump = tokio::spawn(async move {
    while let Some(event) = events.next().await {
      if proxy.send_event(event).is_err() {
        break;
      }
    }
  });
  let mut app = App {
    mock,
    completed: false,
    view: None,
    greeter,
    ipc,
    pointer: None,
    modifiers: ModifiersState::empty(),
    wheel: 0.,
    next: Instant::now(),
    advance: true,
    error: None,
  };
  tokio::task::block_in_place(|| el.run_app(&mut app))?;
  pump.abort();
  if !mock && !app.completed {
    let _ = tokio::time::timeout(Duration::from_secs(1), async {
      Ipc::cancel(&mut *app.greeter.write().await).await;
    })
    .await;
    if app.error.is_none() {
      return Err("Wayland login ended before session start".into());
    }
  }
  if let Some(error) = app.error {
    return Err(error);
  }
  Ok(())
}
