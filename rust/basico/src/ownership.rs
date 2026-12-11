pub fn owner() {
	// ownership
	let s1 = String::from("Hello"); // propietario
	// let s2 = s1; // mueve el propietario a s2
	let s2 = s1.clone();
	println!("{} {}", s1, s2);

	let x = 5; // i32 implementa Copy
	let y = x; // se COPIA, x sigue válido
	println!("{} {}", x, y); // ✅ OK

	// borrowing
	let len = calculate_length(&s1);
	println!("Frase: {} tiene tamaño de: {}", s1, len);
	let mut s3 = String::from("Hola,");
	agregar(&mut s3);
	println!("{}", s3);

	// shadowing
	let z = 5;
	let z = z + 1; // nueva variable x = 6
	let z = z * 2; // nueva variable x = 12
	println!("{}", z); // 12

	// let mut s = String::from("hola");
	// let _r1 = &s;
	// let _r2 = &s;
	// let r3 = &mut s; // ❌ Error: ya hay referencias inmutables activas

	// let mut s = String::from("hola");
	// let r1 = &mut s;
	// let r2 = &mut s; // ❌ solo una referencia mutable
}

fn calculate_length(s: &String) -> usize {
	// toma prestado
	s.len()
}

fn agregar(s: &mut String) {
	// referencia mutable
	s.push_str(" mundo");
}
