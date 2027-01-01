use bevy::prelude::*;

const ARENA_HALF_EXTENTS: Vec2 = Vec2::new(360.0, 240.0);
const PLAYER_SPEED: f32 = 190.0;
const DODGE_SPEED: f32 = 520.0;
const PLAYER_SIZE: Vec2 = Vec2::new(24.0, 30.0);
const ENEMY_SIZE: Vec2 = Vec2::splat(19.0);

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "The Last Riven — Combat Prototype".into(),
                resolution: (960, 640).into(),
                resizable: false,
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                player_movement,
                enemy_pursuit,
                sword_attacks,
                keep_player_in_arena,
            ),
        )
        .run();
}

#[derive(Component)]
struct Player {
    facing: Vec2,
    health: f32,
    light_cooldown: f32,
    heavy_cooldown: f32,
    dodge_cooldown: f32,
    dodge_timer: f32,
    invulnerability_timer: f32,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            facing: Vec2::Y,
            health: 100.0,
            light_cooldown: 0.0,
            heavy_cooldown: 0.0,
            dodge_cooldown: 0.0,
            dodge_timer: 0.0,
            invulnerability_timer: 0.0,
        }
    }
}

#[derive(Component)]
struct Enemy {
    health: f32,
    contact_cooldown: f32,
    speed: f32,
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);

    commands.spawn((
        Sprite::from_color(
            Color::srgb(0.075, 0.078, 0.075),
            Vec2::new(ARENA_HALF_EXTENTS.x * 2.0, ARENA_HALF_EXTENTS.y * 2.0),
        ),
        Transform::from_xyz(0.0, 0.0, -1.0),
    ));

    commands.spawn((
        Sprite::from_color(Color::srgb(0.72, 0.70, 0.62), PLAYER_SIZE),
        Transform::from_xyz(0.0, -35.0, 2.0),
        Player::default(),
    ));

    // Temporary targets for testing movement, facing, and crowd pressure.
    for position in [
        Vec2::new(-180.0, 100.0),
        Vec2::new(170.0, 125.0),
        Vec2::new(-230.0, -95.0),
        Vec2::new(235.0, -145.0),
        Vec2::new(20.0, 205.0),
    ] {
        commands.spawn((
            Sprite::from_color(Color::srgb(0.55, 0.16, 0.12), ENEMY_SIZE),
            Transform::from_xyz(position.x, position.y, 1.0),
            Enemy {
                health: 3.0,
                contact_cooldown: 0.0,
                speed: 62.0,
            },
        ));
    }
}

fn player_movement(
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut player_query: Query<(&mut Transform, &mut Player)>,
) {
    let Ok((mut transform, mut player)) = player_query.single_mut() else {
        return;
    };

    let mut direction = Vec2::ZERO;
    if keyboard.pressed(KeyCode::KeyA) {
        direction.x -= 1.0;
    }
    if keyboard.pressed(KeyCode::KeyD) {
        direction.x += 1.0;
    }
    if keyboard.pressed(KeyCode::KeyS) {
        direction.y -= 1.0;
    }
    if keyboard.pressed(KeyCode::KeyW) {
        direction.y += 1.0;
    }

    if direction != Vec2::ZERO {
        direction = direction.normalize();
        player.facing = direction;
    }

    let delta = time.delta_secs();
    player.light_cooldown = (player.light_cooldown - delta).max(0.0);
    player.heavy_cooldown = (player.heavy_cooldown - delta).max(0.0);
    player.dodge_cooldown = (player.dodge_cooldown - delta).max(0.0);
    player.dodge_timer = (player.dodge_timer - delta).max(0.0);
    player.invulnerability_timer = (player.invulnerability_timer - delta).max(0.0);

    if keyboard.just_pressed(KeyCode::Space) && player.dodge_cooldown <= 0.0 {
        player.dodge_timer = 0.16;
        player.dodge_cooldown = 0.85;
        player.invulnerability_timer = 0.22;
    }

    let speed = if player.dodge_timer > 0.0 {
        DODGE_SPEED
    } else {
        PLAYER_SPEED
    };
    let movement = if player.dodge_timer > 0.0 {
        player.facing
    } else {
        direction
    };

    transform.translation.x += movement.x * speed * delta;
    transform.translation.y += movement.y * speed * delta;
}

fn enemy_pursuit(
    time: Res<Time>,
    mut player_query: Query<(&Transform, &mut Player)>,
    mut enemy_query: Query<(&mut Transform, &mut Enemy), Without<Player>>,
) {
    let Ok((player_transform, mut player)) = player_query.single_mut() else {
        return;
    };

    let player_position = player_transform.translation.truncate();
    let delta = time.delta_secs();

    for (mut transform, mut enemy) in &mut enemy_query {
        enemy.contact_cooldown = (enemy.contact_cooldown - delta).max(0.0);

        let enemy_position = transform.translation.truncate();
        let offset = player_position - enemy_position;
        let distance = offset.length();

        if distance > 23.0 {
            let direction = offset.normalize_or_zero();
            transform.translation.x += direction.x * enemy.speed * delta;
            transform.translation.y += direction.y * enemy.speed * delta;
        } else if enemy.contact_cooldown <= 0.0 && player.invulnerability_timer <= 0.0 {
            player.health = (player.health - 8.0).max(0.0);
            player.invulnerability_timer = 0.35;
            enemy.contact_cooldown = 0.7;
        }
    }
}

fn sword_attacks(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut player_query: Query<(&Transform, &mut Player)>,
    mut enemy_query: Query<(Entity, &Transform, &mut Enemy)>,
) {
    let Ok((player_transform, mut player)) = player_query.single_mut() else {
        return;
    };

    let (range, minimum_dot, damage, cooldown) = if keyboard.just_pressed(KeyCode::KeyK) {
        (82.0, 0.05, 3.0, 0.62)
    } else if keyboard.just_pressed(KeyCode::KeyJ) {
        (58.0, 0.35, 1.0, 0.24)
    } else {
        return;
    };

    if player.light_cooldown > 0.0 || player.heavy_cooldown > 0.0 {
        return;
    }

    if cooldown > 0.5 {
        player.heavy_cooldown = cooldown;
    } else {
        player.light_cooldown = cooldown;
    }

    let origin = player_transform.translation.truncate();
    let facing = player.facing.normalize_or_zero();

    for (entity, transform, mut enemy) in &mut enemy_query {
        let offset = transform.translation.truncate() - origin;
        let distance = offset.length();

        if distance <= range && distance > 0.0 {
            let alignment = facing.dot(offset / distance);
            if alignment >= minimum_dot {
                enemy.health -= damage;
                if enemy.health <= 0.0 {
                    commands.entity(entity).despawn();
                }
            }
        }
    }
}

fn keep_player_in_arena(mut player_query: Query<&mut Transform, With<Player>>) {
    let Ok(mut transform) = player_query.single_mut() else {
        return;
    };

    transform.translation.x = transform
        .translation
        .x
        .clamp(-ARENA_HALF_EXTENTS.x + 14.0, ARENA_HALF_EXTENTS.x - 14.0);
    transform.translation.y = transform
        .translation
        .y
        .clamp(-ARENA_HALF_EXTENTS.y + 18.0, ARENA_HALF_EXTENTS.y - 18.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn player_starts_facing_up_with_full_health() {
        let player = Player::default();
        assert_eq!(player.facing, Vec2::Y);
        assert_eq!(player.health, 100.0);
    }

    #[test]
    fn enemy_has_a_positive_health_pool() {
        let enemy = Enemy {
            health: 3.0,
            contact_cooldown: 0.0,
            speed: 62.0,
        };
        assert!(enemy.health > 0.0);
        assert!(enemy.speed > 0.0);
    }
}
