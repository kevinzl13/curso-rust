use std::f64::consts::PI;

enum Semaforo {
	Red,
	Yellow,
	Green,
}

enum Mensaje {
	Salir,
	Escribir(String),
	Mover { x: i32, y: i32 },
}

enum Shape {
	Circle(f64),
	Rectangle(f64, f64),
}

fn area(shape: &Shape) -> f64 {
	match shape {
		Shape::Circle(r) => PI * r * r,
		Shape::Rectangle(width, height) => width * height,
		// _ => 0.0, // el resto que no coincida
	}
}

pub fn enums() {
	// enums
	let luz = Semaforo::Red;

	match luz {
		Semaforo::Red => println!("Stop"),
		Semaforo::Yellow => println!("Slow Down"),
		Semaforo::Green => println!("Go"),
	}

	let msg = Mensaje::Escribir("cuchau".to_string());

	match msg {
		Mensaje::Escribir(msg) => println!("{}", msg),
		Mensaje::Mover { x, y } => println!("{} {}", x, y),
		Mensaje::Salir => println!("salir"),
	}

	let c = Shape::Circle(6.4);
	let r = Shape::Rectangle(6.8, 7.3);
	println!("{:.2}", area(&c));
	println!("{:>10.2}", area(&r));
}
