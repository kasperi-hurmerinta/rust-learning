fn main() {
    const GENERIC_START_1: &str  =  "On the first day of Christmas,";
    const GENERIC_START_2: &str  =  "My true love sent to me";

    for i in 1..=12 {
        match i {
            1 => {
                println!("{}",GENERIC_START_1);
                println!("{}",GENERIC_START_2);
                println!("A partridge in a pear tree.")
            }
            2 => {
                println!("{}",GENERIC_START_1);
                println!("{}",GENERIC_START_2);
                println!("Two turtle doves.");             
                println!("And a partridge in a pear tree.");             
            }
            3 => {
                println!("{}",GENERIC_START_1);
                println!("{}",GENERIC_START_2);                
            }
            4 => {
                println!("{}",GENERIC_START_1);
                println!("{}",GENERIC_START_2);                
            }
            5 => {
                println!("{}",GENERIC_START_1);
                println!("{}",GENERIC_START_2);                
            }
            6 => {
                println!("{}",GENERIC_START_1);
                println!("{}",GENERIC_START_2);                
            }
            7 => {
                println!("{}",GENERIC_START_1);
                println!("{}",GENERIC_START_2);
            }
            8 => {
                println!("{}",GENERIC_START_1);
                println!("{}",GENERIC_START_2);
            }
            9 => {
                println!("{}",GENERIC_START_1);
                println!("{}",GENERIC_START_2);
            }
            10 => {
                println!("{}",GENERIC_START_1);
                println!("{}",GENERIC_START_2);
            }
            11 => {
                println!("{}",GENERIC_START_1);
                println!("{}",GENERIC_START_2);
            }
            12 => {
                println!("{}",GENERIC_START_1);
                println!("{}",GENERIC_START_2);
            }
            _ => {
                println!("...")
            }         
        }
    }    
}
