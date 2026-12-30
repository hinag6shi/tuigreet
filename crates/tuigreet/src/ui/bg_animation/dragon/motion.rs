//! Acceleration-limited steering and an arc-length sampled wake.

use std::collections::VecDeque;

use rand::{RngExt, SeedableRng, prelude::StdRng};
use tui::layout::Rect;

use super::Point;

pub(super) const SEGMENTS: usize = 80;
const REST: f32 = 2.85;
const DT: f32 = 1.0 / 90.0;
const MAX_SPEED: f32 = 87.4;
const LINEAR_ACCEL: f32 = 138.0;
const MAX_TURN_RATE: f32 = 1.85;
const ANGULAR_ACCEL: f32 = 5.5;

#[derive(Clone, Copy, Debug)]
struct Box2 {
  left:   f32,
  top:    f32,
  right:  f32,
  bottom: f32,
}

impl Box2 {
  fn from_rect(rect: Rect, aspect: f32) -> Self {
    Self {
      left:   f32::from(rect.x),
      top:    f32::from(rect.y) * aspect,
      right:  f32::from(rect.right()),
      bottom: f32::from(rect.bottom()) * aspect,
    }
  }
  fn expand(self, d: f32) -> Self {
    Self {
      left:   self.left - d,
      top:    self.top - d,
      right:  self.right + d,
      bottom: self.bottom + d,
    }
  }
  fn contains(self, p: Point) -> bool {
    p.x >= self.left
      && p.x <= self.right
      && p.y >= self.top
      && p.y <= self.bottom
  }
  fn center(self) -> Point {
    Point::new(
      (self.left + self.right) * 0.5,
      (self.top + self.bottom) * 0.5,
    )
  }
  fn outside_points(self, p: Point) -> [Point; 4] {
    [
      Point::new(self.left - 0.8, p.y.clamp(self.top, self.bottom)),
      Point::new(self.right + 0.8, p.y.clamp(self.top, self.bottom)),
      Point::new(p.x.clamp(self.left, self.right), self.top - 0.8),
      Point::new(p.x.clamp(self.left, self.right), self.bottom + 0.8),
    ]
  }
}

fn nearest(p: Point, candidates: impl Iterator<Item = Point>) -> Option<Point> {
  candidates.min_by(|a, b| a.sub(p).norm().total_cmp(&b.sub(p).norm()))
}

fn angle_error(from: Point, to: Point) -> f32 {
  let a = from.y.atan2(from.x);
  let b = to.y.atan2(to.x);
  (b - a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU)
    - std::f32::consts::PI
}

fn rotate(v: Point, angle: f32) -> Point {
  let (sin, cos) = angle.sin_cos();
  Point::new(v.x * cos - v.y * sin, v.x * sin + v.y * cos)
}

fn approach(current: f32, target: f32, max_step: f32) -> f32 {
  current + (target - current).clamp(-max_step, max_step)
}

/// The body is a single continuous wake following the actual head route.
/// Sampling by distance (not by frame count) preserves length at any speed
/// and leaves the entire body motionless when the head is still.
struct Trail {
  samples: VecDeque<Point>,
}

impl Trail {
  fn new() -> Self {
    Self {
      samples: VecDeque::new(),
    }
  }

  fn reset(&mut self, head: Point, heading: Point, rest: f32) {
    self.samples.clear();
    for i in (0..=SEGMENTS + 2).rev() {
      self
        .samples
        .push_back(head.sub(heading.mul(i as f32 * rest)));
    }
  }

  fn follow(
    &mut self,
    head: Point,
    rest: f32,
    nodes: &mut [Point; SEGMENTS + 1],
  ) {
    if self
      .samples
      .back()
      .is_none_or(|p| head.sub(*p).norm() >= rest * 0.14)
    {
      self.samples.push_back(head);
    }
    nodes[0] = head;
    let mut previous = head;
    let mut travelled = 0.0;
    let mut link = 1;
    let mut oldest_used = 0;
    for (index, &p) in self.samples.iter().enumerate().rev() {
      let delta = p.sub(previous);
      let length = delta.norm();
      if length < 0.00001 {
        continue;
      }
      while link <= SEGMENTS && travelled + length >= rest * link as f32 {
        let t = (rest * link as f32 - travelled) / length;
        nodes[link] = previous.add(delta.mul(t));
        link += 1;
      }
      travelled += length;
      previous = p;
      oldest_used = index;
      if link > SEGMENTS {
        break;
      }
    }
    // Keep an extra point beyond the tail; no unbounded history while idle.
    let discard = oldest_used.saturating_sub(1);
    self.samples.drain(..discard);
    // The initialized trail always has enough length, except for numerical
    // roundoff after resizes. Extend its oldest direction in that case.
    while link <= SEGMENTS {
      let back = nodes[link - 1].sub(nodes[link.saturating_sub(2)]).unit();
      nodes[link] = nodes[link - 1].add(back.mul(rest));
      link += 1;
    }
  }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Edge {
  Left,
  Right,
  Top,
  Bottom,
}
#[derive(Clone, Copy, Debug)]
enum Travel {
  Entering(Point),
  Tracking,
  Leaving(Point),
}

// Keep the belly below horizontal runs and to the right of vertical runs.
// A dead band around the diagonal prevents flicker on small course changes.
fn bank(previous: f32, axis: Point) -> f32 {
  let bias = axis.x - axis.y;
  let target = if bias.abs() < 0.12 {
    previous.signum()
  } else {
    bias.signum()
  };
  approach(previous, target, 10.0 * DT)
}

pub(super) struct Motion {
  pub(super) banks:         [f32; SEGMENTS + 1],
  rng:                      StdRng,
  pub(super) scale:         f32,
  pub(super) aspect:        f32,
  pub(super) layout:        Option<(Rect, Rect)>,
  pub(super) head:          Point,
  pub(super) heading:       Point,
  pub(super) velocity:      Point,
  pub(super) nodes:         [Point; SEGMENTS + 1], /* neck to tail, physical
                                                    * width-cell units */
  trail:                    Trail,
  speed:                    f32,
  angular_speed:            f32,
  filtered_goal:            Option<Point>,
  pub(super) whisker_phase: f32,
  pub(super) phase:         f32,
  pub(super) activity:      f32,
  accumulator:              f32,
  state:                    Travel,
  idle_target:              Option<Point>,
  idle_age:                 f32,
  pause:                    f32,
  last_edge:                Option<Edge>,
}

impl Motion {
  pub(super) fn new() -> Self {
    Self::with_rng(StdRng::from_rng(&mut rand::rng()))
  }
  pub(super) fn with_rng(rng: StdRng) -> Self {
    Self {
      rng,
      scale: 1.0,
      aspect: 2.0,
      layout: None,
      head: Point::default(),
      heading: Point::new(1.0, 0.0),
      banks: [1.0; SEGMENTS + 1],
      velocity: Point::default(),
      nodes: [Point::default(); SEGMENTS + 1],
      trail: Trail::new(),
      speed: 0.0,
      angular_speed: 0.0,
      filtered_goal: None,
      whisker_phase: 0.0,
      phase: 0.0,
      activity: 0.0,
      accumulator: 0.0,
      state: Travel::Tracking,
      idle_target: None,
      idle_age: 0.0,
      pause: 0.0,
      last_edge: None,
    }
  }
  fn world(&self) -> Option<(Box2, Option<Box2>)> {
    let (main, protected) = self.layout?;
    if main.width < 28
      || main.height < 8
      || main.intersection(protected).area() >= main.area()
    {
      return None;
    }
    let blocked = main.intersection(protected);
    Some((
      Box2::from_rect(main, self.aspect),
      (!blocked.is_empty()).then(|| Box2::from_rect(blocked, self.aspect)),
    ))
  }
  fn head_block(&self, block: Option<Box2>) -> Option<Box2> {
    block.map(|b| b.expand(9.0 * self.scale))
  }

  pub(super) fn set_aspect(&mut self, aspect: f32) {
    if aspect.is_finite()
      && aspect > 0.0
      && (aspect - self.aspect).abs() > 0.0001
    {
      self.aspect = aspect;
      if let Some((main, protected)) = self.layout.take() {
        self.set_layout(main, protected);
      }
    }
  }
  pub(super) fn set_layout(&mut self, main: Rect, protected: Rect) {
    let old = self.layout;
    self.layout = Some((main, protected));
    if self.world().is_none() {
      return;
    }
    if old.is_none_or(|(old_main, old_protected)| {
      old_main != main
        || old_main.intersection(old_protected).area() >= old_main.area()
    }) {
      let blocked = main.intersection(protected);
      let free = if blocked.is_empty() {
        f32::INFINITY
      } else {
        let top = f32::from(blocked.y.saturating_sub(main.y)) * self.aspect;
        let bottom = f32::from(main.bottom().saturating_sub(blocked.bottom()))
          * self.aspect;
        let left = f32::from(blocked.x.saturating_sub(main.x));
        let right = f32::from(main.right().saturating_sub(blocked.right()));
        top.max(bottom).max(left).max(right)
      };
      self.scale = (f32::from(main.width) / 100.0)
        .min(f32::from(main.height) * self.aspect / 60.0)
        .min(free / 28.0)
        .clamp(0.42, 2.7)
        / 2.4;
      self.spawn();
    }
  }
  fn edge(&mut self) -> Edge {
    let choices: [Edge; 4] = [Edge::Left, Edge::Right, Edge::Top, Edge::Bottom];
    let mut edge = choices[self.rng.random_range(0..4)];
    while self.last_edge == Some(edge) {
      edge = choices[self.rng.random_range(0..4)];
    }
    self.last_edge = Some(edge);
    edge
  }
  fn edge_points(
    &mut self,
    world: Box2,
    distance: f32,
  ) -> (Point, Point, Point) {
    let fraction = self.rng.random_range(0.12..0.88);
    let x = world.left + (world.right - world.left) * fraction;
    let y = world.top + (world.bottom - world.top) * fraction;
    let x_gate = (world.right - world.left) * 0.60;
    let y_gate = (world.bottom - world.top) * 0.60;
    let x_gate = x_gate.min(100.0 * self.scale);
    let y_gate = y_gate.min(100.0 * self.scale);
    match self.edge() {
      Edge::Left => {
        (
          Point::new(world.left - distance, y),
          Point::new(world.left + x_gate, y),
          Point::new(1.0, 0.0),
        )
      },
      Edge::Right => {
        (
          Point::new(world.right + distance, y),
          Point::new(world.right - x_gate, y),
          Point::new(-1.0, 0.0),
        )
      },
      Edge::Top => {
        (
          Point::new(x, world.top - distance),
          Point::new(x, world.top + y_gate),
          Point::new(0.0, 1.0),
        )
      },
      Edge::Bottom => {
        (
          Point::new(x, world.bottom + distance),
          Point::new(x, world.bottom - y_gate),
          Point::new(0.0, -1.0),
        )
      },
    }
  }
  fn safe_point(&self, p: Point, world: Box2, block: Option<Box2>) -> Point {
    if let Some(block) = block
      && block.contains(p)
    {
      let candidates = block.outside_points(p);
      // Prefer a point on screen over one outside a completely full-width form.
      return nearest(p, candidates.into_iter().filter(|&p| world.contains(p)))
        .or_else(|| nearest(p, candidates.into_iter()))
        .unwrap_or(p);
    }
    p
  }
  fn spawn(&mut self) {
    let Some((world, block)) = self.world() else {
      return;
    };
    let (start, gate, dir) = self.edge_points(world, 32.0 * self.scale);
    self.head = start;
    self.heading = dir;
    self.banks.fill((dir.x - dir.y).signum());
    self.velocity = Point::default();
    self.speed = 0.0;
    self.angular_speed = 0.0;
    self.trail.reset(start, dir, REST * self.scale);
    self.trail.follow(start, REST * self.scale, &mut self.nodes);
    let gate = self.safe_point(gate, world, self.head_block(block));
    self.state = Travel::Entering(gate);
    self.filtered_goal = Some(gate);
    self.activity = 0.0;
    self.phase = 0.0;
    self.idle_target = None;
    self.idle_age = 0.0;
    self.pause = 0.0;
    self.accumulator = 0.0;
  }
  fn idle_point(&mut self, world: Box2, block: Option<Box2>) -> Point {
    for _ in 0..32 {
      let p = Point::new(
        self.rng.random_range(world.left..world.right),
        self.rng.random_range(world.top..world.bottom),
      );
      if block.is_none_or(|b| !b.contains(p))
        && p.sub(self.head).norm() > 18.0 * self.scale
      {
        return p;
      }
    }
    self.safe_point(world.center(), world, block)
  }
  pub(super) fn advance(&mut self, elapsed: f32) {
    if self.world().is_none() {
      return;
    }
    self.accumulator += elapsed.clamp(0.0, 0.25);
    while self.accumulator >= DT {
      self.accumulator -= DT;
      self.tick();
    }
  }
  fn tick(&mut self) {
    let Some((world, block)) = self.world() else {
      return;
    };
    let obstacle = self.head_block(block);
    // The body and head can swim through the form's footprint. Rendering is
    // clipped there; no physical wall can inject a sharp lateral impulse.
    let (goal, stop) = match self.state {
      Travel::Entering(gate) => (gate, 3.0 * self.scale),
      Travel::Leaving(goal) => (goal, 0.8 * self.scale),
      Travel::Tracking => {
        self.idle_age += DT;
        if self.idle_age > 25.0 {
          let (goal, ..) = self
            .edge_points(world, (SEGMENTS as f32 * REST + 40.0) * self.scale);
          self.state = Travel::Leaving(goal);
          (goal, 0.8 * self.scale)
        } else {
          let target = match self.idle_target {
            Some(target) => target,
            None => {
              let p = self.idle_point(world, obstacle);
              self.idle_target = Some(p);
              p
            },
          };
          (target, 3.0 * self.scale)
        }
      },
    };
    let prior_goal = self.filtered_goal.unwrap_or(goal);
    let mut destination =
      prior_goal.add(goal.sub(prior_goal).mul(1.0 - (-DT * 5.0).exp()));
    if destination.sub(goal).norm() < 0.025 * self.scale {
      destination = goal;
    }
    self.filtered_goal = Some(destination);
    let delta = destination.sub(self.head);
    let distance = delta.norm();
    let remaining = (distance - stop).max(0.0);
    let direction = delta.unit();
    let max_speed = MAX_SPEED * self.scale;
    let weave = (remaining / (65.0 * self.scale)).clamp(0.0, 1.0)
      * self.phase.sin()
      * 0.32;
    let course = if remaining < 0.08 * self.scale {
      self.heading
    } else {
      rotate(direction, weave)
    };
    let error = if course.norm() > 0.1 {
      angle_error(self.heading, course)
    } else {
      0.0
    };
    let desired_turn = (error * 4.0).clamp(-MAX_TURN_RATE, MAX_TURN_RATE);
    self.angular_speed =
      approach(self.angular_speed, desired_turn, ANGULAR_ACCEL * DT);
    if error.abs() < 0.0005 && self.angular_speed.abs() < 0.002 {
      self.angular_speed = 0.0;
    }
    self.heading = rotate(self.heading, self.angular_speed * DT).unit();
    // Movement is always along the actual physical heading. A reversal first
    // decelerates and banks, rather than snapping sideways or flipping a
    // sprite.
    // Keep swimming forward through a distant U-turn instead of folding
    // onto the preceding link. This floor fades away on slow, close arrivals.
    let turn_floor = 0.60 * (remaining / (45.0 * self.scale)).clamp(0.0, 1.0);
    let alignment =
      ((self.heading.dot(direction) + 0.14) / 1.14).clamp(turn_floor, 1.0);
    let accel = LINEAR_ACCEL * self.scale;
    let desired_speed = max_speed
      .min(remaining * 3.4)
      .min((2.0 * accel * remaining).sqrt())
      * alignment;
    self.speed = approach(self.speed, desired_speed, accel * DT);
    if remaining < 0.04 * self.scale && self.speed < 0.15 * self.scale {
      self.speed = 0.0;
    }
    let distance_step = (self.speed * DT).min(remaining);
    self.velocity = self.heading.mul(distance_step / DT);
    self.head = self.head.add(self.heading.mul(distance_step));
    let arrived = self.head.sub(goal).norm() <= stop + 0.07 * self.scale
      && destination.sub(goal).norm() < 0.04 * self.scale
      && self.speed <= 0.15 * self.scale;
    if arrived {
      match self.state {
        Travel::Entering(_) => {
          self.state = Travel::Tracking;
          self.idle_target = None;
        },
        Travel::Leaving(_) => {
          self.spawn();
          return;
        },
        Travel::Tracking => {
          self.pause += DT;
          if self.pause > 0.25 {
            self.idle_target = None;
            self.pause = 0.0;
          }
        },
      }
    } else {
      self.pause = 0.0;
    }
    let target_activity = (self.velocity.norm() / max_speed).clamp(0.0, 1.0);
    self.activity +=
      (target_activity - self.activity) * (1.0 - (-DT * 5.0).exp());
    if self.activity < 0.001 && target_activity == 0.0 {
      self.activity = 0.0;
    }
    self.whisker_phase = (self.whisker_phase
      + DT * (2.1 + self.activity * 1.8))
      .rem_euclid(std::f32::consts::TAU);
    self.phase = (self.phase + distance_step / (18.0 * self.scale))
      .rem_euclid(std::f32::consts::TAU);
    self
      .trail
      .follow(self.head, REST * self.scale, &mut self.nodes);
    self.banks[0] = bank(self.banks[0], self.heading);
    for (i, pair) in self.nodes.windows(2).enumerate() {
      self.banks[i + 1] = bank(self.banks[i + 1], pair[0].sub(pair[1]).unit());
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn mirrors_on_both_axes_without_chattering_at_diagonals() {
    for axis in [Point::new(1.0, 0.0), Point::new(0.0, -1.0)] {
      let mut roll = 1.0;
      for _ in 0..24 {
        roll = bank(roll, axis.mul(-1.0));
      }
      assert_eq!(roll, -1.0);
      assert_eq!(bank(roll, Point::new(0.72, 0.69)), -1.0);
      for _ in 0..24 {
        roll = bank(roll, axis);
      }
      assert_eq!(roll, 1.0);
    }
  }

  fn motion() -> Motion {
    let mut m = Motion::with_rng(StdRng::seed_from_u64(42));
    m.set_layout(Rect::new(0, 1, 120, 38), Rect::new(25, 15, 70, 9));
    m
  }
  fn run(m: &mut Motion, seconds: f32) {
    for _ in 0..(seconds / DT).ceil() as usize {
      m.tick();
    }
  }

  #[test]
  fn starts_offscreen_and_new_entry_differs() {
    let mut m = motion();
    let world = m.world().unwrap().0;
    assert!(!world.contains(m.head));
    let old = m.last_edge;
    m.spawn();
    assert!(!world.contains(m.head));
    assert_ne!(old, m.last_edge);
  }

  #[test]
  fn roaming_has_bounded_turns_and_no_position_jumps() {
    let mut m = motion();
    run(&mut m, 3.0);
    let mut max_turn = 0.0_f32;
    let mut max_step = 0.0_f32;
    let mut max_tail_step = 0.0_f32;
    let mut max_angular_accel = 0.0_f32;
    for _ in 0..1800 {
      let old = m.head;
      let heading = m.heading;
      let tail = m.nodes[SEGMENTS];
      let angular = m.angular_speed;
      m.tick();
      max_turn = max_turn.max(angle_error(heading, m.heading).abs());
      max_step = max_step.max(m.head.sub(old).norm());
      max_tail_step = max_tail_step.max(m.nodes[SEGMENTS].sub(tail).norm());
      max_angular_accel =
        max_angular_accel.max((m.angular_speed - angular).abs() / DT);
      assert!(m.nodes.iter().all(|p| p.x.is_finite() && p.y.is_finite()));
    }
    assert!(
      max_turn <= MAX_TURN_RATE * DT + 0.001,
      "angular step {max_turn}"
    );
    assert!(
      max_angular_accel <= ANGULAR_ACCEL + 0.01,
      "angular acceleration {max_angular_accel}"
    );
    assert!(
      max_step <= MAX_SPEED * m.scale * DT + 0.001,
      "head step {max_step}"
    );
    assert!(
      max_tail_step <= MAX_SPEED * m.scale * DT + 0.025,
      "tail step {max_tail_step}"
    );
  }

  #[test]
  fn full_length_follows_a_self_crossing_route() {
    let step = 1.0;
    let mut trail = Trail::new();
    let root = Point::new(0.0, 0.0);
    trail.reset(root, Point::new(1.0, 0.0), step);
    let mut nodes = [Point::default(); SEGMENTS + 1];
    let mut head = root;
    for dir in [
      Point::new(1.0, 0.0),
      Point::new(0.0, 1.0),
      Point::new(-1.0, 0.0),
      Point::new(0.0, -1.0),
    ] {
      for _ in 0..4 {
        head = head.add(dir);
        trail.follow(head, step, &mut nodes);
      }
    }
    assert!(
      nodes[16].sub(nodes[0]).norm() < 0.001,
      "the body may cross its own head"
    );
    assert_eq!(SEGMENTS, 80);
    let length: f32 = nodes.windows(2).map(|p| p[1].sub(p[0]).norm()).sum();
    assert!((length - SEGMENTS as f32).abs() < 0.001, "length {length}");
  }

  #[test]
  fn eventually_leaves_and_reenters() {
    let mut m = motion();
    let mut leaving = false;
    let mut reentered = false;
    for _ in 0..(100.0 / DT) as usize {
      m.tick();
      if matches!(m.state, Travel::Leaving(_)) {
        leaving = true;
      }
      if leaving && matches!(m.state, Travel::Entering(_)) {
        reentered = true;
        break;
      }
    }
    assert!(reentered, "idle dragon should leave and reenter");
  }
}
