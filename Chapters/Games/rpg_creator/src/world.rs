pub mod world {

    pub struct World {
        pub world_name: String,
        pub description: String,
        pub current_index: i8,

     }

     impl Word {
         pub fn new_world(name: String, description: String) -> World {
             World {
                 world_name: name,
                 description: description,
                 current_index = 0,
             }
         }
     }
     pub fn current_location(&self) {
         self.current_index
     }
     pub fn set_location(&mut self, location: i8) {
         self.current_index = location
     }        
}
