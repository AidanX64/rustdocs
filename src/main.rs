use std::io;

use std::cmp::Ordering;

use rand::Rng;

fn main() {
    //declares main function
    println!("Guess the number!"); //prints data 

    let secret_number = rand::thread_rng().gen_range(1..=100); // generates Rng

    println!("the secret number is {secret_number}");

    loop {
        println!("Please input your guess.");

        let mut guess = String::new(); //"let" declares variables "mut" takes user input

        io::stdin() //allows the use of "mut"
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = guess.trim().parse().expect("please guess a number.");

        println!("You guessed: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("Too small."),
            Ordering::Greater => println!("Too big."),
            Ordering::Equal => {
                println!("You Win!");
                break;
            }
        }
    }
}
