use std::{
  cell::{Cell, RefCell},
  collections::VecDeque,
  sync::atomic::{AtomicBool, Ordering},
};

use crate::{
  handler::Handler,
  widget::widget::{Widget, generate_id},
};

struct Event {
  id: egui::Id,
  timestamp: std::time::Instant,
}

pub struct Rain {
  id: Cell<egui::Id>,
  layer: egui::Order,
  pos: egui::Pos2,
  size: egui::Vec2,
  fill_color: egui::Color32,
  border_color: egui::Color32,
  radius: f32,
  border_width: f32,
  speed: f32,
  require_pressed: Option<bool>,
  pressed: AtomicBool,
  events: RefCell<Vec<Event>>,
}

impl Rain {
  pub fn new(
    layer: egui::Order,
    pos: egui::Pos2,
    size: egui::Vec2,
    fill_color: egui::Color32,
    border_color: egui::Color32,
    radius: f32,
    border_width: f32,
    speed: f32,
    require_pressed: Option<bool>,
  ) -> Self {
    Self {
      id: Cell::new(generate_id()),
      layer,
      pos,
      size,
      fill_color,
      border_color,
      radius,
      border_width,
      speed,
      require_pressed,
      pressed: AtomicBool::new(false),
      events: RefCell::new(Vec::new()),
    }
  }

  fn render_segment(&self, ctx: &egui::Context, id: egui::Id, pos: egui::Pos2, size: egui::Vec2) {
    let rect = egui::Rect::from_min_size(pos, size);
    ctx
      .layer_painter(egui::LayerId::new(self.layer, id))
      .rect(
        rect,
        self.radius,
        self.fill_color,
        egui::Stroke::new(self.border_width, self.border_color),
        egui::StrokeKind::Inside,
      );
  }

  fn update_segments(&self, now: std::time::Instant) -> Vec<(egui::Id, egui::Pos2, egui::Vec2)> {
    let mut pressed = self.pressed.load(Ordering::Relaxed);
    let mut last_y = self.size.y;
    let mut last_id = self.id.get();
    let mut segments = vec![];

    self.events.borrow_mut().retain(|event| {
      let elapsed = now.duration_since(event.timestamp).as_secs_f32();
      let y_offset = elapsed * self.speed;
      y_offset < self.size.y
    });

    let make_segment = |id, last_y, y| {
      (
        id,
        egui::Pos2::new(self.pos.x, self.pos.y + y),
        egui::Vec2::new(self.size.x, last_y - y),
      )
    };

    for event in self.events.borrow().iter().rev() {
      let elapsed = now.duration_since(event.timestamp).as_secs_f32();
      let y = self.size.y - elapsed * self.speed;
      if pressed {
        segments.push(make_segment(last_id, last_y, y))
      }
      pressed = !pressed;
      last_y = y;
      last_id = event.id;
    }

    if pressed {
      segments.push(make_segment(last_id, last_y, 0.0))
    }

    segments
  }
}

impl Handler for Rain {
  fn handle(&self, pressed: bool, timestamp: std::time::Instant, _now: std::time::Instant) {
    let last_pressed = self.pressed.swap(pressed, Ordering::Relaxed);
    if last_pressed != pressed {
      let id = self.id.replace(generate_id());
      self.events.borrow_mut().push(Event { id, timestamp });
    }
  }
}

impl Widget for Rain {
  fn render(&self, ctx: &egui::Context, now: std::time::Instant) {
    let segments = self.update_segments(now);

    if let Some(require) = self.require_pressed {
      if require != self.pressed.load(Ordering::Relaxed) {
        return;
      }
    }

    for (id, pos, size) in segments {
      self.render_segment(ctx, id, pos, size);
    }
  }
}
