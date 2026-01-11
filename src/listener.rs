use std::sync::mpsc;

pub struct Message {
  pub pressed: bool,
  pub key_code: u16,
  pub timestamp: std::time::Instant,
}

pub fn listen_keys(
  tx: &mpsc::Sender<Message>,
  path: &str,
  debug: bool,
) -> anyhow::Result<()> {
  let mut device = evdev::Device::open(path)?;
  loop {
    for event in device.fetch_events()? {
      match event.destructure() {
        evdev::EventSummary::Key(_, evdev::KeyCode(key_code), 1) => {
          tx.send(Message {
            pressed: true,
            key_code,
            timestamp: std::time::Instant::now(),
          })?;
          if debug {
            println!("key {} pressed", key_code);
          }
        }

        evdev::EventSummary::Key(_, evdev::KeyCode(key_code), 0) => {
          tx.send(Message {
            pressed: false,
            key_code,
            timestamp: std::time::Instant::now(),
          })?;
          if debug {
            println!("key {} released", key_code);
          }
        }

        _ => {}
      }
    }
  }
}
