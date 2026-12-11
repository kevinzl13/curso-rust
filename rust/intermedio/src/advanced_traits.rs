use std::ops::Add;

#[derive(Clone, Copy)]
struct Money(f64);

trait Drawble {
	fn draw(&self) -> String;
	fn describe(&self) -> String {
		format!("this shape draws as: {}", self.draw())
	}
}

struct Circle;
struct Square;

impl Drawble for Circle {
	fn draw(&self) -> String {
		"o circle".to_string()
	}
}

impl Drawble for Square {
	fn draw(&self) -> String {
		"o square".to_string()
	}
}

fn render<T: Drawble>(item: &T) {
	println!("{}", item.draw())
}

impl Add for Money {
	type Output = Money;

	fn add(self, rhs: Self) -> Self::Output {
		Money(self.0 + rhs.0)
	}
}

pub fn advanced() {
	let shapes: Vec<Box<dyn Drawble>> = vec![Box::new(Circle), Box::new(Square)];

	for s in &shapes {
		println!("{}", s.draw());
		println!("{}", s.describe());
	}

	let c = Circle;
	render(&c);

	let price_a = Money(12.50);
	let price_b = Money(14.50);

	let total = price_a + price_b;
	println!("total ${:.2}", total.0);
}
