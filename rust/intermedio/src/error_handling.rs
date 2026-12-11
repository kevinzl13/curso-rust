use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
	#[error("config file not found: {0}")]
	NotFound(#[from] std::io::Error),
	#[error("failed to parse config {0}")]
	ParseError(String),
}

fn load(path: &str) -> Result<String, ConfigError> {
	let contents = std::fs::read_to_string(path)?;

	Ok(contents)
}

#[derive(Serialize, Deserialize, Debug)]
struct Settings {
	theme: String,
	max_items: u32,
}

// pub fn error() -> Result<(), ConfigError> {
pub fn error() -> Result<(), serde_json::Error> {
	// if let Err(e) = load("random-not-existing-file") {
	// 	println!("{e}");
	// }

	let settings = Settings {
		theme: "dark".to_string(),
		max_items: 50,
	};

	let json = serde_json::to_string(&settings)?;
	println!("{}", json);

	let parsed: Settings = serde_json::from_str(&json)?;
	println!("{:?}", parsed);

	Ok(())
}
