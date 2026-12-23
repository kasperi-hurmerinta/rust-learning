pub mod world {

    pub struct World {
        pub world_name: String,
        pub description: String,
        pub world_index: i8,

     }

     impl Word {
         pub fn new_world(name: String, description: String) -> World {
             World {
                 world_name: name,
                 description: description,
                 world_index = 0,
             }
         }
     }       
