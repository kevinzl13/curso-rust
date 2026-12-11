use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Serialize, Deserialize, Debug)]
struct Settings {
	theme: String,
	max_items: u32,
}

pub fn files() -> Result<(), Box<dyn std::error::Error>> {
	// usar si esta en la raiz de un proyecto y no workspace o la carpeta/archivo esta en la raiz del workspace
	// let path = Path::new("config").join("settings.json");

	let base_dir = env!("CARGO_MANIFEST_DIR"); // -> /home/kevin/Escritorio/dev/programming/rust/curso/intermedio
	let base_dir_path = env!("CARGO_MANIFEST_PATH"); // -> /home/kevin/Escritorio/dev/programming/rust/curso/intermedio/Cargo.toml
	println!("{}\n{}", &base_dir, &base_dir_path);

	// usar si se usa workspace cargo CARGO_MANIFEST_DIR
	let path = Path::new(base_dir).join("config").join("settings.json");

	let contents = fs::read_to_string(&path)?;

	let mut settings: Settings = serde_json::from_str(&contents)?;
	settings.max_items = 100;

	let updated = serde_json::to_string_pretty(&settings)?;
	fs::write(&path, updated)?;

	Ok(())
}
