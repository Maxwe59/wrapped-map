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
