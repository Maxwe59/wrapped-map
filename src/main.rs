use bevy::{color::palettes::basic::PURPLE, prelude::*};
use std::collections::HashMap;
use std::collections::HashSet;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Startup, player_spawn)
        .add_systems(Startup, visualize_map)
        .insert_resource(Map::new(100.0, 5))
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn(Camera2d);
}

fn player_spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn((
        Mesh2d(meshes.add(Circle::default())),
        MeshMaterial2d(materials.add(Color::from(PURPLE))),
        Transform::from_scale(Vec3::splat(50.0)).with_translation(Vec2::ZERO.extend(1.0)),
    ));
}

#[derive(Resource)]
struct Map {
    //total length and height of the square map
    size: f32, //map can only be square
    //used to store objects in different sectors of map
    //each sector composes of a hashmap tracking statics, and a hashmap tracking dynamics
    matrix: Vec<
        Vec<(
            HashSet<MapObject>,
            HashSet<MapObject>,
            HashMap<PlayerID, MapObject>, //for quick access to players
        )>,
    >,
}

impl Map {
    fn new(block_size: f32, block_count: i32) -> Self {
        let matrix: Vec<
            Vec<(
                HashSet<MapObject>,
                HashSet<MapObject>,
                HashMap<PlayerID, MapObject>,
            )>,
        > = (0..block_count)
            .map(|_| {
                (0..block_count)
                    .map(|_| (HashSet::new(), HashSet::new(), HashMap::new()))
                    .collect()
            })
            .collect();
        Map {
            size: (block_size * (block_count as f32)),
            matrix,
        }
    }

    fn request_transform(&self, offset: Vec3, map_object: MapObject) {}
}

enum PlayerID {
    Code(i32),
}

#[derive(Component)]
struct Player {
    current_pos: Vec3,
    speed: f32,
}

#[derive(PartialEq)]
enum MigrationStatus {
    Static,
    Dynamic,
}

#[derive(Component)]
struct MapObject {
    current_pos: Vec3,
    migrate: MigrationStatus,
}
impl MapObject {
    //offsets current position by offset vec3 distance
    fn request_transform(&mut self, offset: Vec3) {
        if self.migrate == MigrationStatus::Static {
            return;
        }
        self.current_pos += offset;
    }
}

fn visualize_map(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    map: Res<Map>,
) {
    let size = map.size;
    commands.spawn((
        Mesh2d(meshes.add(Rectangle::default())),
        MeshMaterial2d(materials.add(Color::WHITE)),
        Transform::from_scale(Vec3::new(size, size, size)),
    ));
}

fn render_player_view(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    map: Res<Map>,
) {

    /*
    spawns the player in the middle of the screen. any player inputs, movement based,
    will be sent to the map resource and the map resource alters the coordinates

    after, the map resources will be read out, and only objects within certain sectors
    are rendered in at the exact positions they are listed at.



     */
}
