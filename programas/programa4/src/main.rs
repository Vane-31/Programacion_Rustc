#[derive(Debug)]
struct Punto {
x: i32,
y: i32,
}
fn main() {
let p = Punto { x: 10, y: 20 };
println!("Punto: {:?}", p);
}