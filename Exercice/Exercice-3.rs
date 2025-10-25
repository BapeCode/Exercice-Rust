// Exercice 3 : Faire une boucle, la stoper au nombre 5 et break la boucle quand ca arrive à 9.
use std::io;

fn main() {
    let mut input = String::new();

    println!("Choisi ta range maxium : ");
    io::stdin()
        .read_line(&mut input)
        .expect("Erreur de communication");

    let range: i32 = input.trim().parse().expect("Une erreur est survenu");

    for i in 1..range {
        if i == 5 {
            continue;
        };

        println!("Nombre : {i}");

        if i == 9 {
            println!("fin du programme ! ");
            break;
        }
    }
}
