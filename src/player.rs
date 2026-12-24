use crate::map_admin::{Map, ObjType};
use bevy::ecs::entity::EntityHashSet; //use this later
use bevy::prelude::*;
use std::collections::HashSet;

pub fn player_plugin(app: &mut App) {
    app.add_systems(Startup, setup)
        .add_systems(Startup, player_spawn)
        .add_systems(Update, player_movement)
        .add_systems(Update, object_manager)
        .insert_resource(ObjTracker::new());
}

#[derive(Resource)]
struct ObjTracker {
    old_frame: HashSet<Entity>,
}
impl ObjTracker {
    fn new() -> Self {
        ObjTracker {
            old_frame: HashSet::new(),
        }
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
            MeshMaterial2d(materials.add(Color::BLACK)),
            Transform::from_scale(Vec3::splat(50.0)).with_translation(Vec2::ZERO.extend(1.0)),
            Player { speed: 1000.0 },
        ))
        .id();
    map.insert_object(entity, Vec2::ZERO.extend(1.0), ObjType::TPlayer);
}

//fn despawner - after any component is despawned also in map, map calls the destroy method and removes it
//fn visibility_manager - for every entity that is spawned but NOT in the current sectors being rendered, make invisible

fn object_manager(
    map: Res<Map>,
    player: Single<Entity, With<Player>>,
    mut transforms: Query<&mut Transform>,
    mut visibilities: Query<&mut Visibility>,
    projection: Single<&Projection, With<Camera2d>>,
    mut tracker: ResMut<ObjTracker>,
) {
    let player_sector = map.global_map[&player];
    let player_world_pos = map.matrix[player_sector.0][player_sector.1][&player_sector.2][&player];

    let world_pos_visible = match *projection {
        Projection::Orthographic(ortho) => ortho.area.size(),
        _ => Vec2::ZERO,
    };

    let sectors_visible = map.calc_visible_sectors(player_world_pos, world_pos_visible);
    let mut track_new_frame: HashSet<Entity> = HashSet::new();
    for sector_pos in sectors_visible {
        let sector = &map.matrix[sector_pos.0][sector_pos.1];
        for stat in sector.values().flatten() {
            if *stat.0 == *player {
                if let Ok(mut transform) = transforms.get_mut(*stat.0) {
                    transform.translation = Vec3::ZERO;
                }
            } else {
                let mut dist_from_player = stat.1 - player_world_pos;
                let half_map = map.size / 2.0;
                dist_from_player.x =
                    (dist_from_player.x + half_map).rem_euclid(map.size) - half_map;
                dist_from_player.y =
                    (dist_from_player.y + half_map).rem_euclid(map.size) - half_map;
                if let Ok(mut transform) = transforms.get_mut(*stat.0) {
                    transform.translation = dist_from_player;
                }
            }
            //if object was in last frame and visible this frame:
            track_new_frame.insert(*stat.0);
            tracker.old_frame.remove(stat.0);
            if let Ok(mut visibile) = visibilities.get_mut(*stat.0) {
                *visibile = Visibility::Visible;
            }
        }
    }
    for entity in &tracker.old_frame {
        //make all entities invisible
        if let Ok(mut visibile) = visibilities.get_mut(*entity) {
            *visibile = Visibility::Hidden;
        }
    }
    //replace old frame with current frame
    tracker.old_frame = track_new_frame;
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
