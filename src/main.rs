use std::io;

use rand::Rng;

fn main() {
    //declares main function
    println!("Guess the number!"); //prints data 

    let secret_number = rand::thread_rng().gen_range(1..=100);

    println!("the secret number is {secret_number}");

    println!("Please input your guess.");

    let mut guess = String::new(); //"let" declares variables "mut" takes user input

    io::stdin() //allows the use of "mut"
        .read_line(&mut guess)
        .expect("Failed to read line");

    println!("You guessed: {guess}");
}
