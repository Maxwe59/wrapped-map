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
    fn new(block_size: f32, block_count: i32) -> Self {
        let matrix: Vec<Vec<HashMap<ObjType, HashMap<Entity, Vec3>>>> = (0..block_count)
            .map(|_| (0..block_count).map(|_| HashMap::new()).collect())
            .collect();
        Map {
            size: (block_size * (block_count as f32)),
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
    fn convert_pos_sector(&self, pos: Vec3) -> (usize, usize) {
        let tl_cent = Vec2::new(
            pos.x + (self.size / 2.0),
            (pos.y + (-1.0 * self.size / 2.0)) * -1.0,
        );
        return (
            (self.size / tl_cent.x).floor() as usize,
            (self.size / tl_cent.y).floor() as usize,
        );
    }
}

#[derive(Component)]
struct Player;

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
enum ObjType {
    Static,
    Dynamic,
    TPlayer,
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
    mut player: Query<Entity, With<Player>>,
) {

    /*
    spawns the player in the middle of the screen. any player inputs, movement based,
    will be sent to the map resource and the map resource alters the coordinates

    after, the map resources will be read out, and only objects within certain sectors
    are rendered in at the exact positions they are listed at.



     */
}

fn update_map_objects(mut map: ResMut<Map>) {}
