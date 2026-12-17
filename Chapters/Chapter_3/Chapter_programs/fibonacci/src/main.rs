fn main() {
    println!("{}", fibonacci(0));
}

fn fibonacci(n: u64 ) -> u64 {

    if n == 0 {
        return 0;
    } else if n == 1 {
        return 1;
    } else {
        let mut current = 1;
        let mut previous = 0;
        for _ in 2..=n {
            let calculation = previous + current;

            previous = current;
            current = calculation;

        }

        current
        
    }
    
}
