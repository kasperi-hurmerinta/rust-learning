pub mod character_creation {

    #[derive(Debug)]
    pub enum GameItems {
        Sword, // Sword.
        HpPotion, // Health potion.
        ArPotion, // Armor potion.
    }
    
    pub struct Character {
      pub  name: String,
      pub  health: i32,
      pub  level: i32,
      pub  gold: i32,
      pub  alive: bool,
      pub  location: i32,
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
                location: 0,
                inventory: vec![GameItems::Sword, GameItems::HpPotion, GameItems::ArPotion] // Fixed itemlist for now.
            }
        }
        pub fn add_item(&mut self, item_name: GameItems) {
            self.inventory.push(item_name);
        }
        pub fn remove_item(&mut self, item_name: GameItems) {
            return;
        }
        pub fn add_lvl(&mut self) {
            self.level += 1
        }
    }
}
