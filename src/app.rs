use std::{
  rc::Rc,
  sync::{Arc, mpsc},
};

use crate::{handler::HandlerManager, listener::Message, widget::widget::Widget};

pub struct App {
  rx: mpsc::Receiver<Message>,
  fps: f32,
  handler_manager: HandlerManager,
  widgets: Vec<Rc<dyn Widget>>,
}

impl App {
  pub fn new(
    rx: mpsc::Receiver<Message>,
    fps: f32,
    handler_manager: HandlerManager,
    widgets: Vec<Rc<dyn Widget>>,
  ) -> Self {
    Self {
      rx,
      fps,
      handler_manager,
      widgets,
    }
  }
}

impl eframe::App for App {
  fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
    [0.0, 0.0, 0.0, 0.0]
  }

  fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
    let now = std::time::Instant::now();

    for Message {
      pressed,
      key_code,
      timestamp,
    } in self.rx.try_iter()
    {
      self.handler_manager.dispatch(key_code, pressed, timestamp, now);
    }

    for widget in &self.widgets {
      widget.render(ctx, now);
    }

    ctx.request_repaint_after(std::time::Duration::from_secs_f32(1.0 / self.fps));
  }
}
