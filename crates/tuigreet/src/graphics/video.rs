//! Silent local video. FFmpeg feeds two reusable buffers off the drawing
//! thread.
use std::{
  fs::OpenOptions,
  io::{self, Read},
  os::unix::fs::OpenOptionsExt,
  process::{Child, Command, Stdio},
  sync::mpsc::{Receiver, SyncSender, TryRecvError, sync_channel},
};

use tui::{buffer::Buffer, layout::Rect};
use tuigreet_config::VideoConfig;

use crate::ui::bg_animation::Animation;

#[derive(Default)]
pub struct Native {
  pub config: VideoConfig,
  pub main:   Rect,
  pub panel:  Rect,
}

impl Animation for Native {
  fn resize(&mut self, _: Rect) {}
  fn set_layout(&mut self, main: Rect, panel: Rect) {
    self.main = main;
    self.panel = panel;
  }
  fn step(&mut self) {}
  fn render(&self, _: Rect, _: &mut Buffer) {}
  fn native(&self) -> Option<&Native> {
    Some(self)
  }
}

fn filters(config: &VideoConfig, width: u32, height: u32, fps: u32) -> String {
  let size = format!("{width}:{height}");
  let scale = match config.scale_mode.as_deref() {
    Some("stretch") => format!("scale={size}"),
    Some("fill") => {
      format!("scale={size}:force_original_aspect_ratio=increase,crop={size}")
    },
    _ => {
      format!(
        "scale={size}:force_original_aspect_ratio=decrease,pad={size}:(ow-iw)/\
         2:(oh-ih)/2"
      )
    },
  };
  let speed = config.speed.unwrap_or(100).clamp(10, 400);
  format!(
    "setpts=(PTS-STARTPTS)*100/{speed},fps={fps},format=rgb24,{scale},setsar=1"
  )
}

struct Decoder {
  child:   Child,
  ready:   Receiver<Vec<u32>>,
  recycle: SyncSender<Vec<u32>>,
  current: Vec<u32>,
}

impl Drop for Decoder {
  fn drop(&mut self) {
    let _ = self.child.kill();
    let _ = self.child.wait();
  }
}

impl Decoder {
  fn open(config: &VideoConfig, w: u32, h: u32, fps: u32) -> io::Result<Self> {
    // Check the opened file and pass this very descriptor to FFmpeg.
    let input = OpenOptions::new()
      .read(true)
      .custom_flags(nix::libc::O_NONBLOCK | nix::libc::O_NOCTTY)
      .open(config.path.as_deref().unwrap_or_default())?;
    if !input.metadata()?.is_file() || u64::from(w) * u64::from(h) > 16_777_216
    {
      return Err(io::Error::other(
        "Expected a local video and a display up to 16 megapixels",
      ));
    }
    let mut child = Command::new("/usr/bin/ffmpeg")
      .env_clear()
      .args([
        "-nostdin",
        "-loglevel",
        "error",
        "-protocol_whitelist",
        "fd",
        "-max_pixels",
        "16777216",
        "-format_whitelist",
        "matroska,webm,gif,avi,mov,mp4,m4a,3gp,3g2,mj2",
        "-stream_loop",
        "-1",
        "-threads",
        "2",
        "-i",
      ])
      .arg("fd:")
      .args([
        "-map",
        "0:v:0",
        "-an",
        "-sn",
        "-dn",
        "-filter_threads",
        "2",
        "-vf",
        &filters(config, w, h, fps),
        "-pix_fmt",
        if cfg!(target_endian = "little") {
          "bgr0"
        } else {
          "0rgb"
        },
        "-f",
        "rawvideo",
        "pipe:1",
      ])
      .stdin(Stdio::from(input))
      .stdout(Stdio::piped())
      .spawn()?;
    let mut pipe = child.stdout.take().unwrap();
    let (send, ready) = sync_channel(1);
    let (recycle, free) = sync_channel::<Vec<u32>>(1);
    let mut frame = vec![0; w as usize * h as usize];
    let decoder = Self {
      child,
      ready,
      recycle,
      current: vec![],
    };
    std::thread::Builder::new()
      .name("video".into())
      .spawn(move || {
        while pipe
          .read_exact(bytemuck::cast_slice_mut(&mut frame))
          .is_ok()
        {
          let n = frame.len();
          if send.send(frame).is_err() {
            break;
          }
          let Ok(next) = free.recv() else { break };
          frame = next;
          frame.resize(n, 0);
        }
      })?;
    Ok(decoder)
  }

  fn advance(&mut self) -> bool {
    match self.ready.try_recv() {
      Ok(next) => {
        let _ = self
          .recycle
          .try_send(std::mem::replace(&mut self.current, next));
        true
      },
      Err(TryRecvError::Empty) => true,
      Err(TryRecvError::Disconnected) => false,
    }
  }
}

#[derive(Default)]
pub struct Player {
  key:     Option<(VideoConfig, u32, u32, u32)>,
  decoder: Option<Decoder>,
}

impl Player {
  pub fn update(
    &mut self,
    config: &VideoConfig,
    w: u32,
    h: u32,
    fps: u32,
    advance: bool,
  ) -> Option<&[u32]> {
    if !self
      .key
      .as_ref()
      .is_some_and(|(c, x, y, f)| c == config && (*x, *y, *f) == (w, h, fps))
    {
      self.key = Some((config.clone(), w, h, fps));
      self.decoder = None;
      match Decoder::open(config, w, h, fps) {
        Ok(d) => self.decoder = Some(d),
        Err(e) => {
          eprintln!("Cannot start video background (requires ffmpeg): {e}")
        },
      }
    }
    let decoder = self.decoder.as_mut()?;
    if advance && !decoder.advance() {
      eprintln!(
        "Video background stopped. Check the file format and FFmpeg output."
      );
      self.decoder = None;
      return None;
    }
    let pixels = &self.decoder.as_ref()?.current;
    (!pixels.is_empty()).then_some(pixels)
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn scale_speed_and_frame_rate_are_bounded() {
    let mut config = VideoConfig::default();
    assert!(filters(&config, 800, 400, 24).contains("pad=800:400"));
    config.scale_mode = Some("fill".into());
    config.speed = Some(0);
    let fill = filters(&config, 800, 400, 24);
    assert!(fill.contains("crop=800:400"));
    assert!(fill.contains("100/10,fps=24"));
    config.scale_mode = Some("stretch".into());
    assert!(filters(&config, 800, 400, 24).contains("scale=800:400,setsar=1"));
  }

  #[test]
  fn missing_file_does_not_restart_the_decoder_on_every_draw() {
    let mut player = Player::default();
    let config = VideoConfig::default();
    assert!(player.update(&config, 640, 480, 24, true).is_none());
    assert!(player.key.is_some());
    assert!(player.decoder.is_none());
  }
}
