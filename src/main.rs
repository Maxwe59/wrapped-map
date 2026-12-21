use bevy::{color::palettes::basic::PURPLE, prelude::*};
use std::collections::HashMap;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Startup, player_spawn)
        .add_systems(Startup, spawn_map_sectors)
        .add_systems(Startup, label_sectors.after(spawn_map_sectors))
        .add_systems(Update, player_movement)
        .add_systems(Update, object_manager)
        .add_systems(Update, check_player_pos)
        .insert_resource(Map::new(500.0, 4))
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

    //returns visible sectors given player position and player sector
    //wolrd_pos_visible is a vec3 of how much of the world is visible (can change with zooming in and out)

    //returns (row, col) of every sector inside a world_pos_visible sized view centered on player_pos,
    //ordered top-left to bottom-right. sectors past an edge wrap around to the other side of the map
    fn calc_visible_sectors(
        &self,
        player_pos: Vec3,
        world_pos_visible: Vec2,
    ) -> Vec<(usize, usize)> {
        let sec_count = self.get_sector_count();
        let sec_size = self.get_sector_size();
        let half_map = self.size / 2.0;
        let half_view = world_pos_visible / 2.0;

        //player position measured from the map's top-left corner (x grows right, y grows down)
        let tl_player = Vec2::new(player_pos.x + half_map, half_map - player_pos.y);

        //unwrapped range of sector indices the view touches.
        //can be negative or >= sec_count when the view hangs over an edge of the map
        let first_col = ((tl_player.x - half_view.x) / sec_size).floor() as i32;
        let last_col = ((tl_player.x + half_view.x) / sec_size).ceil() as i32 - 1;
        let first_row = ((tl_player.y - half_view.y) / sec_size).floor() as i32;
        let last_row = ((tl_player.y + half_view.y) / sec_size).ceil() as i32 - 1;

        //at least the player's own sector; at most the whole map, so no sector is listed twice
        let col_span = (last_col - first_col + 1).clamp(1, sec_count);
        let row_span = (last_row - first_row + 1).clamp(1, sec_count);

        let mut sectors = Vec::with_capacity((row_span * col_span) as usize);
        for row in first_row..first_row + row_span {
            for col in first_col..first_col + col_span {
                //rem_euclid wraps -1 to sec_count - 1 and sec_count to 0
                sectors.push((
                    row.rem_euclid(sec_count) as usize,
                    col.rem_euclid(sec_count) as usize,
                ));
            }
        }
        sectors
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
                    SectorTile,
                ))
                .id();

            map.insert_object(entity, sector_pos, ObjType::Static);
        }
    }
}

//marks the background tile entity of a sector, so other systems can find them
#[derive(Component)]
struct SectorTile;

//numbers every newly spawned sector tile: 1 at the top left, sector_count^2 at the bottom right
//the number comes from the tile's (row, col) in the map resource, counted row by row
fn label_sectors(
    mut commands: Commands,
    map: Res<Map>,
    new_tiles: Query<Entity, Added<SectorTile>>,
) {
    let sec_count = map.get_sector_count() as usize;
    let sec_size = map.get_sector_size();

    for tile in &new_tiles {
        let Some(&(row, col, _)) = map.global_map.get(&tile) else {
            continue;
        };
        let number = row * sec_count + col + 1;

        //label is a child so it moves and despawns with its tile.
        //the tile is scaled up to sec_size, so scale the label back down to keep the text a normal size
        commands.entity(tile).with_child((
            Text2d::new(number.to_string()),
            TextFont {
                font_size: FontSize::Px(sec_size * 0.2),
                ..default()
            },
            TextColor(Color::BLACK),
            Transform::from_xyz(0.0, 0.0, 0.5).with_scale(Vec3::splat(1.0 / sec_size)),
        ));
    }
}

#[derive(Component)]
struct Player {
    speed: f32,
}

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
            Player { speed: 1000.0 },
        ))
        .id();
    map.insert_object(entity, Vec2::ZERO.extend(1.0), ObjType::TPlayer);
}

//fn player_movement - using wasd allows player to move, use map request_translation method to change player position
//fn despawner - after any component is despawned also in map, map calls the destroy method and removes it
//fn object_manager - for every entity within a certain amount of sectors of player, render these. use the exact position map gives you, spawn them relative to the player. make sure to implement sector wraparaound
//fn visibility_manager - for every entity that is spawned but NOT in the current sectors being rendered, make invisible

fn object_manager(
    map: Res<Map>,
    player: Single<Entity, With<Player>>,
    mut transforms: Query<&mut Transform>,
    projection: Single<&Projection, With<Camera2d>>,
) {
    let player_sector = map.global_map[&player];
    let player_world_pos = map.matrix[player_sector.0][player_sector.1][&player_sector.2][&player];

    //world-space width and height the camera shows; follows window size and zoom (projection scale)
    let world_pos_visible = match *projection {
        Projection::Orthographic(ortho) => ortho.area.size(),
        _ => Vec2::ZERO,
    };

    let sectors_visible = map.calc_visible_sectors(player_world_pos, world_pos_visible);

    for sector in sectors_visible {
        let sector = &map.matrix[sector.0][sector.1];
        for stat in sector.values().flatten() {
            if *stat.0 == *player {
                if let Ok(mut transform) = transforms.get_mut(*stat.0) {
                    transform.translation = Vec3::ZERO;
                }
            } else {
                let mut dist_from_player = stat.1 - player_world_pos;
                //wrap x and y into -size/2..size/2 so objects take the shortest way around the map,
                //e.g. a sector just past the left edge shows up to the player's left, not far right
                let half_map = map.size / 2.0;
                dist_from_player.x =
                    (dist_from_player.x + half_map).rem_euclid(map.size) - half_map;
                dist_from_player.y =
                    (dist_from_player.y + half_map).rem_euclid(map.size) - half_map;
                if let Ok(mut transform) = transforms.get_mut(*stat.0) {
                    transform.translation = dist_from_player;
                }
            }
        }
    }
}

fn player_movement(
    mut map: ResMut<Map>,
    player: Single<(Entity, &Player)>,
    keyboard: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
) {
    let mut offset = Vec3::ZERO;

    if keyboard.pressed(KeyCode::KeyW) {
        offset.y += time.delta_secs() * player.1.speed;
    } else if keyboard.pressed(KeyCode::KeyS) {
        offset.y -= time.delta_secs() * player.1.speed;
    }
    if keyboard.pressed(KeyCode::KeyA) {
        offset.x -= time.delta_secs() * player.1.speed;
    } else if keyboard.pressed(KeyCode::KeyD) {
        offset.x += time.delta_secs() * player.1.speed;
    }

    map.request_translate(player.0, offset);
}

fn check_player_pos(player_pos: Single<&Transform, With<Player>>) {
    println!("pos: {:?}", player_pos.translation);
}
