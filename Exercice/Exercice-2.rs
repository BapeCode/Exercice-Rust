// Exercice 2 : Crée une calculette avec 2 entrées et une opération.

use std::io;

fn main() {
    let mut input = String::new();
    let mut input_2 = String::new();
    let mut operation = String::new();

    println!("Bonjour ! Choisi un nombre : ");

    io::stdin()
        .read_line(&mut input)
        .expect("Erreur de lecture");
    let first_number: i32 = input.trim().parse().expect("Ce n'est pas un nombre");

    println!(
        "Parfait ! Tu as choisi : {first_number} en premier nombre, choisi un deuxième nombre maintenant : "
    );

    io::stdin()
        .read_line(&mut input_2)
        .expect("Erreur de lecture");
    let second_number: i32 = input_2.trim().parse().expect("Ce n'est pas un nombre");

    println!("Que veux-tu faire ? Opération (1), Soustration (2), Multiplication (3)");

    io::stdin()
        .read_line(&mut operation)
        .expect("Erreur de lecture");

    let operation_final: i32 = operation.trim().parse().expect("Ce n'est pas un nombre");

    match calculator(first_number, second_number, operation_final) {
        Some(result) => println!("✅ Résultat : {result}"),
        None => println!("❌ Erreur : opération invalide ou division par zéro."),
    }
}

fn calculator(a: i32, b: i32, operator: i32) -> Option<i32> {
    let result = match operator {
        1 => Some(a + b),
        2 => Some(a - b),
        3 => Some(a * b),
        4 => {
            if b == 0 {
                None
            } else {
                Some(a / b)
            }
        }
        _ => None,
    };
    return result;
}
