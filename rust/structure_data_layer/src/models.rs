use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Config {
	pub theme: String,
	pub max_items: u32,
	pub tags: Vec<String>,
}
