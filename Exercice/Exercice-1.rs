// Exercice 1 : Demandez son nom dans le terminal et renvoie en te saluant.

use std::io;
fn main() {
    let mut input = String::new();
    println!("Comment t'appelles-tu ? ");
    io::stdin()
        .read_line(&mut input)
        .expect("Erreur de lecture");
    let name: String = input.trim().parse().expect("Ce n'est pas un character.");
    input.clear();
    println!("Bonjour {name} !")
}
