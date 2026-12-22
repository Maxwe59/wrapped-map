use bevy::prelude::*;

mod map_admin;
use map_admin::map_plugin;
mod player;
use player::player_plugin;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(player_plugin)
        .add_plugins(map_plugin)
        .run();
}



/*

todo:
setup server and client implementations
cleanup function to hide entities not visible by player

water visuals for the map, the entire map is an ocean starting off
create procedural map generation, have islands and land blocks be generated 



*/