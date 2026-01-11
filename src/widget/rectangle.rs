use std::sync::atomic::{AtomicBool, Ordering};

use crate::{handler::Handler, widget::widget::{Widget, generate_id}};

pub struct Rectangle {
  id: egui::Id,
  layer: egui::Order,
  pos: egui::Pos2,
  size: egui::Vec2,
  fill_color: egui::Color32,
  border_color: egui::Color32,
  radius: f32,
  border_width: f32,
  require_pressed: bool,
  pressed: AtomicBool,
}

impl Rectangle {
  pub fn new(
    layer: egui::Order,
    pos: egui::Pos2,
    size: egui::Vec2,
    fill_color: egui::Color32,
    border_color: egui::Color32,
    radius: f32,
    border_width: f32,
    require_pressed: bool,
  ) -> Self {
    Self {
      id: generate_id(),
      layer,
      pos,
      size,
      fill_color,
      border_color,
      radius,
      border_width,
      require_pressed,
      pressed: AtomicBool::new(false),
    }
  }
}

impl Handler for Rectangle {
  fn handle(&self, pressed: bool, _timestamp: std::time::Instant, _now: std::time::Instant) {
    self.pressed.store(pressed, Ordering::Relaxed);
  }
}

impl Widget for Rectangle {
  fn render(&self, ctx: &egui::Context, _now: std::time::Instant) {
    if self.require_pressed != self.pressed.load(Ordering::Relaxed) {
      return;
    }

    let rect = egui::Rect::from_min_size(self.pos, self.size);
    ctx
      .layer_painter(egui::LayerId::new(self.layer, self.id))
      .rect(
        rect,
        self.radius,
        self.fill_color,
        egui::Stroke::new(self.border_width, self.border_color),
        egui::StrokeKind::Inside
      );
  }
}
