struct Task {
	id: u32,
	title: String,
	done: bool,
}

fn print_title(task: &Task) {
	println!("Title: {}", task.title)
}

#[derive(Debug)]
struct User {
	username: String,
	age: u8,
	active: bool,
}

impl User {
	fn new(username: &str, age: u8) -> Self {
		Self {
			username: username.to_string(),
			age,
			active: true,
		}
	}
	fn describe(&self) -> String {
		format!("{} active: {}", self.username, self.active)
	}
}

pub fn structuras() {
	let mut first: Task = Task {
		id: 1,
		title: "Learn_axum".to_string(),
		done: false,
	};

	println!(
		"Id: {} Title: {} Done: {}",
		first.id, first.title, first.done
	);

	first.done = true;

	println!(
		"Id: {} Title: {} Done: {}",
		first.id, first.title, first.done
	);

	print_title(&first);
	print_title(&first);

	let maybe_title: Option<String> = Some("Buy milk".to_string());

	match maybe_title {
		Some(t) => println!("Title: {}", t),
		None => println!("No title was given"),
	}

	let parse: Result<u32, _> = "42".parse::<u32>();
	match parse {
		Ok(n) => println!("{}", n),
		Err(e) => println!("{}", e),
	}

	// structs
	let user1 = User {
		username: "pepe".to_string(),
		age: 22,
		active: true,
	};
	println!(
		"username: {} age: {} active: {}",
		user1.username, user1.age, user1.active
	);

	println!("{}", user1.describe());

	let user2 = User::new("pepe", 21);
	println!("{}", user2.describe());
}
