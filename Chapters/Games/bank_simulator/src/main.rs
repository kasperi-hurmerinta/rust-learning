use std::io;

fn main() {
    println!("Hello, world!");
    bank_loop(1000.0, 1000.0);

}

enum BankSystem {
    Deposit,
    Withdraw,
    Quit,
}

struct Account {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}

fn bank_loop(starting_cash: f64, starting_bank: f64) {
    let mut available_cash = starting_cash;
    let mut available_bank = starting_bank;
    
    loop {

        println!("Welcome to the bank, it seems this is your first time. Let's create an user!");
        println!("Please enter an username;");

        let mut username = String::new();
        io::stdin().read_line(&mut username).expect("Something went wrong!");

        println!("Please enter an email address;");
        let mut email = String::new();
        io::stdin().read_line(&mut email).expect("Something went wrong!");

        let mut new_account = Account::create_account(username, email);

        new_account.increment_sign_in();
        new_account.print_details();
       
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
            BankSystem::Deposit => deposit(&mut available_bank, &mut available_cash),
            BankSystem::Withdraw => withdraw(&mut available_bank),
            BankSystem::Quit => {
                println!("Thank you for attending our bank!");
                break
            }

        }

    }
    
}

impl Account {
    fn create_account(username: String, email: String, ) -> Account {
        Account {
            active: true,
            username: username,
            email: email,
            sign_in_count: 0,
        }
    }

    fn print_details(&self) {
        println!("Username: {} - Email: {} - Active?: {} - Sign-in-count: {}", self.username, self.email, self.active, self.sign_in_count);
    }

    fn increment_sign_in(&mut self) {
        self.sign_in_count += 1;
    }
}

fn deposit(available_bank: &mut f64, available_cash: &mut f64) {
     println!("How much would you like to deposit?");    

     loop {

         let mut how_much_deposit = String::new();

         io::stdin().read_line(&mut how_much_deposit).expect("Something went wrong!");

         let how_much_deposit: f64 = how_much_deposit.trim().parse().expect("You must type an number!");

         *available_bank += how_much_deposit;
         *available_cash -= how_much_deposit;

         print_bank_balance(available_bank);

         return
     }

}

fn withdraw(available_bank: &mut f64) {
    println!("How much would you like to withdraw?");

    loop {

        let mut how_much_withdraw = String::new();

        io::stdin().read_line(&mut how_much_withdraw).expect("Something went wrong!");

        let how_much_withdraw: f64 = how_much_withdraw.trim().parse().expect("You must type an number!");

        print_bank_balance(available_bank);

        *available_bank -= how_much_withdraw;

        return
        
    }

}

fn print_bank_balance(available_bank: &f64) {
    println!("You currently have {} in the bank", &available_bank);

}

