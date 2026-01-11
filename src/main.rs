use std::{
  rc::Rc,
  sync::{Arc, mpsc},
  thread,
};

use clap::Parser;

use crate::{
  config::Config,
  handler::HandlerManager,
  listener::listen_keys,
  widget::widget::{Widget, parse_widget},
};

pub mod app;
pub mod config;
pub mod handler;
pub mod listener;
pub mod widget;

#[derive(Parser)]
struct Args {
  #[arg(short, long)]
  config: String,
}

fn main() -> anyhow::Result<()> {
  let args = Args::parse();
  let mut handler_manager = HandlerManager::new();
  let config = Config::load(&args.config)?;

  let fps = config.fps;
  let scale = config.scale;
  let widgets: Vec<Rc<dyn Widget>> = config
    .widgets
    .into_iter()
    .map(|widget| parse_widget(scale, widget, &mut handler_manager))
    .collect();

  let (tx, rx) = mpsc::channel();

  let device = config.device.clone();
  let debug = config.debug;
  thread::spawn(move || {
    loop {
      let _ = listen_keys(&tx, &device, debug);
    }
  });

  eframe::run_native(
    "keyviewe-rs",
    eframe::NativeOptions {
      viewport: egui::ViewportBuilder::default()
        .with_inner_size([config.size.0 * config.scale, config.size.1 * config.scale]),
      ..Default::default()
    },
    Box::new(move |_| Ok(Box::new(app::App::new(rx, fps, handler_manager, widgets)))),
  )
  .map_err(|err| anyhow::format_err!("{}", err))?;

  Ok(())
}
