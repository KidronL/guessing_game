use std::cmp::Ordering;
use std::io;
use rand::Rng;

fn main() {
    println!("Guess the number!");

    let secret_number = rand::thread_rng().gen_range(1..=100);

    //println!("The secret number is: {secret_number}");
    
    loop {
        println!("Please input your guess.");

        let mut guess = String::new(); // A mutable variable with an inferred type of string.

        io::stdin()
            .read_line(&mut guess) // An example of referencing and ownership. Guess is being borrowed from the inital declaration of guess with &
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        }; //Shadowing a variable and using a match statment to handle invalid input

        //println!("You guessed: {guess}");

        //Used match for modularty and ability to add additional arms in the future.
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            },
        }
    }

}
