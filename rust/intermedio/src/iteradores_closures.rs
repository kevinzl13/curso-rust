pub fn iteradores() {
	// iteradores
	let prices = vec![3.50, 8.80, 12.25, 4.99, 6.00];

	let total: f64 = prices
		.iter()
		.filter(|p| **p > 5.0)
		.fold(0.0, |acc, p| acc + p);

	println!("total over $5: {}", total);

	let formatted: Vec<String> = prices.iter().map(|p| format!("${:.2}", p)).collect();

	println!("{:?}", formatted);

	//closures

	// leer la cadena / prestarlo

	let label = String::from("price report");

	let print_label = || println!("{}", label);

	print_label();

	// mutar la cadena / mutarlo

	let mut counter = 0;

	let mut increment = || {
		counter += 1;
		println!("counter: {}", counter)
	};

	increment();
	increment();

	// el closure necesita sobrevivir a la funcion actual
	// tomar la propiedad

	let data = String::from("one-time payload");

	let consume = move || data;
	let recovered = consume();

	println!("{}", recovered);
}
