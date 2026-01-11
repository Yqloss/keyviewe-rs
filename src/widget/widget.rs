use std::{rc::Rc, sync::Arc};

use crate::{config::WidgetConfig, handler::HandlerManager, widget::rectangle::Rectangle};

pub trait Widget {
  fn render(&self, ctx: &egui::Context, now: std::time::Instant);
}

pub fn generate_id() -> egui::Id {
  egui::Id::new(uuid::Uuid::new_v4())
}

fn layer_from_i32(layer: i32) -> egui::Order {
  match layer {
    0 => egui::Order::Background,
    1 => egui::Order::Middle,
    2 => egui::Order::Foreground,
    _ => egui::Order::Tooltip,
  }
}

pub fn parse_widget(
  scale: f32,
  config: WidgetConfig,
  handler_manager: &mut HandlerManager,
) -> Rc<dyn Widget> {
  match config {
    WidgetConfig::Rectangle {
      layer,
      pos,
      size,
      fill_color,
      border_color,
      radius,
      border_width,
      condition,
    } => {
      let rectangle = Rectangle::new(
        layer_from_i32(layer),
        egui::Pos2::new(pos.0 * scale, pos.1 * scale),
        egui::Vec2::new(size.0 * scale, size.1 * scale),
        egui::Color32::from_rgba_unmultiplied(
          fill_color.0,
          fill_color.1,
          fill_color.2,
          fill_color.3,
        ),
        egui::Color32::from_rgba_unmultiplied(
          border_color.0,
          border_color.1,
          border_color.2,
          border_color.3,
        ),
        radius * scale,
        border_width * scale,
        condition.0,
      );
      let rc = Rc::new(rectangle);
      handler_manager.register_handler(condition.1, rc.clone());
      rc
    }

    WidgetConfig::Text {
      layer,
      pos,
      size,
      text,
      color,
      condition,
    } => {
      let text_widget = crate::widget::text::Text::new(
        layer_from_i32(layer),
        egui::Pos2::new(pos.0 * scale, pos.1 * scale),
        egui::Vec2::new(size.0 * scale, size.1 * scale),
        text.clone(),
        egui::Color32::from_rgba_unmultiplied(color.0, color.1, color.2, color.3),
        condition.0,
      );
      let rc = Rc::new(text_widget);
      handler_manager.register_handler(condition.1, rc.clone());
      rc
    }

    WidgetConfig::Rain {
      layer,
      pos,
      size,
      fill_color,
      border_color,
      radius,
      border_width,
      speed,
      key,
      condition
    } => {
      let rain_widget = crate::widget::rain::Rain::new(
        layer_from_i32(layer),
        egui::Pos2::new(pos.0 * scale, pos.1 * scale),
        egui::Vec2::new(size.0 * scale, size.1 * scale),
        egui::Color32::from_rgba_unmultiplied(
          fill_color.0,
          fill_color.1,
          fill_color.2,
          fill_color.3,
        ),
        egui::Color32::from_rgba_unmultiplied(
          border_color.0,
          border_color.1,
          border_color.2,
          border_color.3,
        ),
        radius * scale,
        border_width * scale,
        speed * scale,
        condition,
      );
      let rc = Rc::new(rain_widget);
      handler_manager.register_handler(key, rc.clone());
      rc
    }
  }
}
