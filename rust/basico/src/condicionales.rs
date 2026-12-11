pub fn conditions() {
	let mut z = 0.155;
	println!("{}", z);
	z = 0.255;
	println!("{}", z);

	let conf = true;
	if conf {
		println!("jojos");
	}

	let condition = true;

	let number = if condition { 5 } else { 6 };

	println!("The value of number is: {number}");

	let mut counter = 0;

	let result = loop {
		counter += 1;

		if counter == 10 {
			break counter * 2;
		}
	};

	println!("The result is {result}");
}
