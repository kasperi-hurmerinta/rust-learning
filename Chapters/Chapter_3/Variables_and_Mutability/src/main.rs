// constants must be annotated like this:

// const THREE_HOURS_IN_SECONDS: u32 = 60*30*3;

// fn main() {
//     let mut  x = 5;
//     println!("The value of x is: {x}");
//     x = 6;
//     println!("The value of x is: {x}");
// }


// fn main() {
//     let spaces = "   ";
//     let spaces = spaces.len(); // len on sama kun pythonissa eli haetaan pituus!

//     println!("The code has {} spaces", spaces);
// }

// let guess: u32 = "42".parse().expect("Must be a number")
// parsella tehdään yleensä stringistä integer esim.

// Signed integer types start with i and unsigned with u // Signed numbers are negative unsigned positive.

// fn main() {
//     let x = 2.0; // -> f64

//     let y: f32 = 3.0; // Annotated to f32 without annotation its f64

//     let z: char = 'K' // This is how you declare char which is one digit like an emoji.
// }

// fn main() {
//     let person_1 = ("Kasperi", 181, 2);

//     let nimi = person_1.0;
//     let pituus = person_1.1;
//     let elain_maara = person_1.2;

//     println!("Nimi: {} - Pituus: {} - Eläinten määrä: {}", nimi, pituus, elain_maara)
// }

// use std::io;

// fn main() {
//     let list = [1, 2, 3, 4, 5];

//     println!("Please enter an array index.");

//     let mut question = String::new(); // Tällä saadaan rustissa kysymys terminaalissa auki niinkuin pythonissa input

//     io::stdin()
//         .read_line(&mut question)
//         .expect("Failed to read line!");

//     let question: usize = question
//         .trim() // Poistetaan ylimääräinen rivinvaihdos.
//         .parse() // Muuttaa tekstin toiseksi tietotyypiksi esim. numeroksi. Tässä tapauksessa = usize
//         .expect("No number was entered"); // Virheen händläys

//     let index = list[question];

//     println!("Valitsit indeksiksi {} ja se sijaitsee {}", question, index);
// }

// fn main() {
//     another_function(5)
// }

// fn another_function(x: i32) {
//     println!("The value of x is {}", x)
// }

// fn main() {
//     let number = 6;

//     if number % 4 == 0 {
//         println!("Number is divisible by 4");
//     } else if number % 3 == 0 {
//         println!("Number is divisible by 3");
//     } else if number % 2 == 0 {
//         println!("Number is divisible by 2");
//     } else {
//         println!("Number is not divisible with 4, 3 or 2");
//     }
    
// }

// fn main() {
//     let condition = true;
//     let number = if condition {5} else {6};

//     println!("The value of number is {}", number);
// }

// fn main() {
//     loop {
//         println!("FUCK!")
//     }
// }

// fn main() {
//     let mut counter = 0;

//     let _countdown = loop {
//         counter += 1;
//         println!("Number is {}", counter);

//         if counter == 10 {
//             break println!("Stopped.")
//         }
//     };
// }

// fn main() {
//     let list = [10, 20, 30, 40, 50];
//     let mut index = 0;

//     while index < list.len() {
//         println!("The value is {}", list[index]);

//         index += 1
//     }
// }

// fn main() {
//     let list = [10, 20, 30, 40, 50];

//     for i in list {
//         println!("the value is {i}")
//     }
// }
