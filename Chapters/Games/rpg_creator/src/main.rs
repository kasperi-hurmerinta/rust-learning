use std::io;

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

fn game_loop() {
    
}

fn create_player() -> Character {
    println!("Character creation... Enter name");
    
    let name = String::new();
    
    let mut current_player = Character::new_character(name);

    current_player
}

impl Character {
    fn new_character(name: String) -> Character {
        Character {
            name: name,
            health: 100,
            level: 0,
            gold: 0,
            alive: true,
            inventory: vec![]
        }
    }
    fn add_item(&mut self, item_name: GameItems) {
        self.inventory.push(item_name);
    }
    fn remove_item(&mut self, item_name: GameItems) {
        // self.inventory.remove(item_name);
        return;
    }
    fn add_lvl(&mut self) {
        self.level += 1
    }

}
