# Guessing Game

A command-line number guessing game written in Rust. It started as the guessing game from chapter 2 of *The Rust Programming Language* and is being extended with levels, lives, and escalating difficulty.

## How to Play

The game picks a secret number between 1 and the current upper limit. Type a guess and press Enter. After each guess you get a hint:

| Hint | Meaning |
|------|---------|
| `Too small` / `Too big` | Your guess is within 10 of the secret number |
| `Way too small!` / `Way too big` | Your guess is more than 10 away, and it costs you a life |
| `You win!` | Correct guess, so you advance to the next level |

You start each level with **3 lives**. Only a "way off" guess costs a life; close guesses are free. When you run out of lives, the game ends.

### Commands

| Input | Action |
|-------|--------|
| A whole number | Submit a guess |
| `q` or `quit` (any capitalization) | Exit the game |
| Anything else | Prompts you to enter a number again |

## Levels

- Level 1 starts with an upper limit of 100.
- Each level you clear raises the upper limit by 10, so the secret number gets harder to find.

## Requirements

- [Rust](https://www.rust-lang.org/tools/install) (stable toolchain)
- The [`rand`](https://crates.io/crates/rand) crate

## Running

```bash
git clone <your-repo-url>
cd <your-repo-folder>
cargo add rand   # if rand isn't already in Cargo.toml
cargo run
```

## Project Structure

Everything currently lives in `src/main.rs`:

- `main` sets the starting level and upper limit, then starts the game.
- `game_loop` runs one level: picks the secret number, reads guesses, tracks lives, and gives hints.
- `Input` is an enum (`Guess`, `Exit`, `Invalid`) representing a parsed line of player input.
- `parse_input` turns the raw string typed by the player into an `Input`.

## Roadmap

I consider this a complete project, however this is not a polished or complete game. My plan is to revisit this project and implement some additional mechanics to create a rogue-like experience.

[ ] A sliding lower limit to add difficulty at higher levels
[ ] A game state to simplify code logic and allow for a save state
[ ] Persistent lives across levels
[ ] Scaling power ups that modify the game loop without breaking balance
[ ] Breaking out code into proper structure across files for readability and scalability

## Credits

Based on the guessing game tutorial from [*The Rust Programming Language*](https://doc.rust-lang.org/book/ch02-00-guessing-game-tutorial.html).