pub mod game_commands {

    pub enum Commands {
        Go(String),
        Search(String),
        Attack(String),
        Open(String),
    }

    pub enum Actions {
        // Directions "Go"
        North,
        East,
        South,
        West,

        // Actions "Search, Attack, Open"
        House,
        Enemy,
        Inventory,
    }

    pub struct CommandInput {
        command: Commands,
        action: Actions,         
    }

}
