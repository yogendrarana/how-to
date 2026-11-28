mod input;
mod ops;

use crate::input::prompt;
use crate::ops::calculate;
use std::println;

pub fn main() {
    println!("Rust Calculator\n");
    println!("====================\n");

    loop {
        let first = prompt("Enter first number: ");
        let a: f64 = match first.parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Invalid number: '{first}'. Starting over...");
                continue;
            }
        };

        let operator = prompt("Enter operator (+, -, *, /): ");

        let second = prompt("Enter second number: ");
        let b: f64 = match second.parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Invalid number: '{second}'. Starting over");
                continue;
            }
        };

        match calculate(a, &operator, b) {
            Ok(result) => println!("Result: {first} {operator} {second} = {result}\n"),
            Err(err) => println!("\nError: {err}\n"),
        }

        let again = prompt("Do you want to calculate again? (y/n): ");
        println!();

        if again.eq_ignore_ascii_case("n") {
            println!("Goodbye!");
            break;
        }
    }
}
