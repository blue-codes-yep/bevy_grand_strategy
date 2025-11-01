// Marching Cubes mesh generation
use bevy::prelude::*;
use bevy::mesh::Indices;
use bevy::render::render_resource::PrimitiveTopology;
use crate::terrain::generation::{VoxelGrid, TerrainConfig};

/// Marching Cubes edge table - indicates which edges are intersected for each cube configuration
const EDGE_TABLE: [i32; 256] = [
    0x0, 0x109, 0x203, 0x30a, 0x406, 0x50f, 0x605, 0x70c,
    0x80c, 0x905, 0xa0f, 0xb06, 0xc0a, 0xd03, 0xe09, 0xf00,
    0x190, 0x99, 0x393, 0x29a, 0x596, 0x49f, 0x795, 0x69c,
    0x99c, 0x895, 0xb9f, 0xa96, 0xd9a, 0xc93, 0xf99, 0xe90,
    0x230, 0x339, 0x33, 0x13a, 0x636, 0x73f, 0x435, 0x53c,
    0xa3c, 0xb35, 0x83f, 0x936, 0xe3a, 0xf33, 0xc39, 0xd30,
    0x3a0, 0x2a9, 0x1a3, 0xaa, 0x7a6, 0x6af, 0x5a5, 0x4ac,
    0xbac, 0xaa5, 0x9af, 0x8a6, 0xfaa, 0xea3, 0xda9, 0xca0,
    0x460, 0x569, 0x663, 0x76a, 0x66, 0x16f, 0x265, 0x36c,
    0xc6c, 0xd65, 0xe6f, 0xf66, 0x86a, 0x963, 0xa69, 0xb60,
    0x5f0, 0x4f9, 0x7f3, 0x6fa, 0x1f6, 0xff, 0x3f5, 0x2fc,
    0xdfc, 0xcf5, 0xfff, 0xef6, 0x9fa, 0x8f3, 0xbf9, 0xaf0,
    0x650, 0x759, 0x453, 0x55a, 0x256, 0x35f, 0x55, 0x15c,
    0xe5c, 0xf55, 0xc5f, 0xd56, 0xa5a, 0xb53, 0x859, 0x950,
    0x7c0, 0x6c9, 0x5c3, 0x4ca, 0x3c6, 0x2cf, 0x1c5, 0xcc,
    0xfcc, 0xec5, 0xdcf, 0xcc6, 0xbca, 0xac3, 0x9c9, 0x8c0,
    0x8c0, 0x9c9, 0xac3, 0xbca, 0xcc6, 0xdcf, 0xec5, 0xfcc,
    0xcc, 0x1c5, 0x2cf, 0x3c6, 0x4ca, 0x5c3, 0x6c9, 0x7c0,
    0x950, 0x859, 0xb53, 0xa5a, 0xd56, 0xc5f, 0xf55, 0xe5c,
    0x15c, 0x55, 0x35f, 0x256, 0x55a, 0x453, 0x759, 0x650,
    0xaf0, 0xbf9, 0x8f3, 0x9fa, 0xef6, 0xfff, 0xcf5, 0xdfc,
    0x2fc, 0x3f5, 0xff, 0x1f6, 0x6fa, 0x7f3, 0x4f9, 0x5f0,
    0xb60, 0xa69, 0x963, 0x86a, 0xf66, 0xe6f, 0xd65, 0xc6c,
    0x36c, 0x265, 0x16f, 0x66, 0x76a, 0x663, 0x569, 0x460,
    0xca0, 0xda9, 0xea3, 0xfaa, 0x8a6, 0x9af, 0xaa5, 0xbac,
    0x4ac, 0x5a5, 0x6af, 0x7a6, 0xaa, 0x1a3, 0x2a9, 0x3a0,
    0xd30, 0xc39, 0xf33, 0xe3a, 0x936, 0x83f, 0xb35, 0xa3c,
    0x53c, 0x435, 0x73f, 0x636, 0x13a, 0x33, 0x339, 0x230,
    0xe90, 0xf99, 0xc93, 0xd9a, 0xa96, 0xb9f, 0x895, 0x99c,
    0x69c, 0x795, 0x49f, 0x596, 0x29a, 0x393, 0x99, 0x190,
    0xf00, 0xe09, 0xd03, 0xc0a, 0xb06, 0xa0f, 0x905, 0x80c,
    0x70c, 0x605, 0x50f, 0x406, 0x30a, 0x203, 0x109, 0x0
];

use super::tri_table::TRI_TABLE;

/// Corner positions of a cube (relative to origin)
const CUBE_CORNERS: [[f32; 3]; 8] = [
    [0.0, 0.0, 0.0], // 0
    [1.0, 0.0, 0.0], // 1
    [1.0, 0.0, 1.0], // 2
    [0.0, 0.0, 1.0], // 3
    [0.0, 1.0, 0.0], // 4
    [1.0, 1.0, 0.0], // 5
    [1.0, 1.0, 1.0], // 6
    [0.0, 1.0, 1.0], // 7
];

/// Edge connections - each edge connects two corners
const EDGE_CONNECTIONS: [[usize; 2]; 12] = [
    [0, 1], [1, 2], [2, 3], [3, 0], // Bottom edges
    [4, 5], [5, 6], [6, 7], [7, 4], // Top edges
    [0, 4], [1, 5], [2, 6], [3, 7], // Vertical edges
];

/// Generate a mesh from voxel grid using Marching Cubes algorithm
pub fn generate_mesh(voxel_grid: &VoxelGrid, config: &TerrainConfig) -> Mesh {
    info!("Starting Marching Cubes mesh generation...");
    let start_time = std::time::Instant::now();

    let (width, height, depth) = voxel_grid.dimensions();
    let mut vertices = Vec::new();
    let mut indices = Vec::new();

    // Process each cube in the grid
    for z in 0..(depth - 1) {
        for y in 0..(height - 1) {
            for x in 0..(width - 1) {
                process_cube(
                    voxel_grid,
                    x, y, z,
                    config.iso_level,
                    &mut vertices,
                    &mut indices,
                );
            }
        }
    }

    let elapsed = start_time.elapsed();
    info!(
        "Marching Cubes complete in {:.3}s ({} vertices, {} triangles)",
        elapsed.as_secs_f32(),
        vertices.len(),
        indices.len() / 3
    );

    // Build Bevy mesh using builder pattern
    // Extract positions, normals, and colors
    let positions: Vec<[f32; 3]> = vertices.iter().map(|v| v.position).collect();
    let normals: Vec<[f32; 3]> = vertices.iter().map(|v| v.normal).collect();
    let colors: Vec<[f32; 4]> = vertices.iter().map(|v| v.color).collect();
    
    Mesh::new(
        PrimitiveTopology::TriangleList,
        Default::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices))
}

/// Vertex data for mesh generation
#[derive(Clone, Copy)]
struct Vertex {
    position: [f32; 3],
    normal: [f32; 3],
    color: [f32; 4],
}

/// Calculate color based on height (y-coordinate)
fn height_to_color(y: f32, max_height: f32) -> [f32; 4] {
    let normalized_height = (y / max_height).clamp(0.0, 1.0);
    
    // Color gradient: low (green) -> mid (brown) -> high (gray/white)
    if normalized_height < 0.3 {
        // Low elevation: dark green to green
        let t = normalized_height / 0.3;
        [
            0.1 + t * 0.2,  // R
            0.4 + t * 0.3,  // G
            0.1 + t * 0.1,  // B
            1.0,
        ]
    } else if normalized_height < 0.6 {
        // Mid elevation: green to brown
        let t = (normalized_height - 0.3) / 0.3;
        [
            0.3 + t * 0.3,  // R
            0.7 - t * 0.3,  // G
            0.2 - t * 0.1,  // B
            1.0,
        ]
    } else if normalized_height < 0.8 {
        // High elevation: brown to gray
        let t = (normalized_height - 0.6) / 0.2;
        [
            0.6 - t * 0.1,  // R
            0.4 - t * 0.1,  // G
            0.1 + t * 0.3,  // B
            1.0,
        ]
    } else {
        // Very high elevation: gray to white (snow peaks)
        let t = (normalized_height - 0.8) / 0.2;
        [
            0.5 + t * 0.5,  // R
            0.3 + t * 0.7,  // G
            0.4 + t * 0.6,  // B
            1.0,
        ]
    }
}

/// Process a single cube and generate triangles
fn process_cube(
    grid: &VoxelGrid,
    x: usize,
    y: usize,
    z: usize,
    iso_level: f32,
    vertices: &mut Vec<Vertex>,
    indices: &mut Vec<u32>,
) {
    let (_width, max_height, _depth) = grid.dimensions();
    // Get density values at cube corners
    let mut cube_values = [0.0; 8];
    for i in 0..8 {
        let corner = CUBE_CORNERS[i];
        let cx = x + corner[0] as usize;
        let cy = y + corner[1] as usize;
        let cz = z + corner[2] as usize;
        cube_values[i] = grid.get(cx, cy, cz);
    }

    // Determine cube configuration
    let mut cube_index = 0;
    for i in 0..8 {
        if cube_values[i] > iso_level {
            cube_index |= 1 << i;
        }
    }

    // Check if cube is entirely inside or outside the surface
    if EDGE_TABLE[cube_index] == 0 {
        return;
    }

    // Calculate vertex positions on edges
    let mut edge_vertices = [[0.0; 3]; 12];
    for i in 0..12 {
        if (EDGE_TABLE[cube_index] & (1 << i)) != 0 {
            let edge = EDGE_CONNECTIONS[i];
            let v1 = cube_values[edge[0]];
            let v2 = cube_values[edge[1]];
            
            // Linear interpolation
            let t = (iso_level - v1) / (v2 - v1);
            let t = t.clamp(0.0, 1.0);
            
            let p1 = CUBE_CORNERS[edge[0]];
            let p2 = CUBE_CORNERS[edge[1]];
            
            edge_vertices[i] = [
                x as f32 + p1[0] + t * (p2[0] - p1[0]),
                y as f32 + p1[1] + t * (p2[1] - p1[1]),
                z as f32 + p1[2] + t * (p2[2] - p1[2]),
            ];
        }
    }

    // Generate triangles
    let tri_config = TRI_TABLE[cube_index];
    let mut i = 0;
    while i < 16 && tri_config[i] != -1 {
        let base_index = vertices.len() as u32;
        
        // Get three vertices for this triangle
        let v0 = edge_vertices[tri_config[i] as usize];
        let v1 = edge_vertices[tri_config[i + 1] as usize];
        let v2 = edge_vertices[tri_config[i + 2] as usize];
        
        // Calculate normal
        let edge1 = [v1[0] - v0[0], v1[1] - v0[1], v1[2] - v0[2]];
        let edge2 = [v2[0] - v0[0], v2[1] - v0[1], v2[2] - v0[2]];
        
        let normal = [
            edge1[1] * edge2[2] - edge1[2] * edge2[1],
            edge1[2] * edge2[0] - edge1[0] * edge2[2],
            edge1[0] * edge2[1] - edge1[1] * edge2[0],
        ];
        
        // Normalize
        let length = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
        let normal = if length > 0.0001 {
            [normal[0] / length, normal[1] / length, normal[2] / length]
        } else {
            [0.0, 1.0, 0.0]
        };
        
        // Calculate colors based on height
        let color0 = height_to_color(v0[1], max_height as f32);
        let color1 = height_to_color(v1[1], max_height as f32);
        let color2 = height_to_color(v2[1], max_height as f32);
        
        // Add vertices
        vertices.push(Vertex { position: v0, normal, color: color0 });
        vertices.push(Vertex { position: v1, normal, color: color1 });
        vertices.push(Vertex { position: v2, normal, color: color2 });
        
        // Add indices
        indices.push(base_index);
        indices.push(base_index + 1);
        indices.push(base_index + 2);
        
        i += 3;
    }
}
