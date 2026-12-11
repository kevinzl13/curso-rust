mod basico;
mod condicionales;
mod enums;
mod genericos;
mod option_result;
mod ownership;
mod structs;
mod traits;

fn main() {
	basico::conceptos_basicos();

	condicionales::conditions();

	structs::structuras();

	enums::enums();

	option_result::options_results();

	ownership::owner();

	traits::traits();

	genericos::genericos();
}
