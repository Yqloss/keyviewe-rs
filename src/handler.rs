use std::{array, rc::Rc, sync::Arc};

pub trait Handler {
  fn handle(&self, pressed: bool, timestamp: std::time::Instant, now: std::time::Instant);
}

pub struct HandlerManager {
  handlers: Box<[Vec<Rc<dyn Handler>>; 65536]>,
}

impl HandlerManager {
  pub fn new() -> Self {
    Self {
      handlers: Box::new(array::from_fn(|_| vec![])),
    }
  }

  pub fn register_handler(&mut self, key_code: u16, handler: Rc<dyn Handler>) {
    self.handlers[key_code as usize].push(handler);
  }

  pub fn dispatch(&self, key_code: u16, pressed: bool, timestamp: std::time::Instant, now: std::time::Instant) {
    for handler in &self.handlers[key_code as usize] {
      handler.handle(pressed, timestamp, now);
    }
  }
}
