pub fn lifetimes() {
	let result = longest("juan", "pablo");
	println!("{}", result);

	let owner = String::from("configmaster");
	let cfg = Config { name: &owner };

	println!("{}", cfg.name);

	// --- Ejemplo de `first` ---
	let numeros = vec![10, 20, 30, 40];
	let primero = first(&numeros);
	println!("El primer número es: {}", primero);

	// --- Ejemplo de `Libro` ---
	// Los strings literales tienen lifetime 'static,
	// pero podrían venir de un String que vive en main
	let titulo = String::from("Cien años de soledad");
	let autor = String::from("Gabriel García Márquez");

	let libro = Libro {
		titulo: &titulo,
		autor: &autor,
	};

	println!("Título: {}", libro.titulo());
	println!("Autor:  {}", libro.autor());

	// `libro` no puede sobrevivir a `titulo` ni a `autor`
	// Si borraras `titulo` o `autor` antes, el compilador fallaría
}

fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
	if a.len() > b.len() { a } else { b }
}

struct Config<'a> {
	name: &'a str,
}

fn first<'a>(v: &'a [i32]) -> &'a i32 {
	&v[0]
}

struct Libro<'a> {
	titulo: &'a str,
	autor: &'a str,
}

impl<'a> Libro<'a> {
	fn titulo(&self) -> &'a str {
		self.titulo
	}

	fn autor(&self) -> &'a str {
		self.autor
	}
}
