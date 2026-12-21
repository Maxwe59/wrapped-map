use bevy::{color::palettes::basic::PURPLE, prelude::*};
use std::collections::HashMap;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Startup, player_spawn)
        .add_systems(Startup, spawn_map_sectors)
        .insert_resource(Map::new(100.0, 5))
        .run();
}

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
enum ObjType {
    Static,
    Dynamic,
    TPlayer,
}

#[derive(Resource)]
struct Map {
    //total length and height of the square map
    size: f32, //map can only be square
    //used to store objects in different sectors of map
    //each sector composes of a hashmap tracking statics, and a hashmap tracking dynamics
    matrix: Vec<Vec<HashMap<ObjType, HashMap<Entity, Vec3>>>>,
    global_map: HashMap<Entity, (usize, usize, ObjType)>,
}

impl Map {
    fn new(sector_size: f32, sec_count: i32) -> Self {
        let matrix: Vec<Vec<HashMap<ObjType, HashMap<Entity, Vec3>>>> = (0..sec_count)
            .map(|_| (0..sec_count).map(|_| HashMap::new()).collect())
            .collect();
        Map {
            size: (sector_size * (sec_count as f32)),
            matrix,
            global_map: HashMap::new(),
        }
    }
    fn insert_object(&mut self, entity: Entity, init_pos: Vec3, obj_type: ObjType) {
        let sector = self.convert_pos_sector(init_pos);
        self.matrix[sector.0][sector.1]
            .entry(obj_type)
            .or_default()
            .insert(entity, init_pos);

        self.global_map
            .insert(entity, (sector.0, sector.1, obj_type));
    }

    //rememeber to also despawn, couple this with despawning teh entity
    //use this method before despawning entity
    fn destroy_object(&mut self, entity: Entity) {
        let sector = self.global_map[&entity];
        if let Some(obj_type_map) = self.matrix[sector.0][sector.1].get_mut(&sector.2) {
            obj_type_map.remove(&entity);
        }
        self.global_map.remove(&entity);
    }

    fn request_translate(&mut self, entity: Entity, offset: Vec3) {
        let sector: (usize, usize, ObjType) = self.global_map[&entity];
        if sector.2 == ObjType::Static {
            return;
        }

        let mut new_pos = self.matrix[sector.0][sector.1][&sector.2][&entity] + offset;
        //handle wrap around situations
        if new_pos.x > self.size / 2.0 {
            new_pos.x = (-1.0 * self.size / 2.0) + (new_pos.x - self.size / 2.0);
        } else if new_pos.x < -1.0 * self.size / 2.0 {
            new_pos.x = (self.size / 2.0) + (new_pos.x + self.size / 2.0);
        }

        if new_pos.y > self.size / 2.0 {
            new_pos.y = (-1.0 * self.size / 2.0) + (new_pos.y - self.size / 2.0)
        } else if new_pos.y < -1.0 * self.size / 2.0 {
            new_pos.y = (self.size / 2.0) + (new_pos.y + self.size / 2.0);
        }

        let new_sector = self.convert_pos_sector(new_pos);
        if new_sector != (sector.0, sector.1) {
            if let Some(bucket) = self.matrix[sector.0][sector.1].get_mut(&sector.2) {
                bucket.remove(&entity);
            }
            self.matrix[new_sector.0][new_sector.1]
                .entry(sector.2)
                .or_default()
                .insert(entity, new_pos);
            self.global_map
                .insert(entity, (new_sector.0, new_sector.1, sector.2));
        } else {
            self.matrix[sector.0][sector.1]
                .entry(sector.2)
                .or_default()
                .insert(entity, new_pos);
        }
    }

    //assuming the world coordinates are (0,0) centered.
    //sector in the first array in hte 0th index are top left corner
    //sector in the last array in the last index are bottom right
    //returns (row, col): row counts down from the top edge, col counts right from the left edge
    fn convert_pos_sector(&self, pos: Vec3) -> (usize, usize) {
        //distance from the top-left corner of the map
        let tl_cent = Vec2::new(
            pos.x + (self.size / 2.0),
            (pos.y + (-1.0 * self.size / 2.0)) * -1.0,
        );
        let sec_size = self.get_sector_size();
        //clamp so positions exactly on the right/bottom edge stay inside the grid
        let max_index = (self.get_sector_count() - 1) as f32;
        let row = (tl_cent.y / sec_size).floor().clamp(0.0, max_index) as usize;
        let col = (tl_cent.x / sec_size).floor().clamp(0.0, max_index) as usize;
        (row, col)
    }

    fn get_sector_size(&self) -> f32 {
        self.size / (self.matrix.len() as f32)
    }

    fn get_sector_count(&self) -> i32 {
        self.matrix.len() as i32
    }
}

fn spawn_map_sectors(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut map: ResMut<Map>,
) {
    let sec_size = map.get_sector_size();
    let sec_count = map.get_sector_count();

    for i in 0..sec_count {
        //each row
        for j in 0..sec_count {
            let y = map.size / 2.0 - (sec_size / 2.0) - (i as f32 * sec_size);
            let x = -1.0 * (map.size / 2.0 - (sec_size / 2.0)) + (j as f32 * sec_size);
            let sector_pos = Vec3::new(x, y, 0.0);
            //each collumn
            let entity = commands
                .spawn((
                    Mesh2d(meshes.add(Rectangle::default())),
                    MeshMaterial2d(materials.add(Color::WHITE)),
                    Transform::from_scale(Vec3::new(sec_size, sec_size, 1.0))
                        .with_translation(sector_pos),
                ))
                .id();

            map.insert_object(entity, sector_pos, ObjType::Static);
        }
    }
}

#[derive(Component)]
struct Player;

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn player_spawn(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut map: ResMut<Map>,
) {
    let entity = commands
        .spawn((
            Mesh2d(meshes.add(Circle::default())),
            MeshMaterial2d(materials.add(Color::from(PURPLE))),
            Transform::from_scale(Vec3::splat(50.0)).with_translation(Vec2::ZERO.extend(1.0)),
            Player,
        ))
        .id();
    map.insert_object(entity, Vec2::ZERO.extend(1.0), ObjType::TPlayer);
}

//fn spawn_map_sectors -should spawn a rectangle that covers each sector exactly, should add each to the map resource
//fn player_movement - using wasd allows player to move, use map request_translation method to change player position
//fn despawner - after any component is despawned also in map, map calls the destroy method and removes it
//fn object_manager - for every entity within a certain amount of sectors of player, render these. use the exact position map gives you, spawn them relative to the player. make sure to implement sector wraparaound
//fn visibility_manager - for every entity that is spawned but NOT in the current sectors being rendered, make invisible

fn render_player_view(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    map: Res<Map>,
    mut player: Query<Entity, With<Player>>,
) {

    /*
    spawns the player in the middle of the screen. any player inputs, movement based,
    will be sent to the map resource and the map resource alters the coordinates

    after, the map resources will be read out, and only objects within certain sectors
    are rendered in at the exact positions they are listed at.



     */
}
