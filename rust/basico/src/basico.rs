use std::collections::HashMap;

pub fn conceptos_basicos() {
	let num: u8 = 5;
	println!("{}", num);

	let r = libcore::add(2, 3);
	println!("2 + 3: {}", r);

	// vectores
	let mut scores: Vec<i32> = Vec::new();
	scores.push(60);
	println!("{:?}", scores);
	scores.push(70);
	scores.push(80);
	scores.push(90);

	for score in &scores {
		println!("{}", score);
	}

	println!("first score: {}", scores[0]);

	// hashmap
	let mut ages: HashMap<String, u32> = HashMap::new();

	ages.insert("codynn".to_string(), 22);
	ages.insert("olo".to_string(), 25);

	if let Some(age) = ages.get("codyyn") {
		println!("codynn is {}", age);
	}

	for (name, age) in &ages {
		println!("{} is {}", name, age);
	}

	fn largest(list: &[i32]) -> i32 {
		let mut largest = list[0];

		for &item in list {
			if item > largest {
				largest = item;
			}
		}
		largest
	}

	let numbers = vec![10, 25, 3, 4, 65];
	println!("largest: {}", largest(&numbers));
}
