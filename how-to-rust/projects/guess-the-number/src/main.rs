mod input;
mod randomizer;

use crate::input::prompt;
use crate::randomizer::randomize;

fn main() {
    println!("Guess a number between 0 and 100!\n");
    println!("====================");

    let mut number = randomize();

    let mut attempt = 1;

    println!("Guess the secret number: ***");
    loop {
        let label = format!("Attempt {attempt}: ");

        let guess = prompt(&label);

        let result: u8 = match guess.parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Invalid number: {guess}. Starting over");
                println!();

                continue;
            }
        };

        if result == number {
            println!("Correct. {number} is the random number. Attempt: {attempt}");
            println!();

            let again = prompt("Do you want to play again? (y/n): ");
            println!();

            if again.eq_ignore_ascii_case("n") {
                println!("Goodbye!");
                break;
            } else {
                number = randomize();
                attempt = 1;
            }
        } else if result > number {
            println!("Incorrect. Answer is smaller than {result}. Attempt: {attempt}");
            println!();
            attempt += 1;
        } else {
            println!("Incorrect. Answer is greater than {result}. Attempt: {attempt}");
            println!();
            attempt += 1;
        }
    }
}
