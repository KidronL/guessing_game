use std::cmp::Ordering;
use std::io;
use rand::Rng;

fn main() {
    println!("Guess the number!");

    let secret_number = rand::thread_rng().gen_range(1..=100);

    //uncomment the below code to test out new logic added
    //println!("The secret number is: {secret_number}");

    //Lives tracks the number of lives the player has based on the incorrect guesses
    let _lives = 3;
    
    loop {
        println!("Please input your guess.");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        }; //Shadowing a variable and using a match statment to handle invalid input

        //println!("You guessed: {guess}");

        //Used match for modularty and ability to add additional arms in the future.
        match guess.cmp(&secret_number) {
            Ordering::Less => {
                if guess + 10 >= secret_number {
                    println!("Too small")
                } else {
                    println!("Way too small!")
                }
            },
            Ordering::Greater => {
                if guess - 10 <= secret_number {
                    println!("Too big")
                } else {
                    println!("Way too big")
                }
            },
            Ordering::Equal => {
                println!("You win!");
                break;
            },
        }
    }

}
