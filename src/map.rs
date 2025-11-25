use bevy::prelude::*;

#[derive(Component)]
pub struct Tile {
    pub q: i32,
    pub r: i32,
}

pub struct MapPlugin;

impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, create_hex_grid);
    }
}

const HEX_SIZE: f32 = 30.0;
const MAP_RADIUS: i32 = 5;

fn create_hex_grid(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    // Isometric scaling
    let y_squash = 0.577;
    let prism_height =  20; // How "thick" the tiles are

    let shape = RegularPolygon::new(HEX_SIZE, 6);
    let mesh_handle = meshes.add(shape);
    
    // Colors
    let top_color = materials.add(ColorMaterial::from(Color::srgb(0.4, 0.7, 0.4))); // Cosy soft green
    let side_color = materials.add(ColorMaterial::from(Color::srgb(0.4, 0.3, 0.25))); // Earthy brown
    let outline_color = materials.add(ColorMaterial::from(Color::srgba(0.2, 0.15, 0.1, 0.5))); // Dark brown outline

    let outline_shape = RegularPolygon::new(HEX_SIZE * 0.95, 6);
    let outline_mesh_handle = meshes.add(outline_shape);
    let outline_material = materials.add(ColorMaterial::from(Color::srgba(0.0, 0.0, 0.0, 0.0))); // Invisible fill for parent

    for q in -MAP_RADIUS..=MAP_RADIUS {
        for r in -MAP_RADIUS..=MAP_RADIUS {
            let x = HEX_SIZE * 3.0f32.sqrt() * (q as f32 + r as f32 / 2.0);
            let y = HEX_SIZE * 3.0 / 2.0 * r as f32;

            let iso_x = x;
            let iso_y = y * y_squash;

            // We group everything under a parent entity for the tile
            commands
                .spawn((
                    Transform::from_xyz(iso_x, iso_y, -1.0 - r as f32 * 0.1), // Z-sort by row
                    Visibility::default(),
                    Tile { q, r },
                ))
                .with_children(|parent| {
                    // 1. The "Prism" Body (Stack of dark layers)
                    // We iterate backwards so the bottom-most layer is rendered first (behind)
                    for i in 1..=prism_height {
                         parent.spawn((
                            Mesh2d(mesh_handle.clone()),
                            MeshMaterial2d(side_color.clone()),
                            Transform::from_xyz(0.0, -(i as f32), -0.01 * i as f32)
                                .with_scale(Vec3::new(1.0, y_squash, 1.0)),
                        ));
                    }

                    // 2. The Top Face
                    parent.spawn((
                        Mesh2d(mesh_handle.clone()),
                        MeshMaterial2d(outline_color.clone()), // Border
                        Transform::from_xyz(0.0, 0.0, 0.1).with_scale(Vec3::new(1.0, y_squash, 1.0)),
                    )).with_children(|top| {
                         // Inner Fill
                         top.spawn((
                            Mesh2d(outline_mesh_handle.clone()),
                            MeshMaterial2d(top_color.clone()),
                            Transform::from_xyz(0.0, 0.0, 0.01),
                        ));
                    });
                });
        }
    }
}
