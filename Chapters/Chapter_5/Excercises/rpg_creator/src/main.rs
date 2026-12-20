struct Character {
    name: String,
    health: u64,
    level: u64,
    gold: u64,
    alive: bool,
    inventory: Vec<GameItems>
}

enum GameState {
    MainMenu,
    GameStart,
    GamePlaying,
    GameOver,
}

enum GameItems {
    HpPotion, // Health potion.
    ArPotion, // Armor potion.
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
            inventory: vec![]
        }
    }
}
