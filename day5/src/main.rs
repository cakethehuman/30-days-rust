#[derive(Debug)]
struct Point<T, U> {
    x: T,
    y: U,
}

fn main() {
    let p = Point { x: 5, y: 4.0 };

    println!("x is {}, y is {}", p.x, p.y); // x is 5, y is 4
    println!("{:?}", p); // Point { x: 5, y: 4.0 }
}
