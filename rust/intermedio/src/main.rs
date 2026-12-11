mod advanced_traits;
mod error_handling;
mod file_i_o;
mod iteradores_closures;
mod lifetimes;
mod smart_pointers;

// fn main() -> Result<(), error_handling::ConfigError> {
fn main() {
	iteradores_closures::iteradores();

	lifetimes::lifetimes();

	smart_pointers::smart();

	advanced_traits::advanced();

	if let Err(e) = error_handling::error() {
		eprintln!("Ups, algo falló: {}", e);
	}

	if let Err(e) = file_i_o::files() {
		eprintln!("algo fallo el file i/o, {}", e);
	}
}
