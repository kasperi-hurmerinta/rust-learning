use std::io;

fn main() {
    println!("Hello, world!");
    bank_loop(1000, 1000);

}

enum BankSystem {
    Deposit,
    Withdraw,
    Quit,
}

fn bank_loop(starting_cash: u64, starting_bank: u64) {
    let mut available_cash = starting_cash;
    let mut available_bank = starting_bank;
    
    loop {

        println!("Welcome to the bank! Please enter (D) for deposit and (W) for withdraw. Type (Q) to exit.");

        let mut deposit_or_withdraw = String::new();

        io::stdin().read_line(&mut deposit_or_withdraw).expect("Something went wrong!");

        let deposit_or_withdraw: &str = deposit_or_withdraw
            .trim();

        let action = match deposit_or_withdraw {
            "d" | "D" => BankSystem::Deposit, 
            "w" | "W" => BankSystem::Withdraw,
            "q" | "Q" => BankSystem::Quit,
             _ => continue,

        };    

        match action {
            BankSystem::Deposit => deposit(&mut available_bank),
            BankSystem::Withdraw => withdraw(&mut available_bank),
            BankSystem::Quit => {
                println!("Thank you for attending our bank!");
                break
            }

        }

    }
    
}

fn deposit(available_bank: &mut u64) {
     println!("How much would you like to deposit?");    

     loop {

         let mut how_much_deposit = String::new();

         io::stdin().read_line(&mut how_much_deposit).expect("Something went wrong!");

         let how_much_deposit: u64 = how_much_deposit.trim().parse().expect("You must type an number!");

         *available_bank += how_much_deposit;

         print_bank_balance(available_bank);


         return
     }
     
     print_bank_balance(available_bank)

}

fn withdraw(available_bank: &mut u64) {
    println!("How much would you like to withdraw?");

    loop {

        let mut how_much_withdraw = String::new();

        io::stdin().read_line(&mut how_much_withdraw).expect("Something went wrong!");

        let how_much_withdraw: u64 = how_much_withdraw.trim().parse().expect("You must type an number!");

        print_bank_balance(available_bank);

        *available_bank -= how_much_withdraw;

        return
        
    }

}

fn print_bank_balance(available_bank: &u64) {
    println!("You currently have {} in the bank", &available_bank);

}

