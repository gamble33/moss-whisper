use bevy::prelude::*;
use bevy::render::render_resource::PrimitiveTopology;
use std::collections::HashMap;

const MAP_RADIUS: i32 = 20;

pub struct VoxelMapPlugin;

impl Plugin for VoxelMapPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(VoxelMap(create_voxel_map()))
            .add_systems(Startup, generate_chunk_mesh)
            .add_systems(Update, spin_system);
    }
}

#[derive(Clone, Copy)]
pub enum TileKind {
    Grass,
    Stone,
}

fn spin_system(time: Res<Time>, mut query: Query<&mut Transform, With<Mesh3d>>) {
    for mut transform in query.iter_mut() {
        // transform.rotate_y(1.0 * time.delta_secs());
        transform.rotate_y(0.5 * time.delta_secs());
    }
}

#[derive(Resource)]
pub struct VoxelMap(pub HashMap<(i32, i32, i32), TileKind>);

pub fn generate_chunk_mesh(
    voxel_map: Res<VoxelMap>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut commands: Commands,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut positions: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let sqrt_3 = 3.0f32.sqrt();
    let size = 1.0;
    let height = size * 0.5;

    for ((q, r, h), _tile_kind) in voxel_map.0.iter() {
        // Convert Axial (q, r) to World (x, z)
        let world_x = size * sqrt_3 * (*q as f32 + *r as f32 / 2.0);
        let world_z = size * 1.5 * *r as f32;

        // Convert Grid Height (h) to World Y
        let world_y = *h as f32 * height; // Stack them based on grid height

        let center = Vec3::new(world_x, world_y, world_z);
        let bottom_center = Vec3::new(center.x, center.y - height, center.z);

        // Calculate corners for top and bottom rings
        let top_corners = hex_corners(center, size);
        let bottom_corners = hex_corners(bottom_center, size);

        for i in 0..6 {
            let next = (i + 1) % 6;

            // --- TOP FACE (Triangle Fan) ---
            // Center -> Corner i -> Corner i+1
            positions.push(center.into());
            positions.push(top_corners[i].into());
            positions.push(top_corners[next].into());

            // Upward normals
            normals.push([0.0, 1.0, 0.0]);
            normals.push([0.0, 1.0, 0.0]);
            normals.push([0.0, 1.0, 0.0]);

            // --- SIDE FACE (Quad) ---
            // Formed by Top[i], Top[next], Bottom[next], Bottom[i]
            let bl = bottom_corners[i]; // Bottom Left
            let tl = top_corners[i]; // Top Left
            let tr = top_corners[next]; // Top Right
            let br = bottom_corners[next]; // Bottom Right

            // Calculate Side Normal (Horizontal)
            // Cross product of Up vector (tl-bl) and Right vector (br-bl)
            let normal_vec = (tr - tl).cross(tl - bl).normalize();
            let n = [normal_vec.x, normal_vec.y, normal_vec.z];

            // Triangle 1: Bottom-Left -> Top-Left -> Top-Right
            positions.push(bl.into());
            positions.push(tl.into());
            positions.push(tr.into());
            normals.push(n);
            normals.push(n);
            normals.push(n);

            // Triangle 2: Bottom-Left -> Top-Right -> Bottom-Right
            positions.push(bl.into());
            positions.push(tr.into());
            positions.push(br.into());
            normals.push(n);
            normals.push(n);
            normals.push(n);
        }
    }

    // 4. Build Mesh
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        bevy::asset::RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);

    commands.spawn((
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.2, 0.8, 0.2), // Green
            cull_mode: None,                        // Double-sided just in case
            ..default()
        })),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));
}

fn hex_corners(center: Vec3, size: f32) -> [Vec3; 6] {
    const PI: f32 = std::f32::consts::PI;
    let mut corners = [Vec3::ZERO; 6];
    for i in 0..6 {
        let angle = (PI / 3.0) * i as f32 + PI / 6.0;
        corners[i] = center + Vec3::new(size * angle.cos(), 0.0, size * angle.sin());
    }
    corners
}

fn create_voxel_map() -> HashMap<(i32, i32, i32), TileKind> {
    let mut map = HashMap::new();
    for q in -MAP_RADIUS..=MAP_RADIUS {
        for r in -MAP_RADIUS..=MAP_RADIUS {
            // Generate height using Perlin noise
            // Scale inputs to make the noise "larger" (smoother features)
            let scale = 0.1;
            let noise_val = perlin_noise(q as f32 * scale, r as f32 * scale);
            
            // Map 0..1 noise to height 0..10
            let height = (noise_val * 30.0).max(1.0) as i32;

            // Fill column
            for h in 0..height {
                map.insert((q, r, h), TileKind::Grass);
            }
        }
    }
    map
}

// --- Simple Perlin-like Noise Implementation ---

fn perlin_noise(x: f32, y: f32) -> f32 {
    let x0 = x.floor() as i32;
    let y0 = y.floor() as i32;
    let x1 = x0 + 1;
    let y1 = y0 + 1;

    let sx = x - x.floor();
    let sy = y - y.floor();

    // Interpolate dot products of gradients
    let n0 = dot_grid_gradient(x0, y0, x, y);
    let n1 = dot_grid_gradient(x1, y0, x, y);
    let ix0 = lerp(n0, n1, smoothstep(sx));

    let n0 = dot_grid_gradient(x0, y1, x, y);
    let n1 = dot_grid_gradient(x1, y1, x, y);
    let ix1 = lerp(n0, n1, smoothstep(sx));

    let value = lerp(ix0, ix1, smoothstep(sy));
    
    // Normalize to 0.0 - 1.0 range (approximate)
    (value + 1.0) / 2.0
}

fn dot_grid_gradient(ix: i32, iy: i32, x: f32, y: f32) -> f32 {
    // Pseudo-random gradient vector
    let (gx, gy) = random_gradient(ix, iy);

    // Distance vector
    let dx = x - ix as f32;
    let dy = y - iy as f32;

    dx * gx + dy * gy
}

fn random_gradient(ix: i32, iy: i32) -> (f32, f32) {
    // Simple hash to generate a pseudo-random gradient vector
    let w = 8 * 32; // Word size
    let s = w / 2;
    let mut a = ix as u32;
    let mut b = iy as u32;
    a = a.wrapping_mul(3284157443);
    b ^= a.rotate_left(s as u32) ^ w as u32;
    b = b.wrapping_mul(1911520717);
    a ^= b.rotate_left(s as u32) ^ w as u32;
    a = a.wrapping_mul(2048419325);
    
    let random = a as f32 * (std::f32::consts::PI * 2.0 / !(0u32) as f32);
    
    (random.cos(), random.sin())
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + t * (b - a)
}

// Smoothstep function for smoother interpolation
fn smoothstep(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}
