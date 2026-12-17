use std::io;

fn main() {
    println!("Hello, world!");
    bank_loop(1000, 0);
}

fn bank_loop(starting_cash: u64, starting_bank: u64) {

    let mut available_cash = starting_cash;
    let mut available_bank = starting_bank;

    println!("Welcome to the bank! Please enter (D) for deposit and (W) for withdraw.");

    let mut deposit_or_withdraw = String::new();

    io::stdin().read_line(&mut deposit_or_withdraw).expect("Something went wrong!");

    let deposit_or_withdraw: &str  = deposit_or_withdraw
        .trim();
    
    match deposit_or_withdraw {
        "d" | "D" => deposit(&mut available_bank), 
        "w" | "W" => withdraw(&mut available_bank),
        _ => println!("Can't make this choice."),
    }

    fn deposit(available_bank: &mut u64) {
        *available_bank += 100;
    }

    fn withdraw(available_bank: &mut u64) {
        *available_bank -= 100;
    }


    println!("Cash: {} and Bank: {}", available_cash, available_bank);

}
