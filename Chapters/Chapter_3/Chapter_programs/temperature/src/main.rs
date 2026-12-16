use std::io;

fn main() {
    println!("Welcome to the temperature convertor! (C for Fahrenheit to celsius and F for vice-versa)");

    let mut question = String::new();

    io::stdin()
        .read_line(&mut question)
        .expect("Something went wrong!");

    let question = question
        .trim();

    if question == "C" {
        const FAHRENHEIT_TO_CELSIUS: f64 = 32.0;
        const DIVISION: f64 = 1.8;

        println!("Please enter your fahrenheit degrees!");

        let mut fahrenheit_question = String::new();

        io::stdin()
            .read_line(&mut fahrenheit_question)
            .expect("Something went wrong!");

        let fahrenheit_question: f64 = fahrenheit_question
            .trim() // Poistetaan ylimäärinen rivinvaihto
            .parse() // Muutan tekstin -> f64
            .expect("No number was entered.");

        let sum = (fahrenheit_question - FAHRENHEIT_TO_CELSIUS) / DIVISION;

        println!("Celsius-asteina: {:.2}", sum);
        
    } else if question == "F" {
        const CELSIUS_TO_FAHRENHEIT: f64 = 32.0;
        const MULTIPLY: f64 = 1.8;
    
        let mut celsius_question = String::new();

        io::stdin()
            .read_line(&mut celsius_question)
            .expect("Something went wrong!");

        let celsius_question: f64 = celsius_question
            .trim() // Poistetaan ylimääräinen rivinvaihto
            .parse() // Muutetaan celsius_question -> f64 - datatyyppiin
            .expect("No number was entered.");

        let sum = (celsius_question * MULTIPLY) + CELSIUS_TO_FAHRENHEIT;

        println!("Fahrenheit-asteina: {:.2}", sum);
        
    } else {
        println!("You must type either C or F!")
    }
    
}
