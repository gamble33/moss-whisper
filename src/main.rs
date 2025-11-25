mod map;

use bevy::prelude::*;

#[derive(Component)]
struct Player;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(map::MapPlugin)
        .add_systems(Startup, setup)
        .add_systems(Update, move_player)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
    
    commands.spawn((
        Sprite {
            color: Color::srgb(0.3, 0.8, 0.3),
            custom_size: Some(Vec2::new(50.0, 50.0)),
            ..default()
        },
        Player,
        Velocity::default(),
    ));
}

#[derive(Component, Default)]
struct Velocity(Vec3);

fn move_player(
    time: Res<Time>,
    input: Res<ButtonInput<KeyCode>>,
    mut query: Query<(&mut Transform, &mut Velocity), With<Player>>,
) {
    let acceleration = 8000.0;
    let damping = 8.0;
    let mut direction = Vec3::ZERO;

    if input.pressed(KeyCode::ArrowUp) || input.pressed(KeyCode::KeyW) {
        direction.y += 1.0;
    }
    if input.pressed(KeyCode::ArrowDown) || input.pressed(KeyCode::KeyS) {
        direction.y -= 1.0;
    }
    if input.pressed(KeyCode::ArrowLeft) || input.pressed(KeyCode::KeyA) {
        direction.x -= 1.0;
    }
    if input.pressed(KeyCode::ArrowRight) || input.pressed(KeyCode::KeyD) {
        direction.x += 1.0;
    }

    for (mut transform, mut velocity) in &mut query {
        let delta = time.delta_secs();

        // Apply acceleration based on input
        if direction != Vec3::ZERO {
            let accel = direction.normalize() * acceleration * delta;
            velocity.0 += &accel;
        }

        // Apply damping (exponential decay)
        let v = velocity.0.clone();
        velocity.0 -= v * damping * delta;

        // Move the player
        transform.translation += &velocity.0 * delta;
    }
}
