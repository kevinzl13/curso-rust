use std::cell::RefCell;
use std::rc::Rc;

enum List {
	Cons(i32, Box<List>),
	Nil,
}

pub fn smart() {
	let lista = List::Cons(
		1,
		Box::new(List::Cons(
			2,
			(Box::new(List::Cons(3, Box::new(List::Nil)))),
		)),
	);

	let mut current = &lista;

	loop {
		match current {
			List::Cons(value, next) => {
				println!("lista valores: {}", value);
				current = next;
			}
			List::Nil => break,
		}
	}

	// Rc<T> permite múltiples dueños de un mismo dato en un solo hilo
	let name = Rc::new(String::from("config"));
	let name2 = Rc::clone(&name);

	println!("count: {}", Rc::strong_count(&name));
	println!("count: {}", Rc::strong_count(&name2));

	// RefCell — Mutabilidad interior
	let count = RefCell::new(0);
	*count.borrow_mut() += 1;
	println!("count value: {}", count.borrow());

	let share = Rc::new(RefCell::new(Vec::<String>::new()));
	share.borrow_mut().push("item".to_string());
	println!("{:?}", share.borrow());
}
