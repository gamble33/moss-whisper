use bevy::prelude::*;
use bevy::input::mouse::MouseMotion;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, move_camera);
    }
}

#[derive(Component)]
pub struct FlyCam {
    pub speed: f32,
    pub sensitivity: f32,
}

impl Default for FlyCam {
    fn default() -> Self {
        Self {
            speed: 20.0,
            sensitivity: 0.003,
        }
    }
}

fn move_camera(
    mut query: Query<(&mut Transform, &FlyCam)>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut mouse_motion: MessageReader<MouseMotion>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
) {
    // Use iter_mut().next() as a safe fallback for single entity queries
    let (mut transform, settings) = match query.iter_mut().next() {
        Some(v) => v,
        None => return,
    };

    // Only move if Right Mouse Button is held (so cursor doesn't get lost)
    if mouse_buttons.pressed(MouseButton::Right) {
        // 1. Rotation (Mouse)
        let mut delta = Vec2::ZERO;
        for event in mouse_motion.read() {
            delta += event.delta;
        }
        
        if delta != Vec2::ZERO {
            // Rotate around global Y (yaw)
            transform.rotate_y(-delta.x * settings.sensitivity);
            // Rotate around local X (pitch)
            transform.rotate_local_x(-delta.y * settings.sensitivity);
        }
    }

    // 2. Movement (WASD + Space/Shift)
    let mut velocity = Vec3::ZERO;
    
    // Calculate forward/right relative to camera yaw, ignoring pitch for movement
    // This feels more natural for "flying" over terrain
    let forward = transform.forward();
    let right = transform.right();
    let up = Vec3::Y;

    if keys.pressed(KeyCode::KeyW) { velocity += *forward; }
    if keys.pressed(KeyCode::KeyS) { velocity -= *forward; }
    if keys.pressed(KeyCode::KeyD) { velocity += *right; }
    if keys.pressed(KeyCode::KeyA) { velocity -= *right; }
    if keys.pressed(KeyCode::Space) { velocity += up; }
    if keys.pressed(KeyCode::ShiftLeft) { velocity -= up; }

    if velocity != Vec3::ZERO {
        transform.translation += velocity.normalize_or_zero() * settings.speed * time.delta_secs();
    }
}

