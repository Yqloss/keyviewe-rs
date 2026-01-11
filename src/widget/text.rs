use std::sync::atomic::AtomicBool;

use crate::{handler::Handler, widget::widget::{Widget, generate_id}};

pub struct Text {
  id: egui::Id,
  layer: egui::Order,
  pos: egui::Pos2,
  size: egui::Vec2,
  text: String,
  color: egui::Color32,
  require_pressed: bool,
  pressed: AtomicBool,
}

impl Text {
  pub fn new(layer: egui::Order, pos: egui::Pos2, size: egui::Vec2, text: String, color: egui::Color32, require_pressed: bool) -> Self {
    Self {
      id: generate_id(),
      layer,
      pos,
      size,
      text,
      color,
      require_pressed,
      pressed: AtomicBool::new(false),
    }
  }

  fn get_font_id(&self, ctx: &egui::Context) -> egui::FontId {
    const SIZE: f32 = 120.0;
    let font = egui::FontId::proportional(SIZE);
    let galley =
      ctx.fonts_mut(|fonts| fonts.layout_no_wrap(self.text.clone(), font, egui::Color32::WHITE));
    let scale = (self.size.x / galley.size().x).min(self.size.y / galley.size().y);
    egui::FontId::proportional(SIZE * scale)
  }
}

impl Handler for Text {
  fn handle(&self, pressed: bool, _timestamp: std::time::Instant, _now: std::time::Instant) {
    self.pressed.store(pressed, std::sync::atomic::Ordering::Relaxed);
  }
}

impl Widget for Text {
  fn render(&self, ctx: &egui::Context, _now: std::time::Instant) {
    if self.require_pressed != self.pressed.load(std::sync::atomic::Ordering::Relaxed) {
      return;
    }

    let center = self.pos + self.size / 2.0;
    let font_id = self.get_font_id(ctx);

    ctx
      .layer_painter(egui::LayerId::new(self.layer, self.id))
      .text(
        center,
        egui::Align2::CENTER_CENTER,
        &self.text,
        font_id,
        self.color,
      );
  }
}
