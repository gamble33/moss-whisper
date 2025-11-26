mod map;
mod voxel_map;
mod camera;

use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(voxel_map::VoxelMapPlugin)
        .add_plugins(camera::CameraPlugin)
        .add_systems(Startup, setup)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        /*
        Projection::Orthographic(OrthographicProjection {
            scale: 0.05, 
            // scaling_mode: ScalingMode::FixedVertical(20.0), // Removed to fix compile error
            ..OrthographicProjection::default_3d()
        }),
         */
        Transform::from_xyz(20.0, 30.0, 40.0).looking_at(Vec3::ZERO, Vec3::Y),
        camera::FlyCam::default(),
    ));

    commands.spawn((
        DirectionalLight {
            shadows_enabled: true,
            illuminance: 2000.0,
            ..default()
        },
        Transform::from_xyz(4.0, 8.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}
