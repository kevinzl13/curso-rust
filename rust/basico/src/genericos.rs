fn largest<T: PartialOrd + Copy>(list: &[T]) -> T {
	let mut largest = list[0];

	for &item in list {
		if item > largest {
			largest = item
		}
	}

	largest
}

pub fn genericos() {
	let numbers = vec![10, 2, 4, 141, 200];
	println!("largest: {}", largest(&numbers));

	let numbers = vec!['a', 'b', 'c', 'd'];
	println!("largest: {}", largest(&numbers));

	let numbers = vec![10.64, 58.65, 78.10];
	println!("largest: {}", largest(&numbers));
}
