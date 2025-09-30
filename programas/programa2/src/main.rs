fn main() {
    let valor = 40;
    let nombre_variable = valor;
    let mut y = 10;
    println!("El valor de y es: {}", y);
    y = 20; // Válido
    println!("El valor de y es: {}", y);
    let z: i32 = 42; // z es de tipo i32 (corregido)
    println!("El valor de z es: {}", z);
    let x = 5;
    //x = 10; // Error: x es immutable
    let x = 5;
    println!("El valor de x es: {}", x);
    let x = x + 1; // Nueva variable x
    println!("El valor de x es: {}", x);
    let x = "Hola"; // Cambiar el tipo de x
    println!("El valor de x es: {}", x);
    const PI: f64 = 3.1416;
    
    println!("Hello, world!");
}