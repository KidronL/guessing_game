use std::cmp::Ordering;
use std::io;
use rand::Rng;

fn main() {
    let level = 1;
    println!("Guess the number!");
    game_loop(level);

    //Lives tracks the number of lives the player has based on the incorrect guesses
    let _lives = 3;
    
   

}

fn game_loop(lvl: i32) {
    println!("Level: {lvl}");

    let secret_number = rand::thread_rng().gen_range(1..=100);

     loop {
        println!("Please input your guess.");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a number :)"); 
                continue;
            },
        };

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
                game_loop(lvl + 1);
            },
        }
    }

}
