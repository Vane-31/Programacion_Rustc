fn main() {
    let entero: i32 = 42;
    let flotante: f64 = 3.14;
    let booleano: bool = true;
    let caracter: char = 'a';
    let tupla: (i32, f64, char) = (42, 3.14, 'a');
    let array: [i32; 3] = [1, 5, 20];

    println!("Entero: {}", entero);
    println!("Flotante: {}", flotante);
    println!("Booleano: {}", booleano);
    println!("Caracter: {}", caracter);
    
    // Para tuplas necesitas {:?} para debug printing
    println!("La tupla es: {:?}", tupla);
    println!("Tupla: ({}, {}, {})", tupla.0, tupla.1, tupla.2);

    // Para arrays también necesitas {:?}
    println!("El array es: {:?}", array);
    println!("Array: [{}, {}, {}]", array[0], array[1], array[2]);
}