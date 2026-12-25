use std::collections::HashMap;

fn main() {
    let mut scores = HashMap::new();

    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Green"), 10);

    let team_name = String::from("Blue");

    println!("{scores:?}");
    
}
