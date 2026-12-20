struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    fn calculate_rectangle(&self) -> u32 {
        self.width * self.height
    }

    fn does_it_fit(&self, comparison: &Rectangle) -> bool {
        if self.width > comparison.width && self.height > comparison.height {
            return true
        } else {
            return false
        }
    }
}

fn main() {
    let assign_rectangle_1 = Rectangle {
        width: 30,
        height: 30,
    };

    let assign_rectangle_2 = Rectangle {
        width: 30,
        height: 30,
    };

    let assign_rectangle_3 = Rectangle {
        width: 30,
        height: 30,
    };


    println!("Can the first rectangle fit inside the second rectangle: {}", assign_rectangle_1.does_it_fit(&assign_rectangle_2));
}
