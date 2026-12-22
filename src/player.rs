use crate::map_admin::{Map, ObjType};
use bevy::prelude::*;

pub fn player_plugin(app: &mut App) {
    app.add_systems(Startup, setup)
        .add_systems(Startup, player_spawn)
        .add_systems(Update, player_movement)
        .add_systems(Update, object_manager);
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
