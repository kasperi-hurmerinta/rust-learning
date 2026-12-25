use std::collections::HashMap;

fn main() {
    println!("Hello, world!");
    let list_test_1 = vec![10,2,45,32,14,38,17,22,93];
    let list_test_2 = vec![44, 44, 44, 100, 200, 300];

    println!("The current median is: {:?}", median(&list_test_1));
    mode(&list_test_2)
   }

fn median(list: &Vec<i32>) -> i32 {
    let mut clone_list = list.clone();

    let (_, median, _) = clone_list.select_nth_unstable(&list.len() / 2);

    *median

}

fn mode(list: &Vec<i32>)  {
    let clone_list = list.clone();

    let mut hashmap = HashMap::new();
    
    for number_count in clone_list {
        let count = hashmap.entry(number_count).or_insert(0);
        *count += 1;
    }

    for (key, value) in hashmap.iter() {
        let highest_number = hashmap.values().max().unwrap();
        
        // println!("Key: {key} Value: {value} Mode: {:?}", highest_number);

        if value  == highest_number {
            println!("Key: {key} and the Value: {value}")
        }
    }

}

