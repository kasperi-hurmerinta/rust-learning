fn main() {
    let mut x: Vec<i32> = Vec::new();

    x.push(1);
    x.push(2);
    x.push(3);
    x.push(4);

    let check_third_index = &x[3];
    // println!("The third index is {}", check_third_index);

    let check_third_index: Option<&i32> = x.get(3);

    match check_third_index {
        Some(check_third_index) => println!("The third index is {}", check_third_index),
        None => println!("There is no third index."),
    }

    for i in &mut x {
        *i += 50;
        println!("{}", i)
    }
}
