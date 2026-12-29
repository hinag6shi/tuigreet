//! Native Linux GPM socket protocol (Gpm_Connect and Gpm_Event in gpm.h).
use std::{io, time::Duration};

use crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use tokio::{
  io::{AsyncReadExt, AsyncWriteExt},
  net::UnixStream,
  sync::mpsc::Sender,
  time::{Instant, sleep_until},
};

use crate::event::Event;

#[cfg(not(test))]
pub fn console() -> Option<u16> {
  use std::os::unix::fs::MetadataExt;
  let dev = std::fs::metadata("/proc/self/fd/0").ok()?.rdev();
  let vt = nix::libc::minor(dev);
  (nix::libc::major(dev) == 4 && (1..=63).contains(&vt)).then_some(vt as u16)
}

fn subscription(vt: u16) -> [u8; 16] {
  let mut request = [0; 16];
  // Move, drag, down, up. Suppress selection/paste, accept all modifiers.
  request[..2].copy_from_slice(&15u16.to_ne_bytes());
  request[6..8].copy_from_slice(&u16::MAX.to_ne_bytes());
  request[8..12].copy_from_slice(&std::process::id().to_ne_bytes());
  request[12..].copy_from_slice(&i32::from(vt).to_ne_bytes());
  request
}

fn decode(data: &[u8; 28], vt: u16) -> Option<MouseEvent> {
  let short = |i: usize| i16::from_ne_bytes([data[i], data[i + 1]]);
  if short(2) != vt as i16 {
    return None;
  }
  let kind = i32::from_ne_bytes(data[12..16].try_into().unwrap()) & 15;
  let kind = match (kind, short(26), data[0]) {
    (8, ..) => return None,
    (_, w, _) if w > 0 => MouseEventKind::ScrollUp,
    (_, w, _) if w < 0 => MouseEventKind::ScrollDown,
    (4, _, 16) => MouseEventKind::ScrollUp,
    (4, _, 32) => MouseEventKind::ScrollDown,
    (4, _, 4) => MouseEventKind::Down(MouseButton::Left),
    (4, _, 1) => MouseEventKind::Down(MouseButton::Right),
    (1 | 2, ..) => MouseEventKind::Moved,
    _ => return None,
  };
  Some(MouseEvent {
    kind,
    column: u16::try_from(short(8)).ok()?.checked_sub(1)?,
    row: u16::try_from(short(10)).ok()?.checked_sub(1)?,
    modifiers: KeyModifiers::empty(),
  })
}

async fn listen(
  mut socket: UnixStream,
  vt: u16,
  tx: &Sender<Event>,
  speed: u16,
) -> io::Result<()> {
  socket.write_all(&subscription(vt)).await?;
  receive(socket, vt, tx, speed).await
}

// Hundredths of a cell keep fractional motion across packets. Integrate
// before coalescing so clicks and animation targets share the final position.
fn scale_motion(
  pos: &mut Option<[i32; 2]>,
  event: &mut MouseEvent,
  packet: &[u8; 28],
  speed: u16,
  size: (u16, u16),
) {
  // GPM already included the first delta in its absolute coordinates.
  let speed = if pos.is_none() { 0 } else { speed };
  let xy = pos
    .get_or_insert([i32::from(event.column) * 100, i32::from(event.row) * 100]);
  for (axis, limit, offset) in [(0, size.0, 4), (1, size.1, 6)] {
    let delta = i16::from_ne_bytes([packet[offset], packet[offset + 1]]);
    // Keep single-row adjustments precise even with accelerated travel.
    let gain = if axis == 1 && delta.unsigned_abs() == 1 {
      speed.min(100)
    } else {
      speed
    };
    xy[axis] = (xy[axis] + i32::from(delta) * i32::from(gain))
      .clamp(0, i32::from(limit.saturating_sub(1)) * 100);
  }
  event.column = ((xy[0] + 50) / 100) as u16;
  event.row = ((xy[1] + 50) / 100) as u16;
}

async fn receive(
  mut socket: UnixStream,
  vt: u16,
  tx: &Sender<Event>,
  speed: u16,
) -> io::Result<()> {
  let mut buf = [0; 28];
  let mut pending = None;
  let mut position = None;
  let mut size = None;
  let mut refresh = Instant::now();
  let mut deadline = Instant::now();
  loop {
    // Preserve partial packets across motion timer wakes.
    let read = socket.read_exact(&mut buf);
    tokio::pin!(read);
    tokio::select! {
      biased;
      _ = sleep_until(deadline), if pending.is_some() => {
        if let Some(event) = pending.take()
          && tx.send(Event::Mouse(event)).await.is_err()
        {
          return Ok(());
        }
        deadline = Instant::now() + Duration::from_millis(16);
        read.await?;
      }
      result = &mut read => { result?; }
    }
    // Some GPM builds prefix packets with GPM_MAGIC.
    if buf[..4] == 0x47706D4Cu32.to_ne_bytes() {
      buf.copy_within(4.., 0);
      socket.read_exact(&mut buf[24..]).await?;
    }
    let Some(mut event) = decode(&buf, vt) else {
      continue;
    };
    if speed != 100 {
      if Instant::now() >= refresh {
        size = crossterm::terminal::size()
          .ok()
          .filter(|&(w, h)| w > 0 && h > 0);
        refresh = Instant::now() + Duration::from_millis(500);
      }
      if let Some(bounds) = size {
        scale_motion(&mut position, &mut event, &buf, speed, bounds);
      }
    }
    if event.kind == MouseEventKind::Moved {
      pending = Some(event);
    } else {
      // Clicks carry their own coordinates and must never be throttled.
      pending = None;
      if tx.send(Event::Mouse(event)).await.is_err() {
        return Ok(());
      }
    }
  }
}

#[cfg(not(test))]
pub async fn run(vt: u16, tx: Sender<Event>, speed: u16) {
  let mut delay = 1;
  while !tx.is_closed() {
    // The optional relay authenticates this session and subscribes on our
    // behalf. Ordinary console logins still use the native GPM protocol.
    let result = match UnixStream::connect("/run/tuigreet-gpm.sock").await {
      Ok(socket) => receive(socket, vt, &tx, speed).await,
      Err(_) => {
        match UnixStream::connect("/dev/gpmctl").await {
          Ok(socket) => listen(socket, vt, &tx, speed).await,
          Err(e) => Err(e),
        }
      },
    };
    if result.is_ok() {
      break;
    }
    if delay == 1 {
      tracing::warn!(
        "No mouse events on tty{vt}. Check GPM socket access and VT ownership"
      );
    }
    tokio::time::sleep(Duration::from_secs(delay)).await;
    delay = (delay * 2).min(30);
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  fn packet(kind: i32, buttons: u8) -> [u8; 28] {
    let mut packet = [0; 28];
    packet[0] = buttons;
    packet[2..4].copy_from_slice(&1u16.to_ne_bytes());
    packet[8..10].copy_from_slice(&42i16.to_ne_bytes());
    packet[10..12].copy_from_slice(&1i16.to_ne_bytes());
    packet[12..16].copy_from_slice(&kind.to_ne_bytes());
    packet
  }

  #[test]
  fn fractional_motion_clamps_and_clicks_stay_on_target() {
    let mut pos = Some([100, 100]);
    let mut data = packet(1, 0);
    data[4..6].copy_from_slice(&1i16.to_ne_bytes());
    let mut event = decode(&data, 1).unwrap();
    for x in [3, 4, 6, 6] {
      scale_motion(&mut pos, &mut event, &data, 160, (7, 4));
      assert_eq!(event.column, x);
    }
    let click = packet(4, 4);
    let mut down = decode(&click, 1).unwrap();
    scale_motion(&mut pos, &mut down, &click, 160, (7, 4));
    assert_eq!((down.column, down.row), (6, 1));
  }

  #[test]
  fn fine_vertical_motion_reaches_every_row_at_high_speed() {
    let mut pos = Some([500, 3900]);
    let mut data = packet(1, 0);
    let mut event = decode(&data, 1).unwrap();
    for (delta, row) in [(-1i16, 38), (-1, 37), (1, 38), (1, 39), (-5, 31)] {
      data[6..8].copy_from_slice(&delta.to_ne_bytes());
      scale_motion(&mut pos, &mut event, &data, 160, (120, 40));
      assert_eq!(event.row, row);
    }
  }

  #[test]
  fn filters_vt_margins_and_releases() {
    assert!(decode(&packet(1, 0), 2).is_none());
    assert!(decode(&packet(8, 4), 1).is_none());
    let mut data = packet(1, 0);
    data[8..10].fill(0);
    assert!(decode(&data, 1).is_none());
    assert_eq!(
      decode(&packet(4 | 16, 1), 1).unwrap().kind,
      MouseEventKind::Down(MouseButton::Right)
    );
    assert_eq!(
      decode(&packet(4, 32), 1).unwrap().kind,
      MouseEventKind::ScrollDown
    );
    let mut data = packet(1, 0);
    data[26..].copy_from_slice(&1i16.to_ne_bytes());
    assert_eq!(decode(&data, 1).unwrap().kind, MouseEventKind::ScrollUp);
  }

  #[tokio::test]
  async fn partial_packets_and_immediate_click() {
    let (client, mut server) = UnixStream::pair().unwrap();
    let (tx, mut rx) = tokio::sync::mpsc::channel(10);
    let task = tokio::spawn(async move { listen(client, 1, &tx, 100).await });
    let mut request = [0; 16];
    server.read_exact(&mut request).await.unwrap();
    assert_eq!(request, subscription(1));
    server.write_all(&packet(1, 0)).await.unwrap();
    let click = packet(4, 4);
    server.write_all(&click[..5]).await.unwrap();
    let next = async || {
      tokio::time::timeout(Duration::from_secs(2), rx.recv())
        .await
        .unwrap()
        .unwrap()
    };
    let mut next = next;
    let Event::Mouse(moved) = next().await else {
      panic!()
    };
    assert_eq!((moved.column, moved.row), (41, 0));
    server.write_all(&click[5..]).await.unwrap();
    let Event::Mouse(down) = next().await else {
      panic!()
    };
    assert_eq!(down.kind, MouseEventKind::Down(MouseButton::Left));
    drop(server);
    assert_eq!(
      task.await.unwrap().unwrap_err().kind(),
      io::ErrorKind::UnexpectedEof
    );
  }
}
