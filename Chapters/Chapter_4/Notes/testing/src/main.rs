fn first_string(s: &String) -> &str {
    let bytes = s.as_bytes();

    for (index, &value) in bytes.iter().enumerate() {
        if value == b' ' {
            return &s[0..index]
        }
    }
    &s[..]
}

fn main() {
    println!("Hello, world!");

    let mut s = String::from("Hello world");

    println!("{}", first_string(&s));

    s.clear();
}

