//! A self-contained, procedural East Asian dragon. All artwork is original
//! printable ASCII strokes and shaded geometry, with a bundled original head.

use std::time::Instant;

use tui::{
  buffer::Buffer,
  layout::{Position, Rect},
  style::Color,
};

use super::Animation;

mod motion;
mod sprite;
use motion::{Motion, SEGMENTS};

#[derive(Clone, Copy, Debug, Default)]
struct Point {
  x: f32,
  y: f32,
}

impl Point {
  const fn new(x: f32, y: f32) -> Self {
    Self { x, y }
  }
  fn add(self, b: Self) -> Self {
    Self::new(self.x + b.x, self.y + b.y)
  }
  fn sub(self, b: Self) -> Self {
    Self::new(self.x - b.x, self.y - b.y)
  }
  fn mul(self, k: f32) -> Self {
    Self::new(self.x * k, self.y * k)
  }
  fn dot(self, b: Self) -> f32 {
    self.x * b.x + self.y * b.y
  }
  fn norm(self) -> f32 {
    self.dot(self).sqrt()
  }
  fn unit(self) -> Self {
    self.mul(1.0 / self.norm().max(0.001))
  }
  fn normal(self) -> Self {
    Self::new(-self.y, self.x)
  }
}

#[derive(Clone, Copy)]
struct Ink {
  ch:  char,
  rgb: [u8; 3],
}

fn color(r: u8, g: u8, b: u8, ch: char) -> Ink {
  Ink { ch, rgb: [r, g, b] }
}

fn mix(a: [u8; 3], b: [u8; 3], t: f32, glyph: char) -> Ink {
  let t = t.clamp(0.0, 1.0);
  let channel = |i: usize| {
    (f32::from(a[i]) * (1.0 - t) + f32::from(b[i]) * t).round() as u8
  };
  color(channel(0), channel(1), channel(2), glyph)
}

fn spine(points: &[Point; SEGMENTS + 1], t: f32) -> Point {
  let position = t.clamp(0.0, 1.0) * SEGMENTS as f32;
  let i = (position as usize).min(SEGMENTS - 1);
  points[i].add(points[i + 1].sub(points[i]).mul(position - i as f32))
}

fn tangent(points: &[Point; SEGMENTS + 1], t: f32) -> Point {
  spine(points, (t + 0.02).min(1.0))
    .sub(spine(points, (t - 0.02).max(0.0)))
    .unit()
}

fn radius(t: f32) -> f32 {
  // Fine tapered tail, fuller torso and a tapering, articulated neck.
  let tail = (t / 0.37).clamp(0.0, 1.0);
  let torso = tail * tail * (3.0 - 2.0 * tail);
  let neck = ((t - 0.76) / 0.24).clamp(0.0, 1.0);
  0.30 + 5.65 * torso - 0.85 * neck
}

fn segment_projection(p: Point, a: Point, b: Point) -> (f32, f32) {
  let delta = b.sub(a);
  let t = p.sub(a).dot(delta) / delta.dot(delta).max(0.0001);
  let t = t.clamp(0.0, 1.0);
  (p.sub(a.add(delta.mul(t))).norm(), t)
}

// Tapered stroked details: antlers, mane, limbs and claws. Line
// work is sampled at the actual cell size, so fine features survive scaling.
#[derive(Clone, Copy)]
struct Stroke {
  a:            Point,
  b:            Point,
  r0:           f32,
  r1:           f32,
  ink:          Ink,
  min_coverage: f32,
}

impl Stroke {
  fn shade(self, p: Point, sample: f32) -> Option<Ink> {
    let margin = self.r0.max(self.r1) + sample;
    if p.x < self.a.x.min(self.b.x) - margin
      || p.x > self.a.x.max(self.b.x) + margin
      || p.y < self.a.y.min(self.b.y) - margin
      || p.y > self.a.y.max(self.b.y) + margin
    {
      return None;
    }
    let (d, t) = segment_projection(p, self.a, self.b);
    let width = self.r0 + (self.r1 - self.r0) * t;
    if d > width.max(sample * self.min_coverage) {
      return None;
    }
    let mut ink = self.ink;
    if width < 0.80 {
      let line = self.b.sub(self.a);
      let angle = line.y.atan2(line.x);
      let index =
        ((angle / std::f32::consts::FRAC_PI_4).round() as i32).rem_euclid(4);
      ink.ch = b"-\\|/"[index as usize] as char;
    }
    Some(ink)
  }
}

fn stroke(
  list: &mut Vec<Stroke>,
  a: Point,
  b: Point,
  r0: f32,
  r1: f32,
  ink: Ink,
) {
  list.push(Stroke {
    a,
    b,
    r0,
    r1,
    ink,
    min_coverage: 0.32,
  });
}

fn limbs(
  list: &mut Vec<Stroke>,
  points: &[Point; SEGMENTS + 1],
  t: f32,
  side: f32,
  phase: f32,
  activity: f32,
  near: bool,
) {
  let base = spine(points, t);
  let axis = tangent(points, t);
  let normal = axis.normal().mul(side);
  let swing = (phase + t * 8.0).sin() * activity;
  let shoulder = base.add(normal.mul(radius(t) * 0.63));
  let elbow = shoulder
    .add(normal.mul(4.0))
    .sub(axis.mul(3.2 - 0.8 * swing));
  let wrist = elbow.add(normal.mul(3.7)).add(axis.mul(3.7 + 1.4 * swing));
  let shade = if near {
    color(95, 33, 27, '#')
  } else {
    color(61, 32, 28, '#')
  };
  let red = if near {
    color(201, 56, 40, '#')
  } else {
    color(133, 44, 35, '*')
  };
  let gold = if near {
    color(230, 161, 75, '*')
  } else {
    color(158, 105, 48, '+')
  };
  let ivory = if near {
    color(255, 230, 167, '@')
  } else {
    color(213, 173, 110, '#')
  };
  // Sculpted muscle, a dark outline and a narrow golden highlight.
  stroke(list, shoulder, elbow, 2.4, 1.5, shade);
  stroke(list, elbow, wrist, 1.5, 1.05, shade);
  stroke(list, shoulder, elbow, 1.9, 1.15, red);
  stroke(list, elbow, wrist, 1.15, 0.82, red);
  stroke(
    list,
    shoulder.add(axis.mul(0.6)),
    elbow.add(axis.mul(0.35)),
    0.65,
    0.42,
    gold,
  );
  stroke(list, elbow.add(axis.mul(0.4)), wrist, 0.46, 0.30, gold);
  stroke(
    list,
    wrist.sub(axis.mul(0.8)),
    wrist.add(axis.mul(0.9)),
    1.28,
    1.05,
    red,
  );
  // Three long, curved articulated digits and pointed gold/ivory talons.
  for (spread, reaches) in [(-2.2, 2.6), (0.2, 3.55), (2.65, 2.5)] {
    let knuckle = wrist
      .add(axis.mul(spread * 0.65))
      .add(normal.mul(reaches * 0.43));
    let nail = wrist.add(axis.mul(spread)).add(normal.mul(reaches));
    let tip = nail.add(axis.mul(1.1)).sub(normal.mul(0.9));
    stroke(list, wrist, knuckle, 0.72, 0.53, shade);
    stroke(list, knuckle, nail, 0.53, 0.30, shade);
    stroke(list, wrist, knuckle, 0.50, 0.36, red);
    stroke(list, knuckle, nail, 0.37, 0.19, gold);
    stroke(list, nail, tip, 0.40, 0.08, ivory);
  }
}

fn portrait_scale(bank: f32) -> f32 {
  0.74 + 0.20 * bank.abs()
}

struct Art {
  banks:  [f32; SEGMENTS + 1],
  spine:  [Point; SEGMENTS + 1],
  behind: Vec<Stroke>,
  front:  Vec<Stroke>,
  neck:   Point,
  dir:    Point,
}

impl Art {
  fn new(
    points: [Point; SEGMENTS + 1],
    dir: Point,
    banks: [f32; SEGMENTS + 1],
    phase: f32,
    activity: f32,
  ) -> Self {
    let neck = points[SEGMENTS];
    // The spine is stored tail first, motion samples are head first.
    let roll =
      |t: f32| banks[SEGMENTS - (t * SEGMENTS as f32).round() as usize];
    let mut behind = Vec::with_capacity(380);
    let mut front = Vec::with_capacity(64);
    // Fork both antlers.
    // Build the strokes once per pose in the same rotating frame as the face.
    let up = dir.normal().mul(-banks[0]);
    let size = portrait_scale(banks[0]);
    let world =
      |(x, y): (f32, f32)| neck.add(dir.mul(x * size)).add(up.mul(y * size));
    let mut strand = |path: &[(f32, f32)], width: f32, ink: Ink| {
      let taper = (width - 0.08) / (path.len() - 1) as f32;
      for (i, pair) in path.windows(2).enumerate() {
        let r = width - taper * i as f32;
        front.push(Stroke {
          a: world(pair[0]),
          b: world(pair[1]),
          r0: r,
          r1: r - taper,
          ink,
          min_coverage: 0.50,
        });
      }
    };
    let gold = color(255, 219, 136, '*');
    for (x, y) in [(-4., 11.), (5., 10.)] {
      strand(&[(x, y), (x - 4., y + 4.), (x - 9., y + 6.)], 1.1, gold);
      strand(&[(x - 3., y + 3.), (x - 3., y + 7.)], 0.74, gold);
    }
    // Large flame-shaped dorsal fins follow the spine; the solid roots hide
    // beneath the outlined torso so the crests never float off the body.
    for i in 4..50 {
      let t = i as f32 / 52.5;
      let axis = tangent(&points, t);
      let normal = axis.normal().mul(-roll(t));
      let root = spine(&points, t).add(normal.mul(radius(t) - 0.8));
      let bend = root.add(normal.mul(2.15 + 1.05 * t)).sub(axis.mul(0.80));
      let crest = if i % 3 == 0 { 2.4 } else { 0.0 };
      let tip = bend
        .add(normal.mul(1.6 + 0.9 * t + crest))
        .sub(axis.mul(2.2 + crest));
      stroke(&mut behind, root, bend, 1.85, 1.05, color(111, 25, 26, '#'));
      stroke(&mut behind, bend, tip, 1.05, 0.13, color(111, 25, 26, '#'));
      stroke(&mut behind, root, bend, 1.50, 0.78, color(221, 48, 35, '#'));
      stroke(&mut behind, bend, tip, 0.78, 0.08, color(244, 65, 41, '*'));
      stroke(
        &mut behind,
        root.add(axis.mul(0.65)),
        bend,
        0.40,
        0.15,
        color(255, 148, 70, '+'),
      );
    }
    limbs(
      &mut behind,
      &points,
      0.40,
      -roll(0.40),
      phase,
      activity,
      false,
    );
    limbs(
      &mut behind,
      &points,
      0.79,
      -roll(0.79),
      phase,
      activity,
      false,
    );
    limbs(&mut front, &points, 0.31, roll(0.31), phase, activity, true);
    limbs(&mut front, &points, 0.73, roll(0.73), phase, activity, true);
    // Tapered flame tuft with multiple connected pointed lobes.
    let tail = points[0];
    let axis = tangent(&points, 0.0);
    let n = axis.normal();
    for (length, spread) in [(7.3, 0.0), (5.4, -3.0), (5.0, 3.0)] {
      let middle = tail.sub(axis.mul(length * 0.55)).add(n.mul(spread * 0.50));
      let tip = tail.sub(axis.mul(length)).add(n.mul(spread));
      stroke(
        &mut behind,
        tail,
        middle,
        1.45,
        0.95,
        color(146, 32, 26, '#'),
      );
      stroke(
        &mut behind,
        tail,
        middle,
        1.12,
        0.72,
        color(235, 59, 39, '#'),
      );
      stroke(
        &mut behind,
        middle,
        tip,
        0.72,
        0.07,
        color(221, 46, 34, '*'),
      );
      stroke(
        &mut behind,
        tail,
        middle,
        0.28,
        0.13,
        color(255, 183, 87, '+'),
      );
    }
    Self {
      banks,
      spine: points,
      behind,
      front,
      neck,
      dir,
    }
  }

  fn body(&self, p: Point, sample: f32) -> Option<Ink> {
    // Each curved link is examined only within its conservative bounding box.
    // Compare squared distances; take a square root once for the winning link.
    let mut best = (f32::MAX, 0.0, 0.0);
    let margin = 6.0 + sample * 0.12;
    for i in 0..SEGMENTS {
      let a = self.spine[i];
      let b = self.spine[i + 1];
      if p.x < a.x.min(b.x) - margin
        || p.x > a.x.max(b.x) + margin
        || p.y < a.y.min(b.y) - margin
        || p.y > a.y.max(b.y) + margin
      {
        continue;
      }
      let delta = b.sub(a);
      let f =
        (p.sub(a).dot(delta) / delta.dot(delta).max(0.0001)).clamp(0.0, 1.0);
      let displacement = p.sub(a.add(delta.mul(f)));
      let d2 = displacement.dot(displacement);
      if d2 < best.0 {
        best = (
          d2,
          (i as f32 + f) / SEGMENTS as f32,
          displacement.dot(delta.unit().normal()),
        );
      }
    }
    let (d2, t, side) = best;
    let d = d2.sqrt();
    let r = radius(t).max(sample * 0.26);
    if d > r + sample * 0.12 {
      return None;
    }
    let side =
      side / r * self.banks[SEGMENTS - (t * SEGMENTS as f32).round() as usize];
    let edge = (d / r).clamp(0.0, 1.0);
    let round = (1.0 - edge * edge).max(0.0).sqrt();
    let along = t * 52.5;
    // One coherent golden belly edge and a bright scarlet centerline. The
    // narrow profile needs larger, less noisy scale bands than a full-screen
    // illustration: gold is reserved for the underside and individual seams.
    if side > 0.24 {
      let band = (along * 1.25).fract();
      let light = 0.38 + 0.46 * round + 0.14 * (1.0 - band);
      return Some(mix(
        [157, 69, 24],
        [255, 215, 112],
        light,
        if edge > 0.9 {
          '+'
        } else if band < 0.20 {
          '='
        } else {
          '#'
        },
      ));
    }
    if edge > 0.93 {
      return Some(mix(
        [138, 29, 22],
        [244, 82, 44],
        0.52,
        if d > r { '.' } else { '+' },
      ));
    }
    let cross = (side + 1.0) * 2.3;
    let row = cross.floor();
    let v = cross.fract();
    let u = (along + row * 0.5).fract();
    let arch = 0.14 + 0.52 * (1.0 - (2.0 * v - 1.0).powi(2)).max(0.0).sqrt();
    let arc = (u - arch).abs();
    let lighting = 0.40 + 0.54 * round;
    // A gold ridge above the belly and paired highlights on each scale.
    if side > 0.10 {
      return Some(mix([188, 63, 24], [255, 202, 93], round, '='));
    }
    if arc < 0.085 && (0.25..0.75).contains(&v) {
      return Some(color(255, 174, 76, '*'));
    }
    if arc < 0.16 {
      let rim = if v < 0.5 { '\\' } else { '/' };
      return Some(mix([185, 49, 28], [255, 143, 59], lighting, rim));
    }
    if u > arch && u < arch + 0.32 {
      return Some(mix([94, 19, 30], [185, 40, 35], round, ':'));
    }
    let plate = 0.42 + 0.36 * round + 0.20 * (1.0 - u);
    Some(mix(
      [132, 25, 28],
      [255, 83, 49],
      plate,
      if round > 0.82 {
        '#'
      } else if round > 0.55 {
        '%'
      } else {
        ':'
      },
    ))
  }

  fn head(&self, p: Point, cell_w: f32, cell_h: f32) -> Option<Ink> {
    let relative = p.sub(self.neck);
    let bank = self.banks[0];
    let normal = self.dir.normal().mul(bank.signum());
    // Foreshorten the portrait during the roll, keeping the neck anchored.
    let head_scale = portrait_scale(bank);
    let local = Point::new(relative.dot(self.dir), relative.dot(normal))
      .mul(1.0 / head_scale);
    let dx =
      Point::new(self.dir.x * cell_w, normal.x * cell_w).mul(1.0 / head_scale);
    let dy =
      Point::new(self.dir.y * cell_h, normal.y * cell_h).mul(1.0 / head_scale);
    let face = sprite::shade(local, dx, dy);
    if bank.abs() >= 0.6 {
      return face;
    }
    // Blend the two profiles only during a roll. The snout stays on axis.
    let mirror = |p: Point| Point::new(p.x, -p.y);
    let other = sprite::shade(mirror(local), mirror(dx), mirror(dy));
    let weight = 0.5 + bank.abs() / 1.2;
    match (face, other) {
      (Some(a), Some(b)) => Some(mix(b.rgb, a.rgb, weight, a.ch)),
      (Some(a), None) => Some(mix([0; 3], a.rgb, weight, a.ch)),
      (None, Some(b)) => Some(mix(b.rgb, [0; 3], weight, b.ch)),
      _ => None,
    }
  }

  fn shade(
    &self,
    p: Point,
    sample: f32,
    cell_w: f32,
    cell_h: f32,
    rear: &[Stroke],
  ) -> Option<Ink> {
    // The head is the foreground layer even when the tail coils underneath.
    self
      .head(p, cell_w, cell_h)
      .or_else(|| self.front.iter().rev().find_map(|s| s.shade(p, sample)))
      .or_else(|| self.body(p, sample))
      .or_else(|| rear.iter().rev().find_map(|s| s.shade(p, sample)))
  }
}

pub struct Dragon {
  motion: Motion,
  last:   Instant,
}

impl Dragon {
  // Trace the centerline directly on the character grid. A distance field
  // sized for tall cells makes a vertical hair several columns wide.
  fn draw_whiskers(&self, buffer: &mut Buffer, region: Rect, protected: Rect) {
    let m = &self.motion;
    let size = portrait_scale(m.banks[0]) * m.scale;
    // The wake lags behind the snout on turns. Blend towards it with
    // speed, leaving the roots rigidly attached to the upper lip.
    let wake = m.nodes[10].sub(m.head).unit();
    let flow = m.activity.clamp(0.0, 1.0);
    let amplitude = (3.2 + 1.0 * flow).max((m.aspect * 0.65 / size).min(4.5));
    for side in [-1.0, 1.0] {
      let curve = |t: f32| {
        let u = 1.0 - t;
        let phase = m.whisker_phase + side * 0.85 - 7.2 * t;
        let spread = 1.0 + 12.5 * t * (2.0 - t) + amplitude * t * phase.sin();
        let follow = flow * t * t * (3.0 - 2.0 * t);
        let lateral = m
          .heading
          .normal()
          .mul(1.0 - follow)
          .sub(wake.normal().mul(follow));
        let forward = 20.0 * u * u * u
          + 3.0 * 21.0 * u * u * t
          + 3.0 * 6.0 * u * t * t
          + 4.0 * (1.0 - flow) * t * t * t;
        let offset = m
          .heading
          .mul(forward)
          .add(wake.mul(31.0 * flow * t * t * t))
          .add(lateral.mul(side * spread));
        let p = m.head.add(offset.mul(size));
        Point::new(p.x, p.y / m.aspect)
      };
      let mut previous = curve(0.);
      for i in 1..=48 {
        let t = i as f32 / 48.;
        let end = curve(t);
        let d = end.sub(previous);
        let steps = d.x.abs().max(d.y.abs()).ceil().max(1.) as usize;
        let glyph = if d.x.abs() > 2.4 * d.y.abs() {
          '-'
        } else if d.y.abs() > 2.4 * d.x.abs() {
          '|'
        } else if d.x * d.y > 0. {
          '\\'
        } else {
          '/'
        };
        let [r, g, b] = mix([255, 233, 165], [225, 134, 67], t * t, glyph).rgb;
        for j in 1..=steps {
          let point = previous.add(d.mul(j as f32 / steps as f32));
          if point.x < 0. || point.y < 0. {
            continue;
          }
          let pos = Position::new(point.x as u16, point.y as u16);
          if region.contains(pos)
            && !protected.contains(pos)
            && let Some(cell) = buffer.cell_mut(pos)
          {
            cell.set_char(glyph).set_fg(Color::Rgb(r, g, b));
          }
        }
        previous = end;
      }
    }
  }

  pub fn new() -> Self {
    Self {
      motion: Motion::new(),
      last:   Instant::now(),
    }
  }
}

impl Animation for Dragon {
  fn resize(&mut self, _area: Rect) {}
  fn set_cell_aspect(&mut self, aspect: f32) {
    self.motion.set_aspect(aspect);
  }
  fn set_layout(&mut self, main: Rect, protected: Rect) {
    self.motion.set_layout(main, protected);
  }
  fn wants_mouse(&self) -> bool {
    true
  }
  fn mouse_move(&mut self, column: u16, row: u16) {
    self.motion.mouse_move(column, row);
  }
  fn step(&mut self) {
    let now = Instant::now();
    let dt = now.duration_since(self.last).as_secs_f32();
    self.last = now;
    self.motion.advance(dt);
  }
  fn render(&self, area: Rect, buffer: &mut Buffer) {
    let Some((main, protected)) = self.motion.layout else {
      return;
    };
    if main.width < 28
      || main.height < 8
      || main.intersection(protected).area() >= main.area()
    {
      return;
    }
    let region = main.intersection(area);
    let scale = self.motion.scale;
    let aspect = self.motion.aspect;
    // The renderer works in anatomy units. Motion is in physical cell units
    // and is converted only here; head, tail and limbs all share one chain.
    let points =
      std::array::from_fn(|i| self.motion.nodes[SEGMENTS - i].mul(1.0 / scale));
    let artwork = Art::new(
      points,
      self.motion.heading,
      self.motion.banks,
      self.motion.phase,
      self.motion.activity,
    );
    self.draw_whiskers(buffer, region, protected);
    let sample = (aspect.max(1.0) / scale).min(7.5);
    // Clip the animated bounding box once and leave the full UI mask intact.
    // Parts may naturally disappear over the outer edge during entry/exit.
    let mut min = self.motion.head;
    let mut max = min;
    for p in self.motion.nodes {
      min.x = min.x.min(p.x);
      min.y = min.y.min(p.y);
      max.x = max.x.max(p.x);
      max.y = max.y.max(p.y);
    }
    let padding = 32.0 * scale;
    let left = (min.x - padding)
      .floor()
      .clamp(f32::from(region.x), f32::from(region.right()))
      as u16;
    let right = (max.x + padding)
      .ceil()
      .clamp(f32::from(region.x), f32::from(region.right()))
      as u16;
    let top = ((min.y - padding) / aspect)
      .floor()
      .clamp(f32::from(region.y), f32::from(region.bottom()))
      as u16;
    let bottom = ((max.y + padding) / aspect)
      .ceil()
      .clamp(f32::from(region.y), f32::from(region.bottom()))
      as u16;
    // Cull the long dorsal crest once per scanline instead of per cell.
    let mut rear = Vec::with_capacity(artwork.behind.len());
    for row in top..bottom {
      let y = (f32::from(row) + 0.5) * aspect / scale;
      rear.clear();
      rear.extend(
        artwork
          .behind
          .iter()
          .filter(|s| {
            let margin = s.r0.max(s.r1) + sample;
            y >= s.a.y.min(s.b.y) - margin && y <= s.a.y.max(s.b.y) + margin
          })
          .copied(),
      );
      for col in left..right {
        if col >= protected.x
          && col < protected.right()
          && row >= protected.y
          && row < protected.bottom()
        {
          continue;
        }
        let p = Point::new((f32::from(col) + 0.5) / scale, y);
        if let Some(ink) =
          artwork.shade(p, sample, 1.0 / scale, aspect / scale, &rear)
          && let Some(cell) = buffer.cell_mut(Position::new(col, row))
        {
          let [r, g, b] = ink.rgb;
          cell.set_char(ink.ch).set_fg(Color::Rgb(r, g, b));
        }
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn moving_whiskers_trail_the_neck_through_turns() {
    let area = Rect::new(0, 0, 160, 80);
    for bend in [-0.6, 0.6] {
      let mut dragon = Dragon::new();
      let m = &mut dragon.motion;
      m.scale = 1.0;
      m.aspect = 2.0;
      m.head = Point::new(80.0, 80.0);
      m.heading = Point::new(1.0, 0.0);
      m.activity = 1.0;
      let wake = Point::new(-0.8, bend);
      m.nodes[10] = m.head.add(wake.mul(28.5));
      let mut frame = Buffer::empty(area);
      dragon.draw_whiskers(&mut frame, area, Rect::default());
      for side in [-1.0, 1.0] {
        assert!(frame.content.iter().enumerate().any(|(i, c)| {
          let offset =
            Point::new((i % 160) as f32 - 80.0, (i / 160) as f32 * 2.0 - 80.0);
          c.symbol() != " "
            && offset.dot(wake) > 26.0
            && side * offset.dot(wake.normal()) > 10.0
        }));
      }
    }
  }

  #[test]
  fn whiskers_change_printed_cells_with_a_stationary_head() {
    for (w, h) in [(80, 24), (120, 40), (200, 60)] {
      let area = Rect::new(0, 0, w, h);
      let mut dragon = Dragon::new();
      dragon.set_layout(area, Rect::default());
      let m = &mut dragon.motion;
      m.heading = Point::new(1., 0.);
      m.banks.fill(1.);
      m.head = Point::new(w as f32 / 2., h as f32);
      m.nodes = std::array::from_fn(|i| {
        m.head.sub(Point::new(i as f32 * 2.85 * m.scale, 0.))
      });
      let first = frame(&dragon, area);
      let mut clock = Motion::new();
      clock.set_layout(area, Rect::default());
      for _ in 0..4 {
        clock.advance(0.25);
      }
      dragon.motion.whisker_phase = clock.whisker_phase;
      let next = frame(&dragon, area);
      for rows in [0..h / 2, h / 2..h] {
        let changes = rows
          .flat_map(|y| (0..w).map(move |x| (x, y)))
          .filter(|&p| first[p].symbol() != next[p].symbol())
          .count();
        assert!(changes >= 3, "{w}x{h}: {changes}");
      }
    }
  }

  #[test]
  fn portrait_retains_eye_and_fangs_on_a_coarse_grid() {
    for facing in [-1.0, 1.0] {
      let art = Art::new(
        std::array::from_fn(|i| {
          Point::new((i as f32 - SEGMENTS as f32) * 2.85 * facing, 0.0)
        }),
        Point::new(facing, 0.0),
        [facing; SEGMENTS + 1],
        0.0,
        0.0,
      );
      let mut glyphs = String::new();
      for y in -7..8 {
        for x in -10..22 {
          if let Some(ink) = art.head(
            Point::new(x as f32 * 1.6 * facing, y as f32 * 3.2),
            1.6,
            3.2,
          ) {
            glyphs.push(ink.ch);
          }
        }
      }
      assert_eq!(glyphs.matches('@').count(), 1);
      assert_eq!(glyphs.matches('v').count(), 2);
    }
  }

  fn frame(dragon: &Dragon, area: Rect) -> Buffer {
    let mut b = Buffer::empty(area);
    dragon.render(area, &mut b);
    b
  }

  #[test]
  fn animated_dragon_is_ascii_and_stays_outside_form() {
    use rand::{SeedableRng, prelude::StdRng};
    let mut dragon = Dragon {
      motion: Motion::with_rng(StdRng::seed_from_u64(42)),
      last:   Instant::now(),
    };
    let area = Rect::new(0, 0, 120, 40);
    let login = Rect::new(28, 16, 64, 8);
    dragon.set_layout(Rect::new(0, 1, 120, 38), login);
    dragon.mouse_move(99, 4);
    let initial = frame(&dragon, area);
    assert!(initial.content.iter().all(|c| c.symbol() == " "));
    for _ in 0..40 {
      dragon.motion.advance(0.25);
    }
    let a = frame(&dragon, area);
    dragon.mouse_move(8, 34);
    for _ in 0..8 {
      dragon.motion.advance(0.25);
    }
    let b = frame(&dragon, area);
    assert_ne!(a, b);
    assert!(a.content.iter().filter(|c| c.symbol() != " ").count() > 18);
    assert!(a.content.iter().all(|c| c.symbol().is_ascii()));
    for y in login.top()..login.bottom() {
      for x in login.left()..login.right() {
        assert_eq!(a[(x, y)].symbol(), " ");
        assert_eq!(b[(x, y)].symbol(), " ");
      }
    }
    assert!(dragon.wants_mouse());
  }

  #[test]
  fn scales_for_cell_aspect_and_small_terminals() {
    let mut dragon = Dragon::new();
    let area = Rect::new(0, 0, 80, 24);
    dragon.set_layout(area, Rect::new(0, 9, 80, 6));
    let s1 = dragon.motion.scale;
    dragon.set_cell_aspect(1.5);
    let s2 = dragon.motion.scale;
    assert!(s2 < s1);
    // Nine free rows above the form, two physical units per row.
    assert!((s1 - 18.0 / 28.0 / 2.4).abs() < 0.001);
    let old_span = 64.0 * (18.0 / 28.0 / 3.0);
    assert!(s1 * SEGMENTS as f32 >= old_span * 1.5);
    dragon.set_cell_aspect(2.0);
    dragon.motion.advance(0.1);
    let rendered = frame(&dragon, area);
    for row in 9..15 {
      for col in 0..80 {
        assert_eq!(rendered[(col, row)].symbol(), " ");
      }
    }
    dragon.set_layout(Rect::new(0, 0, 10, 3), Rect::new(0, 1, 10, 2));
    assert!(
      frame(&dragon, Rect::new(0, 0, 10, 3))
        .content
        .iter()
        .all(|c| c.symbol() == " ")
    );
  }
}
