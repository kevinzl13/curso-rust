mod config_io;
mod errors;
mod models;

use errors::ConfigMasterError;

fn main() -> Result<(), ConfigMasterError> {
	let base_dir = env!("CARGO_MANIFEST_DIR");
	let path = std::path::Path::new(base_dir)
		.join("config")
		.join("settings.json");

	let args: Vec<String> = std::env::args().collect();

	let mut config = config_io::load(&path)?;

	match args.get(1).map(|s| s.as_str()) {
		// get
		// get theme/max_items
		Some("get") => match args.get(2).map(|s| s.as_str()) {
			Some("theme") => println!("{}", config.theme),
			Some("max_items") => println!("{}", config.max_items),
			_ => println!("campo desconocido"),
		},
		// set
		// set field value
		// set theme dark
		Some("set") => {
			if let (Some(field), Some(value)) = (args.get(2), args.get(3)) {
				match field.as_str() {
					"theme" => config.theme = value.clone(),
					"max_items" | "items" => {
						config.max_items = value.parse().unwrap_or(config.max_items)
					}
					_ => {}
				}
				config_io::save(&path, &config)?;
			}
		}
		_ => println!("uso: configmaster <get|set> <field> [value]"),
	}

	Ok(())
}
