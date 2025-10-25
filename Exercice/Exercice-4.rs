// Exercice 4 : Faire un algorithme qui reconnait le chiffre le plus grand d'un vector.
use std::io;

fn main() {
    let mut numbers: Vec<i32> = vec![3, 6, 2, 8, 4, 10, 50, 2, 25];
    let mut input = String::new();
    let mut max = numbers[0];

    io::stdin()
        .read_line(&mut input)
        .expect("Erreur de lecture");

    let number: i32 = input.trim().parse().expect("Erreur de type");
    numbers.push(number);

    for i in &numbers {
        if *i > max {
            max = *i;
        }
    }
    println!("Le nombre le plus grand est {max}");

    for i in &numbers {
        println!("Nombre : {i}")
    }
}
