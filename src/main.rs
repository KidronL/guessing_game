use std::cmp::Ordering;
use std::io;
use rand::Rng;

fn main() {
    let level = 1;
    let upper_limit = 100;
    println!("Guess the number!\n");
    game_loop(level, upper_limit);
}

enum Input {
    Guess(u32),
    Exit,
    Invalid,
}

fn parse_input(raw: &str) -> Input {
    let raw = raw.trim();

    if raw.eq_ignore_ascii_case("q") || raw.eq_ignore_ascii_case("quit") {
        return Input::Exit;
    }

    match raw.parse() {
        Ok(num) => Input::Guess(num),
        Err(_) => Input::Invalid,
    }
}

fn game_loop(lvl: i32, upr: u32) {
    println!("Level: {lvl}");
    println!("Upper Limit: {upr}\n");

    let secret_number = rand::thread_rng().gen_range(1..=upr);
    let mut lives = 3;

     loop {
        println!("Please input your guess.");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match parse_input(&guess) {
            Input::Exit => break,
            Input::Guess(num) => num,
            Input::Invalid => {
                println!("Please enter a number\n");
                continue;
            }
        };

        //Main game logic. If loves != 0, the game will run, else you lose the game.
        if lives != 0 {
            match guess.cmp(&secret_number) {
                Ordering::Less => {
                    if guess + 10 >= secret_number {
                        println!("Too small\n")
                    } else {
                        println!("Way too small!\n");
                        lives -= 1; //You only lose a life if your guess is off by 10 in either way.
                    }
                },
                Ordering::Greater => {
                    if guess - 10 <= secret_number {
                        println!("Too big\n")
                    } else {
                        println!("Way too big\n");
                        lives -= 1;
                    }
                },
                Ordering::Equal => {
                    println!("You win!\n");
                    game_loop(lvl + 1, upr + 10);
                },
            }
        } else {
            println!("You lose");
            break;
        }
     }

}
