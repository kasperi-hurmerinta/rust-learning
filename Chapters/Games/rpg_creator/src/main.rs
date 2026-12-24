mod character;
mod commands;

use std::io;
use crate::character::character_creation::*;
use crate::commands::game_commands::*;

enum GameState {
    MainMenu,
    GameStart,
    GamePlaying,
    GameOver,
}

fn game_loop() {

    // Dont mind this just testing how modules work..
    println!("Character creation test. Name:");

    let mut player_name = String::new();

    io::stdin().read_line(&mut player_name).expect("..");

    let player_name: String = player_name
        .trim()
        .parse()
        .expect("Enter a string.");

    let mut current_player = Character::new_character(player_name);

       
    println!("{}", current_player.name);
    println!("{}", current_player.health);
    println!("{}", current_player.level);
    println!("{}", current_player.gold);
    println!("{}", current_player.alive);

    current_player.add_item(GameItems::HpPotion);
    for i in &current_player.inventory {
        println!("{:?}", i)
    }
    
}

fn main() {
    game_loop()
}

