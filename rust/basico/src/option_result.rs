pub fn options_results() {
	// Option
	let result = find_user(1);

	match result {
		Some(user) => println!("{}", user),
		None => println!("not found"),
	}

	// Result
	match divide(10.0, 2.0) {
		Ok(v) => println!("{}", v),
		Err(e) => println!("{}", e),
	}

	let zz = divide(50.55, 0.0);
	match zz {
		Ok(v) => println!("{v}"),
		Err(e) => println!("{e}"),
	}
}

// option
fn find_user(id: u32) -> Option<String> {
	if id == 1 {
		Some("user 1".to_string())
	} else {
		None
	}
}

// result
fn divide(a: f64, b: f64) -> Result<f64, String> {
	if b == 0.0 {
		Err("not divide by 0".to_string())
	} else {
		Ok(a / b)
	}
}
