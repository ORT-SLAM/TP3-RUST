use std::f64::consts::PI;

// Exercice 1 — Struct Circle avec area(), perimeter(), new()
struct Circle {
    radius: f64,
}

impl Circle {
    fn area(&self) -> f64 {
        PI * self.radius * self.radius
    }

    fn perimeter(&self) -> f64 {
        2.0 * PI * self.radius
    }

    fn new(radius: f64) -> Self {
        Self { radius }
    }
}

// Exercice 2 — Enum Shape avec area() pour chaque variante
enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
    Triangle(f64, f64, f64),
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(radius) => PI * radius * radius,
            Shape::Rectangle(width, height) => width * height,
            Shape::Triangle(a, b, c) => {
                let s = (a + b + c) / 2.0;
                (s * (s - a) * (s - b) * (s - c)).sqrt()
            }
        }
    }
}

// Exercice 3 — divide avec Option<f64>
fn divide(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 {
        None
    } else {
        Some(a / b)
    }
}

fn main() {
    // Exercice 1
    let circle = Circle::new(12.0);
    println!("Aire d'un Cercle: {}", circle.area());
    println!("Perimetre d'un Cercle: {}", circle.perimeter());

    // Exercice 2
    let shapes = [
        Shape::Circle(12.0),
        Shape::Rectangle(12.0, 12.0),
        Shape::Triangle(3.0, 4.0, 5.0),
    ];

    for shape in &shapes {
        match shape {
            Shape::Circle(_) => println!("Aire du Cercle: {}", shape.area()),
            Shape::Rectangle(_, _) => println!("Aire du Rectangle: {}", shape.area()),
            Shape::Triangle(_, _, _) => println!("Aire du Triangle: {}", shape.area()),
        }
    }

    // Exercice 3
    match divide(10.0, 3.0) {
        Some(result) => println!("10 / 3 = {result}"),
        None => println!("Division par zero !"),
    }

    match divide(10.0, 0.0) {
        Some(result) => println!("10 / 0 = {result}"),
        None => println!("Division par zero !"),
    }
}
