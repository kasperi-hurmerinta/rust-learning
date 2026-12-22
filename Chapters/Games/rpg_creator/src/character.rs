pub mod character {
    
    pub mod character_creation {
        pub enum GameItems {
            HpPotion, // Health potion.
            ArPotion, // Armor potion.
        }
                
        pub struct Character {
          pub  name: String,
          pub  health: u64,
          pub  level: u64,
          pub  gold: u64,
          pub  alive: bool,
          pub  inventory: Vec<GameItems>
        }
    
        impl Character {
            pub fn new_character(name: String) -> Character {
                Character {
                    name: name,
                    health: 100,
                    level: 0,
                    gold: 0,
                    alive: true,
                    inventory: vec![]
                }
            }
            pub fn add_item(&mut self, item_name: GameItems) {
                self.inventory.push(item_name);
            }
            pub fn remove_item(&mut self, item_name: GameItems) {
                // self.inventory.remove(item_name);
                return;
            }
            pub fn add_lvl(&mut self) {
                self.level += 1
            }
        }
    }
}
