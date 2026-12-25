use std::collections::HashMap;

fn main() {
    println!("Hello, world!");
    let list_test_1 = vec![10,2,45,32,14,38,17,22,93];
    let list_test_2 = vec![5, 5, 5, 2, 2, 3];

    println!("The current median is: {:?}", median(&list_test_1));
   }

fn median(list: &Vec<i32>) -> i32 {
    let mut clone_list = list.clone();

    let (_, median, _) = clone_list.select_nth_unstable(&list.len() / 2);

    *median

}
