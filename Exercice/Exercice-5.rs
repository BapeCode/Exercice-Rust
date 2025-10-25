// Exerice 5 : Gérer les objects et les structures
use std::io;

struct User {
    name: String,
    email: String,
    age: i8,
    phone: i64,
}

impl User {
    fn new(name: &str, email: &str, age: i8, phone: i64) -> Self {
        Self {
            name: name.to_string(),
            email: email.to_string(),
            age: age,
            phone: phone,
        }
    }

    fn birthday(&mut self) {
        self.age += 1;
    }

    fn is_adult(&self) -> bool {
        return self.age >= 18;
    }

    fn display(&self) {
        println!("Nom   : {}", self.name);
        println!("Email : {}", self.email);
        println!("Âge   : {} ans", self.age);
        println!("Téléphone   : {}", self.phone);
        println!("")
    }
}

fn main() {
    let users = vec![
        User::new("Mathieu", "mathieu@gmail.com", 21, 555111),
        User::new("Nicolas", "nicolas@gmail.com", 17, 555222),
        User::new("Sarah", "sarah@gmail.com", 23, 555333),
    ];
    let mut input = String::new();
    let mut found: bool = false;

    println!("Quel utilisateur cherchez-vous ?");

    io::stdin()
        .read_line(&mut input)
        .expect("Erreur de lecture");
    let user_search: String = input.trim();

    for user in &users {
        if user.name == user_search {
            user.display();
            found = true;
            break;
        }
    }

    if (!found) {
        println!("Aucune personne trouver")
    }
}
