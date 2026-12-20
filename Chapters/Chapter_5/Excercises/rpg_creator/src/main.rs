struct Character {
    name: String,
    health: u64,
    level: u64,
    gold: u64,
    alive: bool,
    inventory: Vec<String>
}

enum gameState {
    mainMenu,
    gameStart,
    gamePlaying,
    gameOver,
}

enum gameItems {
    hp_Potion, // Health potion.
    ar_Potion, // Armor potion.
}

fn main() {
    println!("Hello, world!");
}

impl Character {
    fn new(name: String) -> Character {
        Character {
            name: name,
            health: 100,
            level: 0,
            gold: 0,
            alive: true,
            inventory: Vec::new()
        }
    }
}
