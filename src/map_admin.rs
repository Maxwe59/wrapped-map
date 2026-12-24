use bevy::prelude::*;
use std::collections::HashMap;

pub fn map_plugin(app: &mut App) {
    app.add_systems(Startup, spawn_map_sectors)
        .add_systems(Startup, label_sectors.after(spawn_map_sectors))
        .add_systems(Startup, outline_sectors.after(spawn_map_sectors))
        .insert_resource(Map::new(800.0, 3));
}

#[derive(PartialEq, Eq, Hash, Clone, Copy)]
pub enum ObjType {
    Static,
    Dynamic,
    TPlayer,
}

#[derive(Resource)]
pub struct Map {
    //total length and height of the square map
    pub size: f32, //map can only be square
    //used to store objects in different sectors of map
    //each sector composes of a hashmap tracking statics, and a hashmap tracking dynamics
    pub matrix: Vec<Vec<HashMap<ObjType, HashMap<Entity, Vec3>>>>,
    pub global_map: HashMap<Entity, (usize, usize, ObjType)>,
}

impl Map {
    pub fn new(sector_size: f32, sec_count: i32) -> Self {
        let matrix: Vec<Vec<HashMap<ObjType, HashMap<Entity, Vec3>>>> = (0..sec_count)
            .map(|_| (0..sec_count).map(|_| HashMap::new()).collect())
            .collect();
        Map {
            size: (sector_size * (sec_count as f32)),
            matrix,
            global_map: HashMap::new(),
        }
    }
    pub fn insert_object(&mut self, entity: Entity, init_pos: Vec3, obj_type: ObjType) {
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
    pub fn destroy_object(&mut self, entity: Entity) {
        let sector = self.global_map[&entity];
        if let Some(obj_type_map) = self.matrix[sector.0][sector.1].get_mut(&sector.2) {
            obj_type_map.remove(&entity);
        }
        self.global_map.remove(&entity);
    }

    pub fn request_translate(&mut self, entity: Entity, offset: Vec3) {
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
    pub fn convert_pos_sector(&self, pos: Vec3) -> (usize, usize) {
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
    pub fn calc_visible_sectors(
        &self,
        player_pos: Vec3,
        world_pos_visible: Vec2,
    ) -> Vec<(usize, usize)> {
        let sec_count = self.get_sector_count();
        let sec_size = self.get_sector_size();
        let half_map = self.size / 2.0;
        let half_view = world_pos_visible / 2.0;

        let tl_player = Vec2::new(player_pos.x + half_map, half_map - player_pos.y);

        let first_col = ((tl_player.x - half_view.x) / sec_size).floor() as i32;
        let last_col = ((tl_player.x + half_view.x) / sec_size).ceil() as i32 - 1;
        let first_row = ((tl_player.y - half_view.y) / sec_size).floor() as i32;
        let last_row = ((tl_player.y + half_view.y) / sec_size).ceil() as i32 - 1;

        let col_span = (last_col - first_col + 1).clamp(1, sec_count);
        let row_span = (last_row - first_row + 1).clamp(1, sec_count);

        let mut sectors = Vec::with_capacity((row_span * col_span) as usize);
        for row in first_row..first_row + row_span {
            for col in first_col..first_col + col_span {
                sectors.push((
                    row.rem_euclid(sec_count) as usize,
                    col.rem_euclid(sec_count) as usize,
                ));
            }
        }
        sectors
    }

    pub fn get_sector_size(&self) -> f32 {
        self.size / (self.matrix.len() as f32)
    }

    pub fn get_sector_count(&self) -> i32 {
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

//TESTING FEATURES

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

//draws a thin grey line on every side of each newly spawned sector tile,
//and a thick black line on the sides that lie on the outer edge of the map
fn outline_sectors(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    map: Res<Map>,
    new_tiles: Query<Entity, Added<SectorTile>>,
) {
    let last = map.get_sector_count() as usize - 1;
    let sec_size = map.get_sector_size();

    //one shared mesh and two shared materials for every line, so bevy can batch them
    let line_mesh = meshes.add(Rectangle::default());
    let edge_material = materials.add(Color::BLACK);
    let inner_material = materials.add(Color::srgb(0.85, 0.85, 0.85));

    //line thickness in world units, converted to the tile's local space (the tile is scaled up to sec_size)
    let edge_t = (sec_size * 0.02) / sec_size;
    let inner_t = 2.0 / sec_size;

    for tile in &new_tiles {
        let Some(&(row, col, _)) = map.global_map.get(&tile) else {
            continue;
        };

        //(is this side on the map's outer edge, unit direction from the tile center to that side)
        let sides = [
            (row == 0, Vec2::Y),     //top
            (row == last, -Vec2::Y), //bottom
            (col == 0, -Vec2::X),    //left
            (col == last, Vec2::X),  //right
        ];

        commands.entity(tile).with_children(|tile| {
            for (on_edge, dir) in sides {
                //edge lines sit slightly above inner lines so the grey never draws over the black corners
                let (t, material, z) = if on_edge {
                    (edge_t, edge_material.clone(), 0.45)
                } else {
                    (inner_t, inner_material.clone(), 0.4)
                };
                //tile local space spans -0.5..0.5; put the line just inside the side it belongs to
                let offset = dir * (0.5 - t / 2.0);
                let scale = if dir.x == 0.0 {
                    Vec2::new(1.0, t)
                } else {
                    Vec2::new(t, 1.0)
                };
                tile.spawn((
                    Mesh2d(line_mesh.clone()),
                    MeshMaterial2d(material),
                    //above the tile, below the number label (0.5)
                    Transform::from_translation(offset.extend(z)).with_scale(scale.extend(1.0)),
                ));
            }
        });
    }
}
