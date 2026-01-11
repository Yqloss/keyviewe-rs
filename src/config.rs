use std::collections::HashMap;

use serde::Deserialize;

mod defaults {
  pub fn f32_0() -> f32 {
    0.0
  }

  pub fn f32_1() -> f32 {
    1.0
  }

  pub fn f32_60() -> f32 {
    60.0
  }

  pub fn bool_false() -> bool {
    false
  }
  
  pub fn i32_0() -> i32 {
    0
  }
  
  pub fn option_none<T>() -> Option<T> {
    None
  }

  pub fn color_transparent() -> (u8, u8, u8, u8) {
    (0, 0, 0, 0)
  }
  
  pub fn condition_true() -> (bool, u16) {
    (false, 0)
  }
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum WidgetConfig {
  Rectangle {
    #[serde(default = "defaults::i32_0")]
    layer: i32,
    pos: (f32, f32),
    size: (f32, f32),
    fill_color: (u8, u8, u8, u8),
    #[serde(default = "defaults::color_transparent")]
    border_color: (u8, u8, u8, u8),
    #[serde(default = "defaults::f32_0")]
    radius: f32,
    #[serde(default = "defaults::f32_0")]
    border_width: f32,
    #[serde(default = "defaults::condition_true")]
    condition: (bool, u16)
  },
  
  Text {
    #[serde(default = "defaults::i32_0")]
    layer: i32,
    pos: (f32, f32),
    size: (f32, f32),
    text: String,
    color: (u8, u8, u8, u8),
    #[serde(default = "defaults::condition_true")]
    condition: (bool, u16)
  },

  Rain {
    #[serde(default = "defaults::i32_0")]
    layer: i32,
    pos: (f32, f32),
    size: (f32, f32),
    fill_color: (u8, u8, u8, u8),
    #[serde(default = "defaults::color_transparent")]
    border_color: (u8, u8, u8, u8),
    #[serde(default = "defaults::f32_0")]
    radius: f32,
    #[serde(default = "defaults::f32_0")]
    border_width: f32,
    speed: f32,
    key: u16,
    #[serde(default = "defaults::option_none")]
    condition: Option<bool>
  }
}

#[derive(Deserialize)]
pub struct Config {
  pub device: String,
  #[serde(default)]
  pub counter: Option<String>,
  #[serde(default = "defaults::f32_1")]
  pub scale: f32,
  #[serde(default = "defaults::f32_60")]
  pub fps: f32,
  pub size: (f32, f32),
  #[serde(default = "defaults::bool_false")]
  pub debug: bool,
  pub widgets: Vec<WidgetConfig>,
}

impl Config {
  pub fn load(path: &str) -> anyhow::Result<Self> {
    let content = std::fs::read_to_string(path)?;
    let config: Config = toml::from_str(&content)?;
    Ok(config)
  }
}
