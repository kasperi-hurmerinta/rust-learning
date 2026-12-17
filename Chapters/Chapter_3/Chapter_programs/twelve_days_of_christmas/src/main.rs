fn main() {
    for i in 1..=12 {
        let generic_start_1 = format!("On the {} day of Christmas, ", i);
        let generic_start_2 = "my true love sent to me";
                
        match i {            
            1 => {
                println!("{}", generic_start_1);
                println!("{}", generic_start_2);
                println!("A partridge in a pear tree.")
            }
            2 => {
                println!("{}", generic_start_1);
                println!("{}", generic_start_2);
                println!("Two turtle doves.");             
                println!("And a partridge in a pear tree.");             
            }
            3 => {
                println!("{}", generic_start_1);
                println!("{}", generic_start_2);
          
            }
            4 => {
                println!("{}", generic_start_1);
                println!("{}", generic_start_2);
             
            }
            5 => {
                println!("{}", generic_start_1);
                println!("{}", generic_start_2);
               
            }
            6 => {
                println!("{}", generic_start_1);
                println!("{}", generic_start_2);
              
            }
            7 => {
                println!("{}", generic_start_1);
                println!("{}", generic_start_2);
            }
            8 => {
                println!("{}", generic_start_1);
                println!("{}", generic_start_2);
            }
            9 => {
                println!("{}", generic_start_1);
                println!("{}", generic_start_2);
            }
            10 => {
                println!("{}", generic_start_1);
                println!("{}", generic_start_2);
            }
            11 => {
                println!("{}", generic_start_1);
                println!("{}", generic_start_2);
            }
            12 => {
                println!("{}", generic_start_1);
                println!("{}", generic_start_2);
            }
            _ => {
                println!("...")
            }         
        }
    }    
}
